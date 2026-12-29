//! Words with a dark edge, or cast in layers of gold.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::NIGHT;
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};

/// Writes a centred line in thicker strokes, on the same centre lines as `style` has.
pub fn layer(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    style: &Style,
    look: (Color, f32),
) {
    let (colour, weight) = look;
    let grow = (weight - style.weight) * style.size;
    let size = style.size + grow;
    let thick = Style {
        size,
        weight: weight * style.size / size,
        colour,
        spread: 0.0,
        ..*style
    };
    // Thick strokes stand closer together, so the line is spread to match.
    let gaps = text.chars().count().max(2) as f32 - 1.0;
    let short = letters.width(text, style) + grow - letters.width(text, &thick);
    let thick = thick.spread(short / gaps / size);
    letters.write(ink, text, at - vec2(0.0, grow / 2.0), &thick);
}

/// Writes a centred line that can be read over anything.
pub fn edged(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style) {
    let weight = style.weight + 0.1 + 3.0 / style.size.max(1.0);
    let dark = fade(NIGHT, style.colour.a);
    layer(ink, letters, text, at, style, (dark, weight));
    letters.write(ink, text, at, style);
}
