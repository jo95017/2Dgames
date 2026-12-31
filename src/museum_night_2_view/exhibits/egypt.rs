//! The Egyptian room, where everybody else is also in bandages for bed.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, RED, TEAL, frame, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD};
use crate::shared::ink::{hex, mix};

const SAND: Color = hex(0xe8a848);
const LAPIS: Color = hex(0x2848c0);

/// A coffin with its lid shut, asleep in gold.
pub fn coffin(b: &mut Brush) {
    b.coat(
        &[
            (-20.0, 0.0),
            (-28.0, 52.0),
            (-20.0, 74.0),
            (-17.0, 98.0),
            (0.0, 108.0),
            (17.0, 98.0),
            (20.0, 74.0),
            (28.0, 52.0),
            (20.0, 0.0),
        ],
        SAND,
    );
    b.coat(
        &[
            (-17.0, 70.0),
            (-17.0, 96.0),
            (0.0, 105.0),
            (17.0, 96.0),
            (17.0, 70.0),
            (10.0, 66.0),
            (-10.0, 66.0),
        ],
        LAPIS,
    );
    for y in [74.0, 82.0, 90.0] {
        for x in [-14.0, 14.0] {
            b.line(&[(x - 3.0, y), (x + 3.0, y)], 2.6, GOLD);
        }
    }
    b.ball((0.0, 84.0), 10.0, 12.0, hex(0xe8a060));
    for x in [-4.0, 4.0] {
        b.line(&[(x - 3.0, 86.0), (x, 84.6), (x + 3.0, 86.0)], 1.8, DARK);
    }
    b.line(&[(0.0, 72.0), (0.0, 64.0)], 4.0, LAPIS);
    for (k, paint) in [TEAL, RED, LAPIS, TEAL, RED].into_iter().enumerate() {
        let (y, wide) = (56.0 - 11.0 * k as f32, 24.0 - 1.7 * k as f32);
        b.line(&[(-wide, y), (0.0, y - 5.0), (wide, y)], 5.0, paint);
    }
}

/// The one who is up. He has kept his own teeth for 3,000 years, and this is how.
pub fn mummy(b: &mut Brush) {
    let cloth = hex(0xd8c8a0);
    let dim = mix(cloth, DARK, 0.4);
    for x in [-7.0, 7.0] {
        b.limb((x, 32.0), (x, 5.0), 7.0, 6.0, cloth);
    }
    b.coat(
        &[
            (-15.0, 28.0),
            (-18.0, 56.0),
            (0.0, 64.0),
            (18.0, 56.0),
            (15.0, 28.0),
        ],
        cloth,
    );
    b.ball((0.0, 78.0), 14.0, 15.0, cloth);
    for (y, tilt) in [
        (34.0, 3.0),
        (43.0, -3.0),
        (52.0, 3.0),
        (70.0, -2.0),
        (89.0, 2.0),
    ] {
        b.line(&[(-14.0, y - tilt), (14.0, y + tilt)], 2.0, dim);
    }
    b.mark(
        &[(-12.0, 78.0), (-12.0, 85.0), (13.0, 85.0), (13.0, 78.0)],
        hex(0x50304c),
    );
    b.dot((-4.0, 81.6), 2.6, 2.8, GOLD);
    b.dot((6.0, 81.6), 2.6, 2.8, GOLD);
    b.limb((16.0, 54.0), (27.0, 62.0), 5.0, 5.0, cloth);
    b.limb((27.0, 62.0), (18.0, 72.0), 5.0, 4.6, cloth);
    b.line(&[(24.0, 73.0), (4.0, 72.0)], 3.0, RED);
    b.dot((3.0, 71.0), 6.0, 4.0, CREAM);
    b.tube(
        &[(-14.0, 52.0), (-26.0, 34.0), (-22.0, 18.0), (-30.0, 6.0)],
        5.0,
        4.0,
        cloth,
    );
}

