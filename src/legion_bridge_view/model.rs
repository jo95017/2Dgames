//! Planes of light: one low sun gives every solid thing a bright rim, a lit side, its own
//! colour, a shadow and a deep shadow, each with a hard edge.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, fade, mix};

/// The colours that a country's light gives to anything that stands in it.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// Where the light comes from in the picture.
    pub at: Vec2,
    pub sun: Color,
    /// Multiplies whatever is out of the sun.
    pub shade: Color,
}

/// One colour in five kinds of light.
#[derive(Debug, Clone, Copy)]
pub struct Tones {
    pub rim: Color,
    pub light: Color,
    pub base: Color,
    pub shade: Color,
    pub deep: Color,
}

fn multiply(a: Color, b: Color) -> Color {
    Color::new(a.r * b.r, a.g * b.g, a.b * b.b, a.a)
}

/// The light as it falls on one place.
#[derive(Debug, Clone, Copy)]
pub struct Lamp {
    pub light: Light,
    /// From here towards the light.
    pub way: Vec2,
}

impl Lamp {
    /// A figure on one side of the sun is lit from the other, and one below it from above.
    pub fn at(light: Light, x: f32) -> Self {
        let side = ((light.at.x - x) / 200.0).clamp(-1.0, 1.0);
        let way = vec2(side, -0.5 - 0.5 * (1.0 - side.abs())).normalize();
        Self { light, way }
    }

    pub fn tones(&self, colour: Color) -> Tones {
        let Light { sun, shade, .. } = self.light;
        let white = Color::new(1.0, 1.0, 1.0, colour.a);
        let sun = Color { a: colour.a, ..sun };
        let dark = multiply(colour, shade);
        Tones {
            rim: mix(mix(colour, white, 0.3), sun, 0.72),
            light: mix(mix(colour, white, 0.12), sun, 0.26),
            base: mix(colour, dark, 0.10),
            shade: mix(colour, dark, 0.66),
            deep: mix(dark, multiply(dark, shade), 0.55),
        }
    }

    /// A convex solid in all five tones.
    pub fn solid(&self, ink: &mut Ink, points: &[Vec2], colour: Color) {
        let tones = self.tones(colour);
        ink.convex(points, tones.base);
        ink.crescent(points, -self.way, 0.48, f32::MAX, tones.shade);
        ink.crescent(points, -self.way, 0.2, f32::MAX, tones.deep);
        ink.crescent(points, self.way, 0.27, f32::MAX, tones.light);
        ink.crescent(points, self.way, 0.3, 3.4, tones.rim);
    }

    /// A small one in three, which is all that can be seen of it.
    pub fn small(&self, ink: &mut Ink, points: &[Vec2], colour: Color) {
        let tones = self.tones(colour);
        ink.convex(points, tones.base);
        ink.crescent(points, -self.way, 0.42, f32::MAX, tones.shade);
        ink.crescent(points, self.way, 0.3, 2.6, tones.rim);
    }

    /// A cut stone: a flat face with sloping edges, each in the light it is turned to.
    /// `share` is how much of the stone the face takes up.
    pub fn block(&self, ink: &mut Ink, points: &[Vec2], share: f32, colour: Color) {
        let tones = self.tones(colour);
        let count = points.len();
        let middle = points.iter().sum::<Vec2>() / count as f32;
        let face: Vec<Vec2> = points
            .iter()
            .map(|&at| middle + (at - middle) * share)
            .collect();
        ink.convex(points, tones.shade);
        for i in 0..count {
            let next = (i + 1) % count;
            let out = (points[i] + points[next]) / 2.0 - middle;
            let edge = (points[next] - points[i]).normalize_or_zero().perp();
            let facing = edge.dot(self.way) * edge.dot(out).signum();
            let paint = match facing {
                f if f > 0.75 => tones.rim,
                f if f > 0.25 => tones.light,
                f if f > -0.25 => tones.base,
                f if f > -0.7 => tones.shade,
                _ => tones.deep,
            };
            ink.convex(&[points[i], points[next], face[next], face[i]], paint);
        }
        ink.convex(&face, tones.base);
        ink.crescent(
            &face,
            self.way,
            0.34,
            f32::MAX,
            mix(tones.base, tones.light, 0.6),
        );
    }
}

/// Draws a jointed figure in its own space: y up, x the way it faces.
pub struct Pen<'a> {
    pub ink: &'a mut Ink,
    pub lamp: Lamp,
    pub place: Place,
}

