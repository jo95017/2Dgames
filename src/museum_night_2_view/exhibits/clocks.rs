//! The clock room. No two of them agree.

use std::f32::consts::TAU;

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const BRASS: Color = hex(0xe89830);

/// A face with its hands at some hour.
fn dial(b: &mut Brush, at: P, size: f32, hour: f32, rim: Color) {
    b.ball(at, size, size, rim);
    b.dot(at, size * 0.8, size * 0.8, CREAM);
    // All twelve only where there is room for them.
    let count = if size > 20.0 { 12 } else { 4 };
    for k in 0..count {
        let turn = k as f32 / count as f32 * TAU;
        let (x, y) = (turn.cos() * size, turn.sin() * size);
        b.line(
            &[
                (at.0 + x * 0.6, at.1 + y * 0.6),
                (at.0 + x * 0.72, at.1 + y * 0.72),
            ],
            size * 0.07,
            DARK,
        );
    }
    for (turn, long) in [(hour / 12.0, 0.36), (hour.fract(), 0.56)] {
        let turn = TAU * (0.25 - turn);
        b.line(
            &[
                at,
                (
                    at.0 + turn.cos() * size * long,
                    at.1 + turn.sin() * size * long,
                ),
            ],
            size * 0.1,
            DARK,
        );
    }
}

pub fn grandfather(b: &mut Brush) {
    b.block(
        &[(-23.0, 0.0), (-23.0, 16.0), (23.0, 16.0), (23.0, 0.0)],
        WOOD,
    );
    b.block(
        &[(-17.0, 16.0), (-17.0, 72.0), (17.0, 72.0), (17.0, 16.0)],
        WOOD,
    );
    b.mark(
        &[(-10.0, 22.0), (-10.0, 66.0), (10.0, 66.0), (10.0, 22.0)],
        hex(0x401830),
    );
    b.line(&[(0.0, 66.0), (4.0, 36.0)], 2.0, GOLD);
    b.dot((4.0, 34.0), 6.4, 6.4, GOLD);
    b.coat(
        &[
            (-24.0, 70.0),
            (-24.0, 100.0),
            (-12.0, 104.0),
            (0.0, 114.0),
            (12.0, 104.0),
            (24.0, 100.0),
            (24.0, 70.0),
        ],
        WOOD,
    );
    dial(b, (0.0, 87.0), 17.0, 10.2, BRASS);
}

/// The cuckoo has put its feet up.
pub fn cuckoo(b: &mut Brush) {
    b.block(
        &[(-24.0, -22.0), (-24.0, 16.0), (24.0, 16.0), (24.0, -22.0)],
        WOOD,
    );
    b.block(
        &[
            (-32.0, 12.0),
            (0.0, 36.0),
            (32.0, 12.0),
            (28.0, 6.0),
            (0.0, 26.0),
            (-28.0, 6.0),
        ],
        LEAF,
    );
    dial(b, (0.0, -8.0), 12.0, 3.6, BRASS);
    b.mark(&[(-7.0, 6.0), (-7.0, 18.0), (7.0, 18.0), (7.0, 6.0)], DARK);
    b.block(&[(4.0, 8.0), (30.0, 9.0), (30.0, 12.0), (4.0, 12.0)], GOLD);
    b.ball((23.0, 16.0), 9.0, 5.6, BLUE);
    b.ball((30.0, 20.0), 5.0, 4.6, BLUE);
    b.block(&[(34.0, 21.0), (41.0, 19.0), (34.0, 17.6)], GOLD);
    b.line(&[(28.0, 21.0), (32.0, 21.0)], 1.5, DARK);
    for (x, y) in [(-9.0, -42.0), (9.0, -54.0)] {
        b.line(&[(x, -22.0), (x, y)], 1.6, GOLD);
        b.coat(
            &[
                (x - 4.0, y - 8.0),
                (x - 3.0, y + 4.0),
                (x + 3.0, y + 4.0),
                (x + 4.0, y - 8.0),
            ],
            hex(0x6c3c28),
        );
    }
}

fn gear(b: &mut Brush, at: P, size: f32, teeth: usize, colour: Color) {
    let count = teeth * 4;
    let points: Vec<P> = (0..count)
        .map(|k| {
            let turn = k as f32 / count as f32 * TAU;
            let out = if k % 4 < 2 { size } else { size * 0.8 };
            (at.0 + turn.cos() * out, at.1 + turn.sin() * out)
        })
        .collect();
    b.block(&points, colour);
    b.dot(at, size * 0.52, size * 0.52, mix(colour, DARK, 0.45));
    b.dot(at, size * 0.2, size * 0.2, colour);
}

