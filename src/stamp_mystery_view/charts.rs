//! The map that unfolds out of the book, drawn once for each chart and kept.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{INK, WHITE};
use super::words;
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::options::RENDER_SCALE;
use crate::stamp_mystery::facts;
use crate::stamp_mystery::map::{self, HIGH, Land, WIDE};

/// Where the map lies in the picture. A unit of a chart is a unit of the picture.
pub const MAP: Rect = Rect::new(260.0, 118.0, WIDE, HIGH);

/// Colours of an old atlas: jewels under a little dust, so that what is pointed at stands out.
const TINTS: [Color; 6] = [
    hex(0xd86468),
    hex(0xe0985c),
    hex(0x54a47c),
    hex(0x9070b8),
    hex(0xd890a8),
    hex(0x54a0b0),
];
pub const SEA: Color = hex(0x20589c);
const NOBODY: Color = hex(0x8c90a4);
const BORDER: Color = hex(0x201448);
/// Neighbours, once a clue has told of them. No country has this colour by itself.
const NEAR: Color = hex(0xf8d078);

pub fn on_map(at: Vec2) -> Vec2 {
    at - vec2(MAP.x, MAP.y)
}

pub fn in_picture(at: Vec2) -> Vec2 {
    at + vec2(MAP.x, MAP.y)
}

/// What the clues have lit up: the continent, or the neighbours, of a country.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Lit {
    pub continent: Option<usize>,
    pub neighbours: Option<usize>,
}

impl Lit {
    fn colour(&self, country: usize) -> Color {
        let known = facts::countries();
        let plain = TINTS[map::tint(country)];
        if let Some(secret) = self.neighbours
            && known[secret].neighbours.contains(&country)
        {
            return NEAR;
        }
        if let Some(secret) = self.continent {
            let shared = |place: &&str| known[secret].continents.contains(place);
            if !known[country].continents.iter().any(shared) {
                return mix(plain, hex(0x2c4c8c), 0.8);
            }
        }
        plain
    }
}

#[derive(Default)]
pub struct Charts {
    made: RefCell<HashMap<(usize, Lit), Rc<Print>>>,
}

impl Charts {
    pub fn get(&self, chart: usize, lit: Lit) -> Rc<Print> {
        let mut made = self.made.borrow_mut();
        // The plain ones and a few that are lit up.
        if made.len() > 40 {
            made.clear();
        }
        made.entry((chart, lit))
            .or_insert_with(|| Rc::new(draw(chart, lit)))
            .clone()
    }
}

/// A chart with its top left corner at the origin.
fn draw(chart: usize, lit: Lit) -> Print {
    let print = Print::new(RENDER_SCALE, |ink| {
        ink.rect(0.0, 0.0, WIDE, HIGH, SEA);
        let line = mix(SEA, WHITE, 0.1);
        for k in 1..10 {
            ink.rect(100.0 * k as f32, 0.0, 1.0, HIGH, line);
        }
        for k in 1..6 {
            ink.rect(0.0, 93.3 * k as f32, WIDE, 1.0, line);
        }
        let map = &map::charts()[chart];
        for land in &map.lands {
            let colour = land.country.map_or(NOBODY, |country| lit.colour(country));
            ink.triangles(&land.points, &land.triangles, |at| at, colour);
        }
        ink.slim = true;
        for outline in map.lands.iter().flat_map(Land::outlines) {
            ink.stroke(&smoothed(outline), 0.9, fade(BORDER, 0.9), true);
        }
        ink.slim = false;
        if chart > 0 {
            for pin in map.pins.iter().filter(|pin| pin.small) {
                ink.ring(pin.at, 8.0, 2.0, WHITE);
                ink.hard = true;
                ink.circle(pin.at, 3.8, lit.colour(pin.country));
                ink.hard = false;
            }
        }
    });
    // Land goes on beyond the edges.
    print.piece(Vec2::ZERO, vec2(WIDE, HIGH))
}

