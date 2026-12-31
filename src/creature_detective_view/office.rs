//! The room: a window with too much moon in it, the lamp, the board and the desk.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::pictures::kit::{CREAM, DARK};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::hash;

pub const GOLD: Color = hex(0xffc848);
pub const NIGHT: Color = hex(0x1c1450);
pub const WALLPAPER: Color = hex(0x342078);
pub const WOOD: Color = hex(0x8c4438);
pub const LEATHER: Color = hex(0x0c5c50);
pub const RUBY: Color = hex(0xd81c4c);
pub const JADE: Color = hex(0x10a068);
const MOON: Color = hex(0xffeeb0);
const CORK: Color = hex(0xa04c50);

/// The night outside, inside a rectangle: rings of moonlight, a moon, and a town asleep.
/// Whatever goes round it must cover 40 units, since the rings and the moon spill over.
pub fn night(ink: &mut Ink, corner: Vec2, size: Vec2, moon: Vec2, radius: f32) {
    let sky = [hex(0x141450), hex(0x1c2478), hex(0x2838a0), hex(0x3c58c8)];
    ink.rect(corner.x, corner.y, size.x, size.y, sky[0]);
    let clip = |points: Vec<Vec2>| -> Vec<Vec2> {
        points
            .into_iter()
            .map(|at| at.clamp(corner, corner + size))
            .collect()
    };
    let disc = |radius: f32| -> Vec<Vec2> {
        clip(
            (0..56)
                .map(|k| moon + Vec2::from_angle(k as f32 / 56.0 * std::f32::consts::TAU) * radius)
                .collect(),
        )
    };
    for (k, share) in [2.5, 1.9, 1.4].into_iter().enumerate() {
        ink.convex(&disc(radius * share), sky[k + 1]);
    }
    ink.hard = true;
    for k in 0..46_i64 {
        let at = corner + vec2(hash(3, k), hash(4, k) * 0.7) * size;
        if at.distance(moon) > radius * 1.5 {
            let r = 1.0 + 1.4 * hash(5, k);
            ink.convex(
                &[
                    at - vec2(0.0, r * 1.6),
                    at + vec2(r, 0.0),
                    at + vec2(0.0, r * 1.6),
                    at - vec2(r, 0.0),
                ],
                CREAM,
            );
        }
    }
    ink.hard = false;
    let face = disc(radius);
    ink.convex(&face, MOON);
    ink.crescent(&face, vec2(0.7, 0.7), 0.24, radius * 0.4, hex(0xf0c078));
    ink.crescent(&face, vec2(-0.7, -0.7), 0.14, radius * 0.16, hex(0xfffcec));
    for (x, y, r) in [
        (-0.35, -0.3, 0.2),
        (0.25, 0.12, 0.26),
        (-0.2, 0.42, 0.13),
        (0.42, -0.42, 0.11),
        (-0.58, 0.16, 0.09),
    ] {
        let at = moon + vec2(x, y) * radius;
        let edge: Vec<Vec2> = clip(
            (0..14)
                .map(|k| {
                    at + Vec2::from_angle(k as f32 / 14.0 * std::f32::consts::TAU)
                        * vec2(r, r * 0.86)
                        * radius
                })
                .collect(),
        );
        ink.convex(&edge, hex(0xf4d494));
        ink.crescent(&edge, vec2(-0.6, -0.8), 0.3, radius * 0.05, hex(0xd8a868));
    }
    // Two rows of roofs, with a light on here and there.
    for (row, (tall, wide, colour)) in [(0.3, 58.0, hex(0x282070)), (0.17, 74.0, hex(0x18124c))]
        .into_iter()
        .enumerate()
    {
        let count = (size.x / wide).ceil() as i64;
        let wide = size.x / count as f32;
        for k in 0..count {
            let chance = |i: i64| hash(17 + row as u64, k * 7 + i);
            let left = corner.x + wide * k as f32;
            let foot = corner.y + size.y;
            let top = foot - size.y * tall * (0.55 + 0.6 * chance(0));
            ink.rect(left, top, wide, foot - top, colour);
            let roof = wide * (0.3 + 0.4 * chance(1));
            if chance(2) < 0.6 {
                ink.convex(
                    &[
                        vec2(left, top + 1.0),
                        vec2(left + wide / 2.0, top - roof),
                        vec2(left + wide, top + 1.0),
                    ],
                    colour,
                );
                ink.convex(
                    &[
                        vec2(left + wide * 0.5, top - roof),
                        vec2(left + wide, top + 1.0),
                        vec2(left + wide * 0.55, top + 1.0),
                    ],
                    mix(colour, DARK, 0.4),
                );
            } else {
                ink.rect(left + wide * 0.2, top - 16.0, wide * 0.16, 17.0, colour);
            }
            for w in 0..3 {
                if chance(3 + w) < 0.42 {
                    let at = vec2(
                        left + wide * (0.18 + 0.26 * w as f32),
                        top + 12.0 + 14.0 * chance(6),
                    );
                    ink.rect(at.x, at.y, wide * 0.13, 11.0, hex(0xffc450));
                }
            }
        }
    }
}

