//! The attic: everything that was too good to throw away, and too bad to show.

use macroquad::prelude::Color;

use super::kit::{BLUE, PLUM, RED, TEAL, WOOD, bar};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const CARD: Color = hex(0xd8a468);

/// It is locked. Something inside is glad about that.
pub fn trunk(b: &mut Brush) {
    bar(b, -40.0, 0.0, 40.0, 32.0, BLUE);
    b.coat(
        &[
            (-41.0, 32.0),
            (-38.0, 48.0),
            (0.0, 54.0),
            (38.0, 48.0),
            (41.0, 32.0),
        ],
        BLUE,
    );
    for x in [-26.0, 26.0] {
        bar(b, x - 4.0, 0.0, x + 4.0, 50.0, GOLD);
    }
    bar(b, -42.0, 29.0, 42.0, 34.0, DARK);
    b.dot((-9.0, 32.0), 3.4, 2.4, CREAM);
    b.dot((9.0, 32.0), 3.4, 2.4, CREAM);
    bar(b, -6.0, 18.0, 6.0, 29.0, GOLD);
    b.dot((0.0, 23.0), 2.0, 2.6, DARK);
}

pub fn lamp(b: &mut Brush) {
    b.block(&[(-15.0, 0.0), (-4.0, 6.0), (4.0, 6.0), (15.0, 0.0)], GOLD);
    bar(b, -2.2, 5.0, 2.2, 74.0, GOLD);
    b.block(
        &[(-25.0, 66.0), (-13.0, 96.0), (13.0, 96.0), (25.0, 66.0)],
        RED,
    );
    for k in 0..6 {
        let x = -20.0 + 8.0 * k as f32;
        b.line(&[(x, 66.0), (x, 58.0)], 2.4, GOLD);
    }
    b.line(&[(10.0, 66.0), (10.0, 50.0)], 1.6, CREAM);
}

/// For making clothes on. It has opinions about sleeves.
pub fn dummy(b: &mut Brush) {
    b.line(&[(-14.0, 0.0), (0.0, 12.0), (14.0, 0.0)], 4.0, WOOD);
    bar(b, -2.4, 8.0, 2.4, 40.0, WOOD);
    b.coat(
        &[
            (-15.0, 34.0),
            (-9.0, 54.0),
            (-17.0, 74.0),
            (-14.0, 86.0),
            (0.0, 90.0),
            (14.0, 86.0),
            (17.0, 74.0),
            (9.0, 54.0),
            (15.0, 34.0),
        ],
        hex(0xe890a8),
    );
    b.line(&[(0.0, 36.0), (0.0, 88.0)], 1.8, mix(PLUM, DARK, 0.3));
    b.line(&[(-9.0, 55.0), (9.0, 55.0)], 1.8, mix(PLUM, DARK, 0.3));
    b.ball((0.0, 94.0), 5.0, 5.0, WOOD);
    b.line(&[(-12.0, 86.0), (-15.0, 60.0), (-11.0, 46.0)], 3.4, GOLD);
}

/// Things, and other things. One of them is looking out.
pub fn boxes(b: &mut Brush) {
    for (left, low, right, high) in [
        (-38.0, 0.0, 2.0, 32.0),
        (4.0, 0.0, 38.0, 28.0),
        (-24.0, 32.0, 14.0, 62.0),
    ] {
        bar(b, left, low, right, high, CARD);
        let middle = (left + right) / 2.0;
        b.mark(
            &[
                (middle - 4.0, high),
                (middle + 4.0, high),
                (middle + 4.0, high - 13.0),
                (middle - 4.0, high - 13.0),
            ],
            mix(CARD, CREAM, 0.5),
        );
    }
    b.block(
        &[(-24.0, 62.0), (-38.0, 72.0), (-32.0, 76.0), (-16.0, 62.0)],
        CARD,
    );
    b.block(
        &[(14.0, 62.0), (28.0, 72.0), (22.0, 76.0), (6.0, 62.0)],
        CARD,
    );
    b.mark(
        &[(-21.0, 40.0), (-21.0, 52.0), (11.0, 52.0), (11.0, 40.0)],
        mix(CARD, DARK, 0.75),
    );
    b.dot((-11.0, 46.0), 4.0, 4.4, GOLD);
    b.dot((1.0, 46.0), 4.0, 4.4, GOLD);
    b.dot((-10.0, 46.0), 1.6, 3.4, DARK);
    b.dot((2.0, 46.0), 1.6, 3.4, DARK);
}

