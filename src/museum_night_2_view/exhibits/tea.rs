//! The tea room, which closed at five. The cake did not hear.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, bar, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{hex, mix};

const PINK: Color = hex(0xff88b4);
const CHINA: Color = hex(0xf4f0ff);

fn cup(b: &mut Brush, at: P, size: f32, paint: Color) {
    b.within(at, 0.0, (size, size), |b| {
        b.line(&[(9.0, 11.0), (16.0, 9.0), (8.0, 3.0)], 2.4, paint);
        b.block(
            &[(-6.0, 0.0), (-11.0, 14.0), (11.0, 14.0), (6.0, 0.0)],
            paint,
        );
        b.block(
            &[(-14.0, -2.0), (-14.0, 1.0), (14.0, 1.0), (14.0, -2.0)],
            paint,
        );
    });
}

/// A pot for forty, with a face that has seen all forty.
pub fn teapot(b: &mut Brush) {
    plinth(b, 64.0, 24.0, TEAL);
    b.line(
        &[(-26.0, 58.0), (-46.0, 60.0), (-44.0, 38.0), (-26.0, 36.0)],
        6.0,
        BLUE,
    );
    b.coat(
        &[
            (22.0, 36.0),
            (40.0, 48.0),
            (44.0, 68.0),
            (54.0, 70.0),
            (52.0, 46.0),
            (28.0, 28.0),
        ],
        BLUE,
    );
    b.ball((0.0, 49.0), 32.0, 26.0, BLUE);
    b.block(
        &[(-20.0, 70.0), (-12.0, 80.0), (12.0, 80.0), (20.0, 70.0)],
        mix(BLUE, CREAM, 0.3),
    );
    b.ball((0.0, 85.0), 5.0, 5.0, GOLD);
    b.line(&[(-14.0, 53.0), (-9.0, 50.0), (-4.0, 53.0)], 2.2, DARK);
    b.line(&[(6.0, 53.0), (11.0, 50.0), (16.0, 53.0)], 2.2, DARK);
    b.dot((1.0, 42.0), 3.0, 3.6, DARK);
    b.dot((-16.0, 44.0), 4.0, 3.0, PINK);
    b.dot((17.0, 44.0), 4.0, 3.0, PINK);
}

/// Laid for two. Only one of them is coming.
pub fn table(b: &mut Brush) {
    bar(b, -4.0, 0.0, 4.0, 30.0, WOOD);
    b.block(&[(-18.0, 0.0), (-6.0, 7.0), (6.0, 7.0), (18.0, 0.0)], WOOD);
    b.block(
        &[
            (-46.0, 40.0),
            (-48.0, 20.0),
            (-32.0, 28.0),
            (-16.0, 18.0),
            (0.0, 28.0),
            (16.0, 18.0),
            (32.0, 28.0),
            (48.0, 20.0),
            (46.0, 40.0),
        ],
        CHINA,
    );
    for x in [-32.0, 0.0, 32.0] {
        b.mark(
            &[(x - 6.0, 32.0), (x, 38.0), (x + 6.0, 32.0), (x, 27.0)],
            RED,
        );
    }
    cup(b, (-30.0, 42.0), 0.8, PINK);
    cup(b, (32.0, 42.0), 0.8, TEAL);
    // Three plates of cakes, one over the other.
    bar(b, -1.5, 40.0, 1.5, 84.0, GOLD);
    for (y, half) in [(44.0, 17.0), (60.0, 12.0), (75.0, 8.0)] {
        bar(b, -half, y, half, y + 3.0, CHINA);
        for (k, x) in [-0.6, 0.0, 0.6].into_iter().enumerate() {
            b.ball((x * half, y + 7.0), 4.0, 4.4, [PINK, GOLD, LEAF][k]);
        }
    }
}

pub fn dresser(b: &mut Brush) {
    bar(b, -44.0, 0.0, 44.0, 36.0, WOOD);
    bar(b, -40.0, 36.0, 40.0, 98.0, mix(WOOD, DARK, 0.35));
    bar(b, -47.0, 34.0, 47.0, 40.0, GOLD);
    for x in [-22.0, 22.0] {
        b.mark(
            &[
                (x - 17.0, 5.0),
                (x - 17.0, 29.0),
                (x + 17.0, 29.0),
                (x + 17.0, 5.0),
            ],
            mix(WOOD, DARK, 0.3),
        );
        b.dot((x, 17.0), 2.6, 2.6, GOLD);
    }
    for (row, y) in [53.0, 81.0].into_iter().enumerate() {
        for k in 0..3 {
            let x = -26.0 + 26.0 * k as f32;
            let paint = [BLUE, PINK, TEAL][(k + row) % 3];
            b.ball((x, y), 11.0, 11.0, CHINA);
            b.dot((x, y), 6.4, 6.4, paint);
        }
        bar(b, -40.0, y - 14.0, 40.0, y - 11.0, WOOD);
    }
    bar(b, -45.0, 95.0, 45.0, 101.0, WOOD);
}

/// The oldest thing in the museum that is still on the menu.
pub fn cake(b: &mut Brush) {
    plinth(b, 60.0, 30.0, PLUM);
    for (low, half, paint) in [(32.0, 22.0, PINK), (47.0, 16.0, CHINA), (60.0, 10.0, PINK)] {
        bar(b, -half, low, half, low + 14.0, paint);
        for k in 0..3 {
            let x = half * (-0.62 + 0.62 * k as f32);
            b.mark(
                &[(x - 4.0, low + 14.0), (x, low + 6.0), (x + 4.0, low + 14.0)],
                hex(0x8c3c58),
            );
        }
    }
    b.ball((0.0, 78.0), 4.4, 4.4, RED);
    glass(b, 54.0, 30.0, 90.0);
}

/// All the washing-up, in one go.
pub fn tower(b: &mut Brush) {
    let paints = [TEAL, PINK, GOLD, BLUE, CHINA];
    for (k, x) in [0.0, 3.0, -2.0, 4.0, 1.0].into_iter().enumerate() {
        cup(b, (x, 3.0 + 18.0 * k as f32), 1.2, paints[k]);
    }
    b.line(&[(4.0, 94.0), (16.0, 106.0)], 2.6, GOLD);
}

/// What there is today.
pub fn menu(b: &mut Brush) {
    bar(b, -34.0, -32.0, 34.0, 32.0, WOOD);
    b.mark(
        &[(-29.0, -27.0), (-29.0, 27.0), (29.0, 27.0), (29.0, -27.0)],
        hex(0x203c40),
    );
    b.line(&[(-14.0, 19.0), (14.0, 19.0)], 4.0, CREAM);
    for (y, long, paint) in [(8.0, 24.0, PINK), (-2.0, 17.0, CREAM), (-12.0, 28.0, CREAM)] {
        b.line(&[(-22.0, y), (-22.0 + long, y)], 2.6, paint);
        b.dot((20.0, y), 2.6, 2.6, GOLD);
    }
}

pub fn bunting(b: &mut Brush) {
    b.line(
        &[
            (-68.0, 14.0),
            (-34.0, 5.0),
            (0.0, 2.0),
            (34.0, 5.0),
            (68.0, 14.0),
        ],
        2.4,
        CREAM,
    );
    for (k, paint) in [PINK, TEAL, GOLD, BLUE, RED, LEAF].into_iter().enumerate() {
        let x = -55.0 + 22.0 * k as f32;
        let y = 2.0 + 0.0028 * x * x;
        b.block(&[(x - 9.0, y), (x, y - 20.0), (x + 9.0, y)], paint);
    }
}