impl Pen<'_> {
    pub fn all(&self, points: &[Vec2]) -> Vec<Vec2> {
        points.iter().map(|&at| self.place.apply(at)).collect()
    }

    /// Points round an ellipse in the figure's own space, enough for the size it is drawn.
    pub fn oval(&self, at: Vec2, radii: Vec2) -> Vec<Vec2> {
        round(at, radii, radii.max_element() * self.place.scale.y)
    }

    pub fn solid(&mut self, points: &[Vec2], colour: Color) {
        let points = self.all(points);
        self.lamp.solid(self.ink, &points, colour);
    }

    pub fn small(&mut self, points: &[Vec2], colour: Color) {
        let points = self.all(points);
        self.lamp.small(self.ink, &points, colour);
    }

    pub fn flat(&mut self, points: &[Vec2], colour: Color) {
        let points = self.all(points);
        self.ink.convex(&points, colour);
    }

    /// Light on part of a shape already drawn, in the figure's own space.
    pub fn gleam(&mut self, points: &[Vec2], strength: f32) {
        self.flat(points, fade(self.lamp.light.sun, strength));
    }

    pub fn ribbon(&mut self, points: &[Vec2], width: impl Fn(f32) -> f32, colour: Color) {
        let points = self.all(points);
        let last = (points.len() - 1) as f32;
        let size = self.place.scale.y.abs();
        self.ink
            .ribbon(&points, |i| (width(i as f32 / last) * size, colour));
    }

    /// A rope or a horn: a ribbon with a lit side.
    pub fn cord(&mut self, points: &[Vec2], width: impl Fn(f32) -> f32 + Copy, colour: Color) {
        let tones = self.lamp.tones(colour);
        self.ribbon(points, width, tones.shade);
        let way = vec2(
            self.lamp.way.x * self.place.scale.x.signum(),
            -self.lamp.way.y,
        );
        let last = (points.len() - 1) as f32;
        let shifted = |share: f32| -> Vec<Vec2> {
            let near = |(i, at): (usize, &Vec2)| *at + way * width(i as f32 / last) * share;
            points.iter().enumerate().map(near).collect()
        };
        self.ribbon(&shifted(0.13), |t| width(t) * 0.7, tones.base);
        self.ribbon(&shifted(0.33), |t| width(t) * 0.26, tones.rim);
    }
}

/// Points round an ellipse, as few as will look smooth.
pub fn oval(at: Vec2, radii: Vec2) -> Vec<Vec2> {
    round(at, radii, radii.max_element())
}

fn round(at: Vec2, radii: Vec2, size: f32) -> Vec<Vec2> {
    let count = (size.sqrt() * 2.8).clamp(8.0, 32.0) as usize;
    (0..count)
        .map(|i| {
            let turn = Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU);
            at + turn * radii
        })
        .collect()
}

/// A length of arm or leg, round at both ends.
pub fn limb(from: Vec2, to: Vec2, start: f32, end: f32) -> Vec<Vec2> {
    let along = (to - from).normalize_or(vec2(0.0, -1.0));
    let turned = |angle: f32| Vec2::from_angle(angle).rotate(along);
    let cap = |at: Vec2, radius: f32, first: f32| {
        [0.0, 0.33, 0.67, 1.0]
            .map(move |t: f32| at + turned(first + t * std::f32::consts::PI) * radius)
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    let mut points = cap(to, end, -quarter).to_vec();
    points.extend(cap(from, start, quarter));
    points
}

/// Where a knee or an elbow goes between two ends. `bend` is 1 or -1, for which side.
pub fn joint(from: Vec2, to: Vec2, upper: f32, lower: f32, bend: f32) -> Vec2 {
    let reach = to - from;
    let long = reach.length().clamp(1.0, upper + lower - 0.01);
    let along = (upper * upper - lower * lower + long * long) / (2.0 * long);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let way = reach.normalize_or(vec2(0.0, -1.0));
    from + way * along + way.perp() * out * bend
}

/// A curve through three places.
pub fn curve(from: Vec2, by: Vec2, to: Vec2, count: usize) -> Vec<Vec2> {
    (0..=count)
        .map(|i| {
            let t = i as f32 / count as f32;
            from.lerp(by, t).lerp(by.lerp(to, t), t)
        })
        .collect()
}
