//! The entrance hall: tickets, coats, sweets, and the founder of the museum.

use super::kit::{BLUE, LEAF, PLUM, RED, STONE, TEAL, WOOD, frame, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD};
use crate::shared::ink::{hex, mix};

pub fn tickets(b: &mut Brush) {
    b.block(
        &[(-46.0, 0.0), (-46.0, 98.0), (46.0, 98.0), (46.0, 0.0)],
        RED,
    );
    b.mark(
        &[(-34.0, 42.0), (-34.0, 76.0), (34.0, 76.0), (34.0, 42.0)],
        hex(0x58203c),
    );
    // The attendant is a cactus. It has never been late.
    b.ball((0.0, 54.0), 10.0, 16.0, LEAF);
    b.limb((8.0, 52.0), (17.0, 60.0), 4.0, 4.0, LEAF);
    b.mark(
        &[(-10.0, 66.0), (12.0, 66.0), (8.0, 74.0), (-7.0, 74.0)],
        BLUE,
    );
    b.dot((-3.0, 58.0), 1.6, 2.0, DARK);
    b.dot((5.0, 58.0), 1.6, 2.0, DARK);
    b.block(
        &[(-50.0, 34.0), (-50.0, 42.0), (50.0, 42.0), (50.0, 34.0)],
        GOLD,
    );
    for k in 0..6 {
        let x = -48.0 + 16.0 * k as f32;
        let paint = if k % 2 == 0 { CREAM } else { RED };
        b.block(
            &[
                (x, 86.0),
                (x, 102.0),
                (x + 16.0, 102.0),
                (x + 16.0, 86.0),
                (x + 8.0, 80.0),
            ],
            paint,
        );
    }
}

/// The founder, in marble and a sleep mask.
pub fn bust(b: &mut Brush) {
    plinth(b, 44.0, 42.0, PLUM);
    b.coat(
        &[
            (-22.0, 42.0),
            (-20.0, 58.0),
            (-8.0, 64.0),
            (8.0, 64.0),
            (20.0, 58.0),
            (22.0, 42.0),
        ],
        STONE,
    );
    b.coat(
        &[
            (-12.0, 66.0),
            (-14.0, 82.0),
            (-6.0, 94.0),
            (6.0, 94.0),
            (14.0, 84.0),
            (16.0, 76.0),
            (10.0, 64.0),
            (0.0, 60.0),
        ],
        STONE,
    );
    b.block(
        &[
            (-14.0, 78.0),
            (-14.0, 87.0),
            (16.0, 86.0),
            (15.0, 77.0),
            (1.0, 80.0),
        ],
        hex(0xff5c9c),
    );
    b.coat(
        &[(-4.0, 74.0), (8.0, 76.0), (24.0, 72.0), (10.0, 69.0)],
        mix(STONE, CREAM, 0.5),
    );
}

pub fn coats(b: &mut Brush) {
    b.block(
        &[(-54.0, 74.0), (-54.0, 81.0), (54.0, 81.0), (54.0, 74.0)],
        WOOD,
    );
    for x in [-50.0, 50.0] {
        b.block(
            &[
                (x - 3.0, 0.0),
                (x - 3.0, 78.0),
                (x + 3.0, 78.0),
                (x + 3.0, 0.0),
            ],
            WOOD,
        );
    }
    for (k, paint) in [BLUE, GOLD, TEAL, RED].into_iter().enumerate() {
        let x = -34.0 + 22.0 * k as f32;
        let long = [24.0, 38.0, 18.0, 30.0][k];
        b.coat(
            &[
                (x - 9.0, long),
                (x - 9.0, 64.0),
                (x, 74.0),
                (x + 9.0, 64.0),
                (x + 10.0, long),
            ],
            paint,
        );
        b.line(&[(x, 68.0), (x, long + 3.0)], 1.6, mix(paint, DARK, 0.5));
    }
    for (x, paint) in [(-30.0, LEAF), (-6.0, hex(0xff5c9c)), (22.0, GOLD)] {
        b.coat(
            &[
                (x - 8.0, 0.0),
                (x - 8.0, 14.0),
                (x - 1.0, 14.0),
                (x, 6.0),
                (x + 9.0, 4.0),
                (x + 9.0, 0.0),
            ],
            paint,
        );
    }
}

