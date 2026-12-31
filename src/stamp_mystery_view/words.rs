//! Words with accents, brackets and quotation marks, which the shared alphabet does not have.
//!
//! A letter such as "ã" is written as its capital, with its mark drawn over, under or through
//! it. [`plain`] says which letters are known, and a test looks for any that are not.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::Ink;
use crate::shared::lettering::{Align, Lettering, Style};

/// Nothing is written smaller. A test makes sure that nothing has to be.
const SMALLEST: f32 = 6.0;

/// Height of a line, for letters one unit tall: room for an accent.
pub const LINE: f32 = 1.42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Acute,
    Grave,
    Hat,
    Caron,
    Breve,
    Tilde,
    Dots,
    /// Two strokes, as in "ő".
    Twin,
    Bar,
    Dot,
    DotBelow,
    CommaBelow,
    /// Through the letter, as in "ø".
    Slash,
    /// Through the stem of an "Đ".
    Stroke,
    /// On the shoulder of an "ơ".
    Horn,
    Open,
    Close,
    Quote,
}

/// The letter of the shared alphabet that stands for this one, and what is added to it. None
/// for a letter that cannot be written.
fn plain(letter: char) -> Option<(char, Option<Mark>)> {
    use Mark as M;
    let with = |base, mark| Some((base, Some(mark)));
    match letter {
        ' ' | '.' | ',' | ':' | '!' | '\'' | '-' | '+' | '=' | '?' | '/' | '×' => {
            Some((letter, None))
        }
        c if c.is_ascii_alphanumeric() => Some((c, None)),
        // The Hawaiian and Tongan letter for a catch in the voice.
        'ʻ' | '’' | '‘' => Some(('\'', None)),
        '(' => with(' ', M::Open),
        ')' => with(' ', M::Close),
        '"' => with(' ', M::Quote),
        'á' | 'Á' => with('A', M::Acute),
        'ã' | 'Ã' => with('A', M::Tilde),
        'ă' | 'Ă' => with('A', M::Breve),
        'ä' | 'Ä' => with('A', M::Dots),
        'â' | 'Â' => with('A', M::Hat),
        'ạ' | 'Ạ' => with('A', M::DotBelow),
        'ć' | 'Ć' => with('C', M::Acute),
        'č' | 'Č' => with('C', M::Caron),
        'đ' | 'Đ' => with('D', M::Stroke),
        'é' | 'É' => with('E', M::Acute),
        'è' | 'È' => with('E', M::Grave),
        'ê' | 'Ê' => with('E', M::Hat),
        'ë' | 'Ë' => with('E', M::Dots),
        'ġ' | 'Ġ' => with('G', M::Dot),
        'í' | 'Í' => with('I', M::Acute),
        'ł' | 'Ł' => with('L', M::Slash),
        'ñ' | 'Ñ' => with('N', M::Tilde),
        'ó' | 'Ó' => with('O', M::Acute),
        'ò' | 'Ò' => with('O', M::Grave),
        'ö' | 'Ö' => with('O', M::Dots),
        'ő' | 'Ő' => with('O', M::Twin),
        'ø' | 'Ø' => with('O', M::Slash),
        'ơ' | 'Ơ' => with('O', M::Horn),
        'š' | 'Š' => with('S', M::Caron),
        'ș' | 'Ș' => with('S', M::CommaBelow),
        'ú' | 'Ú' => with('U', M::Acute),
        'ū' | 'Ū' => with('U', M::Bar),
        'ż' | 'Ż' => with('Z', M::Dot),
        _ => None,
    }
}

/// Whether every letter of a text can be written.
#[cfg(test)]
fn is_known(text: &str) -> bool {
    text.chars().all(|letter| plain(letter).is_some())
}

fn bare(text: &str) -> String {
    text.chars()
        .map(|letter| plain(letter).map_or(' ', |(base, _)| base))
        .collect()
}

pub fn width(letters: &Lettering, text: &str, style: &Style) -> f32 {
    letters.width(&bare(text), style)
}

