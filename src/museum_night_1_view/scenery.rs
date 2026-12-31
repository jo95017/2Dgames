//! What is built into every hall: floors, ladders, lifts, the door, and the parts that the
//! walls are made of.
//!
//! Whatever one can stand on has a cream edge along its top, and nothing on a wall has.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{BRASS, Brush, CREAM, DARK, GOLD, MOON, P, WARM, clip, lamp};
use crate::museum_night::{CELL, Floor, HEIGHT, LIFT, Layout, Lift, WIDTH};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::hash;

/// How far a picture goes on past the edges, for when it shakes.
pub const SPARE: f32 = 24.0;
const THICK: f32 = 16.0;
/// The top of the shaft that a lift runs in, over its highest floor.
const HEADROOM: f32 = 74.0;

/// The colours of a hall's floors.
#[derive(Debug, Clone, Copy)]
pub struct Floors {
    pub body: Color,
    pub tiles: [Color; 2],
}

pub fn brush(ink: &mut Ink, x: f32, y: f32, size: f32) -> Brush<'_> {
    Brush::new(ink, vec2(x, y), Vec2::splat(size))
}

/// Everything in a hall that one can stand on or climb, and the door.
pub fn build(ink: &mut Ink, layout: &Layout, paint: &Floors) {
    for shaft in &layout.shafts {
        well(ink, shaft.x, &shaft.stops);
    }
    for floor in &layout.floors {
        let (left, right, y) = (floor.left, floor.right, floor.y);
        let lowest = y > 670.0;
        let (from, to) = ends(floor);
        if lowest {
            ground(ink, paint);
            continue;
        }
        // Its shadow on the wall.
        ink.rect(
            from + 7.0,
            y + THICK,
            to - from - 2.0,
            13.0,
            fade(DARK, 0.42),
        );
        ink.hard = true;
        let mut x = left + 20.0;
        while x < right - 10.0 {
            // Brackets hold it up.
            ink.convex(
                &[
                    vec2(x - 6.0, y + THICK),
                    vec2(x + 6.0, y + THICK),
                    vec2(x, y + THICK + 11.0),
                ],
                mix(BRASS, DARK, 0.45),
            );
            x += CELL * 2.0;
        }
        ink.hard = false;
        board(ink, floor, paint);
    }
    for ladder in &layout.ladders {
        rungs(ink, ladder.x, ladder.top, ladder.bottom);
    }
    door(ink, layout.door);
}

/// How far a floor goes, which is on past the edge of the picture if it reaches it.
fn ends(floor: &Floor) -> (f32, f32) {
    let (left, right) = (floor.left, floor.right);
    (
        if left <= 0.0 { left - SPARE } else { left },
        if right >= WIDTH { right + SPARE } else { right },
    )
}

/// The floor itself, without its shadow.
pub fn board(ink: &mut Ink, floor: &Floor, paint: &Floors) {
    let (left, right, y) = (floor.left, floor.right, floor.y);
    let (from, to) = ends(floor);
    ink.rect(from, y - 1.5, to - from, THICK + 3.0, DARK);
    ink.rect(from, y, to - from, THICK, paint.body);
    ink.rect(
        from,
        y + THICK - 4.0,
        to - from,
        4.0,
        mix(paint.body, DARK, 0.45),
    );
    ink.rect(from, y + 7.0, to - from, 1.8, mix(paint.body, GOLD, 0.6));
    ink.rect(from, y, to - from, 5.0, CREAM);
    // A gold end wherever there is a drop.
    for (end, out) in [(left, -1.0), (right, 1.0)] {
        if end > 1.0 && end < WIDTH - 1.0 {
            let x = end - if out > 0.0 { 7.0 } else { 0.0 };
            ink.rect(x, y - 1.5, 7.0, THICK + 3.0, DARK);
            ink.rect(x + 1.0, y, 5.0, THICK, GOLD);
            ink.rect(x + 1.0, y, 5.0, 5.0, CREAM);
        }
    }
}

