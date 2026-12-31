//! The train shed. Nothing has left it on time, or at all.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, bar, frame};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{fade, hex, mix};

const IRON: Color = hex(0x584c80);

fn wheel_at(b: &mut Brush, at: P, size: f32, paint: Color) {
    b.ball(at, size, size, paint);
    b.dot(at, size * 0.68, size * 0.68, mix(paint, DARK, 0.6));
    for turn in [0.3_f32, 1.35, 2.4] {
        let (x, y) = (turn.cos() * size * 0.7, turn.sin() * size * 0.7);
        b.line(&[(at.0 - x, at.1 - y), (at.0 + x, at.1 + y)], 2.2, paint);
    }
    b.dot(at, size * 0.24, size * 0.24, GOLD);
}

fn rails(b: &mut Brush, half: f32) {
    bar(b, -half, 0.0, half, 3.0, hex(0xb0a4c8));
}

/// The 9.15, which is asleep.
pub fn engine(b: &mut Brush) {
    let green = hex(0x1c9c5c);
    rails(b, 72.0);
    b.coat(
        &[
            (30.0, 96.0),
            (38.0, 108.0),
            (58.0, 108.0),
            (60.0, 96.0),
            (44.0, 90.0),
        ],
        fade(CREAM, 0.6),
    );
    b.block(
        &[(38.0, 60.0), (35.0, 88.0), (55.0, 88.0), (52.0, 60.0)],
        IRON,
    );
    bar(b, -24.0, 28.0, 62.0, 64.0, green);
    for x in [-6.0, 14.0] {
        bar(b, x - 2.0, 28.0, x + 2.0, 64.0, GOLD);
    }
    b.ball((14.0, 68.0), 9.0, 9.0, GOLD);
    b.ball((62.0, 46.0), 9.0, 18.0, IRON);
    b.dot((65.0, 52.0), 4.0, 2.0, CREAM);
    bar(b, -62.0, 24.0, -22.0, 84.0, green);
    b.mark(
        &[(-54.0, 54.0), (-54.0, 76.0), (-32.0, 76.0), (-32.0, 54.0)],
        hex(0xffe08a),
    );
    bar(b, -68.0, 82.0, -16.0, 89.0, RED);
    bar(b, -66.0, 20.0, 66.0, 29.0, RED);
    b.block(&[(62.0, 20.0), (82.0, 3.0), (60.0, 3.0)], GOLD);
    for (x, size) in [(-44.0, 17.0), (-6.0, 17.0), (26.0, 11.0), (50.0, 11.0)] {
        wheel_at(b, (x, size + 3.0), size, RED);
    }
    bar(b, -44.0, 18.0, -4.0, 22.0, CREAM);
}

/// Second class, and the quiet one.
pub fn carriage(b: &mut Brush) {
    rails(b, 60.0);
    bar(b, -56.0, 18.0, 56.0, 72.0, PLUM);
    b.block(
        &[(-60.0, 70.0), (-50.0, 82.0), (50.0, 82.0), (60.0, 70.0)],
        CREAM,
    );
    bar(b, -58.0, 32.0, 58.0, 37.0, GOLD);
    for (k, x) in [-38.0, -13.0, 13.0, 38.0].into_iter().enumerate() {
        b.mark(
            &[
                (x - 9.0, 42.0),
                (x - 9.0, 64.0),
                (x + 9.0, 64.0),
                (x + 9.0, 42.0),
            ],
            hex(0xffe08a),
        );
        if k == 2 {
            // A passenger, since 1958.
            b.dot((x, 50.0), 6.0, 6.0, hex(0xf0e4d8));
            b.mark(
                &[
                    (x - 7.0, 54.0),
                    (x - 4.0, 63.0),
                    (x + 4.0, 63.0),
                    (x + 7.0, 54.0),
                ],
                DARK,
            );
        }
    }
    for x in [-36.0, 36.0] {
        wheel_at(b, (x, 13.0), 10.0, IRON);
    }
}

