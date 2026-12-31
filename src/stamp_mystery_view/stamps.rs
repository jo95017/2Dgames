//! The stamps: a picture in perforated paper, drawn once at each size that is needed and kept.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::rc::Rc;
use std::sync::LazyLock;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::charts::smoothed;
use super::flag;
use super::kit::{Art, Detail, INK, WHITE};
use super::pictures::{self, Drawing, HIGH};
use super::robin;
use super::scenery::{disc, sky};
use super::words;
use crate::shared::ink::{Ink, Place, Print, Shape, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::options::RENDER_SCALE;
use crate::stamp_mystery::facts::{self, Clue};
use crate::stamp_mystery::flags::{self, Flag};
use crate::stamp_mystery::map::{self, Land};

/// The size of most stamps. Prints are this times the scale of their [`Size`].
pub const STAMP: Vec2 = vec2(200.0, 214.0);

/// From the paper's edge to the picture, and to the bottom of the holes.
const MARGIN: f32 = 15.0;
const HOLE: f32 = 4.4;

/// How large a stamp is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Size {
    /// Beside an older clue.
    Tiny,
    /// In the album.
    Small,
    /// The newest clue.
    Middle,
    /// On a country's own page.
    Large,
}

impl Size {
    pub const ALL: [Self; 4] = [Self::Tiny, Self::Small, Self::Middle, Self::Large];

    /// How many times its own size a stamp is, when it is printed.
    pub fn scale(self) -> f32 {
        [0.42, 0.62, 1.16, 1.75][self as usize]
    }

    /// The smallest that is as large as this, or the largest there is.
    pub fn for_scale(scale: f32) -> Self {
        let large = |size: &Self| size.scale() >= scale * 0.9;
        Self::ALL.into_iter().find(large).unwrap_or(Self::Large)
    }

    fn detail(self) -> Detail {
        let [fine, speck, soft, shaded, rimmed] = [
            [0.8, 2.6, 30.0, 18.0, 60.0],
            [0.8, 2.6, 30.0, 17.0, 50.0],
            [0.8, 2.4, 16.0, 14.0, 50.0],
            [0.9, 2.6, 18.0, 15.0, 60.0],
        ][self as usize];
        Detail {
            fine,
            speck,
            soft,
            shaded,
            rimmed,
        }
    }

    /// Holes along the top.
    fn holes(self) -> usize {
        [7, 9, 11, 12][self as usize]
    }
}

/// What is on a stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Clue(Clue, usize),
    /// A country's own, for the album.
    Country(usize),
    /// For whoever has filled the album.
    Robin,
}

impl Face {
    /// A flag and a map are on a wider stamp.
    pub fn size(self) -> Vec2 {
        match self {
            Self::Clue(Clue::Flag | Clue::Shape, _) => vec2(290.0, STAMP.y),
            _ => STAMP,
        }
    }
}

/// Every stamp that has been wanted so far.
#[derive(Default)]
pub struct Prints {
    made: RefCell<HashMap<(Face, Size), Rc<Print>>>,
}

impl Prints {
    pub fn get(&self, letters: &Lettering, face: Face, size: Size) -> Rc<Print> {
        let mut made = self.made.borrow_mut();
        // Enough for any screen. A long evening does not fill the memory.
        if made.len() > 400 {
            made.clear();
        }
        made.entry((face, size))
            .or_insert_with(|| Rc::new(stamp(letters, face, size)))
            .clone()
    }
}

/// A stamp by its middle. `scale` is how many times its own size it is.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    pub at: Vec2,
    pub scale: f32,
    /// Anticlockwise.
    pub angle: f32,
    /// How far it is above the paper.
    pub lift: f32,
}

impl Shown {
    pub fn new(at: Vec2, scale: f32) -> Self {
        Self {
            at,
            scale,
            angle: 0.0,
            lift: 0.0,
        }
    }

    pub fn turned(self, angle: f32) -> Self {
        Self { angle, ..self }
    }

    pub fn lifted(self, lift: f32) -> Self {
        Self { lift, ..self }
    }