/// The lowest floor: tiles, going away.
fn ground(ink: &mut Ink, paint: &Floors) {
    let (y, low) = (680.0, HEIGHT + SPARE);
    ink.rect(-SPARE, y - 1.5, WIDTH + SPARE * 2.0, low - y + 2.0, DARK);
    ink.hard = true;
    for row in 0..2 {
        let (top, bottom) = [(y + 5.0, y + 20.0), (y + 20.0, low)][row];
        for k in -1..=16_i32 {
            let wide = 80.0;
            let at = |k: f32, y: f32| {
                let off = (k * wide - 640.0) * (1.0 + (y - 680.0) * 0.006);
                vec2(640.0 + off, y)
            };
            let k = k as f32;
            let odd = (k as i32 + row as i32).rem_euclid(2) as usize;
            ink.convex(
                &[
                    at(k, top),
                    at(k + 1.0, top),
                    at(k + 1.0, bottom),
                    at(k, bottom),
                ],
                paint.tiles[odd],
            );
        }
    }
    ink.hard = false;
    ink.rect(-SPARE, y, WIDTH + SPARE * 2.0, 5.5, CREAM);
}

/// A brass library ladder.
fn rungs(ink: &mut Ink, x: f32, top: f32, bottom: f32) {
    let high = bottom - top;
    // One can stand at its top, so the edge of the floor goes across it.
    ink.rect(x - 19.0, top + 5.0, 38.0, high - 5.0, fade(DARK, 0.6));
    ink.hard = true;
    let count = (high / 16.0).round();
    for k in 0..count as usize {
        let y = top + 8.0 + k as f32 * high / count;
        ink.rect(x - 13.0, y, 26.0, 5.0, CREAM);
        ink.rect(x - 13.0, y + 3.4, 26.0, 2.4, BRASS);
    }
    for side in [-14.0, 14.0] {
        ink.rect(x + side - 3.5, top, 7.0, high, DARK);
        ink.rect(x + side - 2.5, top, 5.0, high, GOLD);
        ink.rect(x + side + 0.6, top, 1.9, high, mix(BRASS, DARK, 0.25));
    }
    ink.hard = false;
}

/// The shaft of a lift: a dark hole, with the rails that it runs on.
fn well(ink: &mut Ink, x: f32, stops: &[f32]) {
    let (Some(&top), Some(&bottom)) = (stops.first(), stops.last()) else {
        return;
    };
    let (from, wide) = (x - LIFT, LIFT * 2.0);
    ink.rect(
        from,
        top - HEADROOM,
        wide,
        bottom - top + HEADROOM,
        fade(DARK, 0.72),
    );
    for side in [from + 2.0, from + wide - 5.0] {
        ink.rect(
            side,
            top - HEADROOM,
            3.0,
            bottom - top + HEADROOM,
            hex(0x3c9cc0),
        );
    }
    ink.hard = true;
    let mut y = top - HEADROOM + 12.0;
    while y < bottom - 6.0 {
        for side in [from, from + wide - 9.0] {
            ink.rect(side, y, 9.0, 2.5, hex(0x286c94));
        }
        y += 20.0;
    }
    ink.hard = false;
    // The wheel that the rope goes over.
    let wheel = vec2(x, top - HEADROOM - 2.0);
    ink.rect(from - 4.0, wheel.y - 3.0, wide + 8.0, 6.0, hex(0x286c94));
    ink.circle(wheel, 13.0, DARK);
    ink.circle(wheel, 11.0, hex(0x3c9cc0));
    ink.circle(wheel, 4.0, DARK);
}

/// A lift: a brass cage on a turquoise board.
pub fn lift(ink: &mut Ink, lift: &Lift) {
    let (x, y) = (lift.at.x, lift.at.y);
    let (top, _) = lift.reach();
    let roof = y - 66.0;
    ink.rect(x - 1.5, top - HEADROOM, 3.0, roof - top + HEADROOM, BRASS);
    ink.hard = true;
    for k in -2..=2 {
        ink.rect(x + 17.0 * k as f32 - 1.0, roof, 2.0, 66.0, fade(GOLD, 0.6));
    }
    for (a, b) in [(-34.0, 34.0), (34.0, -34.0)] {
        ink.line(
            vec2(x + a, roof + 4.0),
            vec2(x + b, roof + 24.0),
            1.8,
            fade(GOLD, 0.6),
        );
    }
    ink.hard = false;
    ink.convex(
        &[
            vec2(x - 38.0, roof + 1.0),
            vec2(x - 24.0, roof - 7.0),
            vec2(x + 24.0, roof - 7.0),
            vec2(x + 38.0, roof + 1.0),
        ],
        GOLD,
    );
    ink.rect(x - LIFT + 1.0, y - 1.5, LIFT * 2.0 - 2.0, 15.0, DARK);
    ink.rect(x - LIFT + 2.5, y, LIFT * 2.0 - 5.0, 12.0, hex(0x18c8c8));
    ink.rect(
        x - LIFT + 2.5,
        y + 8.5,
        LIFT * 2.0 - 5.0,
        3.5,
        hex(0x0c7c94),
    );
    ink.rect(x - LIFT + 2.5, y, LIFT * 2.0 - 5.0, 4.5, CREAM);
    // Which way it goes next.
    let way = if lift.rising { -1.0 } else { 1.0 };
    let at = vec2(x, y - 74.0);
    ink.convex(
        &[
            at + vec2(-7.0, -4.0 * way),
            at + vec2(7.0, -4.0 * way),
            at + vec2(0.0, 6.0 * way),
        ],
        if lift.waiting > 0.0 {
            hex(0x60fff0)
        } else {
            mix(BRASS, DARK, 0.3)
        },
    );
}

