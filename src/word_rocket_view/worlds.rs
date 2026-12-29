//! The worlds on the way: each one's face in the sky, and its own ground and evening.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::*;
use super::pen::{Pen, Spot, sticker};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::{hash, noise};
use crate::shared::stage::{HEIGHT, WIDTH};

/// Where the ground meets the pad.
pub const GROUND: f32 = 506.0;

pub struct Place {
    pub name: &'static str,
    /// The sky at the top and at the horizon.
    pub high: Color,
    pub low: Color,
    pub land: Color,
    pub shade: Color,
    face: fn(&mut Pen),
    /// What stands about on the ground, at a place and size.
    rubble: fn(&mut Pen),
}

/// Home, seven worlds, and home again.
pub const PLACES: [Place; 9] = [
    EARTH,
    Place {
        name: "THE MOON",
        high: hex(0x0d1540),
        low: hex(0x4a5594),
        land: hex(0x9aa3c4),
        shade: hex(0x6d769f),
        face: moon,
        rubble: crater,
    },
    Place {
        name: "VENUS",
        high: hex(0x1f1c55),
        low: hex(0xc77f8e),
        land: hex(0xe9b65a),
        shade: hex(0xb57850),
        face: venus,
        rubble: puff,
    },
    Place {
        name: "MARS",
        high: hex(0x231447),
        low: hex(0xb5546a),
        land: hex(0xd9633f),
        shade: hex(0x9c3d45),
        face: mars,
        rubble: rock,
    },
    Place {
        name: "JUPITER",
        high: hex(0x1f1a52),
        low: hex(0xc9836a),
        land: hex(0xf0c08a),
        shade: hex(0xc48465),
        face: jupiter,
        rubble: puff,
    },
    Place {
        name: "SATURN",
        high: hex(0x1a1c55),
        low: hex(0x9a78b8),
        land: hex(0xe3bd6e),
        shade: hex(0xa98458),
        face: saturn,
        rubble: puff,
    },
    Place {
        name: "NEPTUNE",
        high: hex(0x0b1a52),
        low: hex(0x3b86c9),
        land: hex(0x5fa8ea),
        shade: hex(0x3a6fc0),
        face: neptune,
        rubble: crystal,
    },
    Place {
        name: "PLUTO",
        high: hex(0x101238),
        low: hex(0x6f5f9e),
        land: hex(0xd8c3cf),
        shade: hex(0x9785a8),
        face: pluto,
        rubble: crystal,
    },
    Place {
        name: "HOME",
        ..EARTH
    },
];

const EARTH: Place = Place {
    name: "EARTH",
    high: hex(0x14225f),
    low: hex(0x8d63a8),
    land: hex(0x3f9a72),
    shade: hex(0x2b6f6a),
    face: earth,
    rubble: tree,
};

/// Draws a world's face, `size` across from the middle.
pub fn planet(ink: &mut Ink, place: usize, at: Vec2, size: f32, time: f32) {
    let place = &PLACES[place.min(PLACES.len() - 1)];
    let outline = (size * 0.06).clamp(1.5, 6.0);
    sticker(ink, Spot::new(at, size / 100.0), outline, time, place.face);
}

/// A band across a disc of 100, between two heights.
fn band(pen: &mut Pen, top: f32, foot: f32, colour: Color) {
    if pen.is_outlining() {
        return;
    }
    let edge = |i: i32, side: f32| {
        let y = top + (foot - top) * i as f32 / 5.0;
        (side * (100.0 - y * y / 100.0).max(0.0).sqrt() * 10.0, y)
    };
    let points: Vec<(f32, f32)> = (0..=5)
        .map(|i| edge(i, 1.0))
        .chain((0..=5).rev().map(|i| edge(i, -1.0)))
        .collect();
    pen.patch(&points, colour);
}

