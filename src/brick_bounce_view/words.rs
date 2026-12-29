//! Words like neon tubes: a white line in a coloured glow, over a shadow.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{NIGHT, WHITE};
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};

/// Writes a line of neon with the middle of its top at `at`. `colour` carries how clear
/// it is.
pub fn neon(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, size: f32, colour: Color) {
    let tube = Style::new(size, fade(WHITE, colour.a))
        .weight(0.15)
        .spread(0.12);
    let shadow = fade(NIGHT, 0.7 * colour.a);
    layered(
        ink,
        letters,
        text,
        at,
        &tube,
        &[(size * 0.26, shadow), (size * 0.13, colour)],
    );
}

/// Writes a line over thicker copies of itself, each a number of units wider and its
/// colour. A thicker letter is also narrower inside, so each is placed on its own.
pub fn layered(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    style: &Style,
    under: &[(f32, Color)],
) {
    let gap = style.size * (0.14 + style.spread);
    let left = at.x - letters.width(text, style) / 2.0;

    for &(wider, colour) in under.iter().chain(&[(0.0, style.colour)]) {
        let size = style.size + wider;
        let copy = Style {
            size,
            weight: (style.size * style.weight + wider) / size,
            colour,
            ..*style
        }
        .centred();
        let mut x = left;
        for letter in text.chars() {
            let letter = letter.to_string();
            let wide = letters.width(&letter, style);
            let top = vec2(x + wide / 2.0, at.y - wider / 2.0);
            letters.write(ink, &letter, top, &copy);
            x += wide + gap;
        }
    }
}
