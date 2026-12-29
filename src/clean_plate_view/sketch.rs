//! Cartoon drawing: groups of rounded shapes that share one dark outline, and faces.

use macroquad::prelude::{Color, Vec2, vec2};

use super::palette::{INK, PINK, WHITE};
use crate::shared::ink::{Ink, Place, fade, mix};
use crate::shared::lettering::{Align, Lettering, Style};

/// The usual thickness of an outline.
pub const LINE: f32 = 3.5;

/// One rounded piece of a drawing, with y up.
#[derive(Clone, Copy)]
pub enum Part<'a> {
    /// Middle, radii and tilt.
    Oval(Vec2, Vec2, f32, Color),
    /// Corners in anticlockwise order, and how far they are rounded. No hollows.
    Slab(&'a [Vec2], f32, Color),
    /// A thick line with round ends.
    Bar(Vec2, Vec2, f32, Color),
}

pub fn dot(x: f32, y: f32, radius: f32, colour: Color) -> Part<'static> {
    oval(x, y, radius, radius, colour)
}

pub fn oval(x: f32, y: f32, across: f32, up: f32, colour: Color) -> Part<'static> {
    Part::Oval(vec2(x, y), vec2(across, up), 0.0, colour)
}

pub fn bar(from: (f32, f32), to: (f32, f32), width: f32, colour: Color) -> Part<'static> {
    Part::Bar(from.into(), to.into(), width, colour)
}

/// A box as four corners, for a slab.
pub fn corners(left: f32, bottom: f32, right: f32, top: f32) -> [Vec2; 4] {
    [
        vec2(left, bottom),
        vec2(right, bottom),
        vec2(right, top),
        vec2(left, top),
    ]
}

/// Draws around a point, turned and stretched as `place` says.
pub struct Pen<'a> {
    pub ink: &'a mut Ink,
    pub place: Place,
    /// A colour that everything is tinted towards, and how far.
    pub wash: Option<(Color, f32)>,
}

impl<'a> Pen<'a> {
    pub fn new(ink: &'a mut Ink, at: Vec2) -> Self {
        Self::with(ink, Place::new(at))
    }

    pub fn with(ink: &'a mut Ink, place: Place) -> Self {
        Self {
            ink,
            place,
            wash: None,
        }
    }

    pub fn washed(self, colour: Color, much: f32) -> Self {
        Self {
            wash: Some((colour, much)),
            ..self
        }
    }

    /// Draws in a smaller place of its own.
    pub fn within(&mut self, at: Vec2, scale: f32, angle: f32) -> Pen<'_> {
        let place = Place {
            at: self.place.apply(at),
            angle: self.place.angle + angle,
            scale: self.place.scale * scale,
        };
        Pen {
            ink: self.ink,
            place,
            wash: self.wash,
        }
    }

    fn tint(&self, colour: Color) -> Color {
        match self.wash {
            Some((wash, much)) => Color {
                a: colour.a,
                ..mix(colour, wash, much)
            },
            None => colour,
        }
    }

    /// Draws parts one over another with no outline.
    pub fn parts(&mut self, parts: &[Part]) {
        for part in parts {
            self.part(part, 0.0, None);
        }
    }

    /// Draws parts as one figure with an outline around the whole of it.
    pub fn figure(&mut self, parts: &[Part]) {
        self.figure_with(parts, LINE);
    }

    pub fn figure_with(&mut self, parts: &[Part], line: f32) {
        for part in parts {
            self.part(part, line, Some(INK));
        }
        self.parts(parts);
    }

    fn part(&mut self, part: &Part, grow: f32, colour: Option<Color>) {
        let mut points = Vec::with_capacity(32);
        let scale = self.place.scale.abs().max_element();
        let own = match *part {
            Part::Oval(at, radii, tilt, own) => {
                let radii = radii + grow;
                let turn = Vec2::from_angle(tilt);
                let size = radii.max_element() * scale;
                let count = (size.sqrt() * 3.7).clamp(9.0, 76.0) as usize;
                points.extend((0..count).map(|i| {
                    let way = Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU);
                    at + turn.rotate(way * radii)
                }));
                own
            }
            Part::Slab(corners, round, own) => {
                rounded(corners, round + grow, scale, &mut points);
                own
            }
            Part::Bar(from, to, width, own) => {
                rounded(&[from, to], width / 2.0 + grow, scale, &mut points);
                own
            }
        };
        for point in &mut points {
            *point = self.place.apply(*point);
        }
        let colour = self.tint(colour.unwrap_or(own));
        self.ink.convex(&points, colour);
    }

    /// A line through several places, with a round end at each.
    pub fn curve(&mut self, points: &[Vec2], width: f32, colour: Color) {
        let placed: Vec<Vec2> = points.iter().map(|&p| self.place.apply(p)).collect();
        let scale = self.place.scale.abs().min_element();
        let colour = self.tint(colour);
        self.ink.stroke(&placed, width * scale, colour, false);
        for end in [placed.first(), placed.last()].into_iter().flatten() {
            self.ink.circle(*end, width * scale / 2.0, colour);
        }
    }
}