/// A coast without the bends too small to see, which leaves about half of its corners.
pub fn smoothed(outline: &[Vec2]) -> Vec<Vec2> {
    const SMALL: f32 = 0.7;
    let Some((&first, &last)) = outline.first().zip(outline.last()) else {
        return Vec::new();
    };
    let mut line = vec![first];
    // Stretches still to look at, the next one at the end.
    let mut stretches = vec![(0, outline.len() - 1)];
    while let Some((from, to)) = stretches.pop() {
        let (a, b) = (outline[from], outline[to]);
        let along = (b - a).normalize_or_zero();
        let off = |at: Vec2| {
            if along == Vec2::ZERO {
                at.distance(a)
            } else {
                (at - a).perp_dot(along).abs()
            }
        };
        let bend = (from + 1..to)
            .map(|k| (k, off(outline[k])))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match bend {
            Some((k, far)) if far > SMALL => stretches.extend([(k, to), (from, k)]),
            _ if b.distance(line[line.len() - 1]) > 0.25 => line.push(b),
            _ => {}
        }
    }
    if line.len() > 2 && last.distance(first) < 0.25 {
        line.pop();
    }
    line
}

/// Lights up the country under the pointer. Its name is not told.
pub fn glow(ink: &mut Ink, chart: usize, country: usize, time: f32) {
    let map = &map::charts()[chart];
    let bright = hex(0xfff8a0);
    let inside = |at: Vec2| in_picture(at.clamp(Vec2::ZERO, vec2(WIDE, HIGH)));
    let lands = map.lands.iter();
    for land in lands.filter(|land| land.country == Some(country)) {
        ink.triangles(&land.points, &land.triangles, inside, bright);
        ink.slim = true;
        for outline in land.outlines().filter(|outline| outline.len() > 2) {
            let line: Vec<Vec2> = outline.iter().map(|&at| inside(at)).collect();
            ink.stroke(&smoothed(&line), 1.6, hex(0xb81838), true);
        }
        ink.slim = false;
    }
    if let Some(pin) = map.pins.iter().find(|pin| pin.country == country) {
        let at = in_picture(pin.at);
        let radius = if pin.small { 11.0 } else { 9.0 } + 1.6 * (time * 6.0).sin();
        ink.ring(at, radius, 6.0, INK);
        ink.ring(at, radius, 3.4, hex(0xff3048));
        if pin.small {
            ink.circle(at, 4.0, bright);
        }
    }
}

/// Room that the plane takes up about its middle, with the pilot's head.
const PLANE: f32 = 36.0;

/// Where the plane waits beside a country, so that it covers neither the country nor its ring.
/// Beside one that nearly fills the chart, only the ring is kept clear.
pub fn beside(chart: usize, country: usize) -> Option<Vec2> {
    let pin = map::pin(chart, country)?;
    let lands: Vec<&Land> = (map::charts()[chart].lands.iter())
        .filter(|land| land.country == Some(country))
        .collect();
    let room = Rect::new(PLANE, PLANE, WIDE - PLANE * 2.0, HIGH - PLANE * 2.0);
    let clear = |at: Vec2| {
        let ring = (0..8).map(|k| at + Vec2::from_angle(k as f32 * TAU / 8.0) * PLANE);
        let mut around = ring.chain([at]);
        !around.any(|at| lands.iter().any(|land| land.holds(at)))
    };
    // The nearest ones first, and of those the one to the upper left.
    let mut places = [66.0, 88.0, 120.0, 170.0, 230.0]
        .into_iter()
        .flat_map(|far| (0..8).map(move |k| (far, k)))
        .map(|(far, k)| pin + Vec2::from_angle(-0.72 * PI + k as f32 * TAU / 8.0) * far)
        .filter(|&at| room.contains(at));
    let nearest = places.clone().next();
    places.find(|&at| clear(at)).or(nearest).map(in_picture)
}

