//! How everything that moves is drawn: solid parts in planes of light, inside one dark line
//! and one glowing line that go round the whole of the figure.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::paint::{INK, LIGHT, VIOLET};
use crate::shared::ink::{Ink, Place, Shape, mix};
use crate::shared::model::{Lamp, Light, Tones};

pub type P = (f32, f32);

/// The moon, up and to the left, and violet where it does not reach.
const MOON: Light = Light {
    at: Vec2::ZERO,
    sun: LIGHT,
    shade: VIOLET,
};
const FROM: Vec2 = vec2(-0.6, -0.8);

/// A rope that ends wider than this goes on in another part.
const WIDE: f32 = 24.0;

/// The lines round a figure.
#[derive(Debug, Clone, Copy)]
pub struct Rim {
    pub dark: f32,
    pub glow: f32,
    pub colour: Color,
}

#[derive(Debug, Clone)]
enum Kind {
    /// A shape with light and shade, or a flat marking.
    Solid,
    Flat,
    /// A line, with its width at each point.
    Rope(Vec<f32>),
}

#[derive(Debug, Clone)]
struct Item {
    points: Vec<Vec2>,
    kind: Kind,
    colour: Color,
}

/// Parts, from the back to the front, already where they go in the picture. They are given in
/// a space of the figure's own, with y up.
#[derive(Debug, Clone)]
pub struct Figure {
    place: Place,
    items: Vec<Item>,
}

/// A curve through every point.
fn smooth(points: &[Vec2], closed: bool, scale: f32) -> Vec<Vec2> {
    let count = points.len() as i32;
    let at = |i: i32| {
        if closed {
            points[i.rem_euclid(count) as usize]
        } else {
            points[i.clamp(0, count - 1) as usize]
        }
    };
    let spans = if closed { count } else { count - 1 };
    let mut curve = Vec::with_capacity(spans.max(1) as usize * 3 + 1);
    for i in 0..spans {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let pieces = ((b.distance(c) * scale).sqrt() / 2.6)
            .round()
            .clamp(1.0, 4.0) as usize;
        for k in 0..pieces {
            curve.push(between(a, b, c, d, k as f32 / pieces as f32));
        }
    }
    if !closed {
        curve.push(points[points.len() - 1]);
    }
    curve
}

fn between(a: Vec2, b: Vec2, c: Vec2, d: Vec2, t: f32) -> Vec2 {
    let (t2, t3) = (t * t, t * t * t);
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
        + (b * 3.0 - a - c * 3.0 + d) * t3)
        * 0.5
}

/// A place on the curve through these points, and the way it goes there. `t` runs from 0 to 1.
pub fn along(points: &[P], t: f32) -> (Vec2, Vec2) {
    let last = points.len() as i32 - 1;
    let at = |i: i32| {
        let (x, y) = points[i.clamp(0, last) as usize];
        vec2(x, y)
    };
    let place = |t: f32| {
        let far = t.clamp(0.0, 1.0) * last as f32;
        let i = (far as i32).min(last - 1);
        between(at(i - 1), at(i), at(i + 1), at(i + 2), far - i as f32)
    };
    let way = place(t + 0.01) - place(t - 0.01);
    (place(t), way.normalize_or(Vec2::X))
}

