//! The toy room, where everything has been told to lie still.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, bar};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK};
use crate::shared::ink::{hex, mix};

const YELLOW: Color = hex(0xffd23c);

pub fn horse(b: &mut Brush) {
    b.tube(
        &[
            (-50.0, 16.0),
            (-26.0, 5.0),
            (0.0, 3.0),
            (26.0, 5.0),
            (50.0, 16.0),
        ],
        7.0,
        7.0,
        RED,
    );
    let hide = hex(0xf0e4d8);
    for (from, to) in [(-20.0, -30.0), (18.0, 28.0)] {
        b.limb((from, 38.0), (to, 10.0), 6.0, 4.6, hide);
    }
    b.coat(
        &[
            (-30.0, 36.0),
            (-28.0, 54.0),
            (-4.0, 52.0),
            (16.0, 58.0),
            (24.0, 82.0),
            (34.0, 88.0),
            (52.0, 72.0),
            (48.0, 64.0),
            (36.0, 68.0),
            (30.0, 40.0),
            (0.0, 30.0),
        ],
        hide,
    );
    for (x, y) in [(-18.0, 44.0), (-6.0, 40.0), (14.0, 44.0)] {
        b.dot((x, y), 4.4, 4.0, hex(0x9c84b0));
    }
    // The mane, the tail and the saddle.
    b.coat(
        &[
            (12.0, 58.0),
            (18.0, 84.0),
            (30.0, 93.0),
            (32.0, 86.0),
            (24.0, 74.0),
            (22.0, 56.0),
        ],
        WOOD,
    );
    b.coat(
        &[
            (-28.0, 52.0),
            (-46.0, 48.0),
            (-50.0, 28.0),
            (-40.0, 34.0),
            (-28.0, 42.0),
        ],
        WOOD,
    );
    b.block(
        &[(-16.0, 42.0), (-18.0, 57.0), (8.0, 58.0), (8.0, 42.0)],
        BLUE,
    );
    b.dot((36.0, 77.0), 2.2, 2.6, DARK);
}

/// Letters that nearly spell something.
pub fn blocks(b: &mut Brush) {
    for (x, y, paint, mark) in [
        (-22.0, 0.0, RED, 0),
        (10.0, 0.0, BLUE, 1),
        (-5.0, 30.0, YELLOW, 2),
        (-8.0, 60.0, LEAF, 0),
    ] {
        bar(b, x - 15.0, y, x + 15.0, y + 30.0, paint);
        let face = mix(paint, DARK, 0.5);
        let at = |px: f32, py: f32| (x + px, y + 15.0 + py);
        match mark {
            0 => {
                b.line(&[at(-6.0, -8.0), at(0.0, 9.0), at(6.0, -8.0)], 3.6, face);
                b.line(&[at(-4.0, -3.0), at(4.0, -3.0)], 3.0, face);
            }
            1 => {
                b.line(
                    &[at(7.0, 7.0), at(-6.0, 7.0), at(-6.0, -8.0), at(7.0, -8.0)],
                    3.6,
                    face,
                );
                b.line(&[at(-6.0, 0.0), at(4.0, 0.0)], 3.4, face);
            }
            _ => b.line(
                &[at(-7.0, 8.0), at(6.0, 8.0), at(-6.0, -8.0), at(7.0, -8.0)],
                3.6,
                face,
            ),
        }
    }
}

/// It has been waiting to do that all day.
pub fn jack(b: &mut Brush) {
    let coil: Vec<(f32, f32)> = (0..9)
        .map(|k| (if k % 2 == 0 { -9.0 } else { 9.0 }, 34.0 + 4.0 * k as f32))
        .collect();
    b.line(&coil, 3.0, CREAM);
    b.block(
        &[(-22.0, 34.0), (-38.0, 62.0), (-34.0, 66.0), (-16.0, 38.0)],
        PLUM,
    );
    bar(b, -22.0, 0.0, 22.0, 36.0, PLUM);
    b.mark(
        &[(0.0, 6.0), (-12.0, 18.0), (0.0, 30.0), (12.0, 18.0)],
        YELLOW,
    );
    b.block(
        &[
            (-18.0, 64.0),
            (-10.0, 74.0),
            (0.0, 68.0),
            (10.0, 74.0),
            (18.0, 64.0),
            (0.0, 58.0),
        ],
        TEAL,
    );
    b.ball((0.0, 80.0), 12.0, 12.0, hex(0xf8d0b0));
    b.block(
        &[
            (-13.0, 84.0),
            (-22.0, 102.0),
            (0.0, 94.0),
            (20.0, 104.0),
            (13.0, 84.0),
        ],
        RED,
    );
    b.dot((-4.0, 82.0), 1.8, 2.4, DARK);
    b.dot((5.0, 82.0), 1.8, 2.4, DARK);
    b.dot((0.0, 78.0), 2.6, 2.6, RED);
    b.line(&[(-6.0, 75.0), (0.0, 72.0), (6.0, 75.0)], 1.8, DARK);
}

