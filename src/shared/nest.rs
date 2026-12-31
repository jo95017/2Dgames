//! Figures built from parts inside parts, each lit according to the size that it is shown at.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{Place, mix};
use super::model::Pen;

/// Whatever is smaller than this on the screen is left out.
const SPECK: f32 = 2.2;

/// Draws a thing inside another, in a space of its own.
pub trait Nest {
    /// `angle` is anticlockwise. A negative width faces the other way.
    fn within(&mut self, at: Vec2, angle: f32, scale: Vec2, draw: impl FnOnce(&mut Pen));

    /// Any outline without hollows, given as plain numbers.
    fn cut(&mut self, points: &[(f32, f32)], colour: Color);
    /// A solid thing: its colour, a shade, and a rim. A small one is spared what would not be
    /// seen on it.
    fn form(&mut self, points: &[Vec2], colour: Color);
    /// The same in five tones, if it is large enough to show them.
    fn bold(&mut self, points: &[Vec2], colour: Color);
    /// The same with no light on it.
    fn plain(&mut self, points: &[(f32, f32)], colour: Color);
    fn ball(&mut self, at: Vec2, radii: Vec2, colour: Color);
    fn dot(&mut self, at: Vec2, radii: Vec2, colour: Color);
    fn line(&mut self, points: &[(f32, f32)], width: f32, colour: Color);
    /// A rope, a rail or a tail: a ribbon in shade, with a lit side.
    fn rope(&mut self, points: &[Vec2], width: impl Fn(f32) -> f32, colour: Color);
}

fn spots(points: &[(f32, f32)]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

/// How wide or high something is, whichever is more.
fn extent(points: &[Vec2]) -> f32 {
    let (low, high) = points
        .iter()
        .fold((points[0], points[0]), |(low, high), &at| {
            (low.min(at), high.max(at))
        });
    (high - low).max_element()
}

/// Points round an ellipse. A picture holds hundreds, so each has as few as it can.
fn round(at: Vec2, radii: Vec2, size: f32) -> Vec<Vec2> {
    let count = (size.sqrt() * 2.1).clamp(6.0, 24.0) as usize;
    (0..count)
        .map(|k| at + Vec2::from_angle(k as f32 / count as f32 * TAU) * radii)
        .collect()
}

impl Nest for Pen<'_> {
    fn within(&mut self, at: Vec2, angle: f32, scale: Vec2, draw: impl FnOnce(&mut Pen)) {
        let outer = self.place;
        let place = Place {
            at: outer.apply(at),
            angle: outer.angle + angle * outer.scale.x.signum(),
            scale: outer.scale * scale,
        };
        draw(&mut Pen {
            ink: self.ink,
            lamp: self.lamp,
            place,
        });
    }

    fn cut(&mut self, points: &[(f32, f32)], colour: Color) {
        self.form(&spots(points), colour);
    }

    fn bold(&mut self, points: &[Vec2], colour: Color) {
        if extent(&self.all(points)) > 45.0 {
            self.solid(points, colour);
        } else {
            self.form(points, colour);
        }
    }

    fn form(&mut self, points: &[Vec2], colour: Color) {
        let points = self.all(points);
        let size = extent(&points);
        if size < SPECK {
            return;
        }
        let tones = self.lamp.tones(colour);
        let way = self.lamp.way;
        self.ink.convex(&points, tones.base);
        if size > 12.0 {
            let ink = &mut self.ink;
            ink.facet(&points, -way, 0.42, f32::MAX, tones.shade);
        }
        if size > 27.0 {
            self.ink.facet(&points, way, 0.3, 2.6, tones.rim);
        }
    }

    fn plain(&mut self, points: &[(f32, f32)], colour: Color) {
        self.flat(&spots(points), colour);
    }

    fn ball(&mut self, at: Vec2, radii: Vec2, colour: Color) {
        let size = radii.max_element() * self.place.scale.y;
        self.form(&round(at, radii, size), colour);
    }

    fn dot(&mut self, at: Vec2, radii: Vec2, colour: Color) {
        let size = radii.max_element() * self.place.scale.y;
        if size * 2.0 < SPECK {
            return;
        }
        self.flat(&round(at, radii, size), colour);
    }

    fn line(&mut self, points: &[(f32, f32)], width: f32, colour: Color) {
        self.ribbon(&spots(points), |_| width, colour);
    }

    fn rope(&mut self, points: &[Vec2], width: impl Fn(f32) -> f32, colour: Color) {
        let tones = self.lamp.tones(colour);
        if width(0.5) * self.place.scale.y < 5.0 {
            // Too thin to have two sides.
            self.ribbon(points, &width, mix(colour, tones.shade, 0.25));
            return;
        }
        self.ribbon(points, &width, mix(colour, tones.shade, 0.75));
        let facing = self.place.scale.x.signum();
        let way = vec2(self.lamp.way.x * facing, -self.lamp.way.y);
        let last = (points.len() - 1) as f32;
        let lit: Vec<Vec2> = points
            .iter()
            .enumerate()
            .map(|(k, &at)| at + way * width(k as f32 / last) * 0.2)
            .collect();
        self.ribbon(&lit, |t| width(t) * 0.52, mix(colour, tones.rim, 0.45));
    }
}