fn spots(points: &[P]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

/// The right half of an outline, from top to bottom, made whole.
pub fn whole(half: &[P]) -> Vec<P> {
    let mut points = half.to_vec();
    let left = half.iter().rev().filter(|at| at.0 != 0.0);
    points.extend(left.map(|&(x, y)| (-x, y)));
    points
}

fn lamp() -> Lamp {
    Lamp {
        light: MOON,
        way: FROM,
    }
}

fn is_convex(points: &[Vec2]) -> bool {
    let count = points.len();
    let turn = |i: usize| {
        let [a, b, c] = [i, i + 1, i + 2].map(|k| points[k % count]);
        (b - a).perp_dot(c - b)
    };
    (0..count).all(|i| turn(i) >= -0.01) || (0..count).all(|i| turn(i) <= 0.01)
}

/// Fills any outline that does not cross itself.
pub fn fill(ink: &mut Ink, points: &[Vec2], colour: Color) {
    if is_convex(points) {
        ink.convex(points, colour);
    } else {
        let points: Vec<P> = points.iter().map(|at| (at.x, at.y)).collect();
        let place = Place::new(Vec2::ZERO).scaled(1.0, -1.0);
        ink.shape(&Shape::new(&points), &place, colour);
    }
}

impl Figure {
    pub fn placed(place: Place) -> Self {
        Self {
            place,
            items: Vec::new(),
        }
    }

    fn scale(&self) -> f32 {
        self.place.scale.y.abs()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn add(&mut self, points: &[Vec2], kind: Kind, colour: Color) {
        let points = points.iter().map(|&at| self.place.apply(at)).collect();
        self.items.push(Item {
            points,
            kind,
            colour,
        });
    }

    /// Where a place of its own is in the picture.
    pub fn at(&self, at: P) -> Vec2 {
        self.place.apply(vec2(at.0, at.1))
    }

    /// Draws a part in a space of its own. `angle` is anticlockwise.
    pub fn within(&mut self, at: P, angle: f32, scale: Vec2, draw: impl FnOnce(&mut Self)) {
        let outer = self.place;
        self.place = Place {
            at: outer.apply(vec2(at.0, at.1)),
            angle: outer.angle + angle * outer.scale.x.signum(),
            scale: outer.scale * scale,
        };
        draw(self);
        self.place = outer;
    }

    /// The same, only turned.
    pub fn turned(&mut self, at: P, angle: f32, draw: impl FnOnce(&mut Self)) {
        self.within(at, angle, Vec2::ONE, draw);
    }

    /// A solid with a soft outline through these points.
    pub fn coat(&mut self, points: &[P], colour: Color) {
        let points = smooth(&spots(points), true, self.scale());
        self.add(&points, Kind::Solid, colour);
    }

    /// A solid with straight edges.
    pub fn block(&mut self, points: &[P], colour: Color) {
        self.add(&spots(points), Kind::Solid, colour);
    }

    pub fn ball(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        let points = self.round(at, wide, high);
        self.add(&points, Kind::Solid, colour);
    }

    /// A flat marking with a soft outline, which no line goes round.
    pub fn patch(&mut self, points: &[P], colour: Color) {
        let points = smooth(&spots(points), true, self.scale());
        self.add(&points, Kind::Flat, colour);
    }

    pub fn chip(&mut self, points: &[P], colour: Color) {
        self.add(&spots(points), Kind::Flat, colour);
    }

    pub fn dot(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        if wide.max(high) * self.scale() > 0.4 {
            let points = self.round(at, wide, high);
            self.add(&points, Kind::Flat, colour);
        }
    }

    fn round(&self, at: P, wide: f32, high: f32) -> Vec<Vec2> {
        let count = ((wide.max(high) * self.scale()).sqrt() * 2.7).clamp(8.0, 30.0) as usize;
        (0..count)
            .map(|k| {
                let turn = Vec2::from_angle(k as f32 / count as f32 * TAU);
                vec2(at.0, at.1) + turn * vec2(wide, high)
            })
            .collect()
    }

    /// A soft line as thick as this at its ends, with a lit side.
    pub fn rope(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        let points = smooth(&spots(points), false, self.scale());
        let last = (points.len() - 1) as f32;
        let scale = self.scale();
        let widths = (0..points.len())
            .map(|k| (from + (to - from) * k as f32 / last) * scale)
            .collect();
        self.add(&points, Kind::Rope(widths), colour);
    }

    /// A marking: a line that no other goes round.
    pub fn mark(&mut self, points: &[P], wide: f32, colour: Color) {
        let points = smooth(&spots(points), false, self.scale());
        let half = wide / 2.0;
        let count = points.len();
        // It is stored as the outline of itself.
        let side = |i: usize| {
            let way = points[(i + 1).min(count - 1)] - points[i.saturating_sub(1)];
            way.normalize_or(Vec2::X).perp() * half
        };
        let there = (0..count).map(|i| points[i] + side(i));
        let back = (0..count).rev().map(|i| points[i] - side(i));
        let outline: Vec<Vec2> = there.chain(back).collect();
        self.add(&outline, Kind::Flat, colour);
    }

    /// An arm or a leg between two places, round at both ends.
    pub fn limb(&mut self, from: P, to: P, start: f32, end: f32, colour: Color) {
        let (a, b) = (vec2(from.0, from.1), vec2(to.0, to.1));
        let points = crate::shared::model::limb(a, b, start, end);
        self.add(&points, Kind::Solid, colour);
    }

    /// A long bone: two knobs with a waist between them.
    pub fn bone(&mut self, from: P, to: P, thick: f32, colour: Color) {
        let (a, b) = (vec2(from.0, from.1), vec2(to.0, to.1));
        let way = (b - a).normalize_or(Vec2::X);
        let (side, long) = (way.perp(), a.distance(b));
        let knob = (thick * 0.9).min(long * 0.3);
        let at = |along: f32, out: f32| a + way * along + side * out * thick;
        let points = [
            at(-0.3 * knob, 0.3),
            at(-0.5 * knob, 0.85),
            at(0.5 * knob, 1.05),
            at(knob * 1.5, 0.56),
            at(long - knob * 1.5, 0.5),
            at(long - 0.4 * knob, 0.95),
            at(long + 0.5 * knob, 0.8),
            at(long + 0.3 * knob, 0.0),
            at(long + 0.5 * knob, -0.8),
            at(long - 0.4 * knob, -0.95),
            at(long - knob * 1.5, -0.5),
            at(knob * 1.5, -0.56),
            at(0.5 * knob, -1.05),
            at(-0.5 * knob, -0.85),
        ];
        let points = smooth(&points, true, self.scale() * 0.7);
        self.add(&points, Kind::Solid, colour);
    }

    /// The lines round it, and nothing inside them.
    pub fn draw_rim(&self, ink: &mut Ink, rim: Rim) {
        if rim.glow > 0.0 {
            self.lines(ink, rim.dark + rim.glow, rim.colour);
        }
        if rim.dark > 0.0 {
            ink.hard = rim.glow > 0.0;
            self.lines(ink, rim.dark, INK);
            ink.hard = false;
        }
    }

    fn lines(&self, ink: &mut Ink, out: f32, colour: Color) {
        for item in &self.items {
            item.line(ink, out, colour);
        }
    }

    /// Everything, inside its lines. Each part has a line of its own as well if `inner` is more
    /// than nothing.
    pub fn draw(&self, ink: &mut Ink, rim: Rim, inner: f32) {
        self.draw_rim(ink, rim);
        for item in &self.items {
            if inner > 0.0 {
                ink.hard = true;
                item.line(ink, inner, INK);
                ink.hard = false;
            }
            item.paint(ink, None);
        }
    }

    /// The inside of everything with hard edges, which takes half the corners. For the many
    /// small pictures that are on show at once.
    pub fn draw_hard(&self, ink: &mut Ink) {
        ink.hard = true;
        for item in &self.items {
            item.paint(ink, None);
        }
        ink.hard = false;
    }

    /// Everything as it looks from far away: part of the way to the colour of the wall, with a
    /// thin line round it that is not as dark as those in front.
    pub fn draw_behind(&self, ink: &mut Ink, wall: Color, haze: f32) {
        ink.hard = true;
        self.lines(ink, 2.4, mix(wall, INK, 0.62));
        ink.hard = false;
        for item in &self.items {
            item.paint(ink, Some((wall, haze)));
        }
    }

    /// How far from here its farthest corner is.
    pub fn reach(&self, from: Vec2) -> f32 {
        let all = self.items.iter().flat_map(|item| &item.points);
        all.map(|at| at.distance(from)).fold(0.0, f32::max)
    }

    /// The corners of a rectangle round everything.
    pub fn bounds(&self) -> Option<(Vec2, Vec2)> {
        let all = self.items.iter().flat_map(|item| &item.points).copied();
        all.map(|at| (at, at))
            .reduce(|(low, high), (a, b)| (low.min(a), high.max(b)))
    }

    /// Everything in two flat colours, for the smallest pictures.
    pub fn draw_flat(&self, ink: &mut Ink, solid: Color, marks: Color) {
        ink.hard = true;
        for item in &self.items {
            match &item.kind {
                Kind::Solid => fill(ink, &item.points, solid),
                Kind::Flat => fill(ink, &item.points, marks),
                Kind::Rope(widths) => ink.ribbon(&item.points, |i| (widths[i].max(0.9), solid)),
            }
        }
        ink.hard = false;
    }
}

impl Item {
    /// Whatever is drawn after covers the inside of it.
    fn line(&self, ink: &mut Ink, out: f32, colour: Color) {
        match &self.kind {
            Kind::Solid => ink.stroke(&self.points, out * 2.0, colour, true),
            Kind::Rope(widths) => {
                // It goes past the ends as well.
                let mut points = self.points.clone();
                let last = points.len() - 1;
                let first = (points[0] - points[1]).normalize_or_zero();
                let end = (points[last] - points[last - 1]).normalize_or_zero();
                // One that goes on in another part has a wide end, and stops there.
                if widths[0] < WIDE {
                    points[0] += first * out;
                }
                if widths[last] < WIDE {
                    points[last] += end * out;
                }
                ink.ribbon(&points, |i| (widths[i] + out * 2.0, colour));
            }
            Kind::Flat => {}
        }
    }

    fn paint(&self, ink: &mut Ink, haze: Option<(Color, f32)>) {
        let far = |colour: Color| haze.map_or(colour, |(wall, much)| mix(colour, wall, much));
        let tones = lamp().tones(self.colour);
        let tones = Tones {
            rim: far(tones.rim),
            light: far(tones.light),
            base: far(tones.base),
            shade: far(tones.shade),
            deep: far(tones.deep),
        };
        match &self.kind {
            Kind::Flat => fill(ink, &self.points, far(self.colour)),
            Kind::Solid => {
                fill(ink, &self.points, tones.base);
                let first = (self.points[0], self.points[0]);
                let (low, high) = self
                    .points
                    .iter()
                    .fold(first, |(low, high), &at| (low.min(at), high.max(at)));
                let size = high - low;
                // One of many has light and shade only where it is large.
                let long = size.max_element() * if ink.hard { 0.4 } else { 1.0 };
                let thin = size.min_element().min(long * 0.7);
                if long > 7.0 {
                    ink.facet(&self.points, -FROM, 0.42, thin * 0.36, tones.shade);
                }
                if long > 90.0 {
                    ink.facet(&self.points, -FROM, 0.18, thin * 0.13, tones.deep);
                }
                if long > 34.0 {
                    ink.facet(&self.points, FROM, 0.24, thin * 0.2, tones.light);
                }
                if long > 70.0 {
                    ink.facet(&self.points, FROM, 0.3, 2.4, tones.rim);
                }
            }
            Kind::Rope(widths) => {
                let widest = widths.iter().copied().fold(0.0, f32::max);
                if widest < if ink.hard { 9.0 } else { 4.0 } {
                    let paint = mix(tones.base, tones.shade, 0.15);
                    ink.ribbon(&self.points, |i| (widths[i], paint));
                    return;
                }
                ink.ribbon(&self.points, |i| (widths[i], tones.shade));
                let lit: Vec<Vec2> = self
                    .points
                    .iter()
                    .zip(widths)
                    .map(|(&at, wide)| at + FROM * *wide * 0.16)
                    .collect();
                ink.ribbon(&lit, |i| (widths[i] * 0.62, tones.base));
                if widest > 12.0 {
                    let lit: Vec<Vec2> = self
                        .points
                        .iter()
                        .zip(widths)
                        .map(|(&at, wide)| at + FROM * *wide * 0.3)
                        .collect();
                    ink.ribbon(&lit, |i| (widths[i] * 0.2, tones.rim));
                }
            }
        }
    }
}

/// An open arc, bowed up by `lift`, for lids and mouths.
pub fn arc(at: P, wide: f32, lift: f32) -> Vec<P> {
    (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            (at.0 + (t * 2.0 - 1.0) * wide, at.1 + (t * PI).sin() * lift)
        })
        .collect()
}

/// Points round a circle.
pub fn ring(at: Vec2, radius: f32, count: usize) -> Vec<Vec2> {
    (0..count)
        .map(|k| at + Vec2::from_angle(k as f32 / count as f32 * TAU) * radius)
        .collect()
}
