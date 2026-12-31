//! What everything in the museum is drawn with: solids in planes of light, which can be drawn
//! first a little larger and in one colour, so that a whole figure has one bold outline.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, Shape, hex, mix};
use crate::shared::model::{Lamp, Light, Tones, limb};

pub const DARK: Color = hex(0x1a0d33);
pub const CREAM: Color = hex(0xfff2d6);
pub const GOLD: Color = hex(0xffc53d);

/// The outline of whatever can hurt, and of nothing else.
pub const DANGER: Color = hex(0xff3038);

/// The lamps are up and to the left.
const FROM: Vec2 = vec2(-0.6, -0.8);
const LAMP: Lamp = Lamp {
    light: Light {
        at: vec2(0.0, 0.0),
        sun: hex(0xfff0b8),
        shade: hex(0x74479c),
    },
    way: FROM,
};

pub type P = (f32, f32);

/// How a figure is painted this time.
#[derive(Debug, Clone, Copy)]
enum Pass {
    Paint,
    /// Everything solid in one colour, and larger all round by this many units of the picture.
    Edge(f32, Color),
}

/// Draws with y up, inside a place.
pub struct Brush<'a> {
    pub ink: &'a mut Ink,
    pub place: Place,
    pass: Pass,
    /// Whether markings have hard edges, which halves their corners. It suits small pictures:
    /// each marking lies on something that has a soft edge of its own.
    crisp: bool,
}

pub fn spot(at: P) -> Vec2 {
    vec2(at.0, at.1)
}

fn spots(points: &[P]) -> Vec<Vec2> {
    points.iter().map(|&at| spot(at)).collect()
}

