//! A poster alphabet drawn from strokes, so words stay sharp at any size.
//!
//! Each letter is a few lines on a grid 10 units tall, with y down. A corner carries
//! the radius it is rounded to.

use macroquad::prelude::{Color, Vec2, vec2};

use super::ink::Ink;

/// One stroke: corners as (x, y, radius), and whether it closes on itself.
type Stroke = (&'static [(f32, f32, f32)], bool);

const TALL: f32 = 10.0;

/// Usual rounding, and the width of most letters and of every digit.
const R: f32 = 2.5;
const W: f32 = 5.4;
const D: f32 = 5.0;

struct Glyph {
    width: f32,
    strokes: Vec<(Vec<Vec2>, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// How a line of text looks.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    /// Height of a capital letter.
    pub size: f32,
    /// Thickness of the strokes, as a share of the height.
    pub weight: f32,
    /// Extra space between letters, as a share of the height.
    pub spread: f32,
    /// Squeezes or stretches letters sideways, but not their strokes. 1 is as they are drawn.
    pub narrow: f32,
    pub colour: Color,
    pub align: Align,
    /// How few pieces curves have: 0 for most, 1 for half as many, which is enough for small
    /// print, and 2 for corners cut straight across, for a great deal of small print.
    pub light: usize,
}

impl Style {
    pub fn new(size: f32, colour: Color) -> Self {
        Self {
            size,
            weight: 0.17,
            spread: 0.0,
            narrow: 1.0,
            colour,
            align: Align::Left,
            light: 0,
        }
    }

    pub fn light(self) -> Self {
        Self { light: 1, ..self }
    }

    pub fn lightest(self) -> Self {
        Self { light: 2, ..self }
    }

    pub fn weight(self, weight: f32) -> Self {
        Self { weight, ..self }
    }

    pub fn spread(self, spread: f32) -> Self {
        Self { spread, ..self }
    }

    pub fn narrow(self, narrow: f32) -> Self {
        Self { narrow, ..self }
    }

    pub fn centred(self) -> Self {
        Self {
            align: Align::Centre,
            ..self
        }
    }

    pub fn right(self) -> Self {
        Self {
            align: Align::Right,
            ..self
        }
    }
}

/// The alphabet, with its corners already rounded.
pub struct Lettering {
    /// The whole of it three times, with fewer and fewer pieces to each curve.
    glyphs: [Vec<Option<Glyph>>; 3],
}

impl Default for Lettering {
    fn default() -> Self {
        Self::new()
    }
}

impl Lettering {
    pub fn new() -> Self {
        Self {
            glyphs: [6, 3, 1].map(alphabet),
        }
    }

    /// Small letters become capitals. Unknown characters become spaces.
    fn glyph(&self, letter: char, light: usize) -> Option<&Glyph> {
        let code = match letter {
            // Kept where ASCII has signs that no game writes.
            '×' => '*',
            '÷' => '%',
            letter => letter.to_ascii_uppercase(),
        } as usize;
        self.glyphs[light.min(2)].get(code)?.as_ref()
    }

    fn advance(&self, letter: char, style: &Style) -> f32 {
        let width = self.glyph(letter, 0).map_or(2.6, |glyph| glyph.width);
        style.size * ((width / TALL + style.weight * 0.5 + 0.14) * style.narrow + style.spread)
    }

    pub fn width(&self, text: &str, style: &Style) -> f32 {
        let gap = style.size * (0.14 * style.narrow + style.spread);
        text.chars().map(|c| self.advance(c, style)).sum::<f32>() - gap
    }

    /// Breaks a text into lines that are no wider than this.
    pub fn lines(&self, text: &str, style: &Style, width: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            if let Some(line) = lines.last_mut() {
                let longer = format!("{line} {word}");
                if self.width(&longer, style) <= width {
                    *line = longer;
                    continue;
                }
            }
            lines.push(word.to_owned());
        }
        lines
    }

    /// Writes a line with its capitals' tops at `at.y`. Returns its width.
    pub fn write(&self, ink: &mut Ink, text: &str, at: Vec2, style: &Style) -> f32 {
        let width = self.width(text, style);
        let mut x = at.x
            - match style.align {
                Align::Left => 0.0,
                Align::Centre => width / 2.0,
                Align::Right => width,
            };

        let thick = style.size * style.weight;
        ink.slim = style.light == 2 && style.size < 13.0;
        for letter in text.chars() {
            if let Some(glyph) = self.glyph(letter, style.light) {
                // The strokes' centre lines sit inside the letter's box.
                let grid = vec2(
                    (style.size * (glyph.width / TALL + style.weight * 0.5) * style.narrow - thick)
                        / glyph.width.max(0.1),
                    (style.size - thick) / TALL,
                );
                let corner = vec2(x, at.y) + thick / 2.0;
                for (points, closed) in &glyph.strokes {
                    let placed: Vec<Vec2> = points.iter().map(|&p| corner + p * grid).collect();
                    ink.stroke(&dress(placed, *closed, thick), thick, style.colour, *closed);
                }
            }
            x += self.advance(letter, style);
        }
        ink.slim = false;
        width
    }
}

/// Every letter, with so many pieces to each curve.
fn alphabet(pieces: usize) -> Vec<Option<Glyph>> {
    (0..128u8)
        .map(|code| {
            let (width, strokes) = drawing(char::from(code))?;
            Some(Glyph {
                width,
                strokes: strokes
                    .iter()
                    .map(|&(corners, closed)| (soften(corners, closed, pieces), closed))
                    .collect(),
            })
        })
        .collect()
}

/// Makes a stroke's corners and ends fit the line of text.
///
/// Open ends grow by half the thickness, which fills the corners where strokes meet.
/// Points as sharp as those of N and M are cut across, so they stay inside the line and
/// the strokes beside them keep their full width.
fn dress(points: Vec<Vec2>, closed: bool, thick: f32) -> Vec<Vec2> {
    if closed || points.len() < 2 {
        return points;
    }

    let last = points.len() - 1;
    let square = |way: Vec2| way.x.abs() < 0.01 || way.y.abs() < 0.01;
    let mut dressed = Vec::with_capacity(points.len() + 4);

    for (i, &at) in points.iter().enumerate() {
        let onward = (points[(i + 1).min(last)] - at).normalize_or_zero();
        let came = (at - points[i.saturating_sub(1)]).normalize_or_zero();

        if i == 0 {
            dressed.push(at - onward * if square(onward) { thick / 2.0 } else { 0.0 });
        } else if i == last {
            dressed.push(at + came * if square(came) { thick / 2.0 } else { 0.0 });
        } else if came.dot(onward) < -0.2 {
            dressed.push(at - came * thick * 0.2);
            dressed.push(at + onward * thick * 0.2);
        } else {
            dressed.push(at);
        }
    }
    dressed
}

/// Replaces each corner that has a radius with a curve of so many pieces.
fn soften(corners: &[(f32, f32, f32)], closed: bool, pieces: usize) -> Vec<Vec2> {
    let count = corners.len();
    let point = |i: usize| vec2(corners[i % count].0, corners[i % count].1);
    let mut points = Vec::new();

    for (i, &(x, y, radius)) in corners.iter().enumerate() {
        let at = vec2(x, y);
        if radius == 0.0 || (!closed && (i == 0 || i == count - 1)) {
            points.push(at);
            continue;
        }

        let (before, after) = (point(i + count - 1) - at, point(i + 1) - at);
        let reach = radius.min(before.length() / 2.0).min(after.length() / 2.0);
        let from = at + before.normalize_or_zero() * reach;
        let to = at + after.normalize_or_zero() * reach;
        for piece in 0..=pieces {
            let t = piece as f32 / pieces as f32;
            // Squarer than a quarter circle: the look of the alphabet.
            let pull = 0.9;
            let (a, b) = (from.lerp(at, t * pull), at.lerp(to, 1.0 - (1.0 - t) * pull));
            points.push(a.lerp(b, t));
        }
    }
    points
}

fn drawing(letter: char) -> Option<(f32, &'static [Stroke])> {
    Some(match letter {
        'A' => (
            6.0,
            &[
                (&[(0., 10., 0.), (3., 0., 0.), (6., 10., 0.)], false),
                (&[(1.2, 6.9, 0.), (4.8, 6.9, 0.)], false),
            ],
        ),
        'B' => (
            W,
            &[
                (
                    &[(0., 0., 0.), (4.9, 0., R), (4.9, 4.8, R), (0., 4.8, 0.)],
                    false,
                ),
                (
                    &[(0., 4.8, 0.), (W, 4.8, R), (W, 10., R), (0., 10., 0.)],
                    false,
                ),
                (&[(0., 0., 0.), (0., 10., 0.)], false),
            ],
        ),
        'C' => (
            W,
            &[(
                &[
                    (W, 2.9, 0.),
                    (W, 0., R),
                    (0., 0., R),
                    (0., 10., R),
                    (W, 10., R),
                    (W, 7.1, 0.),
                ],
                false,
            )],
        ),
        'D' => (
            W,
            &[(
                &[(0., 0., 0.), (W, 0., 3.2), (W, 10., 3.2), (0., 10., 0.)],
                true,
            )],
        ),
        'E' => (
            4.8,
            &[
                (
                    &[(4.8, 0., 0.), (0., 0., 0.), (0., 10., 0.), (4.8, 10., 0.)],
                    false,
                ),
                (&[(0., 4.9, 0.), (3.9, 4.9, 0.)], false),
            ],
        ),
        'F' => (
            4.6,
            &[
                (&[(4.6, 0., 0.), (0., 0., 0.), (0., 10., 0.)], false),
                (&[(0., 5.1, 0.), (3.8, 5.1, 0.)], false),
            ],
        ),
        'G' => (
            W,
            &[(
                &[
                    (W, 2.7, 0.),
                    (W, 0., R),
                    (0., 0., R),
                    (0., 10., R),
                    (W, 10., R),
                    (W, 5.4, 0.),
                    (3., 5.4, 0.),
                ],
                false,
            )],
        ),
        'H' => (
            W,
            &[
                (&[(0., 0., 0.), (0., 10., 0.)], false),
                (&[(W, 0., 0.), (W, 10., 0.)], false),
                (&[(0., 4.9, 0.), (W, 4.9, 0.)], false),
            ],
        ),
        'I' => (0.4, &[(&[(0.2, 0., 0.), (0.2, 10., 0.)], false)]),
        'J' => (
            4.6,
            &[(
                &[(4.6, 0., 0.), (4.6, 10., R), (0., 10., R), (0., 7., 0.)],
                false,
            )],
        ),
        'K' => (
            W,
            &[
                (&[(0., 0., 0.), (0., 10., 0.)], false),
                (&[(W, 0., 0.), (0.4, 5.9, 0.)], false),
                (&[(1.9, 4.6, 0.), (W, 10., 0.)], false),
            ],
        ),
        'L' => (
            4.5,
            &[(&[(0., 0., 0.), (0., 10., 0.), (4.5, 10., 0.)], false)],
        ),
        'M' => (
            7.,
            &[(
                &[
                    (0., 10., 0.),
                    (0., 0., 0.),
                    (3.5, 6.6, 0.),
                    (7., 0., 0.),
                    (7., 10., 0.),
                ],
                false,
            )],
        ),
        'N' => (
            5.6,
            &[(
                &[(0., 10., 0.), (0., 0., 0.), (5.6, 10., 0.), (5.6, 0., 0.)],
                false,
            )],
        ),
        'O' => (
            W,
            &[(&[(0., 0., R), (W, 0., R), (W, 10., R), (0., 10., R)], true)],
        ),
        'P' => (
            W,
            &[
                (
                    &[(0., 0., 0.), (W, 0., R), (W, 5.7, R), (0., 5.7, 0.)],
                    false,
                ),
                (&[(0., 0., 0.), (0., 10., 0.)], false),
            ],
        ),
        'Q' => (
            W,
            &[
                (&[(0., 0., R), (W, 0., R), (W, 10., R), (0., 10., R)], true),
                (&[(3., 7.2, 0.), (5.8, 10.6, 0.)], false),
            ],
        ),
        'R' => (
            W,
            &[
                (
                    &[(0., 0., 0.), (W, 0., R), (W, 5.5, R), (0., 5.5, 0.)],
                    false,
                ),
                (&[(0., 0., 0.), (0., 10., 0.)], false),
                (&[(2.6, 5.5, 0.), (W, 10., 0.)], false),
            ],
        ),
        'S' => (
            W,
            &[(
                &[
                    (W, 2.7, 0.),
                    (W, 0., R),
                    (0., 0., R),
                    (0., 4.9, R),
                    (W, 4.9, R),
                    (W, 10., R),
                    (0., 10., R),
                    (0., 7.3, 0.),
                ],
                false,
            )],
        ),
        'T' => (
            5.6,
            &[
                (&[(0., 0., 0.), (5.6, 0., 0.)], false),
                (&[(2.8, 0., 0.), (2.8, 10., 0.)], false),
            ],
        ),
        'U' => (
            W,
            &[(
                &[(0., 0., 0.), (0., 10., R), (W, 10., R), (W, 0., 0.)],
                false,
            )],
        ),
        'V' => (
            6.0,
            &[(&[(0., 0., 0.), (3., 10., 0.), (6., 0., 0.)], false)],
        ),
        'W' => (
            8.4,
            &[(
                &[
                    (0., 0., 0.),
                    (2.1, 10., 0.),
                    (4.2, 2.4, 0.),
                    (6.3, 10., 0.),
                    (8.4, 0., 0.),
                ],
                false,
            )],
        ),
        'X' => (
            5.8,
            &[
                (&[(0., 0., 0.), (5.8, 10., 0.)], false),
                (&[(5.8, 0., 0.), (0., 10., 0.)], false),
            ],
        ),
        'Y' => (
            5.8,
            &[
                (&[(0., 0., 0.), (2.9, 5.2, 0.), (5.8, 0., 0.)], false),
                (&[(2.9, 5.2, 0.), (2.9, 10., 0.)], false),
            ],
        ),
        'Z' => (
            5.2,
            &[(
                &[(0., 0., 0.), (5.2, 0., 0.), (0., 10., 0.), (5.2, 10., 0.)],
                false,
            )],
        ),

        '0' => (
            D,
            &[(&[(0., 0., R), (D, 0., R), (D, 10., R), (0., 10., R)], true)],
        ),
        '1' => (D, &[(&[(1., 2.2, 0.), (3., 0., 0.), (3., 10., 0.)], false)]),
        '2' => (
            D,
            &[(
                &[
                    (0., 2.7, 0.),
                    (0., 0., R),
                    (D, 0., R),
                    (D, 5., 2.),
                    (0., 10., 0.),
                    (D, 10., 0.),
                ],
                false,
            )],
        ),
        '3' => (
            D,
            &[
                (
                    &[(0., 0., 0.), (D, 0., R), (D, 4.8, R), (1.6, 4.8, 0.)],
                    false,
                ),
                (
                    &[(1.6, 4.8, 0.), (D, 4.8, R), (D, 10., R), (0., 10., 0.)],
                    false,
                ),
            ],
        ),
        '4' => (
            D,
            &[(
                &[(3.7, 10., 0.), (3.7, 0., 0.), (0., 7.2, 0.), (D, 7.2, 0.)],
                false,
            )],
        ),
        '5' => (
            D,
            &[(
                &[
                    (4.7, 0., 0.),
                    (0., 0., 0.),
                    (0., 4.3, 0.),
                    (D, 4.3, R),
                    (D, 10., R),
                    (0., 10., 0.),
                ],
                false,
            )],
        ),
        '6' => (
            D,
            &[
                (&[(4.6, 0., 0.), (0., 0., R), (0., 5., 0.)], false),
                (
                    &[(0., 4.4, R), (D, 4.4, R), (D, 10., R), (0., 10., R)],
                    true,
                ),
            ],
        ),
        '7' => (D, &[(&[(0., 0., 0.), (D, 0., 0.), (1.6, 10., 0.)], false)]),
        '8' => (
            D,
            &[
                (
                    &[(0.3, 0., R), (4.7, 0., R), (4.7, 4.7, R), (0.3, 4.7, R)],
                    true,
                ),
                (
                    &[(0., 4.7, R), (D, 4.7, R), (D, 10., R), (0., 10., R)],
                    true,
                ),
            ],
        ),
        '9' => (
            D,
            &[
                (&[(0.4, 10., 0.), (D, 10., R), (D, 5., 0.)], false),
                (&[(0., 0., R), (D, 0., R), (D, 5.6, R), (0., 5.6, R)], true),
            ],
        ),

        '.' => (0.4, &[(&[(0.2, 9.8, 0.), (0.2, 10., 0.)], false)]),
        ',' => (0.6, &[(&[(0.6, 9.4, 0.), (0., 11.6, 0.)], false)]),
        ':' => (
            0.4,
            &[
                (&[(0.2, 3.2, 0.), (0.2, 3.4, 0.)], false),
                (&[(0.2, 8.2, 0.), (0.2, 8.4, 0.)], false),
            ],
        ),
        '!' => (
            0.4,
            &[
                (&[(0.2, 0., 0.), (0.2, 6.4, 0.)], false),
                (&[(0.2, 9.8, 0.), (0.2, 10., 0.)], false),
            ],
        ),
        '\'' => (0.4, &[(&[(0.2, 0., 0.), (0.2, 2., 0.)], false)]),
        '-' => (3.6, &[(&[(0., 5., 0.), (3.6, 5., 0.)], false)]),
        '+' => (
            4.4,
            &[
                (&[(0., 5.2, 0.), (4.4, 5.2, 0.)], false),
                (&[(2.2, 3., 0.), (2.2, 7.4, 0.)], false),
            ],
        ),
        '=' => (
            4.4,
            &[
                (&[(0., 3.7, 0.), (4.4, 3.7, 0.)], false),
                (&[(0., 6.7, 0.), (4.4, 6.7, 0.)], false),
            ],
        ),
        // A times sign.
        '*' => (
            5.,
            &[
                (&[(0., 2.6, 0.), (5., 7.6, 0.)], false),
                (&[(5., 2.6, 0.), (0., 7.6, 0.)], false),
            ],
        ),
        // A divide sign.
        '%' => (
            4.4,
            &[
                (&[(0., 5.2, 0.), (4.4, 5.2, 0.)], false),
                (&[(2.2, 2., 0.), (2.2, 2.2, 0.)], false),
                (&[(2.2, 8.2, 0.), (2.2, 8.4, 0.)], false),
            ],
        ),
        '?' => (
            4.8,
            &[
                (
                    &[
                        (0., 2.6, 0.),
                        (0., 0., R),
                        (4.8, 0., R),
                        (4.8, 4.7, 2.),
                        (2.4, 4.9, 1.),
                        (2.4, 6.8, 0.),
                    ],
                    false,
                ),
                (&[(2.4, 9.8, 0.), (2.4, 10., 0.)], false),
            ],
        ),
        // Brackets reach a little above and below the other letters.
        '(' => (
            2.4,
            &[(
                &[(2.4, -1., 0.), (0., 1.6, R), (0., 8.4, R), (2.4, 11., 0.)],
                false,
            )],
        ),
        ')' => (
            2.4,
            &[(
                &[(0., -1., 0.), (2.4, 1.6, R), (2.4, 8.4, R), (0., 11., 0.)],
                false,
            )],
        ),
        '/' => (4.2, &[(&[(4.2, 0., 0.), (0., 10., 0.)], false)]),
        _ => return None,
    })
}