fn features(pen: &mut Pen, blush: Color) {
    if pen.is_outlining() {
        return;
    }
    pen.oval(-50.0, 20.0, 13.0, 8.0, blush);
    pen.oval(50.0, 20.0, 13.0, 8.0, blush);
    pen.eye(-28.0, 0.0, 11.0);
    pen.eye(28.0, 0.0, 11.0);
    pen.smile(0.0, 22.0, 40.0);
}

fn earth(pen: &mut Pen) {
    let green = hex(0x63c46a);
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0x3f8fe8));
    if !pen.is_outlining() {
        pen.blob(
            &[
                (-88.0, -36.0),
                (-60.0, -76.0),
                (-20.0, -84.0),
                (-14.0, -52.0),
                (-46.0, -34.0),
                (-58.0, -8.0),
            ],
            green,
        );
        pen.blob(
            &[
                (20.0, -66.0),
                (58.0, -72.0),
                (86.0, -36.0),
                (92.0, 14.0),
                (66.0, -4.0),
                (44.0, -30.0),
            ],
            green,
        );
        pen.blob(
            &[
                (-46.0, 52.0),
                (-8.0, 50.0),
                (20.0, 66.0),
                (4.0, 94.0),
                (-34.0, 86.0),
            ],
            green,
        );
        pen.line(&[(-8.0, -72.0), (28.0, -72.0)], 11.0, WHITE);
        pen.line(&[(44.0, 58.0), (68.0, 58.0)], 10.0, WHITE);
    }
    features(pen, PINK);
}

fn moon(pen: &mut Pen) {
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xdfe3f2));
    let hollow = hex(0xb9c0db);
    for (x, y, size) in [
        (-52.0, -48.0, 19.0),
        (18.0, -68.0, 13.0),
        (62.0, -34.0, 15.0),
        (-34.0, 66.0, 14.0),
        (48.0, 58.0, 18.0),
    ] {
        if !pen.is_outlining() {
            pen.oval(x, y, size, size * 0.9, hollow);
        }
    }
    features(pen, PINK);
}

fn venus(pen: &mut Pen) {
    let swirl = hex(0xfff0c2);
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xf7c95c));
    band(pen, 78.0, 92.0, hex(0xe8a548));
    if !pen.is_outlining() {
        pen.bend(
            &[(-76.0, -46.0), (-30.0, -62.0), (14.0, -50.0), (54.0, -64.0)],
            12.0,
            swirl,
        );
        pen.bend(&[(-40.0, -82.0), (0.0, -78.0), (30.0, -86.0)], 9.0, swirl);
        pen.bend(
            &[(-52.0, 62.0), (-8.0, 56.0), (34.0, 66.0), (66.0, 54.0)],
            11.0,
            swirl,
        );
    }
    features(pen, hex(0xff9d7a));
}

fn mars(pen: &mut Pen) {
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xe8704a));
    band(pen, -96.0, -78.0, CREAM);
    band(pen, 40.0, 58.0, hex(0xcf5540));
    if !pen.is_outlining() {
        pen.oval(-48.0, -44.0, 22.0, 12.0, hex(0xcf5540));
        pen.oval(46.0, -52.0, 16.0, 9.0, hex(0xcf5540));
        pen.oval(24.0, 76.0, 20.0, 8.0, hex(0xcf5540));
    }
    features(pen, hex(0xffa98a));
}

fn jupiter(pen: &mut Pen) {
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xf6d3a2));
    band(pen, -76.0, -58.0, hex(0xd79468));
    band(pen, -44.0, -26.0, hex(0xe9ad77));
    band(pen, 42.0, 58.0, hex(0xd79468));
    band(pen, 74.0, 86.0, hex(0xe9ad77));
    if !pen.is_outlining() {
        pen.oval(48.0, 52.0, 24.0, 14.0, RED);
        pen.oval(48.0, 52.0, 13.0, 7.0, hex(0xff8a6b));
    }
    features(pen, hex(0xf59a7d));
}