/// A round window, and the night outside.
pub fn window(b: &mut Brush) {
    b.ball((0.0, 0.0), 34.0, 34.0, WOOD);
    b.dot((0.0, 0.0), 27.0, 27.0, hex(0x182070));
    b.dot((7.0, 7.0), 11.0, 11.0, hex(0xffecb0));
    b.dot((3.0, 10.0), 9.0, 9.0, hex(0x182070));
    for (x, y) in [(-14.0, 12.0), (-8.0, -14.0), (13.0, -13.0)] {
        b.dot((x, y), 1.8, 1.8, CREAM);
    }
    b.line(&[(-28.0, 0.0), (28.0, 0.0)], 3.4, WOOD);
    b.line(&[(0.0, -28.0), (0.0, 28.0)], 3.4, WOOD);
}

/// Nobody has ever been seen to get on it.
pub fn penny(b: &mut Brush) {
    let hoop = |at: P, size: f32| -> Vec<P> {
        (0..=16)
            .map(|k| {
                let turn = k as f32 / 16.0 * std::f32::consts::TAU;
                (at.0 + size * turn.cos(), at.1 + size * turn.sin())
            })
            .collect()
    };
    let (large, small) = ((12.0, 35.0), (-38.0, 12.0));
    for turn in [0.0_f32, 0.79, 1.57, 2.36] {
        let (x, y) = (32.0 * turn.cos(), 32.0 * turn.sin());
        b.line(
            &[(large.0 - x, large.1 - y), (large.0 + x, large.1 + y)],
            1.6,
            CREAM,
        );
    }
    b.line(&hoop(large, 33.0), 4.0, TEAL);
    b.line(&hoop(small, 10.0), 3.4, TEAL);
    b.line(
        &[
            (12.0, 36.0),
            (14.0, 76.0),
            (6.0, 80.0),
            (-20.0, 58.0),
            small,
        ],
        4.4,
        RED,
    );
    b.line(&[(6.0, 88.0), (15.0, 78.0), (28.0, 84.0)], 3.6, GOLD);
    b.coat(
        &[(-12.0, 78.0), (-10.0, 85.0), (6.0, 83.0), (8.0, 78.0)],
        WOOD,
    );
    b.ball(large, 4.0, 4.0, GOLD);
}

pub fn carpets(b: &mut Brush) {
    for (x, y, paint) in [(-17.0, 13.0, RED), (15.0, 13.0, TEAL), (-1.0, 38.0, PLUM)] {
        b.ball((x, y), 15.0, 13.0, paint);
        b.dot((x, y), 9.4, 8.0, mix(paint, CREAM, 0.6));
        b.dot((x, y), 5.4, 4.6, paint);
        b.dot((x, y), 2.0, 1.8, DARK);
    }
}

/// Great-aunt Ada, who was turned to the wall in 1890.
pub fn turned(b: &mut Brush) {
    bar(b, -30.0, -34.0, 30.0, 34.0, WOOD);
    b.mark(
        &[(-23.0, -27.0), (-23.0, 27.0), (23.0, 27.0), (23.0, -27.0)],
        mix(CARD, DARK, 0.2),
    );
    b.line(&[(-23.0, 0.0), (23.0, 0.0)], 4.0, WOOD);
    b.line(&[(0.0, -27.0), (0.0, 27.0)], 4.0, WOOD);
    b.line(&[(-20.0, 34.0), (0.0, 46.0), (20.0, 34.0)], 1.8, GOLD);
    b.mark(
        &[(-18.0, -22.0), (-18.0, -12.0), (-4.0, -12.0), (-4.0, -22.0)],
        CREAM,
    );
}

/// The slope of the roof over a corner of the top storey, with its beams.
fn slope(b: &mut Brush, side: f32) {
    let at = |x: f32, y: f32| (x * side, y);
    b.mark(
        &[at(0.0, -10.0), at(0.0, 150.0), at(330.0, 150.0)],
        hex(0x3c2050),
    );
    b.line(&[at(-10.0, -8.0), at(330.0, 152.0)], 11.0, WOOD);
    for x in [70.0, 160.0, 250.0] {
        b.line(&[at(x, x * 0.47), at(x, 150.0)], 7.0, mix(WOOD, DARK, 0.4));
    }
}

pub fn left_slope(b: &mut Brush) {
    slope(b, 1.0);
}

pub fn right_slope(b: &mut Brush) {
    slope(b, -1.0);
}