pub fn signal(b: &mut Brush) {
    bar(b, -9.0, 0.0, 9.0, 6.0, IRON);
    bar(b, -3.0, 5.0, 3.0, 102.0, CREAM);
    for y in [18.0, 40.0] {
        bar(b, -3.0, y, 3.0, y + 10.0, IRON);
    }
    b.within((0.0, 88.0), -0.35, (1.0, 1.0), |b| {
        bar(b, -8.0, -5.0, 34.0, 7.0, RED);
        b.mark(
            &[(20.0, -5.0), (20.0, 7.0), (26.0, 7.0), (26.0, -5.0)],
            CREAM,
        );
    });
    b.ball((-8.0, 84.0), 6.0, 6.0, LEAF);
    b.block(&[(-5.0, 102.0), (0.0, 110.0), (5.0, 102.0)], RED);
}

/// Everybody's, and nobody's.
pub fn luggage(b: &mut Brush) {
    for (left, low, right, high, paint) in [
        (-32.0, 0.0, 30.0, 26.0, WOOD),
        (-24.0, 26.0, 26.0, 46.0, TEAL),
        (-18.0, 46.0, 14.0, 62.0, RED),
    ] {
        bar(b, left, low, right, high, paint);
        for x in [left + 9.0, right - 12.0] {
            b.mark(
                &[(x, low), (x, high), (x + 4.0, high), (x + 4.0, low)],
                GOLD,
            );
        }
        let middle = (left + right) / 2.0;
        b.line(
            &[
                (middle - 6.0, high - 5.0),
                (middle, high - 9.0),
                (middle + 6.0, high - 5.0),
            ],
            2.4,
            DARK,
        );
    }
    b.coat(
        &[(-12.0, 62.0), (-9.0, 72.0), (5.0, 72.0), (8.0, 62.0)],
        PLUM,
    );
    bar(b, -17.0, 61.0, 13.0, 64.0, PLUM);
}

/// Water for the engine, with a tap for ducks.
pub fn tank(b: &mut Brush) {
    for x in [-20.0, 20.0] {
        b.block(
            &[
                (x * 1.2 - 3.0, 0.0),
                (x - 3.0, 52.0),
                (x + 3.0, 52.0),
                (x * 1.2 + 3.0, 0.0),
            ],
            IRON,
        );
    }
    b.line(&[(-23.0, 6.0), (20.0, 48.0)], 2.6, IRON);
    b.line(&[(23.0, 6.0), (-20.0, 48.0)], 2.6, IRON);
    bar(b, -30.0, 50.0, 30.0, 92.0, BLUE);
    for y in [58.0, 82.0] {
        bar(b, -32.0, y, 32.0, y + 4.0, GOLD);
    }
    b.block(&[(-33.0, 91.0), (0.0, 106.0), (33.0, 91.0)], RED);
    b.tube(&[(28.0, 60.0), (40.0, 58.0), (42.0, 34.0)], 6.0, 6.0, IRON);
    b.mark(
        &[(39.0, 20.0), (42.0, 28.0), (45.0, 20.0), (42.0, 16.0)],
        hex(0x80d0ff),
    );
}

/// Every station there is, and one that there is not.
pub fn lines(b: &mut Brush) {
    frame(b, 96.0, 54.0, CREAM, |b| {
        b.line(
            &[(-40.0, -14.0), (-20.0, -14.0), (0.0, 10.0), (40.0, 10.0)],
            4.0,
            RED,
        );
        b.line(
            &[(-40.0, 14.0), (-14.0, 14.0), (10.0, -14.0), (40.0, -14.0)],
            4.0,
            BLUE,
        );
        b.line(&[(-28.0, -22.0), (-28.0, 20.0)], 4.0, LEAF);
        for (x, y) in [
            (-28.0, -14.0),
            (-28.0, 14.0),
            (-6.0, 4.0),
            (24.0, 10.0),
            (24.0, -14.0),
        ] {
            b.dot((x, y), 4.4, 4.4, DARK);
            b.dot((x, y), 2.4, 2.4, CREAM);
        }
    });
}

/// A wheel that came off something. They are still looking for the rest.
pub fn wheel(b: &mut Brush) {
    wheel_at(b, (0.0, 0.0), 32.0, RED);
}