pub fn top(b: &mut Brush) {
    b.within((0.0, 0.0), -0.16, (1.0, 1.0), |b| {
        bar(b, -2.5, 46.0, 2.5, 66.0, WOOD);
        b.ball((0.0, 68.0), 5.0, 5.0, RED);
        b.block(
            &[(-30.0, 34.0), (-20.0, 48.0), (20.0, 48.0), (30.0, 34.0)],
            YELLOW,
        );
        b.block(
            &[(-30.0, 34.0), (-26.0, 24.0), (26.0, 24.0), (30.0, 34.0)],
            RED,
        );
        b.block(&[(-26.0, 24.0), (0.0, 0.0), (26.0, 24.0)], BLUE);
        for x in [-14.0, 0.0, 14.0] {
            b.dot((x, 41.0), 3.4, 3.4, PLUM);
        }
    });
}

/// A doll's house, in a doll's house.
pub fn house(b: &mut Brush) {
    bar(b, -40.0, 0.0, 40.0, 62.0, hex(0xff8cb0));
    b.block(&[(-48.0, 60.0), (0.0, 98.0), (48.0, 60.0)], TEAL);
    for (x, y, paint) in [
        (-19.0, 34.0, YELLOW),
        (19.0, 34.0, PLUM),
        (-19.0, 5.0, BLUE),
        (19.0, 5.0, LEAF),
    ] {
        b.mark(
            &[
                (x - 16.0, y),
                (x - 16.0, y + 24.0),
                (x + 16.0, y + 24.0),
                (x + 16.0, y),
            ],
            mix(paint, DARK, 0.25),
        );
        b.mark(
            &[(x, y + 24.0), (x - 9.0, y), (x + 9.0, y)],
            mix(paint, CREAM, 0.4),
        );
    }
    // Somebody very small is up as well.
    b.dot((-19.0, 11.0), 3.6, 3.6, hex(0xb06a3c));
    b.mark(&[(-23.0, 5.0), (-19.0, 9.0), (-15.0, 5.0)], hex(0xff7a1f));
    b.line(&[(-40.0, 32.0), (40.0, 32.0)], 3.0, CREAM);
    b.dot((0.0, 74.0), 6.0, 6.0, YELLOW);
}

pub fn duck(b: &mut Brush) {
    bar(b, -32.0, 8.0, 32.0, 14.0, BLUE);
    for x in [-22.0, 22.0] {
        b.ball((x, 7.0), 7.0, 7.0, RED);
    }
    b.coat(
        &[
            (-34.0, 40.0),
            (-24.0, 16.0),
            (16.0, 14.0),
            (30.0, 28.0),
            (20.0, 42.0),
            (26.0, 58.0),
            (16.0, 70.0),
            (0.0, 64.0),
            (0.0, 46.0),
            (-16.0, 40.0),
        ],
        YELLOW,
    );
    b.block(&[(22.0, 60.0), (40.0, 54.0), (23.0, 50.0)], hex(0xff8c28));
    b.dot((14.0, 60.0), 2.4, 3.0, DARK);
    b.patch(
        &[(-20.0, 34.0), (-14.0, 22.0), (8.0, 22.0), (6.0, 34.0)],
        hex(0xf0a828),
    );
    b.line(&[(32.0, 11.0), (46.0, 18.0), (54.0, 6.0)], 1.8, CREAM);
}

pub fn kite(b: &mut Brush) {
    b.within((0.0, 4.0), 0.3, (1.0, 1.0), |b| {
        b.block(&[(0.0, 38.0), (-24.0, 6.0), (0.0, 6.0)], RED);
        b.block(&[(0.0, 38.0), (24.0, 6.0), (0.0, 6.0)], YELLOW);
        b.block(&[(-24.0, 6.0), (0.0, -34.0), (0.0, 6.0)], TEAL);
        b.block(&[(24.0, 6.0), (0.0, -34.0), (0.0, 6.0)], BLUE);
    });
    b.line(
        &[(10.0, -28.0), (22.0, -36.0), (34.0, -28.0), (48.0, -34.0)],
        2.0,
        CREAM,
    );
    for (x, y, paint) in [(24.0, -36.0, RED), (40.0, -31.0, LEAF)] {
        b.mark(
            &[
                (x - 6.0, y - 5.0),
                (x - 6.0, y + 5.0),
                (x + 6.0, y - 5.0),
                (x + 6.0, y + 5.0),
            ],
            paint,
        );
    }
}