/// Points around a polygon whose corners are rounded outwards by `radius`, enough of them
/// to look smooth when drawn at `scale`.
fn rounded(corners: &[Vec2], radius: f32, scale: f32, points: &mut Vec<Vec2>) {
    let count = corners.len();
    for (i, &at) in corners.iter().enumerate() {
        let came = at - corners[(i + count - 1) % count];
        let onward = corners[(i + 1) % count] - at;
        let from = vec2(came.y, -came.x).to_angle();
        let turn = came.angle_between(onward);
        // A line's two ends turn right round, which either way of measuring may give.
        let turn = if count == 2 {
            std::f32::consts::PI
        } else {
            turn.max(0.0)
        };
        let size = radius * scale;
        let pieces = (turn * size.max(1.0).sqrt() * 0.8).ceil().clamp(1.0, 14.0) as usize;
        for k in 0..=pieces {
            let angle = from + turn * k as f32 / pieces as f32;
            points.push(at + Vec2::from_angle(angle) * radius);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Happy,
    /// Eyes shut with delight.
    Joy,
    /// Up to no good.
    Cheeky,
    Worried,
    /// Mouth wide open.
    Gasp,
    Hurt,
}

/// A face about 30 units wide, with its eyes towards `look`.
pub fn face(pen: &mut Pen, mood: Mood, look: Vec2) {
    let look = look.clamp_length_max(1.0) * vec2(2.4, 2.4);
    for side in [-1.0, 1.0] {
        let x = side * 8.5;
        match mood {
            Mood::Joy => {
                let arc = |k: f32| vec2(x + 5.0 * k, 3.0 + 5.0 * (1.0 - k * k));
                pen.curve(&[-1.0, -0.65, -0.3, 0.0, 0.3, 0.65, 1.0].map(arc), 3.2, INK);
            }
            Mood::Hurt => {
                pen.curve(&[vec2(x - 4.5, 9.5), vec2(x + 4.5, 1.5)], 3.2, INK);
                pen.curve(&[vec2(x - 4.5, 1.5), vec2(x + 4.5, 9.5)], 3.2, INK);
            }
            _ => {
                let wide = if mood == Mood::Gasp { 1.15 } else { 1.0 };
                pen.parts(&[
                    oval(x, 6.0, 7.6 * wide, 9.2 * wide, INK),
                    oval(x, 6.0, 5.8 * wide, 7.4 * wide, WHITE),
                    oval(x + look.x, 5.5 + look.y, 3.5, 4.4, INK),
                    dot(x + look.x + 1.2, 7.5 + look.y, 1.4, WHITE),
                ]);
            }
        }
        match mood {
            Mood::Cheeky => pen.curve(
                &[vec2(x - side * 6.5, 13.0), vec2(x + side * 6.5, 18.0)],
                3.4,
                INK,
            ),
            Mood::Worried => pen.curve(
                &[vec2(x - side * 5.0, 19.0), vec2(x + side * 6.0, 15.5)],
                2.8,
                INK,
            ),
            Mood::Happy | Mood::Joy => {
                pen.parts(&[oval(side * 16.5, -3.5, 4.2, 2.8, fade(PINK, 0.85))]);
            }
            Mood::Gasp | Mood::Hurt => {}
        }
    }

    let smile = |wide: f32, deep: f32, y: f32| {
        [-1.0, -0.8, -0.55, -0.28, 0.0, 0.28, 0.55, 0.8, 1.0]
            .map(|k: f32| vec2(wide * k, y - deep * (1.0 - k * k)))
    };
    match mood {
        Mood::Happy => pen.curve(&smile(6.5, 5.0, -5.0), 3.0, INK),
        Mood::Joy => {
            let mouth = [
                vec2(-6.5, -5.0),
                vec2(-3.5, -10.0),
                vec2(3.5, -10.0),
                vec2(6.5, -5.0),
            ];
            pen.parts(&[
                Part::Slab(&mouth, 2.6, INK),
                oval(0.0, -10.0, 4.0, 2.2, super::palette::TOMATO),
            ]);
        }
        Mood::Cheeky => {
            let grin = [vec2(-6.0, -6.0), vec2(3.0, -10.0), vec2(7.0, -4.5)];
            pen.parts(&[Part::Slab(&grin, 2.4, INK), Part::Slab(&grin, 0.4, WHITE)]);
        }
        Mood::Worried => pen.curve(&smile(5.0, -3.5, -9.0), 3.0, INK),
        Mood::Gasp => pen.parts(&[oval(0.0, -8.5, 4.4, 5.6, INK)]),
        Mood::Hurt => {
            let wave = [-7.0, -3.5, 0.0, 3.5, 7.0]
                .map(|x: f32| vec2(x, -8.0 + if x.abs() == 3.5 { 2.5 } else { -1.0 }));
            pen.curve(&wave, 3.0, INK);
        }
    }
}

/// A soft shadow on the table under something.
pub fn shadow(ink: &mut Ink, at: Vec2, across: f32) {
    ink.ellipse(at, vec2(across, across * 0.34), fade(INK, 0.16));
}

/// Letters with a dark outline and a drop of shade below. Each outline is the same letter,
/// larger and heavier by just enough to stand `line` units proud all the way round.
pub fn label(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style, line: f32) {
    let own = Style {
        align: Align::Left,
        ..*style
    };
    let size = style.size + line * 2.0;
    let dark = Style {
        size,
        weight: (style.size * style.weight + line * 2.0) / size,
        colour: fade(INK, style.colour.a),
        ..own
    };
    let left = at.x
        - match style.align {
            Align::Left => 0.0,
            Align::Centre => letters.width(text, style) / 2.0,
            Align::Right => letters.width(text, style),
        };

    // Every outline goes down before any face, so that none covers its neighbour.
    for (drop, front) in [(line * 0.6, false), (0.0, false), (0.0, true)] {
        let mut x = left;
        for letter in text.chars() {
            let mut shape = [0; 4];
            let shape: &str = letter.encode_utf8(&mut shape);
            let wide = letters.width(shape, &own);
            if front {
                letters.write(ink, shape, vec2(x, at.y), &own);
            } else {
                let over = letters.width(shape, &dark) - wide;
                let corner = vec2(x - over / 2.0, at.y - line + drop);
                letters.write(ink, shape, corner, &dark);
            }
            x += wide + style.size * (0.14 + style.spread);
        }
    }
}

/// A rounded card with an outline, for gauges.
pub fn card(ink: &mut Ink, corner: Vec2, size: Vec2, colour: Color) {
    let round = 12.0;
    let middle = corner + size / 2.0;
    let half = size / 2.0 - round;
    let mut pen = Pen::new(ink, middle);
    let edge = corners(-half.x, -half.y, half.x, half.y);
    pen.within(vec2(4.0, -5.0), 1.0, 0.0)
        .parts(&[Part::Slab(&edge, round + LINE, fade(INK, 0.3))]);
    pen.figure(&[Part::Slab(&edge, round, colour)]);
}

/// Overshoots a little and settles at 1: how things pop up.
pub fn pop(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 + (-(6.0 * t)).exp() * -(t * 9.0).cos()
}