/// The frame of a window round a rectangle, with bars across it.
pub fn window(ink: &mut Ink, corner: Vec2, size: Vec2, bars: (usize, usize)) {
    let edge = 14.0;
    let wood = hex(0x5c2c68);
    let bright = mix(wood, CREAM, 0.35);
    for k in 1..bars.0 {
        let x = corner.x + size.x * k as f32 / bars.0 as f32;
        ink.rect(x - 4.0, corner.y, 8.0, size.y, wood);
        ink.rect(x - 4.0, corner.y, 2.4, size.y, bright);
    }
    for k in 1..bars.1 {
        let y = corner.y + size.y * k as f32 / bars.1 as f32;
        ink.rect(corner.x, y - 4.0, size.x, 8.0, wood);
        ink.rect(corner.x, y - 4.0, size.x, 2.4, bright);
    }
    let (a, b) = (corner - edge, corner + size + edge);
    for (at, wide, tall) in [
        (a, edge, b.y - a.y),
        (vec2(b.x - edge, a.y), edge, b.y - a.y),
        (a, b.x - a.x, edge),
        (vec2(a.x, b.y - edge), b.x - a.x, edge),
    ] {
        ink.rect(at.x, at.y, wide, tall, wood);
    }
    ink.rect(a.x, a.y, b.x - a.x, 4.0, bright);
    ink.rect(a.x, a.y, 4.0, b.y - a.y, bright);
}

/// The board that portraits hang on: cork in a wooden frame, with lamplight across it.
pub fn board(ink: &mut Ink, corner: Vec2, size: Vec2) {
    let (a, b) = (corner, corner + size);
    ink.rect(a.x + 7.0, a.y + 9.0, size.x, size.y, fade(DARK, 0.5));
    ink.rect(a.x, a.y, size.x, size.y, WOOD);
    ink.rect(a.x, a.y, size.x, 3.4, mix(WOOD, GOLD, 0.6));
    ink.rect(a.x, a.y, 3.4, size.y, mix(WOOD, GOLD, 0.45));
    ink.rect(a.x, b.y - 4.0, size.x, 4.0, mix(WOOD, DARK, 0.5));
    let (a, b) = (a + 10.0, b - 10.0);
    ink.rect(a.x, a.y, b.x - a.x, b.y - a.y, CORK);
    // The lamp stands at the right, and throws its light up across the cork.
    let lit = mix(CORK, hex(0xffb060), 0.2);
    let along = |t: f32| a.x + (b.x - a.x) * t;
    ink.convex(
        &[
            vec2(b.x, a.y),
            vec2(b.x, b.y),
            vec2(along(0.62), b.y),
            vec2(along(0.3), a.y),
        ],
        lit,
    );
    ink.convex(
        &[
            vec2(b.x, a.y),
            vec2(b.x, b.y),
            vec2(along(0.8), b.y),
            vec2(along(0.55), a.y),
        ],
        mix(CORK, hex(0xffb060), 0.34),
    );
    ink.rect(a.x, a.y, b.x - a.x, 5.0, fade(DARK, 0.5));
    ink.rect(a.x, a.y, 5.0, b.y - a.y, fade(DARK, 0.4));
    ink.hard = true;
    for k in 0..34_i64 {
        let at = a + vec2(hash(8, k), hash(9, k)) * (b - a);
        ink.rect(at.x, at.y, 3.0 + 4.0 * hash(10, k), 2.0, fade(DARK, 0.28));
    }
    ink.hard = false;
}

