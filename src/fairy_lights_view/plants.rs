//! Leaves, grass and flowers as a mouse sees them, from underneath.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{GILT, GOLD, Hue, LEAF, LINEN, MOSS, Nest, SOOT};
use crate::shared::ink::{fade, mix};
use crate::shared::model::{Pen, curve, limb};

/// The upper half of an oval, from right to left.
pub fn dome(at: Vec2, radii: Vec2) -> Vec<Vec2> {
    const PIECES: usize = 14;
    (0..=PIECES)
        .map(|k| {
            let turn = std::f32::consts::PI * k as f32 / PIECES as f32;
            at + Vec2::from_angle(turn) * radii
        })
        .collect()
}

/// A leaf with one half in the light.
pub fn leaf(pen: &mut Pen, hue: &Hue, root: Vec2, tip: Vec2, wide: f32, colour: Color) {
    let along = tip - root;
    let side = along.normalize_or_zero().perp() * wide;
    let tones = pen.lamp.tones(hue.of(colour));
    for (way, paint) in [
        (1.0, mix(tones.base, tones.light, 0.6)),
        (-1.0, mix(tones.base, tones.shade, 0.75)),
    ] {
        let edge = [
            (0.0, 0.0),
            (0.06, 0.4),
            (0.14, 0.7),
            (0.24, 0.92),
            (0.36, 1.0),
            (0.5, 0.95),
            (0.64, 0.78),
            (0.78, 0.53),
            (0.9, 0.25),
            (1.0, 0.0),
        ]
        .map(|(t, out)| root + along * t + side * out * way);
        pen.flat(&edge, paint);
    }
    let vein = mix(tones.shade, tones.deep, 0.4);
    pen.ribbon(&[root, tip], |t| wide * 0.09 * (1.0 - t) + 1.0, vein);
    for t in [0.2, 0.4, 0.6] {
        let from = root + along * t;
        for way in [1.0, -1.0] {
            let out = from + along * 0.13 + side * (0.72 - 0.35 * t) * way;
            pen.ribbon(&[from, out], |t| 2.4 - 1.4 * t, vein);
        }
    }
}

/// A blade of grass, or a stalk that bends under its own weight.
pub fn blade(pen: &mut Pen, hue: &Hue, [from, by, to]: [Vec2; 3], wide: f32, colour: Color) {
    let spine = curve(from, by, to, 10);
    pen.rope(&spine, |t| wide * (1.0 - t * t) + 0.8, hue.of(colour));
}

pub fn stalk(pen: &mut Pen, hue: &Hue, [from, by, to]: [Vec2; 3], wide: f32, colour: Color) {
    let spine = curve(from, by, to, 10);
    pen.rope(&spine, |t| wide * (1.0 - 0.4 * t), hue.of(colour));
}

/// A fern, with its leaves in pairs.
pub fn fern(pen: &mut Pen, hue: &Hue, [from, by, to]: [Vec2; 3], wide: f32, colour: Color) {
    const PAIRS: usize = 10;
    let spine = curve(from, by, to, PAIRS + 2);
    let tones = pen.lamp.tones(hue.of(colour));
    for k in 1..=PAIRS {
        let at = spine[k];
        let along = (spine[k + 1] - at).normalize_or_zero();
        let share = k as f32 / PAIRS as f32;
        let long = wide * (share * 3.0).min(1.0) * (1.26 - share);
        for (way, paint) in [(1.0, tones.light), (-1.0, tones.shade)] {
            let out = (along.perp() * way + along * 0.45) * long;
            let thick = along * long * 0.17;
            pen.flat(
                &[
                    at - thick * 0.4,
                    at + out * 0.45 - thick,
                    at + out,
                    at + out * 0.5 + thick,
                ],
                mix(tones.base, paint, 0.7),
            );
        }
    }
    pen.ribbon(&spine, |t| 7.0 - 5.0 * t, tones.shade);
}