fn saturn(pen: &mut Pen) {
    // The ring passes behind the planet's top and in front of its foot.
    let ring = |from: f32, wide: f32, high: f32| -> Vec<(f32, f32)> {
        (0..=20)
            .map(|i| {
                let (sin, cos) = (from + i as f32 / 20.0 * std::f32::consts::PI).sin_cos();
                let (x, y) = (cos * wide, sin * high);
                (x * 0.97 + y * 0.24, y - x * 0.24 + 14.0)
            })
            .collect()
    };
    let half = std::f32::consts::PI;
    pen.line(&ring(half, 164.0, 40.0), 15.0, hex(0xb98ad0));
    pen.line(&ring(half, 142.0, 32.0), 11.0, hex(0xe7c4f0));
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xf3cf7c));
    band(pen, -70.0, -54.0, hex(0xe0ab56));
    band(pen, -40.0, -30.0, hex(0xe9bd66));
    band(pen, 66.0, 80.0, hex(0xe0ab56));
    pen.inside(0.0, -16.0, 0.95, |pen| features(pen, hex(0xf5a06a)));
    pen.line(&ring(0.0, 164.0, 40.0), 15.0, hex(0xb98ad0));
    pen.line(&ring(0.0, 142.0, 32.0), 11.0, hex(0xe7c4f0));
}

fn neptune(pen: &mut Pen) {
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0x4a86ee));
    band(pen, -66.0, -50.0, hex(0x6da6fa));
    band(pen, 50.0, 64.0, hex(0x3668cf));
    if !pen.is_outlining() {
        pen.oval(-44.0, -36.0, 20.0, 10.0, hex(0x2f59bd));
        pen.line(&[(20.0, -76.0), (50.0, -76.0)], 7.0, WHITE);
        pen.line(&[(28.0, 74.0), (52.0, 74.0)], 7.0, WHITE);
    }
    features(pen, hex(0x9fb8ff));
}

fn pluto(pen: &mut Pen) {
    pen.oval(0.0, 0.0, 100.0, 100.0, hex(0xe9cfc6));
    if !pen.is_outlining() {
        pen.oval(-60.0, -44.0, 24.0, 16.0, hex(0xc79c9c));
        pen.oval(66.0, -40.0, 16.0, 22.0, hex(0xc79c9c));
        // A pale heart on its chin.
        let heart = [
            (0.0, 90.0),
            (-34.0, 58.0),
            (-26.0, 42.0),
            (0.0, 54.0),
            (26.0, 42.0),
            (34.0, 58.0),
        ];
        pen.blob(&heart, CREAM);
    }
    pen.inside(0.0, -12.0, 1.0, |pen| features(pen, PINK));
}

// --- the ground ------------------------------------------------------------------

fn crater(pen: &mut Pen) {
    if pen.is_outlining() {
        return;
    }
    pen.oval(0.0, 6.0, 74.0, 17.0, hex(0x6d769f));
    pen.oval(0.0, 10.0, 60.0, 11.0, hex(0x565f8a));
}

fn rock(pen: &mut Pen) {
    pen.patch(
        &[
            (-60.0, 10.0),
            (-44.0, -40.0),
            (-10.0, -58.0),
            (30.0, -36.0),
            (58.0, 10.0),
        ],
        hex(0xb84a42),
    );
    pen.patch(
        &[(-10.0, -58.0), (30.0, -36.0), (58.0, 10.0), (4.0, 10.0)],
        hex(0x8c3341),
    );
}

fn puff(pen: &mut Pen) {
    if pen.is_outlining() {
        return;
    }
    let steam = hex(0xffe2ba);
    pen.oval(-36.0, 0.0, 40.0, 22.0, steam);
    pen.oval(8.0, -12.0, 46.0, 32.0, steam);
    pen.oval(50.0, 2.0, 34.0, 18.0, steam);
}

