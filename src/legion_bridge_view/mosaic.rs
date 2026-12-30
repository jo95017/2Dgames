//! Small square stones that fly about, and words cut into marble.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::SOOT;
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// Space from one stone of a mosaic to the next.
pub const PITCH: f32 = 13.0;

/// A loose stone, which tumbles as it moves.
pub fn stone(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let half = size * 0.47;
    let turn = Vec2::from_angle((at.x + at.y) * 0.03);
    let corners = [
        vec2(-half, -half),
        vec2(half, -half),
        vec2(half, half),
        vec2(-half, half),
    ];
    let shade = mix(colour, SOOT, 0.35);
    let thick = vec2(0.0, size * 0.22);
    ink.convex(
        &corners.map(|corner| at + thick + turn.rotate(corner)),
        shade,
    );
    let light = 0.16 * hash(5, (size * 100.0) as i64);
    ink.convex(
        &corners.map(|corner| at + turn.rotate(corner)),
        mix(colour, SOOT, light),
    );
}

/// Words cut into stone: a light edge below a dark line.
pub fn carved(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    style: &Style,
    edge: Color,
) {
    let under = Style {
        colour: edge,
        ..*style
    };
    let off = (style.size * 0.05).max(1.4);
    letters.write(ink, text, at + vec2(off, off * 1.2), &under);
    letters.write(ink, text, at, style);
}