pub fn sweets(b: &mut Brush) {
    plinth(b, 40.0, 40.0, RED);
    b.ball((0.0, 62.0), 23.0, 23.0, hex(0x5890d8));
    for (k, paint) in [RED, GOLD, LEAF, PLUM, CREAM, RED, TEAL, GOLD, PLUM]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (-13.0 + 9.0 * (k % 4) as f32, 48.0 + 9.0 * (k / 4) as f32);
        b.ball((x, y), 5.0, 5.0, paint);
    }
    b.block(&[(-9.0, 82.0), (-7.0, 91.0), (7.0, 91.0), (9.0, 82.0)], RED);
    b.dot((0.0, 24.0), 7.0, 7.0, GOLD);
    b.dot((0.0, 24.0), 3.0, 3.0, DARK);
}

pub fn founder(b: &mut Brush) {
    frame(b, 62.0, 72.0, hex(0x1c5c68), |b| {
        b.coat(
            &[
                (-28.0, -36.0),
                (-22.0, -14.0),
                (0.0, -6.0),
                (22.0, -14.0),
                (28.0, -36.0),
            ],
            hex(0x402878),
        );
        b.ball((0.0, 6.0), 14.0, 16.0, hex(0xe8a878));
        // A moustache of which people spoke.
        b.coat(
            &[
                (0.0, 2.0),
                (12.0, 5.0),
                (25.0, 10.0),
                (14.0, -4.0),
                (0.0, -3.0),
                (-14.0, -4.0),
                (-25.0, 10.0),
                (-12.0, 5.0),
            ],
            hex(0xf0e0d0),
        );
        b.dot((-5.0, 11.0), 1.8, 2.2, DARK);
        b.dot((6.0, 11.0), 1.8, 2.2, DARK);
        b.block(
            &[(-15.0, 19.0), (-11.0, 34.0), (11.0, 34.0), (15.0, 19.0)],
            DARK,
        );
    });
}

/// A map of the museum, on which somebody has drawn a moustache.
pub fn map(b: &mut Brush) {
    frame(b, 84.0, 56.0, hex(0xe8c890), |b| {
        for (x, y, paint) in [
            (-26.0, 12.0, RED),
            (0.0, 12.0, TEAL),
            (26.0, 12.0, PLUM),
            (-26.0, -12.0, BLUE),
            (0.0, -12.0, LEAF),
            (26.0, -12.0, GOLD),
        ] {
            b.block(
                &[
                    (x - 11.0, y - 9.0),
                    (x - 11.0, y + 9.0),
                    (x + 11.0, y + 9.0),
                    (x + 11.0, y - 9.0),
                ],
                paint,
            );
        }
        b.line(
            &[(-26.0, -12.0), (-26.0, 0.0), (14.0, 0.0), (26.0, 12.0)],
            2.6,
            CREAM,
        );
        b.dot((-26.0, -12.0), 4.4, 4.4, CREAM);
    });
}

/// The museum, in the museum.
pub fn model(b: &mut Brush) {
    plinth(b, 88.0, 30.0, WOOD);
    b.block(
        &[(-34.0, 30.0), (-34.0, 58.0), (34.0, 58.0), (34.0, 30.0)],
        hex(0xe89060),
    );
    b.block(&[(-40.0, 58.0), (0.0, 78.0), (40.0, 58.0)], TEAL);
    for x in [-24.0, -8.0, 8.0, 24.0] {
        b.block(
            &[
                (x - 3.0, 30.0),
                (x - 3.0, 58.0),
                (x + 3.0, 58.0),
                (x + 3.0, 30.0),
            ],
            CREAM,
        );
    }
    b.line(&[(0.0, 78.0), (0.0, 94.0)], 2.0, GOLD);
    b.block(&[(0.0, 94.0), (0.0, 84.0), (17.0, 89.0)], RED);
}
