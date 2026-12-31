//! The colours that mean the same in every hall, and small folk-art motifs.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Print, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// The darkest lines.
pub const INK: Color = hex(0x12071f);
/// Moonlight, and the violet where it does not reach.
pub const LIGHT: Color = hex(0xfff3cc);
pub const VIOLET: Color = hex(0x7c4cb4);

pub const CREAM: Color = hex(0xfff0d0);
pub const GOLD: Color = hex(0xffc02c);
pub const PINK: Color = hex(0xff3c94);
pub const TEAL: Color = hex(0x28e8d0);
pub const LEAF: Color = hex(0x24c070);
pub const SKY: Color = hex(0x38a8ff);
/// Only for what hurts.
pub const DANGER: Color = hex(0xff3420);
/// The bones that are to be found.
pub const IVORY: Color = hex(0xffeab4);
/// The paper of sheets and gauges.
pub const NIGHT: Color = hex(0x1c0a34);

/// The colours of paper flags and petals, in turn.
pub const GAY: [Color; 5] = [PINK, GOLD, TEAL, hex(0xff7a28), hex(0x9c5cff)];

/// A drawing that keeps still, without whatever is painted over in it. It is made with its
/// origin at the middle of a square, `side` wide, and is shown by [`Slim::show`].
pub struct Slim {
    print: Print,
    middle: Vec2,
}

impl Slim {
    /// `middle` is where the origin of the drawing is in the square.
    pub fn new(side: f32, middle: Vec2, draw: impl FnOnce(&mut Ink, Vec2)) -> Self {
        let whole = Print::new(1.5, |ink| draw(ink, middle));
        let print = whole
            .without_hidden(side)
            .piece(Vec2::ZERO, Vec2::splat(side));
        Self { print, middle }
    }

    pub fn show(&self, ink: &mut Ink, at: Vec2, scale: f32) {
        ink.print_at(&self.print, at - self.middle * scale, scale);
    }

    pub fn show_by(&self, ink: &mut Ink, place: impl Fn(Vec2) -> Vec2) {
        ink.print_by(&self.print, |at| place(at - self.middle));
    }
}

/// A wall that fills the picture, with room for a shake at each side.
pub fn still(draw: impl FnOnce(&mut Ink)) -> Slim {
    let plain = Print::new(1.5, draw);
    Slim::new(1_310.0, Vec2::splat(15.0), |ink, at| {
        ink.print_at(&plain, at, 1.0)
    })
}

/// Words with a dark line round them, for reading on anything.
pub fn inked(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style, line: Color) {
    // Hardly any of its curves are seen.
    let under = Style {
        colour: line,
        light: if style.size < 40.0 { 2 } else { 1 },
        ..*style
    };
    let out = (style.size * 0.075).max(1.6);
    for way in [
        vec2(-0.8, -0.8),
        vec2(0.8, -0.8),
        vec2(-0.8, 0.9),
        vec2(1.1, 1.2),
    ] {
        letters.write(ink, text, at + way * out, &under);
    }
    letters.write(ink, text, at, style);
}

/// A painted flower.
pub fn flower(ink: &mut Ink, at: Vec2, radius: f32, petals: usize, turn: f32, colour: Color) {
    for k in 0..petals {
        let way = Vec2::from_angle(turn + k as f32 / petals as f32 * TAU);
        let side = way.perp() * radius * (2.2 / petals as f32).min(0.4);
        ink.convex(
            &[
                at + way * radius * 0.2,
                at + way * radius * 0.6 + side,
                at + way * radius * 0.92 + side * 0.6,
                at + way * radius,
                at + way * radius * 0.92 - side * 0.6,
                at + way * radius * 0.6 - side,
            ],
            colour,
        );
    }
}

/// A star of two sizes of points.
pub fn star(ink: &mut Ink, at: Vec2, radius: f32, points: usize, turn: f32, colour: Color) {
    for k in 0..points {
        let angle = turn + k as f32 / points as f32 * TAU;
        let way = Vec2::from_angle(angle);
        let side = way.perp() * radius * 1.4 / points as f32;
        ink.convex(&[at + side, at + way * radius, at - side], colour);
    }
}

/// A string of cut-paper flags, from one place to another, that stirs.
pub fn flags(ink: &mut Ink, from: Vec2, to: Vec2, sag: f32, size: f32, time: f32) {
    let count = (from.distance(to) / (size * 1.12)).round().max(2.0) as usize;
    let place = |t: f32| from.lerp(to, t) + vec2(0.0, sag * 4.0 * t * (1.0 - t));
    let string: Vec<Vec2> = (0..=16).map(|k| place(k as f32 / 16.0)).collect();
    ink.stroke(&string, 2.0, CREAM, false);
    for k in 0..count {
        let t = (k as f32 + 0.5) / count as f32;
        let (half, top) = (size * 0.46, place(t));
        let sway = 0.07 * (time * 1.8 + k as f32 * 1.3).sin();
        let turn = Vec2::from_angle(sway);
        let at = |x: f32, y: f32| top + turn.rotate(vec2(x * half, y * size));
        let paint = GAY[k % GAY.len()];
        ink.convex(
            &[at(-1.0, 0.0), at(1.0, 0.0), at(1.0, 0.72), at(-1.0, 0.72)],
            paint,
        );
        for x in [-0.66, 0.0, 0.66] {
            ink.convex(&[at(x - 0.34, 0.7), at(x + 0.34, 0.7), at(x, 1.0)], paint);
        }
        // Holes cut in the paper.
        ink.hard = true;
        let hole = mix(paint, INK, 0.72);
        if k % 2 == 0 {
            ink.circle(at(0.0, 0.36), half * 0.4, hole);
            ink.circle(at(0.0, 0.36), half * 0.17, paint);
        } else {
            for (x, y) in [(0.0, 0.18), (0.42, 0.38), (0.0, 0.58), (-0.42, 0.38)] {
                ink.circle(at(x, y), half * 0.18, hole);
            }
        }
        for x in [-0.72, 0.72] {
            for y in [0.12, 0.6] {
                ink.circle(at(x, y), half * 0.1, hole);
            }
        }
        ink.hard = false;
    }
}

/// Rays from a place, two colours in turn, which cover everything as far as `far`.
pub fn rays(ink: &mut Ink, at: Vec2, far: f32, count: usize, turn: f32, colour: Color) {
    for k in 0..count {
        let angle = turn + k as f32 / count as f32 * TAU;
        let half = TAU / count as f32 / 4.0;
        ink.convex(
            &[
                at,
                at + Vec2::from_angle(angle - half) * far,
                at + Vec2::from_angle(angle + half) * far,
            ],
            colour,
        );
    }
}

/// Small stars over a rectangle.
pub fn stars(ink: &mut Ink, corner: Vec2, size: Vec2, count: i64, salt: u64, colour: Color) {
    ink.hard = true;
    for k in 0..count {
        let at = corner + vec2(hash(salt, k), hash(salt + 1, k)) * size;
        let r = 1.0 + 1.8 * hash(salt + 2, k);
        ink.convex(
            &[
                at - vec2(0.0, r * 1.5),
                at + vec2(r * 0.8, 0.0),
                at + vec2(0.0, r * 1.5),
                at - vec2(r * 0.8, 0.0),
            ],
            colour,
        );
    }
    ink.hard = false;
}
