//! The fossil gallery: things that have been asleep for longer than anybody.

use super::kit::{LEAF, RED, STONE, TEAL, WOOD, frame, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const ROCK: macroquad::prelude::Color = hex(0xc07850);

fn spiral(b: &mut Brush, size: f32, colour: macroquad::prelude::Color) {
    b.ball((0.0, 0.0), size, size, colour);
    let line: Vec<P> = (0..22)
        .map(|k| {
            let turn = k as f32 * 0.62;
            let out = size * (0.92 - 0.036 * k as f32);
            (out * turn.cos(), out * turn.sin())
        })
        .collect();
    b.line(&line, size * 0.1, mix(colour, DARK, 0.5));
    for k in 0..14 {
        let turn = k as f32 * 0.449;
        let (x, y) = (turn.cos(), turn.sin());
        b.line(
            &[
                (x * size * 0.74, y * size * 0.74),
                (x * size * 0.97, y * size * 0.97),
            ],
            size * 0.06,
            mix(colour, DARK, 0.4),
        );
    }
}

pub fn ammonite(b: &mut Brush) {
    plinth(b, 66.0, 26.0, TEAL);
    b.within((0.0, 60.0), 0.3, (1.0, 1.0), |b| {
        spiral(b, 35.0, hex(0xe08848))
    });
}

/// A fly in amber, not pleased.
pub fn amber(b: &mut Brush) {
    plinth(b, 54.0, 38.0, WOOD);
    b.coat(
        &[
            (-18.0, 38.0),
            (-23.0, 60.0),
            (-8.0, 82.0),
            (12.0, 80.0),
            (22.0, 58.0),
            (16.0, 38.0),
        ],
        hex(0xffa020),
    );
    b.ball((0.0, 58.0), 6.0, 8.0, hex(0x5c2810));
    b.ball((0.0, 68.0), 4.6, 4.0, hex(0x5c2810));
    b.line(
        &[(-14.0, 66.0), (0.0, 60.0), (14.0, 66.0)],
        2.6,
        hex(0x8c4418),
    );
    b.line(
        &[(-12.0, 50.0), (0.0, 58.0), (12.0, 50.0)],
        1.8,
        hex(0x5c2810),
    );
    b.dot((-2.4, 69.0), 1.8, 1.8, CREAM);
    b.dot((2.6, 69.0), 1.8, 1.8, CREAM);
    glass(b, 52.0, 38.0, 92.0);
}

/// Eggs in a nest. One of them is looking at you.
pub fn nest(b: &mut Brush) {
    b.coat(
        &[
            (-46.0, 0.0),
            (-42.0, 16.0),
            (-20.0, 20.0),
            (20.0, 20.0),
            (42.0, 16.0),
            (46.0, 0.0),
        ],
        hex(0xb06c30),
    );
    for (x, turn, paint) in [
        (-24.0, 0.2, hex(0x78c8a8)),
        (0.0, 0.0, hex(0xf0a0a0)),
        (24.0, -0.2, hex(0x88a8e8)),
    ] {
        b.within((x, 30.0), turn, (1.0, 1.0), |b| {
            b.coat(
                &[
                    (-12.0, -10.0),
                    (-13.0, 4.0),
                    (0.0, 23.0),
                    (13.0, 4.0),
                    (12.0, -10.0),
                    (0.0, -16.0),
                ],
                paint,
            );
        });
    }
    b.mark(
        &[
            (-10.0, 34.0),
            (-5.0, 41.0),
            (1.0, 36.0),
            (6.0, 42.0),
            (11.0, 34.0),
            (5.0, 26.0),
            (-6.0, 27.0),
        ],
        DARK,
    );
    b.dot((-3.0, 33.0), 3.0, 3.4, GOLD);
    b.dot((4.4, 33.0), 3.0, 3.4, GOLD);
    b.dot((-2.4, 33.0), 1.3, 2.0, DARK);
    b.dot((5.0, 33.0), 1.3, 2.0, DARK);
    b.line(
        &[(-44.0, 10.0), (-10.0, 13.0), (18.0, 8.0), (44.0, 11.0)],
        3.0,
        hex(0x7c4420),
    );
}

pub fn trilobites(b: &mut Brush) {
    frame(b, 92.0, 54.0, hex(0x8c4c38), |b| {
        // Two of them, and one that left.
        for x in [-28.0, 2.0, 32.0] {
            let gone = x > 30.0;
            let paint = if gone { hex(0x6c3428) } else { STONE };
            if gone {
                b.dot((x, 0.0), 11.0, 18.0, paint);
                continue;
            }
            b.ball((x, 0.0), 11.0, 18.0, paint);
            b.line(&[(x, 12.0), (x, -16.0)], 2.0, DARK);
            for y in [-10.0, -4.0, 2.0, 8.0] {
                b.line(
                    &[(x - 9.0, y - 2.0), (x, y), (x + 9.0, y - 2.0)],
                    1.6,
                    mix(STONE, DARK, 0.6),
                );
            }
        }
    });
}

pub fn fish(b: &mut Brush) {
    b.block(
        &[
            (-50.0, -26.0),
            (-46.0, 24.0),
            (-10.0, 30.0),
            (44.0, 25.0),
            (50.0, -20.0),
            (12.0, -30.0),
        ],
        ROCK,
    );
    b.coat(
        &[
            (-34.0, 0.0),
            (-14.0, 14.0),
            (14.0, 9.0),
            (26.0, 2.0),
            (38.0, 14.0),
            (36.0, -14.0),
            (26.0, -4.0),
            (12.0, -11.0),
            (-16.0, -13.0),
        ],
        hex(0x6c2c30),
    );
    b.line(&[(-18.0, 0.0), (26.0, 0.0)], 2.4, hex(0xf0b080));
    for x in [-10.0, -2.0, 6.0, 14.0] {
        b.line(
            &[(x + 3.0, 8.0), (x, 0.0), (x + 3.0, -8.0)],
            1.8,
            hex(0xf0b080),
        );
    }
    b.dot((-23.0, 3.0), 2.6, 2.6, hex(0xf0b080));
}

/// A footprint, with a small slipper beside it for scale.
pub fn footprint(b: &mut Brush) {
    b.block(
        &[
            (-40.0, 0.0),
            (-48.0, 50.0),
            (-30.0, 92.0),
            (26.0, 96.0),
            (46.0, 54.0),
            (38.0, 0.0),
        ],
        ROCK,
    );
    let deep = hex(0x5c2434);
    for (x, y) in [(-26.0, 74.0), (0.0, 84.0), (26.0, 72.0)] {
        b.patch(
            &[
                (-9.0, 32.0),
                (x - 8.0, y - 8.0),
                (x, y),
                (x + 8.0, y - 10.0),
                (9.0, 32.0),
            ],
            deep,
        );
    }
    b.dot((0.0, 32.0), 15.0, 14.0, deep);
}

/// The ground, in the order that it happened, with somebody's lunch at the top.
pub fn layers(b: &mut Brush) {
    let paints = [
        hex(0x6c3058),
        hex(0xa84848),
        hex(0xe08848),
        hex(0xd8b058),
        hex(0x58a878),
        hex(0x388098),
    ];
    for (k, paint) in paints.into_iter().enumerate() {
        let y = 15.0 * k as f32;
        let bend = |x: f32| y + 4.0 * (x * 0.08 + k as f32).sin();
        b.block(
            &[
                (-42.0, bend(-42.0).max(0.0)),
                (-42.0, bend(-42.0) + 17.0),
                (0.0, bend(0.0) + 17.0),
                (42.0, bend(42.0) + 17.0),
                (42.0, bend(42.0).max(0.0)),
                (0.0, bend(0.0).max(0.0)),
            ],
            paint,
        );
    }
    b.within((-20.0, 38.0), 0.0, (1.0, 1.0), |b| {
        spiral(b, 8.0, hex(0xffe0b0))
    });
    b.limb((12.0, 24.0), (28.0, 30.0), 3.0, 3.0, hex(0xffe0b0));
    b.block(
        &[(2.0, 91.0), (2.0, 97.0), (26.0, 97.0), (26.0, 91.0)],
        hex(0xf0d090),
    );
    b.block(
        &[(2.0, 96.0), (4.0, 99.0), (24.0, 99.0), (26.0, 96.0)],
        LEAF,
    );
    b.block(
        &[(4.0, 99.0), (6.0, 104.0), (22.0, 104.0), (24.0, 99.0)],
        hex(0xf0d090),
    );
    b.dot((15.0, 97.0), 4.0, 1.6, RED);
}

pub fn digger(b: &mut Brush) {
    // Spades, a bucket and a brush, left just so.
    b.block(
        &[(-24.0, 0.0), (-28.0, 26.0), (0.0, 26.0), (-4.0, 0.0)],
        TEAL,
    );
    b.tube(&[(-28.0, 26.0), (-14.0, 42.0), (0.0, 26.0)], 2.6, 2.6, GOLD);
    b.within((22.0, 0.0), 0.16, (1.0, 1.0), |b| {
        b.block(
            &[(-2.6, 20.0), (-2.6, 72.0), (2.6, 72.0), (2.6, 20.0)],
            WOOD,
        );
        b.block(&[(-9.0, 72.0), (-9.0, 78.0), (9.0, 78.0), (9.0, 72.0)], RED);
        b.coat(
            &[
                (-10.0, 26.0),
                (-10.0, 8.0),
                (0.0, 0.0),
                (10.0, 8.0),
                (10.0, 26.0),
            ],
            STONE,
        );
    });
}
