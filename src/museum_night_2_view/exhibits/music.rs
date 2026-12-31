//! The music room, in which nobody is to touch anything, least of all the drums.

use macroquad::prelude::Color;

use super::kit::{BLUE, PLUM, RED, TEAL, WOOD, bar, frame};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const BRASS: Color = hex(0xffb830);
const EBONY: Color = hex(0x38285c);
const VARNISH: Color = hex(0xc8602c);

/// A grand piano with its lid up. It snores in B flat.
pub fn piano(b: &mut Brush) {
    for x in [-42.0, 4.0, 42.0] {
        b.block(
            &[
                (x - 3.0, 0.0),
                (x - 5.0, 28.0),
                (x + 5.0, 28.0),
                (x + 3.0, 0.0),
            ],
            EBONY,
        );
    }
    b.block(
        &[(-20.0, 46.0), (44.0, 98.0), (54.0, 92.0), (52.0, 46.0)],
        mix(EBONY, PLUM, 0.6),
    );
    b.line(&[(20.0, 46.0), (32.0, 84.0)], 2.6, BRASS);
    b.block(
        &[
            (-52.0, 26.0),
            (-52.0, 40.0),
            (-36.0, 48.0),
            (54.0, 48.0),
            (54.0, 26.0),
        ],
        EBONY,
    );
    b.block(
        &[(-58.0, 34.0), (-58.0, 40.0), (-28.0, 40.0), (-28.0, 34.0)],
        CREAM,
    );
    for k in 0..5 {
        let x = -54.0 + 5.6 * k as f32;
        b.mark(
            &[(x, 37.0), (x, 40.0), (x + 2.8, 40.0), (x + 2.8, 37.0)],
            DARK,
        );
    }
    b.block(
        &[(-40.0, 48.0), (-34.0, 70.0), (-14.0, 70.0), (-20.0, 48.0)],
        CREAM,
    );
    b.line(&[(-33.0, 62.0), (-20.0, 62.0)], 2.0, DARK);
    b.line(&[(-35.0, 55.0), (-22.0, 55.0)], 2.0, DARK);
}

pub fn harp(b: &mut Brush) {
    for k in 0..7 {
        let x = -14.0 + 6.4 * k as f32;
        b.line(
            &[
                (x, 14.0 + 2.0 * k as f32),
                (x, 88.0 - 1.4 * (k as f32 - 1.0).powi(2)),
            ],
            1.6,
            CREAM,
        );
    }
    b.block(
        &[(-26.0, 0.0), (-26.0, 10.0), (18.0, 10.0), (18.0, 0.0)],
        VARNISH,
    );
    b.tube(
        &[(-20.0, 8.0), (-22.0, 50.0), (-20.0, 96.0)],
        7.0,
        7.0,
        BRASS,
    );
    b.tube(
        &[(-20.0, 94.0), (-4.0, 96.0), (10.0, 78.0), (30.0, 74.0)],
        8.0,
        8.0,
        BRASS,
    );
    b.tube(
        &[(30.0, 76.0), (22.0, 40.0), (4.0, 8.0)],
        9.0,
        13.0,
        VARNISH,
    );
    b.ball((-20.0, 100.0), 6.0, 6.0, BRASS);
}

/// The drums are resting.
pub fn drums(b: &mut Brush) {
    for (x, high) in [(-40.0, 70.0), (40.0, 78.0)] {
        bar(b, x - 1.4, 0.0, x + 1.4, high, CREAM);
        b.block(
            &[
                (x - 19.0, high - 2.0),
                (x, high + 5.0),
                (x + 19.0, high - 2.0),
            ],
            BRASS,
        );
    }
    for (x, paint) in [(-15.0, TEAL), (15.0, BLUE)] {
        bar(b, x - 13.0, 50.0, x + 13.0, 68.0, paint);
        bar(b, x - 14.5, 66.0, x + 14.5, 70.0, CREAM);
    }
    b.ball((0.0, 27.0), 28.0, 27.0, RED);
    b.dot((0.0, 27.0), 22.0, 21.0, CREAM);
    // Shut eyes.
    b.line(&[(-11.0, 31.0), (-7.0, 28.0), (-3.0, 31.0)], 2.2, DARK);
    b.line(&[(3.0, 31.0), (7.0, 28.0), (11.0, 31.0)], 2.2, DARK);
    b.dot((0.0, 19.0), 3.0, 2.4, DARK);
    bar(b, -46.0, 28.0, -27.0, 42.0, PLUM);
}