/// Writes a line with its capitals' tops at `at.y`.
pub fn write(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style) {
    let base = bare(text);
    letters.write(ink, &base, at, style);
    if text.is_ascii() && !text.contains(['(', ')', '"']) {
        return;
    }
    let whole = letters.width(&base, style);
    let left = at.x
        - match style.align {
            Align::Left => 0.0,
            Align::Centre => whole / 2.0,
            Align::Right => whole,
        };
    let gap = style.size * (0.14 * style.narrow + style.spread);
    for (i, (from, letter)) in text.char_indices().enumerate() {
        let Some((base, Some(mark))) = plain(letter) else {
            continue;
        };
        let before = if from == 0 {
            0.0
        } else {
            let before: String = text.chars().take(i).collect();
            width(letters, &before, style) + gap
        };
        let wide = letters.width(&base.to_string(), style);
        let corner = vec2(left + before, at.y);
        draw(
            ink,
            mark,
            corner,
            wide,
            style.size,
            style.weight,
            style.colour,
        );
    }
}

/// `corner` is the top left of the letter, which is `wide` across and `size` tall.
fn draw(ink: &mut Ink, mark: Mark, corner: Vec2, wide: f32, size: f32, weight: f32, colour: Color) {
    let middle = corner.x + wide / 2.0;
    // In shares of the letter's height, from the middle of its top.
    let place = |x: f32, y: f32| vec2(middle + x * size, corner.y + y * size);
    let thick = size * weight.min(0.17) * 0.82;
    let mut stroke = |points: &[(f32, f32)]| {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| place(x, y)).collect();
        ink.stroke(&points, thick, colour, false);
    };
    match mark {
        Mark::Acute => stroke(&[(-0.07, -0.1), (0.11, -0.27)]),
        Mark::Grave => stroke(&[(0.07, -0.1), (-0.11, -0.27)]),
        Mark::Hat => stroke(&[(-0.17, -0.09), (0.0, -0.24), (0.17, -0.09)]),
        Mark::Caron => stroke(&[(-0.17, -0.25), (0.0, -0.11), (0.17, -0.25)]),
        Mark::Breve => stroke(&[(-0.17, -0.26), (-0.08, -0.13), (0.08, -0.13), (0.17, -0.26)]),
        Mark::Tilde => stroke(&[(-0.2, -0.12), (-0.08, -0.22), (0.08, -0.14), (0.2, -0.24)]),
        Mark::Bar => stroke(&[(-0.18, -0.17), (0.18, -0.17)]),
        Mark::Slash if wide < size * 0.55 => stroke(&[(-0.38, 0.62), (0.06, 0.38)]),
        Mark::Slash => stroke(&[(-0.32, 1.04), (0.32, -0.04)]),
        Mark::Stroke => stroke(&[(-0.42, 0.5), (-0.02, 0.5)]),
        Mark::Horn => stroke(&[(0.2, 0.08), (0.36, 0.02), (0.38, -0.12)]),
        Mark::CommaBelow => stroke(&[(0.04, 1.1), (-0.05, 1.27)]),
        Mark::Open => stroke(&[(0.08, -0.04), (-0.06, 0.24), (-0.06, 0.76), (0.08, 1.04)]),
        Mark::Close => stroke(&[(-0.08, -0.04), (0.06, 0.24), (0.06, 0.76), (-0.08, 1.04)]),
        Mark::Quote => {
            stroke(&[(-0.09, 0.0), (-0.09, 0.27)]);
            stroke(&[(0.09, 0.0), (0.09, 0.27)]);
        }
        Mark::Dots => {
            for x in [-0.13, 0.13] {
                ink.circle(place(x, -0.17), thick * 0.6, colour);
            }
        }
        Mark::Twin => {
            stroke(&[(-0.14, -0.1), (-0.02, -0.27)]);
            stroke(&[(0.06, -0.1), (0.18, -0.27)]);
        }
        Mark::Dot => ink.circle(place(0.0, -0.18), thick * 0.65, colour),
        Mark::DotBelow => ink.circle(place(0.0, 1.17), thick * 0.65, colour),
    }
}

/// Breaks a text into lines no wider than this. Accents survive.
pub fn lines(letters: &Lettering, text: &str, style: &Style, wide: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if let Some(line) = lines.last_mut() {
            let longer = format!("{line} {word}");
            if width(letters, &longer, style) <= wide {
                *line = longer;
                continue;
            }
        }
        lines.push(word.to_owned());
    }
    lines
}