/// The way in, where the guard wakes up.
fn door(ink: &mut Ink, at: Vec2) {
    let (x, y) = (at.x - 2.0, at.y);
    for (reach, strength) in [(74.0, 0.12), (50.0, 0.14)] {
        ink.disc_above(
            vec2(x, y - 88.0),
            Vec2::splat(reach),
            y,
            fade(WARM, strength),
        );
    }
    let arch_at = |grow: f32| arch(x, 27.0 + grow, y - 92.0 - grow, y);
    ink.convex(&arch_at(5.0), DARK);
    ink.convex(&arch_at(3.5), GOLD);
    ink.convex(&arch_at(0.0), hex(0x8c3c30));
    ink.convex(
        &clip(&arch_at(-3.0), &corners(x - 40.0, y - 110.0, 80.0, 46.0)),
        hex(0xffd878),
    );
    ink.rect(x - 1.2, y - 90.0, 2.4, 90.0, DARK);
    ink.hard = true;
    for side in [-14.0, 14.0] {
        ink.rect(x + side - 8.0, y - 56.0, 16.0, 22.0, hex(0x64242c));
        ink.rect(x + side - 8.0, y - 28.0, 16.0, 22.0, hex(0x64242c));
    }
    ink.hard = false;
    for side in [-4.5, 4.5] {
        ink.circle(vec2(x + side, y - 31.0), 2.2, GOLD);
    }
}

pub fn corners(x: f32, y: f32, wide: f32, high: f32) -> [Vec2; 4] {
    [
        vec2(x, y),
        vec2(x + wide, y),
        vec2(x + wide, y + high),
        vec2(x, y + high),
    ]
}

/// A tall window or door with a round top, whose middle is at `x`.
pub fn arch(x: f32, half: f32, top: f32, bottom: f32) -> Vec<Vec2> {
    let mut points: Vec<Vec2> = (0..=18)
        .map(|k| {
            let turn = PI + PI * k as f32 / 18.0;
            vec2(x, top + half) + Vec2::from_angle(turn) * half
        })
        .collect();
    points.extend([vec2(x + half, bottom), vec2(x - half, bottom)]);
    points
}

fn disc(at: Vec2, radius: f32) -> Vec<Vec2> {
    (0..56)
        .map(|k| at + Vec2::from_angle(k as f32 / 56.0 * TAU) * radius)
        .collect()
}

/// The sky of a hall's windows.
#[derive(Debug, Clone, Copy)]
pub struct Night {
    pub moon: Vec2,
    pub radius: f32,
    /// From far away from the moon to close beside it, and the moon.
    pub rings: [Color; 4],
    pub face: Color,
    /// Whether it is the sun, with no stars about it and no hollows.
    pub day: bool,
}

