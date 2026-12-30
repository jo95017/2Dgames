//! Cut paper: flat shapes, each with a soft shadow on whatever lies behind it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::BARK;
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};

const SHADOW: Vec2 = vec2(4.0, 5.0);
const DARK: f32 = 0.22;

/// `off` turned by `angle`, clockwise on screen, and moved to `at`.
pub fn turned(at: Vec2, angle: f32, off: Vec2) -> Vec2 {
    at + Vec2::from_angle(angle).rotate(off)
}

pub fn cut(ink: &mut Ink, points: &[Vec2], colour: Color) {
    let shadow: Vec<Vec2> = points.iter().map(|&point| point + SHADOW).collect();
    ink.convex(&shadow, fade(BARK, DARK * colour.a));
    ink.convex(points, colour);
}

/// A box of paper round a middle.
pub fn card(ink: &mut Ink, at: Vec2, half: Vec2, angle: f32, colour: Color) {
    let corners = [
        vec2(-half.x, -half.y),
        vec2(half.x, -half.y),
        half,
        vec2(-half.x, half.y),
    ];
    cut(
        ink,
        &corners.map(|corner| turned(at, angle, corner)),
        colour,
    );
}

pub fn disc(ink: &mut Ink, at: Vec2, radii: Vec2, colour: Color) {
    ink.ellipse(at + SHADOW, radii, fade(BARK, DARK * colour.a));
    ink.ellipse(at, radii, colour);
}

/// Words with a cut edge behind them.
pub fn words(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    style: &Style,
    behind: Color,
) {
    let deep = style.size * 0.09;
    let under = Style {
        colour: behind,
        ..*style
    };
    for step in 1..=3 {
        let off = vec2(0.7, 1.0) * deep * step as f32 / 3.0;
        letters.write(ink, text, at + off, &under);
    }
    letters.write(ink, text, at, style);
}
