//! Names of games as they would be cut in stone over a door: Roman capitals, with thick and thin
//! strokes and a serif at each end. Only the letters that a title has needed are here.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{Ink, hex, mix};

/// Letters are drawn 100 units tall, with y down.
const TALL: f32 = 100.0;
const THICK: f32 = 19.0;
const THIN: f32 = 8.0;
const GAP: f32 = 7.0;

/// How far a serif reaches beyond its stroke, how deep it is, and how far it curves in.
const REACH: f32 = 9.0;
const SLAB: f32 = 4.0;
const BRACKET: f32 = 13.0;

fn width(letter: char) -> f32 {
    match letter {
        'M' => 124.0,
        'U' => 98.0,
        'S' => 70.0,
        'E' => 80.0,
        'N' => 104.0,
        'I' => 38.0,
        'G' => 100.0,
        'H' => 104.0,
        'T' => 92.0,
        'A' => 110.0,
        'P' => 86.0,
        'R' => 104.0,
        'Y' => 100.0,
        _ => 40.0,
    }
}

/// The name on two lines of the same width, with its top left corner here. `number` is the
/// game's own, such as "II". Returns how far down it reaches.
pub fn museum_night(
    ink: &mut Ink,
    number: &str,
    at: Vec2,
    across: f32,
    [first, second, third]: [Color; 3],
) -> f32 {
    const SPACE: f32 = 30.0;
    let tall = across / wide("MUSEUM", 1.0);
    let night = wide("NIGHT", 1.0) + SPACE / TALL;
    let taller = across / (night + wide(number, 1.0));
    carved(ink, "MUSEUM", at, tall, first);
    let below = at + vec2(0.0, tall * 1.2);
    carved(ink, "NIGHT", below, taller, second);
    carved(
        ink,
        number,
        below + vec2(night * taller, 0.0),
        taller,
        third,
    );
    below.y + taller
}

/// How wide a word is at a size, the height of its letters.
pub fn wide(text: &str, size: f32) -> f32 {
    let units: f32 = text.chars().map(|letter| width(letter) + GAP).sum();
    (units - GAP) * size / TALL
}

struct Chisel<'a> {
    ink: &'a mut Ink,
    /// The top left of the letter.
    at: Vec2,
    scale: f32,
    colour: Color,
}