/// The night, through an opening of any shape without hollows.
pub fn night(ink: &mut Ink, opening: &[Vec2], sky: &Night) {
    ink.convex(opening, sky.rings[0]);
    for (share, colour) in [(3.1, 1), (2.2, 2), (1.5, 3)] {
        ink.convex(
            &clip(&disc(sky.moon, sky.radius * share), opening),
            sky.rings[colour],
        );
    }
    ink.hard = true;
    let (low, high) = opening
        .iter()
        .fold((opening[0], opening[0]), |(low, high), &at| {
            (low.min(at), high.max(at))
        });
    let count = if sky.day {
        0
    } else {
        ((high - low).element_product() / 3_200.0) as i64
    };
    let seed = opening[0].x as u64;
    for k in 0..count {
        let at = low + (high - low) * vec2(hash(seed + 1, k), hash(seed + 2, k));
        let r = 1.0 + 1.5 * hash(seed + 3, k);
        if at.distance(sky.moon) > sky.radius * 1.6 {
            let star = [
                at - vec2(0.0, r * 1.7),
                at + vec2(r, 0.0),
                at + vec2(0.0, r * 1.7),
                at - vec2(r, 0.0),
            ];
            ink.convex(&clip(&star, opening), fade(CREAM, 0.75));
        }
    }
    ink.hard = false;
    let face = clip(&disc(sky.moon, sky.radius), opening);
    if face.len() < 3 {
        return;
    }
    ink.convex(&face, sky.face);
    // The hollows of a yellow moon are brown, and of a pale one blue.
    let shade = if sky.face.b < 0.8 {
        hex(0xe0a860)
    } else {
        mix(sky.face, sky.rings[3], 0.45)
    };
    let inner = clip(
        &disc(sky.moon + vec2(0.16, 0.16) * sky.radius, sky.radius),
        &face,
    );
    ink.convex(&face, mix(sky.face, CREAM, 0.45));
    ink.convex(&inner, sky.face);
    if sky.day {
        return;
    }
    for (x, y, r) in [
        (-0.32, -0.3, 0.2),
        (0.3, 0.1, 0.27),
        (-0.2, 0.42, 0.14),
        (0.44, -0.42, 0.11),
    ] {
        let hollow = clip(
            &disc(sky.moon + vec2(x, y) * sky.radius, r * sky.radius),
            &face,
        );
        if hollow.len() > 2 {
            ink.convex(&hollow, mix(sky.face, shade, 0.7));
        }
    }
}

/// An arched window with bars, and the light that falls through it.
pub fn window(ink: &mut Ink, x: f32, half: f32, top: f32, bottom: f32, sky: &Night, stone: Color) {
    ink.convex(
        &arch(x, half + 16.0, top - 16.0, bottom + 10.0),
        mix(stone, DARK, 0.35),
    );
    ink.convex(&arch(x, half + 12.0, top - 14.0, bottom + 6.0), stone);
    ink.convex(
        &arch(x + 3.0, half + 3.0, top - 1.0, bottom),
        mix(stone, DARK, 0.6),
    );
    let opening = arch(x, half, top, bottom);
    night(ink, &opening, sky);
    let bar = mix(stone, DARK, 0.45);
    ink.rect(x - 2.5, top, 5.0, bottom - top, bar);
    for share in [-0.5, 0.5] {
        let lift = half * (1.0 - (1.0_f32 - share * share).sqrt());
        ink.rect(
            x + half * share - 1.5,
            top + lift,
            3.0,
            bottom - top - lift,
            bar,
        );
    }
    let mut y = top + half;
    while y < bottom - 20.0 {
        ink.rect(x - half, y, half * 2.0, 3.0, bar);
        y += half * 0.9;
    }
    ink.rect(x - half - 22.0, bottom, half * 2.0 + 44.0, 11.0, stone);
    ink.rect(
        x - half - 22.0,
        bottom,
        half * 2.0 + 44.0,
        3.0,
        mix(stone, MOON, 0.5),
    );
}

/// A shaft of moonlight across the hall, from this wide at the top.
pub fn moonbeam(ink: &mut Ink, x: f32, half: f32, top: f32, slant: f32, strength: f32) {
    let low = 680.0;
    for (share, more) in [(1.0, 1.0), (0.62, 0.8)] {
        let wide = half * share;
        ink.convex(
            &[
                vec2(x - wide, top),
                vec2(x + wide, top),
                vec2(x + wide * 1.25 + slant, low),
                vec2(x - wide * 1.25 + slant, low),
            ],
            fade(MOON, strength * more),
        );
    }
}