/// A smooth curve through every point, with so many pieces between two of them.
pub fn curve(points: &[P], pieces: usize, closed: bool) -> Vec<Vec2> {
    let count = points.len() as i32;
    let at = |i: i32| {
        let i = if closed {
            i.rem_euclid(count)
        } else {
            i.clamp(0, count - 1)
        };
        spot(points[i as usize])
    };
    let spans = if closed { count } else { count - 1 };
    let mut line = Vec::with_capacity(spans as usize * pieces + 1);
    for i in 0..spans {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..pieces {
            let t = k as f32 / pieces as f32;
            let bend =
                (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t;
            line.push((b * 2.0 + (c - a) * t + bend) * 0.5);
        }
    }
    if !closed {
        line.push(at(count - 1));
    }
    line
}

/// The same outline, larger all round.
fn grown(points: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = points.len();
    let area: f32 = (0..count)
        .map(|i| points[i].perp_dot(points[(i + 1) % count]))
        .sum();
    let outward = if area > 0.0 { -by } else { by };
    (0..count)
        .map(|i| {
            let before = (points[i] - points[(i + count - 1) % count]).normalize_or_zero();
            let after = (points[(i + 1) % count] - points[i]).normalize_or_zero();
            let side = (before + after).normalize_or(before).perp();
            points[i] + side * outward / side.dot(before.perp()).max(0.55)
        })
        .collect()
}

fn bulges(points: &[Vec2]) -> bool {
    let count = points.len();
    let turn = |i: usize| {
        let (a, b, c) = (points[i], points[(i + 1) % count], points[(i + 2) % count]);
        (b - a).perp_dot(c - b)
    };
    let way = turn(0).signum();
    (0..count).all(|i| turn(i) * way >= -0.01)
}

/// Fills any outline, given in units of the picture.
pub fn fill(ink: &mut Ink, points: &[Vec2], colour: Color) {
    if bulges(points) {
        ink.convex(points, colour);
        return;
    }
    let turned: Vec<P> = points.iter().map(|at| (at.x, -at.y)).collect();
    ink.shape(&Shape::new(&turned), &Place::new(Vec2::ZERO), colour);
}

pub fn tones(colour: Color) -> Tones {
    LAMP.tones(colour)
}

impl<'a> Brush<'a> {
    pub fn new(ink: &'a mut Ink, at: Vec2, scale: f32) -> Self {
        Self {
            ink,
            place: Place::new(at).scaled(scale, scale),
            pass: Pass::Paint,
            crisp: false,
        }
    }

    /// For something small, of which there may be many.
    pub fn small(ink: &'a mut Ink, at: Vec2, scale: f32) -> Self {
        Self {
            crisp: true,
            ..Self::new(ink, at, scale)
        }
    }

    pub fn facing(mut self, side: f32) -> Self {
        self.place.scale.x *= side;
        self
    }

    pub fn turned(mut self, angle: f32) -> Self {
        self.place.angle += angle * self.place.scale.x.signum();
        self
    }

    /// Everything solid in one colour, and larger by `grow`.
    pub fn flat(mut self, grow: f32, colour: Color) -> Self {
        self.pass = Pass::Edge(grow, colour);
        self
    }

    /// Draws the same figure with each of these outlines under it, and then as it is.
    pub fn outlined(&mut self, edges: &[(f32, Color)], draw: impl Fn(&mut Brush)) {
        for (k, &(grow, colour)) in edges.iter().enumerate() {
            // Only the outermost needs a soft edge of its own.
            self.ink.hard = k > 0 && self.crisp;
            draw(&mut Brush {
                ink: self.ink,
                place: self.place,
                pass: Pass::Edge(grow, colour),
                crisp: self.crisp,
            });
            self.ink.hard = false;
        }
        draw(self);
    }

    pub fn within(&mut self, at: P, angle: f32, scale: P, draw: impl FnOnce(&mut Brush)) {
        let outer = self.place;
        draw(&mut Brush {
            place: Place {
                at: outer.apply(spot(at)),
                angle: outer.angle + angle * outer.scale.x.signum(),
                scale: outer.scale * spot(scale),
            },
            ink: self.ink,
            pass: self.pass,
            crisp: self.crisp,
        });
    }

    /// The same brush, for a tool that wants one of its own.
    pub fn again(&mut self) -> Brush<'_> {
        Brush {
            ink: self.ink,
            place: self.place,
            pass: self.pass,
            crisp: self.crisp,
        }
    }

    /// Units of the picture for each unit of this drawing.
    pub fn size(&self) -> f32 {
        self.place.scale.y.abs()
    }

    pub fn is_edge(&self) -> bool {
        matches!(self.pass, Pass::Edge(..))
    }

    fn placed(&self, points: &[Vec2]) -> Vec<Vec2> {
        points.iter().map(|&at| self.place.apply(at)).collect()
    }

    /// A solid with straight edges: its colour, a shaded side, a lit one, and a rim if it is
    /// large enough to have one.
    pub fn block(&mut self, points: &[P], colour: Color) {
        self.solid(&spots(points), colour);
    }

    /// A smooth outline, without the points that would not be missed.
    fn outline(&self, points: &[P]) -> Vec<Vec2> {
        let pieces = if self.size() > 1.2 { 4 } else { 2 };
        let line = curve(points, pieces, true);
        if !self.crisp {
            return line;
        }
        let near = 0.55 / self.size();
        let mut kept = vec![line[0]];
        for i in 1..line.len() {
            let (last, next) = (kept[kept.len() - 1], line[(i + 1) % line.len()]);
            let way = (next - last).normalize_or_zero();
            if (line[i] - last).perp_dot(way).abs() > near || way == Vec2::ZERO {
                kept.push(line[i]);
            }
        }
        if kept.len() < 4 { line } else { kept }
    }

    /// The same with a soft outline.
    pub fn coat(&mut self, points: &[P], colour: Color) {
        let points = self.outline(points);
        self.solid(&points, colour);
    }

    pub fn solid(&mut self, points: &[Vec2], colour: Color) {
        let points = self.placed(points);
        if let Pass::Edge(grow, paint) = self.pass {
            fill(self.ink, &grown(&points, grow), paint);
            return;
        }
        let (low, high) = points
            .iter()
            .fold((points[0], points[0]), |(low, high), &at| {
                (low.min(at), high.max(at))
            });
        let (long, thin) = ((high - low).max_element(), (high - low).min_element());
        let tones = tones(colour);
        // The smallest bits of a small picture are spared soft edges too.
        self.ink.hard = self.crisp && long < 15.0;
        fill(self.ink, &points, tones.base);
        self.ink.hard = self.crisp;
        if long > if self.crisp { 11.0 } else { 7.0 } {
            let deep = (thin * 0.4).max(1.6);
            self.ink.facet(&points, -FROM, 0.4, deep, tones.shade);
        }
        if long > 90.0 {
            self.ink
                .facet(&points, -FROM, 0.18, thin * 0.14, tones.deep);
        }
        if long > 26.0 {
            self.ink
                .facet(&points, FROM, 0.26, thin * 0.24, tones.light);
        }
        if long > 60.0 {
            self.ink.facet(&points, FROM, 0.3, 2.6, tones.rim);
        }
        self.ink.hard = false;
    }

    /// A flat marking on something solid, with straight edges.
    pub fn mark(&mut self, points: &[P], colour: Color) {
        self.paint(&spots(points), colour);
    }

    /// The same with a soft outline.
    pub fn patch(&mut self, points: &[P], colour: Color) {
        let points = self.outline(points);
        self.paint(&points, colour);
    }

    fn paint(&mut self, points: &[Vec2], colour: Color) {
        if !self.is_edge() {
            let points = self.placed(points);
            self.ink.hard = self.crisp;
            fill(self.ink, &points, colour);
            self.ink.hard = false;
        }
    }

    /// A flat round marking.
    pub fn dot(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        let points = self.oval(at, wide, high);
        self.paint(&points, colour);
    }

    pub fn ball(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        let points = self.oval(at, wide, high);
        self.solid(&points, colour);
    }

    fn oval(&self, at: P, wide: f32, high: f32) -> Vec<Vec2> {
        let size = wide.max(high) * self.size();
        let count = (size.sqrt() * 4.2).clamp(6.0, 32.0) as usize;
        (0..count)
            .map(|k| {
                let turn = Vec2::from_angle(k as f32 / count as f32 * TAU);
                spot(at) + turn * vec2(wide, high)
            })
            .collect()
    }

    /// A length of arm or leg, round at both ends.
    pub fn limb(&mut self, from: P, to: P, start: f32, end: f32, colour: Color) {
        self.solid(&limb(spot(from), spot(to), start, end), colour);
    }

    /// A tail, a rope or a rib: a soft line with a lit side.
    pub fn tube(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        let pieces = if self.size() > 1.2 { 6 } else { 3 };
        self.pipe(&curve(points, pieces, false), from, to, colour);
    }

    pub fn pipe(&mut self, line: &[Vec2], from: f32, to: f32, colour: Color) {
        let size = self.size();
        let line = self.placed(line);
        let last = (line.len() - 1) as f32;
        let wide = |i: usize| (from + (to - from) * i as f32 / last) * size;
        if let Pass::Edge(grow, paint) = self.pass {
            self.ink.ribbon(&line, |i| (wide(i) + grow * 2.0, paint));
            return;
        }
        let tones = tones(colour);
        if from.max(to) * size < 4.0 {
            self.ink.ribbon(&line, |i| (wide(i), tones.base));
            return;
        }
        self.ink
            .ribbon(&line, |i| (wide(i), mix(tones.base, tones.shade, 0.8)));
        let lit: Vec<Vec2> = line
            .iter()
            .enumerate()
            .map(|(i, &at)| at + FROM * wide(i) * 0.17)
            .collect();
        self.ink.hard = self.crisp;
        self.ink.ribbon(&lit, |i| (wide(i) * 0.58, tones.light));
        self.ink.hard = false;
    }

    /// A marking: a soft line, as thick all along.
    pub fn line(&mut self, points: &[P], wide: f32, colour: Color) {
        // Whatever is thinner than this would only be a blur.
        if !self.is_edge() && wide * self.size() > 0.75 {
            let (wide, line) = (wide * self.size(), self.placed(&spots(points)));
            self.ink.hard = self.crisp;
            self.ink.stroke(&line, wide, colour, false);
            self.ink.hard = false;
        }
    }
}

/// A brush for a figure, which has hard markings only while it is small.
pub fn brush(ink: &mut Ink, at: Vec2, scale: f32) -> Brush<'_> {
    if scale < 0.65 {
        Brush::small(ink, at, scale)
    } else {
        Brush::new(ink, at, scale)
    }
}