impl Chisel<'_> {
    fn place(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(x, y) * self.scale
    }

    fn cut(&mut self, points: &[(f32, f32)]) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| self.place(x, y)).collect();
        self.ink.convex(&points, self.colour);
    }

    /// The end of an upright stroke. `way` is 1 at the foot of a letter and -1 at its head.
    fn serif(&mut self, x: f32, wide: f32, y: f32, way: f32) {
        let half = wide / 2.0;
        let edge = half + REACH;
        let (slab, waist) = (y - SLAB * way, y - (SLAB + BRACKET) * way);
        self.cut(&[
            (x - edge, y),
            (x + edge, y),
            (x + edge, slab),
            (x - edge, slab),
        ]);
        // Two slopes are enough to look like a curve.
        let bend = half + REACH * 0.3;
        let knee = y - (SLAB + BRACKET * 0.35) * way;
        self.cut(&[
            (x - edge, slab),
            (x + edge, slab),
            (x + bend, knee),
            (x - bend, knee),
        ]);
        self.cut(&[
            (x - bend, knee),
            (x + bend, knee),
            (x + half, waist),
            (x - half, waist),
        ]);
    }

    fn upright(&mut self, x: f32, wide: f32, top: f32, foot: f32) {
        let half = wide / 2.0;
        self.cut(&[
            (x - half, top),
            (x + half, top),
            (x + half, foot),
            (x - half, foot),
        ]);
    }

    /// An upright with a serif at both ends.
    fn stem(&mut self, x: f32, wide: f32) {
        self.upright(x, wide, 0.0, TALL);
        self.serif(x, wide, 0.0, -1.0);
        self.serif(x, wide, TALL, 1.0);
    }

    /// A level thin stroke from `left` to `right`, with its middle at `y`.
    fn arm(&mut self, left: f32, right: f32, y: f32) {
        let half = THIN / 2.0;
        self.cut(&[
            (left, y - half),
            (right, y - half),
            (right, y + half),
            (left, y + half),
        ]);
    }

    /// The wedge at the end of an arm, `tall` units up or down from its outer edge.
    fn beak(&mut self, x: f32, y: f32, tall: f32, back: f32) {
        self.cut(&[(x, y), (x + back * 0.2, y + tall), (x + back, y)]);
    }

    /// A stroke through these places, each with its own width.
    fn curve(&mut self, points: &[(f32, f32, f32)]) {
        const PIECES: usize = 7;
        let spot = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
        let mut way = Vec::new();
        for i in 0..points.len() as isize - 1 {
            let (a, b, c, d) = (spot(i - 1), spot(i), spot(i + 1), spot(i + 2));
            for piece in 0..PIECES {
                let t = piece as f32 / PIECES as f32;
                let blend = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
                };
                let at = self.place(blend(a.0, b.0, c.0, d.0), blend(a.1, b.1, c.1, d.1));
                way.push((at, blend(a.2, b.2, c.2, d.2)));
            }
        }
        let last = points[points.len() - 1];
        way.push((self.place(last.0, last.1), last.2));
        let line: Vec<Vec2> = way.iter().map(|(at, _)| *at).collect();
        let (scale, colour) = (self.scale, self.colour);
        self.ink.ribbon(&line, |i| (way[i].1 * scale, colour));
    }

    fn letter(&mut self, letter: char) {
        let half = THICK / 2.0;
        match letter {
            'I' => self.stem(19.0, THICK),
            'H' => {
                self.stem(20.0, THICK);
                self.stem(84.0, THICK);
                self.arm(20.0, 84.0, 47.0);
            }
            'N' => {
                self.upright(18.0, THIN, 6.0, TALL);
                self.serif(18.0, THIN, TALL, 1.0);
                self.upright(87.0, THIN, 0.0, TALL);
                self.serif(87.0, THIN, 0.0, -1.0);
                self.cut(&[(4.0, 0.0), (24.0, 0.0), (91.0, TALL), (80.0, TALL)]);
                self.cut(&[(1.0, 0.0), (24.0, 0.0), (26.0, SLAB), (1.0, SLAB)]);
            }
            'M' => {
                self.upright(17.0, THIN, 6.0, TALL);
                self.serif(17.0, THIN, TALL, 1.0);
                self.upright(104.0, THICK, 0.0, TALL);
                self.serif(104.0, THICK, TALL, 1.0);
                self.cut(&[(12.0, 0.0), (31.0, 0.0), (67.0, 84.0), (58.0, TALL)]);
                self.cut(&[(96.0, 0.0), (104.0, 0.0), (61.0, TALL), (56.0, 92.0)]);
                self.cut(&[(2.0, 0.0), (31.0, 0.0), (32.0, SLAB), (2.0, SLAB)]);
                self.cut(&[(94.0, 0.0), (122.0, 0.0), (122.0, SLAB), (94.0, SLAB)]);
            }
            'U' => {
                self.upright(20.0, THICK, 0.0, 62.0);
                self.serif(20.0, THICK, 0.0, -1.0);
                self.upright(81.0, THIN, 0.0, 62.0);
                self.serif(81.0, THIN, 0.0, -1.0);
                self.curve(&[
                    (20.0, 60.0, THICK),
                    (24.0, 79.0, THICK * 0.95),
                    (36.0, 92.0, THICK * 0.72),
                    (52.0, 97.0, THIN * 1.15),
                    (68.0, 92.0, THIN),
                    (78.0, 79.0, THIN),
                    (81.0, 60.0, THIN),
                ]);
            }
            'E' => {
                self.stem(20.0, THICK);
                self.arm(20.0, 72.0, THIN / 2.0);
                self.arm(20.0, 58.0, 48.0);
                self.arm(20.0, 75.0, TALL - THIN / 2.0);
                self.beak(72.0, 0.0, 28.0, -17.0);
                self.beak(77.0, TALL, -31.0, -19.0);
                self.cut(&[(50.0, 48.0), (60.0, 34.0), (60.0, 62.0)]);
            }
            'T' => {
                self.upright(46.0, THICK, 0.0, TALL);
                self.serif(46.0, THICK, TALL, 1.0);
                self.arm(5.0, 87.0, THIN / 2.0);
                self.beak(3.0, 0.0, 30.0, 18.0);
                self.beak(89.0, 0.0, 30.0, -18.0);
            }
            'S' => {
                self.curve(&[
                    (59.0, 20.0, 5.0),
                    (50.0, 7.0, THIN),
                    (34.0, 3.5, THIN),
                    (17.0, 10.0, THIN * 1.6),
                    (13.0, 26.0, THICK * 0.86),
                    (24.0, 40.0, THICK),
                    (45.0, 53.0, THICK * 1.06),
                    (57.0, 70.0, THICK * 0.92),
                    (53.0, 88.0, THIN * 1.7),
                    (36.0, 96.5, THIN),
                    (18.0, 92.0, THIN),
                    (8.0, 76.0, 5.0),
                ]);
                self.cut(&[(63.0, 0.0), (63.0, 31.0), (58.0, 31.0), (49.0, 6.0)]);
                self.cut(&[(4.0, TALL), (4.0, 66.0), (9.0, 66.0), (19.0, 94.0)]);
            }
            'G' => {
                self.curve(&[
                    (80.0, 24.0, 5.0),
                    (70.0, 9.0, THIN),
                    (52.0, 3.5, THIN),
                    (30.0, 10.0, THIN * 1.5),
                    (17.0, 28.0, THICK * 0.85),
                    (14.0, 50.0, THICK),
                    (17.0, 72.0, THICK * 0.85),
                    (30.0, 90.0, THIN * 1.5),
                    (52.0, 96.5, THIN),
                    (72.0, 93.0, THIN),
                    (83.0, 86.0, THIN),
                ]);
                self.cut(&[(85.0, 0.0), (85.0, 34.0), (80.0, 34.0), (69.0, 8.0)]);
                self.upright(82.0, THICK, 54.0, 91.0);
                self.serif(82.0, THICK, 54.0, -1.0);
                self.cut(&[(82.0 - half, 90.0), (82.0 + half, 90.0), (74.0, 98.0)]);
            }
            'A' => {
                self.cut(&[(44.0, 0.0), (58.0, 0.0), (98.0, TALL), (76.0, TALL)]);
                self.cut(&[(44.0, 0.0), (53.0, 12.0), (21.0, TALL), (12.0, TALL)]);
                self.arm(32.0, 74.0, 63.0);
                self.serif(16.0, THIN, TALL, 1.0);
                self.serif(87.0, THICK, TALL, 1.0);
            }
            'P' => {
                self.stem(20.0, THICK);
                self.bowl(80.0);
            }
            'R' => {
                self.stem(20.0, THICK);
                self.bowl(80.0);
                self.cut(&[(40.0, 52.0), (60.0, 52.0), (92.0, 94.0), (72.0, 97.0)]);
                self.cut(&[
                    (72.0, 95.0),
                    (91.0, 92.0),
                    (104.0, 96.0),
                    (104.0, TALL),
                    (76.0, TALL),
                ]);
            }
            'Y' => {
                self.upright(50.0, THICK, 48.0, TALL);
                self.serif(50.0, THICK, TALL, 1.0);
                self.cut(&[(10.0, 0.0), (32.0, 0.0), (59.0, 52.0), (42.0, 58.0)]);
                self.cut(&[(78.0, 0.0), (87.0, 0.0), (58.0, 56.0), (49.0, 50.0)]);
                self.serif(21.0, THICK, 0.0, -1.0);
                self.serif(82.0, THIN, 0.0, -1.0);
            }
            _ => {}
        }
    }

    /// The round part of a P or an R, out to `right`.
    fn bowl(&mut self, right: f32) {
        self.arm(20.0, 48.0, THIN / 2.0);
        self.arm(20.0, 48.0, 54.0);
        let middle = right - THICK / 2.0;
        self.curve(&[
            (46.0, THIN / 2.0, THIN),
            (60.0, 7.0, THIN * 1.4),
            (middle, 20.0, THICK * 0.9),
            (middle, 38.0, THICK * 0.9),
            (60.0, 51.0, THIN * 1.4),
            (46.0, 54.0, THIN),
        ]);
    }
}

/// Writes a word with the tops of its letters at `at.y`, standing out from the wall behind it.
pub fn carved(ink: &mut Ink, text: &str, at: Vec2, size: f32, colour: Color) {
    let scale = size / TALL;
    let dark = hex(0x120a34);
    // Its depth, then the light along its upper edges, then its face.
    let layers = [
        (vec2(6.0, 7.0), dark),
        (vec2(3.0, 3.5), dark),
        (vec2(1.5, 2.0), mix(colour, dark, 0.55)),
        (Vec2::ZERO, colour),
    ];
    for (off, colour) in layers {
        let mut x = at.x;
        for letter in text.chars() {
            let mut chisel = Chisel {
                ink,
                at: vec2(x, at.y) + off,
                scale,
                colour,
            };
            chisel.letter(letter);
            x += (width(letter) + GAP) * scale;
        }
    }
}