    /// A corner of a stamp this large, from (-1, -1) at its top left to (1, 1).
    fn corner(&self, stamp: Vec2, corner: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(-self.angle).rotate(corner * stamp / 2.0 * self.scale)
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering, prints: &Prints, face: Face) {
        let size = Size::for_scale(self.scale);
        let print = prints.get(letters, face, size);
        // A hard shadow, further off for a stamp in the air.
        let off = vec2(0.7, 1.0) * (1.5 + 5.0 * self.scale + self.lift);
        let shadow = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| self.corner(face.size(), vec2(x, y) * 0.985) + off);
        ink.convex(&shadow, fade(INK, 0.4));
        let (from, times) = (
            self.corner(face.size(), vec2(-1.0, -1.0)),
            self.scale / size.scale(),
        );
        let turn = Vec2::from_angle(-self.angle) * times;
        ink.print_by(&print, |at| from + turn.rotate(at));
    }
}

/// Paper with a row of bites out of every edge.
fn paper(ink: &mut Ink, size: Size, stamp: Vec2, colour: Color) {
    let bites = match size {
        Size::Large | Size::Middle => 4,
        Size::Tiny | Size::Small => 2,
    };
    let across = size.holes() as f32 * stamp.x / STAMP.x;
    let holes = [across.round() as usize, size.holes() + 1];
    let shape = perforated(stamp, holes, bites, HOLE);
    let place = Place::new(Vec2::ZERO).scaled(size.scale(), size.scale());
    ink.shape(&shape, &place, colour);
}

/// Where a stamp of this size will be, in a colour a little lighter than its mount.
pub fn ghost(ink: &mut Ink, corner: Vec2, size: Vec2, colour: Color) {
    let holes = [size.x, size.y].map(|long| (long / 21.0) as usize);
    ink.hard = true;
    let shape = perforated(size, holes, 2, 4.2);
    ink.shape(&shape, &Place::new(corner), colour);
    ink.hard = false;
}

/// A sheet with so many holes along the top and down the side, its top left at the origin.
fn perforated(size: Vec2, holes: [usize; 2], bites: usize, deep: f32) -> Shape {
    let mut points = Vec::new();
    let corners = [vec2(0.0, 0.0), vec2(size.x, 0.0), size, vec2(0.0, size.y)];
    for (k, &from) in corners.iter().enumerate() {
        let to = corners[(k + 1) % 4];
        let count = holes[k % 2];
        let way = (to - from).normalize();
        let pitch = (to - from).length() / count as f32;
        points.push(from);
        for hole in 0..count {
            let middle = from + way * pitch * (hole as f32 + 0.5);
            for bite in 0..=bites {
                let turn = PI * bite as f32 / bites as f32;
                let along = way * -turn.cos() * pitch * 0.27;
                points.push(middle + along + way.perp() * turn.sin() * deep);
            }
        }
    }
    let flipped: Vec<(f32, f32)> = points.iter().map(|at| (at.x, -at.y)).collect();
    Shape::new(&flipped)
}

/// Draws a picture on the paper, cut off at its margin.
fn layer(ink: &mut Ink, size: Size, stamp: Vec2, draw: impl FnOnce(&mut Art)) {
    let scale = size.scale();
    draw(&mut Art {
        ink,
        place: Place::new(vec2(stamp.x / 2.0, stamp.y - MARGIN) * scale).scaled(scale, scale),
        detail: size.detail(),
        under: Vec::new(),
        paper: (Vec2::splat(MARGIN * scale), (stamp - MARGIN) * scale),
    });
}

fn poster(ink: &mut Ink, size: Size, drawing: Drawing) {
    match drawing {
        Drawing::Poster(draw) => layer(ink, size, STAMP, draw),
        Drawing::Animal(species, scene) => {
            layer(ink, size, STAMP, scene);
            let scale = size.scale();
            let side = HIGH * scale;
            let coarse = if size == Size::Small { 1.3 } else { 1.0 };
            let room = (STAMP - MARGIN * 2.0) * scale;
            let whole = Print::new(RENDER_SCALE, |ink| {
                let middle = vec2(room.x / 2.0, room.y - side / 2.0);
                pictures::animal(ink, species, middle, side, coarse);
            });
            // Whatever sticks out of the picture is cut off.
            let cut = whole.piece(Vec2::ZERO, room);
            ink.print_at(&cut, Vec2::splat(MARGIN * scale), 1.0);
        }
    }
}

