//! The bridge that grows across the river, stone by stone.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::folk::Cast;
use super::land::{FAR, LIP, NEAR, ROAD, WATER, paving};
use super::palette::{CRIMSON, GOLD, LEAF, LEATHER, Palette, WHITE};
use crate::legion_bridge::STONES;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::{Lamp, limb};

/// The middle of the arch, and its outer and inner sizes.
const HEART: Vec2 = vec2((NEAR + FAR) / 2.0, WATER + 6.0);
const OUTER: Vec2 = vec2(230.0, HEART.y - LIP - 8.0);
const INNER: Vec2 = vec2(170.0, 66.0);
/// How far the back of the arch is towards the middle of the picture.
const DEPTH: f32 = 0.86;

/// The place in the arch of each stone in turn: from both sides to the middle.
const ORDER: [usize; STONES] = [0, 9, 1, 8, 2, 7, 3, 6, 4, 5];

/// A corner of the arch: `turn` runs from 0 at the near side to 1 at the far one.
fn on_arch(turn: f32, size: Vec2) -> Vec2 {
    let angle = PI * (1.0 - turn);
    HEART + vec2(angle.cos(), -angle.sin()) * size
}

/// Where a stone goes, for whatever flies up when it lands.
pub fn stone_at(stone: usize) -> Vec2 {
    let place = ORDER[stone.min(STONES - 1)];
    on_arch((place as f32 + 0.5) / STONES as f32, (OUTER + INNER) / 2.0)
}

/// The corners of one stone: along its outer edge and back along its inner one.
fn wedge(place: usize) -> [Vec2; 6] {
    let turn = |t: f32| (place as f32 + 0.012 + 0.976 * t) / STONES as f32;
    [
        on_arch(turn(0.0), OUTER),
        on_arch(turn(0.5), OUTER),
        on_arch(turn(1.0), OUTER),
        on_arch(turn(1.0), INNER),
        on_arch(turn(0.5), INNER),
        on_arch(turn(0.0), INNER),
    ]
}

/// The bridge with `stones` laid. The newest is `drop` units above its place. `deck` is
/// how much of the road on top is there, from 0 to 1.
pub fn draw(ink: &mut Ink, colours: &Palette, stones: usize, drop: f32, deck: f32, time: f32) {
    let laid = || ORDER.iter().take(stones).enumerate();
    let lifted = |stone: usize| if stone + 1 == stones { drop } else { 0.0 };

    for (_, &place) in laid().filter(|(stone, _)| lifted(*stone) == 0.0) {
        reflection(ink, colours, place, time);
    }
    if deck < 1.0 {
        scaffold(ink, colours, 1.0 - deck);
    }
    for (_, &place) in laid().filter(|(stone, _)| lifted(*stone) == 0.0) {
        inside(ink, colours, place);
    }
    if deck > 0.0 {
        road(ink, colours, deck);
    }
    if stones < STONES {
        for &place in &ORDER[stones..] {
            chalk(ink, place, stones < STONES && place == ORDER[stones], time);
        }
    }
    for (stone, &place) in laid() {
        let up = vec2(0.0, -lifted(stone));
        if up.y < 0.0 {
            // A streak behind it as it falls.
            let at = stone_at(stone) + up;
            let tail = [
                at + vec2(-30.0, 0.0),
                at + vec2(30.0, 0.0),
                at + vec2(8.0, up.y - 50.0),
                at + vec2(-8.0, up.y - 50.0),
            ];
            ink.convex(&tail, fade(WHITE, 0.5));
        }
        block(ink, colours, place, up);
    }
}

/// One stone of the arch.
fn block(ink: &mut Ink, colours: &Palette, place: usize, up: Vec2) {
    let points = wedge(place).map(|at| at + up);
    let middle = points.iter().sum::<Vec2>() / 6.0;
    let lamp = Lamp::at(colours.light, middle.x);
    // Every other stone is from another bed of the quarry.
    let colour = if place.is_multiple_of(2) {
        colours.stone
    } else {
        mix(colours.stone, colours.rock, 0.16)
    };
    lamp.block(ink, &points, 0.78, colour);
}

/// The underside of a stone, which shows at the sides of the arch.
fn inside(ink: &mut Ink, colours: &Palette, place: usize) {
    let points = wedge(place);
    let eye = vec2(HEART.x, ROAD - 10.0);
    let back = |at: Vec2| eye + (at - eye) * DEPTH;
    let sunny = (place < STONES / 2) == (colours.light.at.x > HEART.x - 60.0);
    let tones = Lamp::at(colours.light, points[4].x).tones(mix(colours.stone, colours.rock, 0.3));
    let paint = if sunny { tones.light } else { tones.deep };
    let steps = [(3, 4), (4, 5)];
    for (k, (a, b)) in steps.into_iter().enumerate() {
        let face = [points[a], points[b], back(points[b]), back(points[a])];
        let turn = if sunny { 0.16 } else { 0.08 } * k as f32;
        ink.convex(&face, mix(paint, tones.shade, turn));
    }
}

/// The stone again, upside down in the water.
fn reflection(ink: &mut Ink, colours: &Palette, place: usize, time: f32) {
    let sway = |y: f32| 4.0 * (time * 2.2 + y * 0.16).sin();
    let points = wedge(place).map(|at| {
        let y = HEART.y + (HEART.y - at.y) * 0.42 + 2.0;
        vec2(at.x + sway(y), y)
    });
    let paint = mix(colours.stone, colours.water[1], 0.55);
    ink.convex(&points, fade(paint, 0.6));
}