/// The cat, in a nightcap that it did not agree to.
pub fn cat(b: &mut Brush) {
    plinth(b, 48.0, 32.0, LAPIS);
    let black = hex(0x3c3478);
    b.coat(
        &[
            (-17.0, 32.0),
            (-20.0, 48.0),
            (-9.0, 68.0),
            (6.0, 70.0),
            (12.0, 50.0),
            (13.0, 32.0),
        ],
        black,
    );
    b.tube(
        &[(-16.0, 36.0), (-28.0, 40.0), (-26.0, 54.0)],
        5.0,
        4.0,
        black,
    );
    b.coat(
        &[
            (-8.0, 66.0),
            (-9.0, 80.0),
            (4.0, 85.0),
            (14.0, 80.0),
            (17.0, 72.0),
            (8.0, 66.0),
        ],
        black,
    );
    b.block(&[(-8.0, 78.0), (-8.0, 96.0), (1.0, 83.0)], black);
    b.coat(
        &[
            (0.0, 82.0),
            (4.0, 92.0),
            (-4.0, 104.0),
            (18.0, 98.0),
            (14.0, 80.0),
        ],
        RED,
    );
    b.dot((-4.0, 104.0), 4.0, 4.0, CREAM);
    b.line(&[(3.0, 77.0), (11.0, 76.0)], 2.6, GOLD);
    b.line(&[(-8.0, 64.0), (8.0, 66.0)], 5.0, GOLD);
}

pub fn jars(b: &mut Brush) {
    plinth(b, 92.0, 28.0, SAND);
    for (k, paint) in [TEAL, hex(0xe87840), BLUE].into_iter().enumerate() {
        let x = -28.0 + 28.0 * k as f32;
        b.coat(
            &[
                (x - 8.0, 28.0),
                (x - 12.0, 48.0),
                (x - 8.0, 60.0),
                (x + 8.0, 60.0),
                (x + 12.0, 48.0),
                (x + 8.0, 28.0),
            ],
            paint,
        );
        b.line(&[(x - 11.0, 46.0), (x + 11.0, 46.0)], 3.0, GOLD);
        b.ball((x, 66.0), 8.0, 8.0, hex(0xf0d0a0));
        b.dot((x - 3.0, 67.0), 1.4, 1.6, DARK);
        b.dot((x + 3.0, 67.0), 1.4, 1.6, DARK);
        match k {
            0 => b.block(&[(x + 6.0, 67.0), (x + 16.0, 64.0), (x + 6.0, 62.0)], GOLD),
            1 => b.block(
                &[
                    (x - 8.0, 70.0),
                    (x - 7.0, 82.0),
                    (x, 74.0),
                    (x + 7.0, 82.0),
                    (x + 8.0, 70.0),
                ],
                hex(0x6c3c30),
            ),
            // Somebody has put the biscuits in this one.
            _ => b.block(
                &[
                    (x - 9.0, 72.0),
                    (x - 6.0, 78.0),
                    (x + 6.0, 78.0),
                    (x + 9.0, 72.0),
                ],
                RED,
            ),
        }
    }
    glass(b, 88.0, 28.0, 90.0);
}

/// The sphinx, whose nose is held on with a plaster.
pub fn sphinx(b: &mut Brush) {
    plinth(b, 112.0, 16.0, hex(0xb06838));
    b.coat(
        &[
            (-50.0, 16.0),
            (-52.0, 40.0),
            (-34.0, 54.0),
            (-4.0, 48.0),
            (14.0, 40.0),
            (18.0, 16.0),
        ],
        SAND,
    );
    b.block(
        &[(6.0, 16.0), (6.0, 27.0), (50.0, 27.0), (52.0, 16.0)],
        SAND,
    );
    b.coat(
        &[
            (-6.0, 34.0),
            (-4.0, 74.0),
            (10.0, 88.0),
            (28.0, 78.0),
            (30.0, 40.0),
            (20.0, 34.0),
        ],
        LAPIS,
    );
    for y in [46.0, 56.0, 66.0] {
        b.line(&[(-5.0, y), (4.0, y - 2.0)], 3.0, GOLD);
    }
    b.coat(
        &[
            (6.0, 48.0),
            (6.0, 74.0),
            (18.0, 82.0),
            (30.0, 74.0),
            (32.0, 54.0),
            (20.0, 42.0),
        ],
        hex(0xe8a060),
    );
    b.dot((15.0, 66.0), 3.0, 2.4, CREAM);
    b.dot((26.0, 66.0), 3.0, 2.4, CREAM);
    b.dot((16.0, 66.0), 1.4, 1.8, DARK);
    b.dot((27.0, 66.0), 1.4, 1.8, DARK);
    b.within((21.0, 58.0), 0.6, (1.0, 1.0), |b| {
        b.block(
            &[(-7.0, -2.6), (-7.0, 2.6), (7.0, 2.6), (7.0, -2.6)],
            hex(0xffc8a8),
        );
    });
    b.line(&[(14.0, 50.0), (24.0, 50.0)], 2.0, DARK);
}