fn stamp(letters: &Lettering, face: Face, size: Size) -> Print {
    let whole = Print::new(RENDER_SCALE, |ink| {
        paper(ink, size, face.size(), WHITE);
        match face {
            Face::Clue(Clue::Flag, country) => {
                layer(ink, size, face.size(), |a| {
                    a.flat(
                        &[(-150., -5.), (150., -5.), (150., 190.), (-150., 190.)],
                        hex(0x24205c),
                    );
                });
                let small = matches!(size, Size::Tiny | Size::Small);
                let flag = if small {
                    flags::small(country)
                } else {
                    flags::large(country)
                };
                let room = vec2(248.0, 172.0) * size.scale();
                put_flag(ink, flag, face.size() * size.scale() / 2.0, room, small);
            }
            Face::Clue(Clue::Shape, country) => shape(ink, size, face.size(), country),
            Face::Clue(clue, country) => poster(ink, size, pictures::of(clue, country)),
            Face::Country(country) => {
                poster(ink, size, pictures::best(country));
                own(ink, letters, size, country);
            }
            Face::Robin => layer(ink, size, STAMP, |a| {
                let gold = hex(0xd89020);
                sky(a, gold);
                disc(a, gold, (0., 96.), 54., hex(0xfff0a0));
                a.flat(
                    &[(-90., -5.), (90., -5.), (90., 26.), (-90., 26.)],
                    hex(0x8c2c40),
                );
                let pose = robin::Pose::still(robin::Mood::Glad);
                a.within((0., 16.), 0., Vec2::splat(0.98), |a| {
                    robin::figure(a, &pose)
                });
            }),
        }
    });
    let side = face.size().max_element() * size.scale();
    whole
        .without_hidden(side)
        .piece(Vec2::ZERO, face.size() * size.scale())
}

/// The flag and the price, on a country's own stamp.
fn own(ink: &mut Ink, letters: &Lettering, size: Size, country: usize) {
    let scale = size.scale();
    let flag = flags::small(country);
    let room = vec2(58.0, 42.0);
    let shown = flag.size * (room / flag.size).min_element();
    let middle = vec2(MARGIN + 7.0, MARGIN + 7.0) + shown / 2.0;
    let edge = (shown + 6.0) * scale;
    let corner = middle * scale - edge / 2.0;
    // Nepal's is no rectangle, and needs something behind it.
    ink.rect(corner.x, corner.y, edge.x, edge.y, WHITE);
    let hard = size != Size::Large;
    put_flag(ink, flag, middle * scale, room * scale, hard);
    let price = format!("{}P", facts::countries()[country].level);
    let at = vec2(MARGIN + 7.0, STAMP.y - MARGIN - 21.0) * scale;
    let style = Style::new(15.0 * scale, INK).weight(0.2).light();
    words::write(ink, letters, &price, at + Vec2::splat(1.6 * scale), &style);
    let style = Style {
        colour: WHITE,
        ..style
    };
    words::write(ink, letters, &price, at, &style);
}

/// A flag on a stamp. A small one does without soft edges.
fn put_flag(ink: &mut Ink, flag: &Flag, middle: Vec2, room: Vec2, hard: bool) {
    ink.hard = hard;
    flag::draw(ink, flag, middle, room);
    ink.hard = false;
}

/// The coasts of the world, much simplified, on a map one unit wide.
static WORLD: LazyLock<Vec<Shape>> = LazyLock::new(|| {
    let mut coasts = Vec::new();
    for land in &map::charts()[0].lands {
        for outline in land.outlines() {
            let mut kept: Vec<Vec2> = Vec::new();
            for &at in outline {
                if kept.last().is_none_or(|last| last.distance(at) > 9.0) {
                    kept.push(at);
                }
            }
            if kept.len() > 3 {
                let flipped: Vec<_> = kept
                    .iter()
                    .map(|at| (at.x / map::WIDE, -at.y / map::WIDE))
                    .collect();
                coasts.push(Shape::new(&flipped));
            }
        }
    }
    coasts
});

