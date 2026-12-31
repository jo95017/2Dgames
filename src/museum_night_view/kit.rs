//! The brush that every figure and every bone is painted with, and the colours of the night.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, Shape, hex, mix};
use crate::shared::model::{Lamp, Light, Tones, limb, oval};

pub type P = (f32, f32);

/// The darkest lines.
pub const DARK: Color = hex(0x120a30);
pub const CREAM: Color = hex(0xfff2d4);
pub const GOLD: Color = hex(0xffc848);
pub const BRASS: Color = hex(0xe09a34);
pub const IVORY: Color = hex(0xffeccc);
pub const SCARLET: Color = hex(0xe8243c);
/// Moonlight, and lamplight.
pub const MOON: Color = hex(0x8cb0ff);
pub const WARM: Color = hex(0xffc060);

/// Moonlight comes in from the upper left, and whatever is out of it is violet.
const LIGHT: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff4cc),
    shade: hex(0x7454b0),
};

pub fn lamp() -> Lamp {
    Lamp {
        light: LIGHT,
        way: vec2(-0.6, -0.8),
    }
}

/// How a figure is painted. Whatever must be found at a glance is painted twice: first its
/// edge, then itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    Whole,
    /// Only a line round every part, this wide and in this colour.
    Edge(f32, Color),
    /// All in one colour, for a shape that is still to be filled in.
    Flat(Color),
}

/// Draws in a space of its own: y is up, and x is the way that a figure faces.
pub struct Brush<'a> {
    pub ink: &'a mut Ink,
    pub place: Place,
    pub paint: Paint,
}