/// Wheels on the wall that go round, or would.
pub fn gears(b: &mut Brush) {
    gear(b, (-24.0, 4.0), 32.0, 10, BRASS);
    gear(b, (23.0, -10.0), 21.0, 8, hex(0xc85838));
    gear(b, (28.0, 25.0), 15.0, 7, TEAL);
}

pub fn alarm(b: &mut Brush) {
    plinth(b, 58.0, 30.0, PLUM);
    for x in [-15.0, 15.0] {
        b.limb((x, 40.0), (x * 1.4, 32.0), 3.0, 3.0, RED);
        b.ball((x, 84.0), 11.0, 8.0, BRASS);
    }
    b.line(&[(-8.0, 90.0), (0.0, 96.0), (8.0, 90.0)], 3.0, RED);
    dial(b, (0.0, 58.0), 25.0, 7.0, RED);
}

pub fn hourglass(b: &mut Brush) {
    plinth(b, 60.0, 14.0, WOOD);
    for x in [-22.0, 22.0] {
        b.block(
            &[
                (x - 2.6, 18.0),
                (x - 2.6, 92.0),
                (x + 2.6, 92.0),
                (x + 2.6, 18.0),
            ],
            BRASS,
        );
    }
    b.coat(
        &[
            (-16.0, 22.0),
            (-15.0, 40.0),
            (-3.0, 55.0),
            (-15.0, 70.0),
            (-16.0, 88.0),
            (16.0, 88.0),
            (15.0, 70.0),
            (3.0, 55.0),
            (15.0, 40.0),
            (16.0, 22.0),
        ],
        hex(0x80c0e0),
    );
    b.mark(&[(-14.0, 22.0), (0.0, 42.0), (14.0, 22.0)], GOLD);
    b.mark(
        &[(-12.0, 72.0), (12.0, 72.0), (2.0, 57.0), (-2.0, 57.0)],
        GOLD,
    );
    for y in [15.0, 88.0] {
        b.block(
            &[(-28.0, y), (-28.0, y + 8.0), (28.0, y + 8.0), (28.0, y)],
            WOOD,
        );
    }
}

/// A sundial, with a bedside lamp so that it works at night.
pub fn sundial(b: &mut Brush) {
    plinth(b, 46.0, 40.0, hex(0x8c80b8));
    b.ball((0.0, 43.0), 32.0, 6.0, hex(0xb8a8d8));
    b.block(&[(-9.0, 44.0), (8.0, 44.0), (8.0, 66.0)], BRASS);
    b.line(&[(34.0, 0.0), (34.0, 88.0), (20.0, 94.0)], 2.6, BRASS);
    b.block(
        &[(4.0, 84.0), (12.0, 101.0), (26.0, 97.0), (24.0, 80.0)],
        RED,
    );
}

pub fn watches(b: &mut Brush) {
    plinth(b, 90.0, 32.0, RED);
    for (k, paint) in [BRASS, TEAL, hex(0xe08898)].into_iter().enumerate() {
        let x = -27.0 + 27.0 * k as f32;
        b.line(&[(x, 72.0), (x + 4.0, 80.0), (x - 2.0, 88.0)], 2.0, GOLD);
        dial(b, (x, 56.0), 12.0, 2.0 + 3.7 * k as f32, paint);
        b.block(
            &[
                (x - 3.0, 67.0),
                (x - 3.0, 72.0),
                (x + 3.0, 72.0),
                (x + 3.0, 67.0),
            ],
            paint,
        );
    }
    glass(b, 86.0, 32.0, 92.0);
}

/// Clocks for places a long way off.
pub fn cities(b: &mut Brush) {
    b.block(
        &[(-76.0, -21.0), (-76.0, 21.0), (76.0, 21.0), (76.0, -21.0)],
        hex(0x1c4c78),
    );
    for (k, hour) in [9.75, 4.1, 1.5, 11.9].into_iter().enumerate() {
        dial(
            b,
            (-54.0 + 36.0 * k as f32, 0.0),
            15.0,
            hour,
            [BRASS, RED, TEAL, PLUM][k],
        );
    }
}