/// A flower with its face to us.
pub fn flower(pen: &mut Pen, hue: &Hue, at: Vec2, size: f32, petals: usize, colour: Color) {
    let tones = pen.lamp.tones(hue.of(colour));
    for k in 0..petals {
        let turn = std::f32::consts::TAU * (k as f32 + 0.3) / petals as f32;
        let way = Vec2::from_angle(turn);
        let side = way.perp() * size * 2.1 / petals as f32;
        let facing = 0.5 + 0.5 * way.dot(vec2(-0.6, 0.8));
        for (side, paint) in [
            (side, mix(tones.base, tones.light, facing)),
            (-side, mix(tones.shade, tones.base, facing)),
        ] {
            pen.flat(
                &[
                    at + way * size * 0.2,
                    at + way * size * 0.66 + side,
                    at + way * size * 0.94 + side * 0.6,
                    at + way * size,
                ],
                paint,
            );
        }
    }
    pen.bold(&pen.oval(at, Vec2::splat(size * 0.3)), hue.of(GILT));
}

/// A stalk hung with bells, each smaller than the last.
pub fn bells(pen: &mut Pen, hue: &Hue, spine: [Vec2; 3], size: f32, colour: Color) {
    let curved = curve(spine[0], spine[1], spine[2], 12);
    pen.rope(&curved, |t| 11.0 - 7.0 * t, hue.of(LEAF));
    // From the tip down, so that each bell hangs over the one below.
    for k in (4..=12).rev().step_by(2) {
        let shrink = 1.0 - 0.07 * (k - 4) as f32;
        let root = curved[k] + vec2(10.0, -22.0 * shrink);
        pen.line(&[curved[k].into(), root.into()], 4.0, hue.of(LEAF));
        pen.within(root, 0.12, Vec2::splat(size * shrink), |pen| {
            pen.dot(
                vec2(0.0, -40.0),
                vec2(20.0, 5.0),
                hue.of(mix(colour, SOOT, 0.55)),
            );
            pen.bold(
                &[
                    vec2(-7.0, 2.0),
                    vec2(7.0, 2.0),
                    vec2(14.0, -8.0),
                    vec2(16.0, -24.0),
                    vec2(24.0, -42.0),
                    vec2(8.0, -38.0),
                    vec2(-8.0, -38.0),
                    vec2(-24.0, -42.0),
                    vec2(-16.0, -24.0),
                    vec2(-14.0, -8.0),
                ],
                hue.of(colour),
            );
        });
    }
}

/// A dandelion that has gone to seed.
pub fn clock(pen: &mut Pen, hue: &Hue, [from, by, to]: [Vec2; 3], size: f32) {
    stalk(pen, hue, [from, by, to], 10.0, MOSS);
    let tones = pen.lamp.tones(hue.of(LINEN));
    pen.dot(to, Vec2::splat(size), fade(tones.base, 0.3));
    for k in 0..18 {
        let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 18.0);
        let long = size * if k % 2 == 0 { 0.96 } else { 0.72 };
        let tip = to + way * long;
        pen.ribbon(&[to, tip], |_| 1.8, tones.base);
        let side = way.perp() * size * 0.13;
        pen.flat(
            &[
                tip - way * size * 0.12,
                tip + side,
                tip + way * size * 0.06,
                tip - side,
            ],
            tones.light,
        );
    }
    pen.ball(to, Vec2::splat(size * 0.17), hue.of(GOLD));
}

/// A hump of moss or a stone.
pub fn mound(pen: &mut Pen, hue: &Hue, at: Vec2, radii: Vec2, colour: Color) {
    let mut outline = dome(at, radii);
    outline.push(at + vec2(-radii.x, -30.0));
    outline.push(at + vec2(radii.x, -30.0));
    pen.bold(&outline, hue.of(colour));
}

/// A reed with a brown head, which grows at the edge of ponds.
pub fn reed(pen: &mut Pen, hue: &Hue, [from, by, to]: [Vec2; 3], colour: Color) {
    stalk(pen, hue, [from, by, to], 8.0, colour);
    let along = (to - by).normalize_or_zero();
    pen.bold(
        &limb(to - along * 46.0, to + along * 46.0, 13.0, 11.0),
        hue.of(super::palette::WOOD),
    );
}