/// Where a stone will go. The next one's place glows.
fn chalk(ink: &mut Ink, place: usize, next: bool, time: f32) {
    let points = wedge(place);
    if next {
        let throb = 0.32 + 0.14 * (time * 4.0).sin();
        ink.convex(&points, fade(GOLD, throb));
    } else {
        ink.convex(&points, fade(WHITE, 0.10));
    }
    let (wide, colour) = if next {
        (3.0, GOLD)
    } else {
        (1.8, fade(WHITE, 0.7))
    };
    ink.stroke(&points, wide, colour, true);
}

/// The timber that holds the arch up until it can hold itself.
fn scaffold(ink: &mut Ink, colours: &Palette, clear: f32) {
    let wood = fade(hex(0xb0703a), clear);
    let lamp = |x: f32| Lamp::at(colours.light, x);
    let rib = INNER - vec2(9.0, 8.0);
    let under = |x: f32| {
        let off = ((x - HEART.x) / rib.x).clamp(-1.0, 1.0);
        vec2(x, HEART.y - rib.y * (1.0 - off * off).sqrt())
    };
    for x in [610.0, 720.0, 830.0] {
        let post = limb(vec2(x, WATER + 34.0), under(x), 6.0, 5.5);
        lamp(x).solid(ink, &post, wood);
        let ring = fade(colours.glint, 0.5 * clear);
        ink.ellipse(vec2(x, WATER + 34.0), vec2(17.0, 3.0), ring);
    }
    for (from, to) in [
        (610.0, 672.0),
        (720.0, 664.0),
        (720.0, 776.0),
        (830.0, 768.0),
    ] {
        let brace = limb(vec2(from, WATER - 2.0), under(to), 3.6, 3.6);
        lamp(from).small(ink, &brace, wood);
    }
    let beam = limb(vec2(578.0, WATER + 1.0), vec2(862.0, WATER + 1.0), 5.0, 5.0);
    lamp(720.0).small(ink, &beam, wood);
    let edge: Vec<Vec2> = (0..=24).map(|k| on_arch(k as f32 / 24.0, rib)).collect();
    let tones = lamp(720.0).tones(wood);
    ink.stroke(&edge, 12.0, tones.shade, false);
    let top: Vec<Vec2> = (0..=24)
        .map(|k| on_arch(k as f32 / 24.0, rib + vec2(3.5, 3.5)))
        .collect();
    ink.stroke(&top, 4.0, tones.light, false);
}

/// The road and the stonework over the arch, which come in from both banks and meet.
fn road(ink: &mut Ink, colours: &Palette, share: f32) {
    let half = (FAR - NEAR) / 2.0 * share;
    let lamp = Lamp::at(colours.light, HEART.x);
    for (from, side) in [(NEAR, 1.0), (FAR, -1.0)] {
        let lamp = Lamp::at(colours.light, from);
        let tones = lamp.tones(mix(colours.stone, colours.rock, 0.42));
        const COLUMNS: usize = 24;
        let step = half / COLUMNS as f32;
        let left = if side > 0.0 { from } else { from - half };
        let tops = [LIP; COLUMNS + 1];
        let arch = |x: f32| {
            let off = ((x - HEART.x) / OUTER.x).clamp(-1.0, 1.0);
            HEART.y - OUTER.y * (1.0 - off * off).sqrt() + 1.0
        };
        ink.skyline(left, step, &tops, |i| {
            (arch(left + step * i as f32), tones.base, tones.shade)
        });
        // Its courses.
        for y in [344.0, 366.0, 388.0, 410.0] {
            let reach = OUTER.x * (1.0 - ((HEART.y - y) / OUTER.y).powi(2)).max(0.0).sqrt();
            let end = (from + side * half - HEART.x) * -side;
            let inner = HEART.x - side * reach.max(end);
            if (inner - from) * side > 0.0 {
                ink.line(vec2(from, y), vec2(inner, y), 2.0, tones.deep);
            }
        }
        paving(ink, colours, from, from + side * half);
        let tones = lamp.tones(colours.stone);
        let low = from.min(from + side * half);
        ink.rect(low, LIP - 5.0, half, 16.0, tones.base);
        ink.rect(low, LIP - 5.0, half, 5.0, tones.rim);
        ink.rect(low, LIP + 11.0, half, 5.0, tones.deep);
    }
    // The keystone goes through to the top.
    if share >= 1.0 {
        let key = [
            vec2(HEART.x - 22.0, LIP - 9.0),
            vec2(HEART.x + 22.0, LIP - 9.0),
            vec2(HEART.x + 17.0, LIP + 38.0),
            vec2(HEART.x - 17.0, LIP + 38.0),
        ];
        lamp.solid(ink, &key, colours.stone);
    }
}

/// Pennants that mark how many wrong answers the barbarians are away. The nearest is red, and
/// one they have passed is green and leans.
pub fn stakes(ink: &mut Ink, cast: &Cast, places: impl Iterator<Item = (f32, bool)>, time: f32) {
    for (k, (x, passed)) in places.enumerate() {
        let lamp = Lamp::at(cast.light, x);
        let colour = match (passed, k) {
            (true, _) => LEAF,
            (false, 0) => CRIMSON,
            (false, _) => GOLD,
        };
        let foot = vec2(x, LIP - 5.0);
        let top = foot
            + if passed {
                vec2(-16.0, -26.0)
            } else {
                vec2(0.0, -40.0)
            };
        ink.line(foot, top, 5.0, lamp.tones(LEATHER).base);
        let flap = 3.0 * (time * 5.0 + k as f32).sin();
        let flag = [top, top + vec2(26.0, 7.0 + flap), top + vec2(0.0, 15.0)];
        lamp.small(ink, &flag, colour);
    }
}