fn crystal(pen: &mut Pen) {
    for (x, high, lean) in [(-26.0, 52.0, -14.0), (22.0, 64.0, 16.0), (0.0, 92.0, 0.0)] {
        let tip = (x + lean, -high);
        pen.patch(
            &[
                (x - 17.0, 10.0),
                (x - 12.0 + lean, -high * 0.7),
                tip,
                (x + lean, 10.0),
            ],
            hex(0xd6f3ff),
        );
        pen.patch(
            &[
                (x + lean, 10.0),
                tip,
                (x + 13.0 + lean, -high * 0.7),
                (x + 17.0, 10.0),
            ],
            hex(0x9ccdf5),
        );
    }
}

fn tree(pen: &mut Pen) {
    pen.block(-7.0, -30.0, 14.0, 42.0, BROWN_SHADE);
    pen.patch(
        &[(-44.0, -20.0), (0.0, -96.0), (44.0, -20.0)],
        hex(0x2f8a63),
    );
    pen.patch(
        &[(-34.0, -62.0), (0.0, -124.0), (34.0, -62.0)],
        hex(0x3fa674),
    );
}

/// The sky from top to bottom. `space` runs from 0, on the ground, to 1, far out.
pub fn sky(ink: &mut Ink, place: usize, space: f32, time: f32) {
    let place = &PLACES[place];
    let high = mix(place.high, hex(0x0c1138), space);
    let low = mix(place.low, hex(0x232a68), space);
    ink.skyline(-20.0, WIDTH + 40.0, &[-20.0; 2], |_| {
        (HEIGHT + 20.0, high, low)
    });

    for i in 0..86 {
        let across = hash(11, i) * WIDTH;
        let down = hash(12, i) * 520.0 * (1.0 + 0.4 * space);
        let twinkle = 0.55 + 0.45 * (time * (0.8 + 1.7 * hash(13, i)) + i as f32).sin();
        // Stars fade towards the brighter horizon.
        let clear = (1.0 - down / 620.0).max(space * 0.8);
        let size = 1.2 + 2.0 * hash(14, i).powi(3);
        spark(
            ink,
            vec2(across, down),
            size * 1.7,
            fade(CREAM, twinkle * clear),
        );
    }
}

/// A star with four points.
pub fn spark(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let nip = size * 0.3;
    for (wide, high) in [(nip, size), (size, nip)] {
        ink.convex(
            &[
                at + vec2(0.0, -high),
                at + vec2(wide, 0.0),
                at + vec2(0.0, high),
                at + vec2(-wide, 0.0),
            ],
            colour,
        );
    }
}

/// The land, `down` below its usual place once the rocket climbs.
pub fn ground(ink: &mut Ink, place: usize, down: f32, across: f32) {
    if down > HEIGHT - 330.0 {
        return;
    }
    let seed = place as u64 * 31;
    let place = &PLACES[place];
    let hazy = mix(place.shade, place.low, 0.45);

    for (level, bumps, size, colour) in [
        (-46.0, 0.0042, 40.0, hazy),
        (-14.0, 0.0065, 26.0, place.shade),
    ] {
        let tops: Vec<f32> = (0..=56)
            .map(|i| {
                let x = i as f32 * 24.0 - 30.0 - across * 0.6;
                GROUND + down * 0.92 + level - size * noise(seed + level as u64, x * bumps)
            })
            .collect();
        ink.skyline(-30.0, 24.0, &tops, |_| {
            (GROUND + down + 24.0, colour, colour)
        });
    }

    let tops = [GROUND + down; 2];
    ink.skyline(-30.0, WIDTH + 60.0, &tops, |_| {
        (HEIGHT + 20.0, place.land, place.shade)
    });
    for (i, (x, size)) in [
        (46.0, 0.5),
        (262.0, 0.36),
        (610.0, 0.42),
        (838.0, 0.5),
        (1246.0, 0.46),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec2(x + across, GROUND + down + 8.0 + 9.0 * (i % 2) as f32);
        sticker(ink, Spot::new(at, size), 2.5, 0.0, place.rubble);
    }
}