pub fn pyramids(b: &mut Brush) {
    frame(b, 108.0, 54.0, hex(0xd8582c), |b| {
        b.dot((26.0, 8.0), 13.0, 13.0, hex(0xffd860));
        for (x, high) in [(-28.0, 40.0), (12.0, 28.0), (40.0, 18.0)] {
            b.mark(
                &[
                    (x - high * 0.8, -20.0),
                    (x, high - 20.0),
                    (x + high * 0.2, -20.0),
                ],
                SAND,
            );
            b.mark(
                &[
                    (x, high - 20.0),
                    (x + high * 0.8, -20.0),
                    (x + high * 0.2, -20.0),
                ],
                hex(0x984028),
            );
        }
        b.mark(
            &[(-54.0, -27.0), (-54.0, -18.0), (54.0, -20.0), (54.0, -27.0)],
            hex(0xf0c060),
        );
    });
}

/// A frieze that tells a long story about a goose.
pub fn frieze(b: &mut Brush) {
    b.block(
        &[(-84.0, -22.0), (-84.0, 22.0), (84.0, 22.0), (84.0, -22.0)],
        hex(0xd89848),
    );
    let red = hex(0x8c2838);
    for (k, x) in [-64.0, -28.0].into_iter().enumerate() {
        // People who walk sideways, away.
        b.dot((x, 11.0), 4.0, 4.4, red);
        b.line(&[(x, 7.0), (x, -6.0)], 6.0, red);
        b.line(&[(x, -6.0), (x - 6.0, -17.0)], 3.0, red);
        b.line(&[(x, -6.0), (x + 7.0, -17.0)], 3.0, red);
        b.line(
            &[
                (x - 12.0, 9.0 - 6.0 * k as f32),
                (x - 6.0, 4.0),
                (x, 4.0),
                (x + 8.0, 4.0),
                (x + 12.0, 10.0),
            ],
            2.6,
            red,
        );
    }
    let white = hex(0xfff0d8);
    b.patch(
        &[
            (2.0, -2.0),
            (16.0, 6.0),
            (30.0, -2.0),
            (22.0, -11.0),
            (8.0, -10.0),
        ],
        white,
    );
    b.line(&[(6.0, -2.0), (-2.0, 8.0), (-9.0, 7.0)], 4.0, white);
    b.line(&[(14.0, -10.0), (14.0, -17.0)], 2.0, red);
    b.line(&[(20.0, -10.0), (20.0, -17.0)], 2.0, red);
    b.patch(
        &[(44.0, 0.0), (58.0, 9.0), (72.0, 0.0), (58.0, -8.0)],
        white,
    );
    b.dot((58.0, 0.0), 5.0, 6.0, LAPIS);
    b.line(&[(52.0, -8.0), (50.0, -16.0)], 2.6, LAPIS);
}

pub fn papyrus(b: &mut Brush) {
    b.coat(
        &[
            (-18.0, 0.0),
            (-22.0, 24.0),
            (-14.0, 38.0),
            (14.0, 38.0),
            (22.0, 24.0),
            (18.0, 0.0),
        ],
        TEAL,
    );
    b.line(&[(-21.0, 24.0), (21.0, 24.0)], 4.0, GOLD);
    for (x, y) in [(-26.0, 84.0), (-8.0, 98.0), (12.0, 94.0), (28.0, 80.0)] {
        b.line(&[(x * 0.3, 36.0), (x, y)], 3.0, LEAF);
        for k in 0..5 {
            let turn = 0.5 + 0.54 * k as f32;
            b.line(
                &[(x, y), (x + 13.0 * turn.cos(), y + 13.0 * turn.sin())],
                2.6,
                LEAF,
            );
        }
    }
}