/// The desk from `left` to the right-hand edge of the picture, and from `top` down to its foot,
/// with green leather on it.
pub fn desk(ink: &mut Ink, left: f32, top: f32) {
    ink.rect(left, top - 7.0, 1_300.0 - left, 8.0, mix(WOOD, GOLD, 0.45));
    ink.rect(left, top, 1_300.0 - left, 760.0 - top, WOOD);
    ink.rect(left, top + 5.0, 1_300.0 - left, 6.0, mix(WOOD, DARK, 0.4));
    ink.rect(left, top + 14.0, 1_300.0 - left, 760.0 - top, LEATHER);
    ink.rect(
        left,
        top + 18.0,
        1_300.0 - left,
        2.0,
        mix(LEATHER, GOLD, 0.6),
    );
}

/// The green lamp. `at` is the middle of its foot.
pub fn lamp(ink: &mut Ink, at: Vec2, size: f32) {
    let place = |x: f32, y: f32| at + vec2(x, -y) * size;
    let brass = hex(0xe8a030);
    let shade = hex(0x10a468);
    ink.convex(
        &[
            place(-30.0, 0.0),
            place(30.0, 0.0),
            place(24.0, 10.0),
            place(-24.0, 10.0),
        ],
        brass,
    );
    ink.convex(
        &[
            place(8.0, 0.0),
            place(30.0, 0.0),
            place(24.0, 10.0),
            place(8.0, 10.0),
        ],
        mix(brass, DARK, 0.4),
    );
    ink.line(place(0.0, 8.0), place(0.0, 96.0), 7.0 * size, brass);
    ink.line(place(-2.0, 8.0), place(-2.0, 96.0), 2.0 * size, CREAM);
    ink.convex(
        &[
            place(-52.0, 84.0),
            place(52.0, 84.0),
            place(120.0, -10.0),
            place(-120.0, -10.0),
        ],
        fade(hex(0xffe890), 0.17),
    );
    ink.convex(
        &[
            place(-40.0, 84.0),
            place(40.0, 84.0),
            place(70.0, -6.0),
            place(-70.0, -6.0),
        ],
        fade(hex(0xffe890), 0.17),
    );
    ink.convex(
        &[
            place(-44.0, 88.0),
            place(44.0, 88.0),
            place(38.0, 78.0),
            place(-38.0, 78.0),
        ],
        hex(0xfff4c0),
    );
    let hood = [
        place(-62.0, 88.0),
        place(-48.0, 116.0),
        place(-26.0, 128.0),
        place(26.0, 128.0),
        place(48.0, 116.0),
        place(62.0, 88.0),
    ];
    ink.convex(&hood, shade);
    ink.crescent(
        &hood,
        vec2(-0.5, -0.86),
        0.3,
        11.0 * size,
        mix(shade, CREAM, 0.5),
    );
    ink.crescent(
        &hood,
        vec2(0.8, 0.6),
        0.35,
        20.0 * size,
        mix(shade, DARK, 0.45),
    );
    ink.convex(
        &[
            place(-7.0, 128.0),
            place(7.0, 128.0),
            place(4.0, 137.0),
            place(-4.0, 137.0),
        ],
        brass,
    );
}

/// A magnifying glass, or what is left of one.
pub fn glass(ink: &mut Ink, at: Vec2, size: f32, whole: bool) {
    let brass = if whole { GOLD } else { hex(0x6c5c8c) };
    let way = vec2(0.7, 0.72);
    ink.line(
        at + way * size * 0.9,
        at + way * size * 2.1,
        size * 0.44,
        if whole { WOOD } else { hex(0x4c3c6c) },
    );
    if whole {
        ink.circle(at, size, hex(0x78c8f0));
        let gleam = [
            vec2(-0.7, 0.2),
            vec2(0.1, -0.7),
            vec2(0.4, -0.5),
            vec2(-0.5, 0.5),
        ];
        ink.convex(&gleam.map(|point| at + point * size), CREAM);
    } else {
        ink.stroke(
            &[
                vec2(-0.5, -0.5),
                vec2(0.0, -0.1),
                vec2(-0.2, 0.3),
                vec2(0.5, 0.6),
            ]
            .map(|point| at + point * size),
            size * 0.16,
            brass,
            false,
        );
    }
    ink.ring(at, size, size * 0.3, brass);
}