/// And where it waits beside a part of the world: at the lower corner of its frame.
pub fn beside_frame(chart: usize) -> Vec2 {
    let place = frame(chart);
    let at = vec2(place.x, place.bottom()) + vec2(-10.0, 16.0);
    at.clamp(
        vec2(MAP.x, MAP.y) + PLANE,
        vec2(MAP.right(), MAP.bottom()) - PLANE,
    )
}

/// A country that it is not.
pub fn cross(ink: &mut Ink, chart: usize, country: usize) {
    if let Some(at) = map::pin(chart, country) {
        let at = in_picture(at);
        for (width, colour) in [(8.0, WHITE), (4.6, hex(0xd01838))] {
            for way in [vec2(8.0, 8.0), vec2(8.0, -8.0)] {
                ink.line(at - way, at + way, width, colour);
            }
        }
    }
}

/// Where a chart lies on the map of the world, in the picture.
pub fn frame(chart: usize) -> Rect {
    let (at, half) = map::charts()[chart].place;
    let low = (at - half).clamp(Vec2::splat(4.0), vec2(WIDE, HIGH) - 4.0);
    let high = (at + half).clamp(Vec2::splat(4.0), vec2(WIDE, HIGH) - 4.0);
    let (low, high) = (in_picture(low), in_picture(high));
    Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
}

/// The chart under a place on the map of the world. Of two, the nearer one, which is smaller.
pub fn chart_at(at: Vec2) -> Option<usize> {
    let size = |chart: &usize| frame(*chart).w * frame(*chart).h;
    (1..map::charts().len())
        .filter(|&chart| frame(chart).contains(at))
        .min_by(|a, b| size(a).total_cmp(&size(b)))
}

/// A place to point at for a chart: inside its frame, and in no smaller one's.
pub fn chart_spot(chart: usize) -> Vec2 {
    let place = frame(chart);
    let middle = vec2(place.x + place.w / 2.0, place.y + place.h / 2.0);
    let mut best = (middle, f32::INFINITY);
    for k in 0..=400 {
        let share = vec2((k % 21) as f32 / 20.0, (k / 21) as f32 / 19.1);
        let at = vec2(place.x, place.y) + 2.0 + share * vec2(place.w - 4.0, place.h - 4.0);
        let far = at.distance(middle);
        if far < best.1 && chart_at(at) == Some(chart) {
            best = (at, far);
        }
    }
    best.0
}

/// The frames of all the charts on the world, with one of them lit up.
pub fn frames(ink: &mut Ink, letters: &Lettering, chosen: Option<usize>, time: f32) {
    let edge = |place: Rect| {
        [
            vec2(place.x, place.y),
            vec2(place.right(), place.y),
            vec2(place.right(), place.bottom()),
            vec2(place.x, place.bottom()),
        ]
    };
    for chart in 1..map::charts().len() {
        ink.stroke(&edge(frame(chart)), 1.6, fade(WHITE, 0.6), true);
    }
    if let Some(chart) = chosen {
        let place = frame(chart);
        ink.rect(
            place.x,
            place.y,
            place.w,
            place.h,
            fade(hex(0xfff0a0), 0.34),
        );
        let beat = 1.0 + 0.6 * (time * 6.0).sin();
        ink.stroke(&edge(place), 7.0 + beat, INK, true);
        ink.stroke(&edge(place), 3.6 + beat, hex(0xffc830), true);
        // Its name, on a tag at its upper edge.
        let style = Style::new(21.0, INK).weight(0.2).centred();
        let name = map::charts()[chart].name;
        let half = words::width(letters, name, &style) / 2.0 + 14.0;
        let x = (place.x + place.w / 2.0).clamp(MAP.x + half + 6.0, MAP.right() - half - 6.0);
        let y = (place.y - 34.0).max(MAP.y + 6.0);
        ink.rect(x - half - 2.0, y - 2.0, half * 2.0 + 4.0, 38.0, INK);
        ink.rect(x - half, y, half * 2.0, 34.0, hex(0xffc830));
        words::write(ink, letters, name, vec2(x, y + 7.0), &style);
    }
}
