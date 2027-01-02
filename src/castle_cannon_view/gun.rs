//! The cannon, its cart, and pumpkins of three kinds.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{BARK, CREAM, GOLD, LEAF, ORANGE, PINK, RED, RUST, TEAL, WHITE};
use super::paper::{card, cut, disc, turned};
use crate::castle_cannon::Pumpkin;
use crate::shared::ink::{Ink, fade, hex, mix};

pub fn colour(kind: Pumpkin) -> Color {
    match kind {
        Pumpkin::Plain => ORANGE,
        Pumpkin::Bouncing => PINK,
        Pumpkin::Splitting => TEAL,
    }
}

pub fn pumpkin(ink: &mut Ink, at: Vec2, size: f32, angle: f32, kind: Pumpkin) {
    let skin = colour(kind);
    let dark = mix(skin, BARK, 0.3);
    let spot = |x: f32, y: f32| turned(at, angle, vec2(x, y) * size);
    // An oval that turns with the rest of it.
    let oval = |x: f32, wide: f32, high: f32| -> Vec<Vec2> {
        let count = ((wide.max(high) * size).sqrt() * 5.0).clamp(10.0, 80.0) as usize;
        (0..count)
            .map(|k| {
                let way = Vec2::from_angle(k as f32 / count as f32 * TAU);
                spot(x + way.x * wide, way.y * high)
            })
            .collect()
    };
    cut(
        ink,
        &[
            spot(-0.14, -0.7),
            spot(-0.05, -1.35),
            spot(0.25, -1.3),
            spot(0.16, -0.7),
        ],
        LEAF,
    );
    cut(ink, &oval(0.0, 1.08, 0.95), dark);
    for (x, wide) in [(-0.5, 0.42), (0.5, 0.42), (0.0, 0.5)] {
        ink.convex(
            &oval(x, wide, 0.8),
            mix(skin, WHITE, if x == 0.0 { 0.18 } else { 0.0 }),
        );
    }
    match kind {
        Pumpkin::Plain => {}
        // A coil round a bouncing one, and a seam where a splitting one comes apart.
        Pumpkin::Bouncing => {
            let coil: Vec<Vec2> = (0..9)
                .map(|k| {
                    spot(
                        -0.9 + 0.225 * k as f32,
                        if k % 2 == 0 { -0.18 } else { 0.22 },
                    )
                })
                .collect();
            ink.stroke(&coil, size * 0.16, WHITE, false);
        }
        Pumpkin::Splitting => {
            for x in [-0.36, 0.36] {
                ink.line(spot(x, -0.8), spot(x, 0.8), size * 0.13, GOLD);
            }
        }
    }
}

/// A face for a pumpkin big enough to have one.
pub fn face(ink: &mut Ink, at: Vec2, size: f32) {
    for side in [-1.0, 1.0] {
        let eye = at + vec2(0.38 * side, -0.16) * size;
        ink.convex(
            &[
                eye + vec2(-0.16, 0.14) * size,
                eye + vec2(0.0, -0.2) * size,
                eye + vec2(0.16, 0.14) * size,
            ],
            BARK,
        );
    }
    let smile: Vec<Vec2> = (0..=10)
        .map(|k| {
            let angle = PI * (0.12 + 0.076 * k as f32);
            at + Vec2::from_angle(angle) * vec2(0.6, 0.46) * size
        })
        .collect();
    ink.stroke(&smile, size * 0.12, BARK, false);
}

/// The cannon, with its barrel turned up by `angle` degrees. `kick` is 1 as it fires.
pub fn cannon(ink: &mut Ink, hinge: Vec2, angle: f32, kick: f32, size: f32) {
    let turn = -angle.to_radians();
    let axle = hinge + vec2(-6.0, 14.0) * size;
    let hinge = hinge - Vec2::from_angle(turn) * 12.0 * kick * size;
    let spot = |x: f32, y: f32| turned(hinge, turn, vec2(x, y) * size);

    let iron = hex(0x4a4458);
    // The breech, the barrel and the rim of its mouth.
    disc(
        ink,
        spot(-20.0, 0.0),
        Vec2::splat(19.0 * size),
        mix(iron, BARK, 0.3),
    );
    ink.circle(spot(-41.0, 0.0), 6.0 * size, iron);
    cut(
        ink,
        &[
            spot(-22.0, -19.0),
            spot(50.0, -14.0),
            spot(50.0, 14.0),
            spot(-22.0, 19.0),
        ],
        iron,
    );
    ink.convex(
        &[
            spot(-20.0, -14.0),
            spot(48.0, -10.0),
            spot(48.0, -5.0),
            spot(-20.0, -7.0),
        ],
        fade(WHITE, 0.25),
    );
    for x in [-6.0, 22.0] {
        ink.line(spot(x, -18.0), spot(x, 18.0), 5.0 * size, GOLD);
    }
    cut(
        ink,
        &[
            spot(46.0, -19.0),
            spot(58.0, -19.0),
            spot(58.0, 19.0),
            spot(46.0, 19.0),
        ],
        mix(iron, WHITE, 0.15),
    );

    // The carriage and its wheel stay put.
    cut(
        ink,
        &[
            axle + vec2(-52.0, 18.0) * size,
            axle + vec2(-6.0, -20.0) * size,
            axle + vec2(16.0, -16.0) * size,
            axle + vec2(12.0, 6.0) * size,
            axle + vec2(-46.0, 22.0) * size,
        ],
        RED,
    );
    wheel(ink, axle, 24.0 * size, 0.0);
}

