//! A game's name in lettering of its own, for its title screen.
//!
//! `tools/title_lettering.py` cuts the letters out of a font and says how each game's
//! `title.txt` is laid out.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{Ink, Place, Shape};

/// One outline, which is a letter or a part of one.
struct Piece {
    word: usize,
    /// Counted from the back. Most names have a shadow and then a face.
    layer: usize,
    shape: Shape,
}

/// The outlines of a name.
pub struct Title(Vec<Piece>);

/// Where one word of a name goes, and how it looks.
pub struct Line<'a> {
    /// Where the first letter starts, at the height of the capitals' tops.
    pub at: Vec2,
    /// Height of a capital letter.
    pub size: f32,
    /// A colour for each layer, from the back to the front.
    pub colours: &'a [Color],
}

impl Title {
    /// Reads what the tool wrote. Anything else is a mistake in the program, which the tests
    /// would find.
    pub fn new(text: &str) -> Self {
        Self(text.lines().map(piece).collect())
    }

    /// Writes a name of a word to a line. Every word's shadow is under all of the letters.
    pub fn write(&self, ink: &mut Ink, lines: &[Line]) {
        let layers = lines.iter().map(|line| line.colours.len()).max();
        for layer in 0..layers.unwrap_or(0) {
            for (word, line) in lines.iter().enumerate() {
                if let Some(&colour) = line.colours.get(layer) {
                    let size = line.size / 100.0;
                    let place = Place::new(line.at + vec2(0.0, line.size)).scaled(size, size);
                    self.paint(ink, word, layer, &place, colour);
                }
            }
        }
    }

    /// Fills one layer of a word. Its baseline starts at the place, where a scale of 1 makes
    /// capitals about 100 high.
    pub fn paint(&self, ink: &mut Ink, word: usize, layer: usize, place: &Place, colour: Color) {
        for piece in &self.0 {
            if (piece.word, piece.layer) == (word, layer) {
                ink.shape(&piece.shape, place, colour);
            }
        }
    }
}

fn piece(line: &str) -> Piece {
    let numbers: Vec<f32> = line
        .split(' ')
        .map(|number| number.parse().expect("title.txt holds only numbers"))
        .collect();
    let (labels, outline) = numbers.split_at(2);
    // Down the picture is down the page, and a shape's points run up.
    let corners = outline.as_chunks::<2>().0.iter();
    let points: Vec<(f32, f32)> = corners.map(|&[x, y]| (x, -y)).collect();
    Piece {
        word: labels[0] as usize,
        layer: labels[1] as usize,
        shape: Shape::new(&points),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::ink::Print;
    use super::*;

    /// A letter whose outline touches itself is filled in where it should be open.
    #[test]
    fn every_letter_of_every_name_is_filled_exactly() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut names = 0;
        for folder in std::fs::read_dir(source).unwrap() {
            let file = folder.unwrap().path().join("title.txt");
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            names += 1;
            for (k, piece) in Title::new(&text).0.iter().enumerate() {
                let (area, filled) = piece.shape.areas();
                let off = (area - filled).abs();
                assert!(area > 0.0 && off < 0.5, "{file:?}, line {}: {off}", k + 1);
            }
        }
        assert!(names >= 12, "only {names} names");
    }

    #[test]
    fn all_the_shadows_are_under_all_the_letters() {
        let square = "0 0 10 0 10 10";
        let title = Title::new(&format!(
            "0 0 {square}\n0 1 {square}\n1 0 {square}\n1 1 {square}"
        ));
        let grey = |shade: f32| Color::new(shade, 0.0, 0.0, 1.0);
        let (near, far) = ([grey(0.2), grey(0.8)], [grey(0.4), grey(1.0)]);
        let line = |colours| Line {
            at: Vec2::ZERO,
            size: 50.0,
            colours,
        };
        let print = Print::new(1.0, |ink| title.write(ink, &[line(&near), line(&far)]));
        let mut order: Vec<f32> = print.colours().map(|colour| colour.r).collect();
        order.dedup();
        assert_eq!(
            order,
            [51.0, 102.0, 204.0, 255.0].map(|shade| shade / 255.0)
        );
        // The baseline is a letter's height below the place that was asked for.
        let (low, high) = print.bounds();
        assert!(low.distance(vec2(0.0, 50.0)) < 1.5, "{low}");
        assert!(high.distance(vec2(5.0, 55.0)) < 1.5, "{high}");
    }
}