pub fn gramophone(b: &mut Brush) {
    bar(b, -26.0, 0.0, 26.0, 24.0, WOOD);
    bar(b, -29.0, 22.0, 29.0, 27.0, GOLD);
    b.block(
        &[(-20.0, 27.0), (-20.0, 31.0), (20.0, 31.0), (20.0, 27.0)],
        DARK,
    );
    b.tube(&[(16.0, 32.0), (22.0, 46.0), (8.0, 54.0)], 4.0, 7.0, BRASS);
    b.coat(
        &[
            (12.0, 48.0),
            (-10.0, 46.0),
            (-34.0, 58.0),
            (-36.0, 82.0),
            (-16.0, 92.0),
            (4.0, 78.0),
            (14.0, 58.0),
        ],
        BRASS,
    );
    b.dot((-22.0, 72.0), 12.0, 16.0, mix(VARNISH, DARK, 0.4));
}

/// It is taller than whoever plays it.
pub fn cello(b: &mut Brush) {
    bar(b, -1.6, 0.0, 1.6, 8.0, CREAM);
    b.coat(
        &[
            (0.0, 6.0),
            (-19.0, 14.0),
            (-20.0, 28.0),
            (-11.0, 38.0),
            (-15.0, 50.0),
            (-8.0, 60.0),
            (8.0, 60.0),
            (15.0, 50.0),
            (11.0, 38.0),
            (20.0, 28.0),
            (19.0, 14.0),
        ],
        VARNISH,
    );
    bar(b, -3.0, 34.0, 3.0, 94.0, EBONY);
    b.ball((0.0, 98.0), 5.0, 5.0, VARNISH);
    for x in [-9.0, 9.0] {
        b.line(&[(x, 24.0), (x * 0.8, 32.0), (x, 40.0)], 2.2, DARK);
        b.line(&[(x * 0.3, 90.0), (x * 0.9, 90.0)], 3.0, GOLD);
    }
    bar(b, -7.0, 24.0, 7.0, 27.0, CREAM);
}

/// A horn that goes round and round and comes out here.
pub fn horn(b: &mut Brush) {
    let ring: Vec<P> = (0..=12)
        .map(|k| {
            let turn = k as f32 / 12.0 * std::f32::consts::TAU;
            (18.0 * turn.cos() - 6.0, 18.0 * turn.sin() + 4.0)
        })
        .collect();
    b.tube(&ring, 6.0, 6.0, BRASS);
    b.tube(
        &[(-24.0, 6.0), (-26.0, 24.0), (-14.0, 34.0)],
        4.0,
        4.0,
        BRASS,
    );
    b.coat(
        &[
            (6.0, -8.0),
            (16.0, -30.0),
            (40.0, -26.0),
            (36.0, -4.0),
            (14.0, 2.0),
        ],
        BRASS,
    );
    b.dot((29.0, -17.0), 7.0, 11.0, mix(VARNISH, DARK, 0.4));
}

/// The first page of a lullaby.
pub fn score(b: &mut Brush) {
    frame(b, 88.0, 50.0, CREAM, |b| {
        let ink = hex(0x402058);
        for y in [-14.0, -7.0, 0.0, 7.0, 14.0] {
            b.line(&[(-40.0, y), (40.0, y)], 1.4, mix(ink, CREAM, 0.45));
        }
        for (x, y) in [(-28.0, -8.0), (-12.0, -1.0), (4.0, 5.0), (20.0, -4.0)] {
            b.dot((x, y), 5.0, 4.0, ink);
            b.line(&[(x + 4.0, y), (x + 4.0, y + 19.0)], 2.0, ink);
        }
        b.line(&[(-8.0, 18.0), (8.0, 24.0)], 4.0, ink);
        b.dot((33.0, 4.0), 5.0, 4.0, RED);
        b.line(&[(37.0, 4.0), (37.0, -14.0)], 2.0, RED);
    });
}