pub fn wheel(ink: &mut Ink, at: Vec2, radius: f32, turn: f32) {
    disc(ink, at, Vec2::splat(radius), hex(0x8a5a34));
    ink.circle(at, radius * 0.76, CREAM);
    for k in 0..8 {
        let spoke = Vec2::from_angle(TAU * k as f32 / 8.0 + turn) * radius * 0.84;
        ink.line(at, at + spoke, radius * 0.13, hex(0x8a5a34));
    }
    ink.circle(at, radius * 0.24, RUST);
}

/// A cart heaped with whatever is left on it.
pub fn cart(ink: &mut Ink, at: Vec2, size: f32, load: &[Pumpkin], turn: f32) {
    for (k, &kind) in load.iter().enumerate().rev() {
        let (row, along) = match k {
            0..4 => (0, k),
            4..7 => (1, k - 4),
            _ => (2, k - 7),
        };
        let x = (along as f32 - 1.5 + 0.5 * row as f32) * 17.0;
        let spot = at + vec2(x, -30.0 - 13.0 * row as f32) * size;
        pumpkin(ink, spot, 9.5 * size, 0.0, kind);
    }
    cut(
        ink,
        &[
            at + vec2(-42.0, -30.0) * size,
            at + vec2(42.0, -30.0) * size,
            at + vec2(34.0, -8.0) * size,
            at + vec2(-34.0, -8.0) * size,
        ],
        hex(0xb5743c),
    );
    ink.line(
        at + vec2(-38.0, -20.0) * size,
        at + vec2(38.0, -20.0) * size,
        2.4 * size,
        fade(BARK, 0.35),
    );
    wheel(ink, at + vec2(-18.0, -8.0) * size, 11.0 * size, turn);
    wheel(ink, at + vec2(18.0, -8.0) * size, 11.0 * size, turn);
}

/// A star of paper where the cannon has just fired.
pub fn bang(ink: &mut Ink, at: Vec2, size: f32) {
    for (scale, colour) in [(1.0, RED), (0.72, GOLD), (0.42, WHITE)] {
        for k in 0..5 {
            let angle = TAU * k as f32 / 5.0 + 0.3;
            let way = Vec2::from_angle(angle);
            let side = way.perp() * size * scale * 0.34;
            ink.convex(
                &[
                    at + side,
                    at + way * size * scale,
                    at - side,
                    at - way * size * scale * 0.5,
                ],
                colour,
            );
        }
    }
}

pub fn pole(ink: &mut Ink, from: Vec2, to: Vec2) {
    let half = (to - from).perp().normalize_or_zero() * 3.0;
    let middle = (from + to) / 2.0;
    let along = (to - from) / 2.0;
    card(ink, middle, vec2(half.length(), along.length()), 0.0, CREAM);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ink::Print;

    #[test]
    fn a_pumpkin_keeps_its_shape_as_it_turns() {
        // How wide and how high it is, give or take a shadow that falls the same way always.
        let size = |angle: f32| {
            let print = Print::new(1.5, |ink| {
                pumpkin(ink, Vec2::ZERO, 100.0, angle, Pumpkin::Plain);
            });
            let (low, high) = print.bounds();
            high - low
        };
        let upright = size(0.0);
        let over = size(PI);
        let aside = size(PI / 2.0);
        assert!(upright.distance(over) < 3.0, "{upright}, {over}");
        assert!(
            (upright - vec2(aside.y, aside.x)).length() < 3.0,
            "{upright}, {aside}"
        );
    }

    #[test]
    fn the_wheel_stays_on_the_ground_as_the_cannon_fires() {
        // With the barrel this low, the wheel is the lowest part of it.
        let foot = |kick: f32| {
            let print = Print::new(1.5, |ink| cannon(ink, Vec2::ZERO, 20.0, kick, 1.0));
            print.bounds().1.y
        };
        assert_eq!(foot(1.0), foot(0.0));
    }
}