/// Words made to fit a box.
#[derive(Debug, Clone)]
pub struct Block {
    pub lines: Vec<String>,
    pub style: Style,
    pub tall: f32,
}

/// A text, and what decides how large it can be written: its size, weight, spread and room.
type Asked = (String, [u32; 5]);

thread_local! {
    /// What was asked lately. The same few texts are fitted again in every frame.
    static FITTED: RefCell<HashMap<Asked, Block>> = RefCell::default();
}

/// The largest that a text can be written in this room, but no larger than `style` says. Its
/// letters are drawn closer together before they are made smaller.
pub fn fit(letters: &Lettering, text: &str, style: &Style, room: Vec2) -> Block {
    let numbers = [style.size, style.weight, style.spread, room.x, room.y].map(f32::to_bits);
    let asked = (text.to_owned(), numbers);
    let known = FITTED.with_borrow(|fitted| fitted.get(&asked).cloned());
    let mut block = known.unwrap_or_else(|| {
        let block = fitted(letters, text, style, room);
        FITTED.with_borrow_mut(|fitted| {
            if fitted.len() > 300 {
                fitted.clear();
            }
            fitted.insert(asked, block.clone());
        });
        block
    });
    block.style = Style {
        size: block.style.size,
        narrow: block.style.narrow,
        ..*style
    };
    block
}

/// Forgets every text fitted so far, and gives each with the size it was written in, for tests.
pub fn take_fitted() -> Vec<(String, f32)> {
    let fitted = FITTED.take().into_iter();
    fitted
        .map(|((text, _), block)| (text, block.style.size))
        .collect()
}

fn fitted(letters: &Lettering, text: &str, style: &Style, room: Vec2) -> Block {
    let mut style = *style;
    loop {
        for narrow in [1.0, 0.91, 0.82] {
            let style = Style { narrow, ..style };
            let lines = lines(letters, text, &style, room.x);
            let fits = |line: &String| width(letters, line, &style) <= room.x;
            let tall = (lines.len() as f32 * LINE - (LINE - 1.0)) * style.size;
            if (lines.iter().all(fits) && tall <= room.y) || style.size < SMALLEST {
                return Block { lines, style, tall };
            }
        }
        style.size *= 0.965;
    }
}

impl Block {
    /// Writes it with its top here. `at.x` is where the style's alignment puts it.
    pub fn write(&self, ink: &mut Ink, letters: &Lettering, at: Vec2) {
        for (i, line) in self.lines.iter().enumerate() {
            let y = at.y + i as f32 * self.style.size * LINE;
            write(ink, letters, line, vec2(at.x, y), &self.style);
        }
    }

    /// Writes it with its middle at this height.
    pub fn write_middle(&self, ink: &mut Ink, letters: &Lettering, at: Vec2) {
        self.write(ink, letters, at - vec2(0.0, self.tall / 2.0));
    }

    pub fn coloured(mut self, colour: Color) -> Self {
        self.style.colour = colour;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ink::{Print, hex};
    use crate::stamp_mystery::facts::{self, Clue};

    #[test]
    fn every_letter_of_every_country_and_clue_is_known() {
        let clues = [Clue::Taste, Clue::Landmark, Clue::Neighbours, Clue::Capital];
        for (i, country) in facts::countries().iter().enumerate() {
            assert!(is_known(country.name), "{}", country.name);
            assert!(is_known(country.fact), "{}", country.fact);
            for clue in clues {
                assert!(is_known(&facts::text(clue, i)), "{}", facts::text(clue, i));
            }
        }
        assert!(!is_known("Ω"));
    }

    #[test]
    fn an_accent_is_drawn_over_its_letter_and_takes_no_room() {
        let (letters, style) = (Lettering::new(), Style::new(20.0, hex(0)));
        assert_eq!(
            width(&letters, "São Tomé", &style),
            width(&letters, "Sao Tome", &style)
        );
        let top = |text: &str| {
            let print = Print::new(1.0, |ink| write(ink, &letters, text, Vec2::ZERO, &style));
            print.bounds().0.y
        };
        assert!(top("ã") < top("a") - 2.0);
    }
}
