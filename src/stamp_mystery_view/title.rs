//! The game's name, as if painted with a brush on the front of a postcard.
//! The font is Caveat Brush.

use std::sync::LazyLock;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::WHITE;
use crate::shared::ink::{Ink, Place, hex};
use crate::shared::title::Title;

/// Radians. The words climb a little to the right.
const SLOPE: f32 = 0.05;

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

/// Writes the name with its top left corner about here.
pub fn name(ink: &mut Ink, at: Vec2) {
    // Where each word's line begins, its size, and its colour.
    let words: [(Vec2, f32, Color); 3] = [
        (vec2(4.0, 42.0), 0.44, hex(0x8ce0e8)),
        (vec2(0.0, 151.0), 1.06, hex(0xffc838)),
        (vec2(2.0, 261.0), 0.96, WHITE),
    ];
    for (k, &(start, size, colour)) in words.iter().enumerate() {
        let start = at + start;
        let mut write = |off: f32, colour: Color| {
            let place = Place::new(start + Vec2::splat(off))
                .turned(SLOPE)
                .scaled(size, size);
            NAME.paint(ink, k, 0, &place, colour);
        };
        for off in [6.0, 3.0] {
            write(off, hex(0x120a34));
        }
        write(0.0, colour);
    }
}
