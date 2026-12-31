//! The game's name, as if painted with a brush on the front of a postcard.
//!
//! `tools/stamp_mystery_title.py` cuts its letters from the font Caveat Brush and says how
//! `title.txt` is laid out.

use std::sync::LazyLock;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::WHITE;
use crate::shared::ink::{Ink, Place, Shape, hex};

/// Radians. The words climb a little to the right.
const SLOPE: f32 = 0.05;

/// For each piece of a letter, the word it is in and its outline.
static PIECES: LazyLock<Vec<(usize, Shape)>> = LazyLock::new(|| {
    let lines = include_str!("title.txt").lines();
    lines
        .map(|line| {
            let mut numbers = line.split(' ').map(|n| n.parse::<f32>().unwrap_or(0.0));
            let word = numbers.next().unwrap_or(0.0) as usize;
            let mut points = Vec::new();
            while let (Some(x), Some(y)) = (numbers.next(), numbers.next()) {
                // Down the picture is down the page, and a shape's points run up.
                points.push((x, -y));
            }
            (word, Shape::new(&points))
        })
        .collect()
});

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
            for (_, shape) in PIECES.iter().filter(|(word, _)| *word == k) {
                ink.shape(shape, &place, colour);
            }
        };
        for off in [6.0, 3.0] {
            write(off, hex(0x120a34));
        }
        write(0.0, colour);
    }
}