/// A small map of the world with a mark on it.
pub fn little_world(ink: &mut Ink, corner: Vec2, wide: f32, country: usize) {
    let place = Place::new(corner).scaled(wide, wide);
    ink.hard = true;
    for coast in WORLD.iter() {
        ink.shape(coast, &place, hex(0x8cc8d8));
    }
    ink.hard = false;
    if let Some(pin) = map::pin(0, country) {
        let at = corner + pin * wide / map::WIDE;
        let size = (wide * 0.028).max(2.6);
        ink.ring(at, size * 2.1, size * 0.7, hex(0xffd040));
        ink.circle(at, size, hex(0xff3838));
    }
}

/// A country by itself on the sea, with a small map of where it is.
fn shape(ink: &mut Ink, size: Size, stamp: Vec2, country: usize) {
    let scale = size.scale();
    let (sea, deep) = (hex(0x1868b8), hex(0x14286c));
    layer(ink, size, stamp, |a| {
        a.flat(
            &[(-150., -5.), (150., -5.), (150., 190.), (-150., 190.)],
            sea,
        );
        let line = mix(sea, WHITE, 0.14);
        // Lines this thin come out in dashes on a small stamp.
        let lines = if scale > 1.0 { 1..8 } else { 0..0 };
        for k in lines {
            let (x, y) = (-130. + 32.5 * k as f32, 30.7 * k as f32);
            a.flat(&[(x, 0.), (x + 1.2, 0.), (x + 1.2, 184.), (x, 184.)], line);
            a.flat(
                &[(-130., y), (130., y), (130., y + 1.2), (-130., y + 1.2)],
                line,
            );
        }
        a.flat(&[(-4., -5.), (150., -5.), (150., 95.), (-4., 95.)], WHITE);
        a.flat(&[(0., -5.), (150., -5.), (150., 91.), (0., 91.)], deep);
    });
    let corner = vec2(stamp.x / 2.0 + 3.0, stamp.y - MARGIN - 82.0) * scale;
    little_world(ink, corner, 124.0 * scale, country);

    let middle = vec2(MARGIN + 66.0, stamp.y / 2.0) * scale;
    if map::is_speck(country) {
        // Nobody could make out its shape, so it is what it is: a dot in the sea.
        for (radius, share) in [(44.0, 0.16), (27.0, 0.3)] {
            ink.circle(middle, radius * scale, mix(sea, WHITE, share));
        }
        ink.circle(middle, 7.0 * scale, hex(0xffc838));
        return;
    }
    // Canada has so many islands that a small stamp has to do with those on the map of the world.
    let whole = map::shape(country);
    let lands: Vec<&Land> = if scale < 1.0 && whole.points.len() > 1_000 {
        let world = map::charts()[0].lands.iter();
        world.filter(|land| land.country == Some(country)).collect()
    } else {
        vec![whole]
    };
    let points = || lands.iter().flat_map(|land| land.points.iter().copied());
    let low = points().fold(Vec2::INFINITY, Vec2::min);
    let high = points().fold(Vec2::NEG_INFINITY, Vec2::max);
    let times = (vec2(116.0, 164.0) * scale / (high - low)).min_element();
    let place = |at: Vec2| middle + (at - (low + high) / 2.0) * times;
    let off = vec2(2.4, 3.4) * scale;
    for land in lands {
        if scale > 1.0 {
            ink.triangles(&land.points, &land.triangles, |at| place(at) + off, deep);
        }
        ink.triangles(&land.points, &land.triangles, place, hex(0xffc838));
        ink.slim = true;
        for outline in land.outlines() {
            let line: Vec<Vec2> = outline.iter().map(|&at| place(at)).collect();
            let width = 1.0 * scale.max(1.0);
            ink.stroke(&smoothed(&line), width, hex(0x8c3428), true);
        }
        ink.slim = false;
    }
}