/// A great column, as high as the hall.
pub fn column(ink: &mut Ink, x: f32, half: f32, top: f32, stone: Color, gilt: Color) {
    let bottom = 680.0;
    let tones = lamp().tones(stone);
    ink.rect(x - half, top, half * 2.0, bottom - top, tones.base);
    ink.rect(
        x + half * 0.25,
        top,
        half * 0.75,
        bottom - top,
        mix(stone, DARK, 0.28),
    );
    ink.rect(
        x + half * 0.68,
        top,
        half * 0.32,
        bottom - top,
        mix(stone, DARK, 0.5),
    );
    ink.rect(
        x - half,
        top,
        half * 0.3,
        bottom - top,
        mix(stone, MOON, 0.3),
    );
    ink.hard = true;
    for share in [-0.42, -0.08, 0.26] {
        ink.rect(
            x + half * share,
            top + 40.0,
            half * 0.09,
            bottom - top - 80.0,
            mix(stone, DARK, 0.4),
        );
    }
    ink.hard = false;
    // Its head and its foot.
    for (y, grow, high) in [
        (top, 16.0, 12.0),
        (top + 12.0, 9.0, 10.0),
        (top + 26.0, 4.0, 5.0),
        (bottom - 30.0, 5.0, 7.0),
        (bottom - 23.0, 10.0, 23.0),
    ] {
        ink.rect(x - half - grow, y, (half + grow) * 2.0, high, gilt);
        ink.rect(
            x - half - grow,
            y,
            (half + grow) * 2.0,
            2.6,
            mix(gilt, CREAM, 0.5),
        );
        ink.rect(
            x + half * 0.4,
            y,
            half * 0.6 + grow,
            high,
            mix(gilt, DARK, 0.4),
        );
    }
}

/// A lamp on the wall, with its light round it in rings.
pub fn sconce(ink: &mut Ink, x: f32, y: f32) {
    for (reach, strength) in [(78.0, 0.09), (50.0, 0.11), (27.0, 0.16)] {
        ink.circle(vec2(x, y), reach, fade(WARM, strength));
    }
    ink.rect(x - 2.0, y + 8.0, 4.0, 24.0, mix(BRASS, DARK, 0.35));
    ink.convex(
        &[
            vec2(x - 13.0, y + 5.0),
            vec2(x + 13.0, y + 5.0),
            vec2(x + 7.0, y + 14.0),
            vec2(x - 7.0, y + 14.0),
        ],
        mix(BRASS, DARK, 0.15),
    );
    ink.circle(vec2(x, y), 9.5, hex(0xffb850));
    ink.circle(vec2(x - 1.5, y - 1.5), 6.0, hex(0xffe8a8));
}

/// A picture frame, or a case let into the wall.
pub fn framed(ink: &mut Ink, x: f32, y: f32, wide: f32, high: f32, gilt: Color, paper: Color) {
    ink.rect(x + 6.0, y + 7.0, wide, high, fade(DARK, 0.45));
    ink.rect(x, y, wide, high, gilt);
    ink.rect(x, y, wide, 3.0, mix(gilt, CREAM, 0.5));
    ink.rect(x, y, 3.0, high, mix(gilt, CREAM, 0.35));
    ink.rect(x, y + high - 3.0, wide, 3.0, mix(gilt, DARK, 0.45));
    ink.rect(
        x + 8.0,
        y + 8.0,
        wide - 16.0,
        high - 16.0,
        mix(paper, DARK, 0.45),
    );
    ink.rect(x + 11.0, y + 11.0, wide - 19.0, high - 19.0, paper);
}

/// A wall from the ceiling to the floor, lit in slanting planes.
pub fn wall(ink: &mut Ink, colour: Color) {
    let (left, right) = (-SPARE, WIDTH + SPARE);
    ink.rect(left, -SPARE, right - left, HEIGHT + SPARE * 2.0, colour);
    let plane = |ink: &mut Ink, a: f32, b: f32, paint: Color| {
        ink.convex(
            &[
                vec2(a, -SPARE),
                vec2(b, -SPARE),
                vec2(b + 190.0, HEIGHT),
                vec2(a + 190.0, HEIGHT),
            ],
            paint,
        );
    };
    plane(ink, 120.0, 460.0, mix(colour, MOON, 0.07));
    plane(ink, 700.0, 900.0, mix(colour, MOON, 0.05));
    plane(ink, 980.0, right, mix(colour, DARK, 0.14));
    ink.rect(left, 56.0, right - left, 14.0, mix(colour, DARK, 0.45));
    ink.rect(left, 70.0, right - left, 5.0, mix(colour, GOLD, 0.3));
}

/// Points round part of a circle, for ribs and rims.
pub fn sweep(at: P, radius: f32, from: f32, to: f32, count: usize) -> Vec<Vec2> {
    (0..=count)
        .map(|k| {
            let turn = from + (to - from) * k as f32 / count as f32;
            vec2(at.0, at.1) + Vec2::from_angle(turn) * radius
        })
        .collect()
}
