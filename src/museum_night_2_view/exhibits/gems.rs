//! The gem vault, which has more locks than the rest put together, and one mouse with a key.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const PINK: Color = hex(0xff58a8);
const ICE: Color = hex(0x70d8f8);

/// A cut stone, seen from the side.
fn jewel(b: &mut Brush, at: P, size: f32, colour: Color) {
    b.within(at, 0.0, (size, size), |b| {
        b.block(
            &[
                (-1.0, 0.3),
                (-0.55, 0.72),
                (0.55, 0.72),
                (1.0, 0.3),
                (0.0, -0.9),
            ],
            colour,
        );
        let (light, deep) = (mix(colour, CREAM, 0.6), mix(colour, DARK, 0.4));
        b.mark(
            &[(-0.55, 0.72), (-0.3, 0.3), (0.3, 0.3), (0.55, 0.72)],
            light,
        );
        b.mark(
            &[(-1.0, 0.3), (-0.3, 0.3), (0.0, -0.9)],
            mix(colour, CREAM, 0.25),
        );
        b.mark(&[(0.3, 0.3), (1.0, 0.3), (0.0, -0.9)], deep);
    });
}

fn shown(b: &mut Brush, stand: Color, stone: Color) {
    plinth(b, 54.0, 36.0, stand);
    b.coat(
        &[(-18.0, 36.0), (-14.0, 44.0), (14.0, 44.0), (18.0, 36.0)],
        hex(0x501c60),
    );
    jewel(b, (0.0, 62.0), 20.0, stone);
    glass(b, 52.0, 36.0, 90.0);
}

pub fn ruby(b: &mut Brush) {
    shown(b, TEAL, RED);
}

pub fn emerald(b: &mut Brush) {
    shown(b, RED, LEAF);
}

pub fn diamond(b: &mut Brush) {
    shown(b, PLUM, ICE);
}

/// Crystals as tall as a door.
pub fn crystals(b: &mut Brush) {
    for (x, lean, wide, high, paint) in [
        (-26.0, 0.34, 11.0, 62.0, PLUM),
        (28.0, -0.36, 11.0, 58.0, BLUE),
        (-9.0, 0.1, 14.0, 96.0, PINK),
        (13.0, -0.13, 13.0, 78.0, ICE),
    ] {
        b.within((x, 8.0), lean, (1.0, 1.0), |b| {
            b.block(
                &[
                    (-wide, 0.0),
                    (-wide, high * 0.8),
                    (-wide * 0.2, high),
                    (wide, high * 0.76),
                    (wide, 0.0),
                ],
                paint,
            );
            b.mark(
                &[
                    (-wide * 0.2, high),
                    (wide, high * 0.76),
                    (wide, 0.0),
                    (wide * 0.2, 0.0),
                    (wide * 0.1, high * 0.74),
                ],
                mix(paint, DARK, 0.36),
            );
        });
    }
    b.coat(
        &[
            (-46.0, 0.0),
            (-40.0, 15.0),
            (-10.0, 20.0),
            (20.0, 16.0),
            (44.0, 12.0),
            (48.0, 0.0),
        ],
        hex(0x685090),
    );
}

pub fn geode(b: &mut Brush) {
    b.coat(
        &[
            (-42.0, 0.0),
            (-48.0, 34.0),
            (-30.0, 68.0),
            (6.0, 78.0),
            (40.0, 58.0),
            (47.0, 26.0),
            (38.0, 0.0),
        ],
        hex(0x705888),
    );
    b.coat(
        &[
            (-28.0, 12.0),
            (-32.0, 34.0),
            (-18.0, 56.0),
            (6.0, 62.0),
            (28.0, 48.0),
            (32.0, 26.0),
            (20.0, 10.0),
        ],
        PLUM,
    );
    b.patch(
        &[
            (-16.0, 20.0),
            (-20.0, 34.0),
            (-8.0, 48.0),
            (8.0, 50.0),
            (20.0, 38.0),
            (18.0, 22.0),
        ],
        hex(0x401058),
    );
    for (x, y, size) in [
        (-19.0, 20.0, 9.0),
        (-14.0, 44.0, 10.0),
        (10.0, 50.0, 10.0),
        (23.0, 34.0, 9.0),
        (10.0, 17.0, 9.0),
    ] {
        jewel(b, (x, y), size, PINK);
    }
}