fn spots(points: &[P]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

/// A curve through every point, with so many pieces between two of them.
pub fn smooth(points: &[Vec2], closed: bool, pieces: impl Fn(f32) -> usize) -> Vec<Vec2> {
    let count = points.len() as i32;
    let at = |i: i32| {
        let i = if closed {
            i.rem_euclid(count)
        } else {
            i.clamp(0, count - 1)
        };
        points[i as usize]
    };
    let spans = if closed { count } else { count - 1 };
    let mut line = Vec::with_capacity(spans as usize * 3 + 1);
    for i in 0..spans {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let steps = pieces(b.distance(c)).max(1);
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let bend = (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t;
            let twist = (b * 3.0 - a - c * 3.0 + d) * t * t * t;
            line.push((b * 2.0 + (c - a) * t + bend + twist) * 0.5);
        }
    }
    if !closed {
        line.push(at(count - 1));
    }
    line
}

/// The part of a polygon that is inside another. Neither has any hollows.
pub fn clip(points: &[Vec2], within: &[Vec2]) -> Vec<Vec2> {
    let area: f32 = (0..within.len())
        .map(|i| within[i].perp_dot(within[(i + 1) % within.len()]))
        .sum();
    let mut left = points.to_vec();
    for i in 0..within.len() {
        let (from, to) = (within[i], within[(i + 1) % within.len()]);
        let side = |at: Vec2| (to - from).perp_dot(at - from) * area.signum();
        let mut kept = Vec::with_capacity(left.len() + 2);
        for k in 0..left.len() {
            let (a, b) = (left[k], left[(k + 1) % left.len()]);
            let (near, far) = (side(a), side(b));
            if near >= 0.0 {
                kept.push(a);
            }
            if near * far < 0.0 {
                kept.push(a.lerp(b, near / (near - far)));
            }
        }
        left = kept;
    }
    left
}

fn extent(points: &[Vec2]) -> Vec2 {
    let (low, high) = points
        .iter()
        .fold((points[0], points[0]), |(low, high), &at| {
            (low.min(at), high.max(at))
        });
    high - low
}

impl<'a> Brush<'a> {
    pub fn new(ink: &'a mut Ink, at: Vec2, scale: Vec2) -> Self {
        Self {
            ink,
            place: Place::new(at).scaled(scale.x, scale.y),
            paint: Paint::Whole,
        }
    }

    /// Units of the picture for each unit of this drawing.
    pub fn scale(&self) -> f32 {
        self.place.scale.y.abs()
    }

    pub fn tones(&self, colour: Color) -> Tones {
        lamp().tones(colour)
    }

    /// Paints the whole of something, with a dark edge round it if `edge` is more than none.
    pub fn edged(&mut self, edge: f32, draw: impl Fn(&mut Brush)) {
        if edge > 0.0 && self.paint == Paint::Whole {
            self.paint = Paint::Edge(edge, DARK);
            draw(self);
            self.paint = Paint::Whole;
        }
        draw(self);
    }

    /// Draws a part in a space of its own. `angle` is anticlockwise.
    pub fn within(&mut self, at: P, angle: f32, size: Vec2, draw: impl FnOnce(&mut Brush)) {
        let outer = self.place;
        let place = Place {
            at: outer.apply(vec2(at.0, at.1)),
            angle: outer.angle + angle * outer.scale.x.signum(),
            scale: outer.scale * size,
        };
        draw(&mut Brush {
            ink: self.ink,
            place,
            paint: self.paint,
        });
    }

    pub fn turned(&mut self, at: P, angle: f32, draw: impl FnOnce(&mut Brush)) {
        self.within(at, angle, Vec2::ONE, draw);
    }

    fn pieces(&self) -> impl Fn(f32) -> usize + use<> {
        let scale = self.scale();
        move |long| ((long * scale).sqrt() / 2.6).round().clamp(1.0, 5.0) as usize
    }

    /// A solid with a soft outline through these points: its colour, a shaded side and a lit
    /// one, each with a hard edge.
    pub fn form(&mut self, points: &[P], colour: Color) {
        let points = smooth(&spots(points), true, self.pieces());
        self.solid(&points, colour);
    }

    /// The same with straight edges.
    pub fn block(&mut self, points: &[P], colour: Color) {
        self.solid(&spots(points), colour);
    }

    pub fn oval(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        let points = self.round(at, wide, high);
        self.solid(&points, colour);
    }

    fn round(&self, at: P, wide: f32, high: f32) -> Vec<Vec2> {
        let scale = self.scale().max(0.01);
        oval(Vec2::ZERO, vec2(wide, high) * scale)
            .into_iter()
            .map(|point| vec2(at.0, at.1) + point / scale)
            .collect()
    }

    /// A length of arm or leg, round at both ends.
    pub fn limb(&mut self, from: P, to: P, start: f32, end: f32, colour: Color) {
        let points = limb(vec2(from.0, from.1), vec2(to.0, to.1), start, end);
        self.solid(&points, colour);
    }

    fn solid(&mut self, points: &[Vec2], colour: Color) {
        let placed: Vec<Vec2> = points.iter().map(|&at| self.place.apply(at)).collect();
        let size = extent(&placed);
        let (long, thin) = (size.max_element(), size.min_element());
        if long < 1.6 {
            return;
        }
        if let Paint::Edge(wide, paint) = self.paint {
            self.ink.hard = true;
            self.ink.stroke(&placed, wide * 2.0, paint, true);
            self.ink.hard = false;
            return;
        }
        let tones = self.tones(colour);
        let base = match self.paint {
            Paint::Flat(paint) => paint,
            _ => tones.base,
        };
        self.fill(points, base);
        if self.paint != Paint::Whole {
            return;
        }
        let from = lamp().way;
        // Hard inner edges halve the cost of what is too small for them to be seen.
        self.ink.hard = long < 30.0;
        if long > 6.0 {
            let deep = thin.max(long * 0.12);
            self.ink
                .facet(&placed, -from, 0.42, deep * 0.36, tones.shade);
        }
        if long > 90.0 {
            self.ink.facet(&placed, -from, 0.2, thin * 0.14, tones.deep);
        }
        if long > 26.0 {
            self.ink.facet(&placed, from, 0.26, thin * 0.2, tones.light);
        }
        if long > 80.0 {
            self.ink.facet(&placed, from, 0.3, 2.4, tones.rim);
        }
        self.ink.hard = false;
    }

    fn fill(&mut self, points: &[Vec2], colour: Color) {
        let points: Vec<P> = points.iter().map(|at| (at.x, at.y)).collect();
        self.ink.shape(&Shape::new(&points), &self.place, colour);
    }

    /// A marking on something: it has no light of its own, and no edge.
    pub fn mark(&mut self, points: &[P], colour: Color) {
        if self.paint == Paint::Whole {
            self.fill(&spots(points), colour);
        }
    }

    /// The same with a soft outline.
    pub fn patch(&mut self, points: &[P], colour: Color) {
        if self.paint == Paint::Whole {
            let points = smooth(&spots(points), true, self.pieces());
            self.fill(&points, colour);
        }
    }

    pub fn dot(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        if self.paint == Paint::Whole && wide.max(high) * self.scale() > 0.7 {
            let points = self.round(at, wide, high);
            self.fill(&points, colour);
        }
    }

    /// A soft line that is as thick as `from` at one end and `to` at the other.
    pub fn line(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        if self.paint == Paint::Whole && from.max(to) * self.scale() > 0.5 {
            self.ribbon(points, |t| from + (to - from) * t, 0.0, colour);
        }
    }

    fn ribbon(&mut self, points: &[P], wide: impl Fn(f32) -> f32, off: f32, colour: Color) {
        let line = smooth(&spots(points), false, self.pieces());
        let last = (line.len() - 1) as f32;
        let scale = self.scale();
        let way = lamp().way;
        let placed: Vec<Vec2> = line
            .iter()
            .enumerate()
            .map(|(k, &at)| self.place.apply(at) + way * wide(k as f32 / last) * off * scale)
            .collect();
        self.ink
            .ribbon(&placed, |k| (wide(k as f32 / last) * scale, colour));
    }

    /// A rib, a rope, a horn or a tail: a soft line with a lit side.
    pub fn tube(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        let wide = |t: f32| from + (to - from) * t;
        match self.paint {
            Paint::Edge(edge, paint) => {
                let more = edge * 2.0 / self.scale();
                self.ribbon(points, |t| wide(t) + more, 0.0, paint);
            }
            Paint::Flat(paint) => self.ribbon(points, wide, 0.0, paint),
            Paint::Whole => {
                let tones = self.tones(colour);
                if from.max(to) * self.scale() < 3.0 {
                    self.ribbon(points, wide, 0.0, mix(tones.base, tones.shade, 0.25));
                    return;
                }
                self.ribbon(points, wide, 0.0, tones.shade);
                self.ribbon(points, |t| wide(t) * 0.62, 0.16, tones.base);
                if from.max(to) * self.scale() > 9.0 {
                    self.ribbon(points, |t| wide(t) * 0.24, 0.3, tones.rim);
                }
            }
        }
    }
}