pub fn crown(b: &mut Brush) {
    plinth(b, 60.0, 34.0, PLUM);
    b.coat(
        &[
            (-26.0, 34.0),
            (-23.0, 46.0),
            (0.0, 50.0),
            (23.0, 46.0),
            (26.0, 34.0),
        ],
        RED,
    );
    b.block(
        &[
            (-19.0, 48.0),
            (-24.0, 76.0),
            (-11.0, 63.0),
            (0.0, 82.0),
            (11.0, 63.0),
            (24.0, 76.0),
            (19.0, 48.0),
        ],
        GOLD,
    );
    for (x, y, paint) in [(-24.0, 78.0, RED), (0.0, 84.0, ICE), (24.0, 78.0, LEAF)] {
        b.ball((x, y), 4.0, 4.0, paint);
    }
    for (x, paint) in [(-10.0, BLUE), (0.0, RED), (10.0, BLUE)] {
        b.dot((x, 54.0), 3.0, 3.4, paint);
    }
}

/// A safe. The note on it says what the number is.
pub fn safe(b: &mut Brush) {
    let iron = hex(0x3c5c8c);
    b.block(
        &[(-42.0, 4.0), (-42.0, 86.0), (42.0, 86.0), (42.0, 4.0)],
        iron,
    );
    b.block(
        &[(-34.0, 12.0), (-34.0, 78.0), (34.0, 78.0), (34.0, 12.0)],
        mix(iron, CREAM, 0.16),
    );
    for x in [-30.0, 30.0] {
        b.block(
            &[
                (x - 7.0, 0.0),
                (x - 7.0, 5.0),
                (x + 7.0, 5.0),
                (x + 7.0, 0.0),
            ],
            DARK,
        );
    }
    b.ball((-6.0, 46.0), 15.0, 15.0, GOLD);
    b.dot((-6.0, 46.0), 9.0, 9.0, iron);
    for k in 0..3 {
        let turn = 0.5 + k as f32 * std::f32::consts::TAU / 3.0;
        b.line(
            &[
                (-6.0, 46.0),
                (-6.0 + 13.0 * turn.cos(), 46.0 + 13.0 * turn.sin()),
            ],
            3.0,
            GOLD,
        );
    }
    b.within((21.0, 60.0), -0.1, (1.0, 1.0), |b| {
        b.block(
            &[(-10.0, -10.0), (-10.0, 10.0), (10.0, 10.0), (10.0, -10.0)],
            hex(0xffe860),
        );
        for y in [-4.0, 1.0, 6.0] {
            b.line(&[(-7.0, y), (6.0, y)], 1.6, DARK);
        }
    });
}

pub fn ring(b: &mut Brush) {
    plinth(b, 44.0, 42.0, TEAL);
    b.coat(
        &[(-15.0, 42.0), (-12.0, 50.0), (12.0, 50.0), (15.0, 42.0)],
        RED,
    );
    let round: Vec<P> = (0..=16)
        .map(|k| k as f32 / 16.0 * std::f32::consts::TAU)
        .map(|turn| (15.0 * turn.cos(), 64.0 + 15.0 * turn.sin()))
        .collect();
    b.line(&round, 4.6, GOLD);
    jewel(b, (0.0, 86.0), 13.0, PINK);
}

/// A mine cart, for getting them home in.
pub fn cart(b: &mut Brush) {
    for (x, y, paint) in [
        (-24.0, 46.0, RED),
        (-6.0, 50.0, ICE),
        (12.0, 47.0, LEAF),
        (27.0, 44.0, PINK),
    ] {
        jewel(b, (x, y), 13.0, paint);
    }
    b.block(
        &[(-34.0, 10.0), (-44.0, 42.0), (44.0, 42.0), (34.0, 10.0)],
        WOOD,
    );
    b.line(&[(-41.0, 33.0), (41.0, 33.0)], 4.0, hex(0x5c5c90));
    for x in [-22.0, 22.0] {
        b.ball((x, 9.0), 9.0, 9.0, hex(0x5c5c90));
        b.dot((x, 9.0), 3.0, 3.0, GOLD);
    }
}
