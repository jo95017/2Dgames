//! What every portrait is made with. A picture is drawn in a square that runs from -100 to
//! 100 both ways, with y up. Whatever sticks out is cut off at the edge.
//!
//! The parts leave out what would not be seen at the size the picture is drawn, so one
//! function serves for the large card and for the smallest on the wall.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, Shape, fade, hex, mix};
use crate::shared::model::{Lamp, Light, Pen, Tones, limb};
use crate::shared::nest::Nest;

/// The darkest lines: eyes, noses, mouths.
pub const DARK: Color = hex(0x1c1030);
pub const CREAM: Color = hex(0xfff0d8);

/// The desk lamp, which lights every portrait from the upper left.
pub const LAMP: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff0b8),
    shade: hex(0x84408c),
};
pub const FROM: Vec2 = vec2(-0.6, -0.8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pupil {
    Round,
    /// Upright, as a cat's or an adder's.
    Slit,
    /// Level, as a frog's or an octopus's.
    Bar,
    /// All one colour, as in most small animals.
    Bead,
}

/// An eye is not part of the stored picture: it is drawn anew each frame, so that it can move.
#[derive(Debug, Clone, Copy)]
pub struct Eye {
    pub at: Vec2,
    /// Half its width and height. The width is negative for a mirrored one.
    pub size: Vec2,
    pub angle: f32,
    pub look: EyeLook,
}

#[derive(Debug, Clone, Copy)]
pub struct EyeLook {
    pub iris: Color,
    pub lid: Color,
    pub pupil: Pupil,
    /// How far the lid hangs down when nothing is going on: 0 is wide awake, 1 is shut.
    pub droop: f32,
    /// How far the lid slopes down towards the nose. Below nothing it looks worried.
    pub frown: f32,
}

pub fn iris(iris: Color, lid: Color) -> EyeLook {
    EyeLook {
        iris,
        lid,
        pupil: Pupil::Round,
        droop: 0.0,
        frown: 0.0,
    }
}

/// A dark, shining eye.
pub fn bead(lid: Color) -> EyeLook {
    iris(hex(0x6c4468), lid).pupil(Pupil::Bead)
}

impl EyeLook {
    pub fn pupil(self, pupil: Pupil) -> Self {
        Self { pupil, ..self }
    }

    pub fn droop(self, droop: f32) -> Self {
        Self { droop, ..self }
    }

    pub fn frown(self, frown: f32) -> Self {
        Self { frown, ..self }
    }
}

/// Draws one portrait.
pub struct Sketch<'a> {
    pub ink: &'a mut Ink,
    pub eyes: &'a mut Vec<Eye>,
    pub place: Place,
    /// 1, or more for a drawing that must do with fewer corners than it would like.
    pub coarse: f32,
}

pub type P = (f32, f32);

fn spots(points: &[P]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

/// A curve through every point, with so many pieces between two of them.
fn smooth(points: &[Vec2], closed: bool, pieces: impl Fn(f32) -> usize) -> Vec<Vec2> {
    let count = points.len();
    let at = |i: i32| {
        if closed {
            points[i.rem_euclid(count as i32) as usize]
        } else {
            points[i.clamp(0, count as i32 - 1) as usize]
        }
    };
    let spans = if closed { count } else { count - 1 };
    let mut curve = Vec::with_capacity(spans * 3 + 1);
    for i in 0..spans as i32 {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let steps = pieces(b.distance(c));
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            curve.push(
                (b * 2.0
                    + (c - a) * t
                    + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
                    + (b * 3.0 - a - c * 3.0 + d) * t3)
                    * 0.5,
            );
        }
    }
    if !closed {
        curve.push(points[count - 1]);
    }
    curve
}

/// Leaves out the points of an outline that would not be missed: those no further than this
/// from the line between their neighbours.
fn sparse(points: Vec<Vec2>, closed: bool, off: f32) -> Vec<Vec2> {
    let count = points.len();
    let mut kept: Vec<Vec2> = vec![points[0]];
    for i in 1..count {
        let last = kept[kept.len() - 1];
        let next = match i + 1 {
            next if next < count => points[next],
            _ if closed => points[0],
            _ => {
                kept.push(points[i]);
                break;
            }
        };
        let along = (next - last).normalize_or_zero();
        if (points[i] - last).perp_dot(along).abs() > off || along == Vec2::ZERO {
            kept.push(points[i]);
        }
    }
    if kept.len() < 3 { points } else { kept }
}

/// The right half of an outline, from top to bottom, made whole.
pub fn whole(half: &[P]) -> Vec<P> {
    let mut points = half.to_vec();
    let left = half.iter().rev().filter(|at| at.0 != 0.0);
    points.extend(left.map(|&(x, y)| (-x, y)));
    points
}

impl Sketch<'_> {
    /// Units of the picture for each unit of this drawing.
    pub fn scale(&self) -> f32 {
        self.place.scale.y.abs()
    }

    /// Whether something this long is large enough to be worth drawing. A small portrait is
    /// spared more, because it hangs among many. A coarse one is not: it may lose its shading,
    /// but never a leg.
    pub fn shows(&self, long: f32) -> bool {
        long * self.scale() > if self.is_small() { 4.2 } else { 2.8 }
    }

    /// Whether this is one of a wall of small portraits, where a dozen hairs are only a blur.
    pub fn is_small(&self) -> bool {
        self.scale() < 0.55
    }

    pub fn tones(&self, colour: Color) -> Tones {
        lamp().tones(colour)
    }

    pub fn pen(&mut self) -> Pen<'_> {
        Pen {
            ink: self.ink,
            lamp: lamp(),
            place: self.place,
        }
    }

    /// Draws a part in a space of its own. `angle` is anticlockwise.
    pub fn within(&mut self, at: P, angle: f32, size: f32, draw: impl FnOnce(&mut Sketch)) {
        self.nested(vec2(at.0, at.1), angle, Vec2::splat(size), draw);
    }

    fn nested(&mut self, at: Vec2, angle: f32, scale: Vec2, draw: impl FnOnce(&mut Sketch)) {
        let outer = self.place;
        draw(&mut Sketch {
            place: Place {
                at: outer.apply(at),
                angle: outer.angle + angle * outer.scale.x.signum(),
                scale: outer.scale * scale,
            },
            ink: self.ink,
            eyes: self.eyes,
            coarse: self.coarse,
        });
    }

    /// Draws the same thing on the left and on the right. The function draws the right one.
    pub fn both(&mut self, draw: impl Fn(&mut Sketch)) {
        self.nested(Vec2::ZERO, 0.0, vec2(-1.0, 1.0), &draw);
        draw(self);
    }

    fn pieces(&self) -> impl Fn(f32) -> usize + use<> {
        let (scale, most) = (self.scale(), if self.is_small() { 1.0 } else { 3.0 });
        move |long| ((long * scale).sqrt() / 2.8).round().clamp(1.0, most) as usize
    }

    fn outline(&self, points: &[P]) -> Vec<Vec2> {
        let curve = smooth(&spots(points), true, self.pieces());
        sparse(curve, true, 0.9 * self.coarse / self.scale())
    }

    fn path(&self, points: &[P]) -> Vec<Vec2> {
        let curve = smooth(&spots(points), false, self.pieces());
        sparse(curve, false, self.coarse / self.scale())
    }

    /// A body, a head or any other solid with a soft outline through these points: its
    /// colour, a shaded side, a lit side and a bright rim.
    pub fn coat(&mut self, points: &[P], colour: Color) {
        let points = self.outline(points);
        self.solid(&points, colour);
    }

    /// The same with straight edges.
    pub fn block(&mut self, points: &[P], colour: Color) {
        self.solid(&spots(points), colour);
    }

    fn solid(&mut self, points: &[Vec2], colour: Color) {
        let tones = self.tones(colour);
        self.fill(points, tones.base);
        let placed: Vec<Vec2> = points.iter().map(|&at| self.place.apply(at)).collect();
        let (low, high) = placed
            .iter()
            .fold((placed[0], placed[0]), |(low, high), &at| {
                (low.min(at), high.max(at))
            });
        let (long, thin) = (
            (high - low).max_element(),
            (high - low).min_element().min(long_cap(high - low)),
        );
        let small = self.is_small();
        // A coarse one is shaded as if it were smaller.
        let long = long / self.coarse;
        self.ink.hard = small;
        if long > if small { 22.0 } else { 15.0 } {
            self.ink
                .facet(&placed, -FROM, 0.4, thin * 0.34, tones.shade);
        }
        if long > 125.0 {
            self.ink
                .facet(&placed, -FROM, 0.18, thin * 0.13, tones.deep);
        }
        if long > if small { 60.0 } else { 44.0 } {
            self.ink.facet(&placed, FROM, 0.24, thin * 0.2, tones.light);
        }
        if long > 110.0 {
            self.ink.facet(&placed, FROM, 0.3, 2.6, tones.rim);
        }
        self.ink.hard = false;
    }

    /// A flat marking with a soft outline.
    pub fn patch(&mut self, points: &[P], colour: Color) {
        let points = self.outline(points);
        self.mark(&points, colour);
    }

    /// A flat marking with straight edges.
    pub fn chip(&mut self, points: &[P], colour: Color) {
        self.mark(&spots(points), colour);
    }

    /// A flat marking lies on something with a soft edge, and in a small picture has none.
    fn mark(&mut self, points: &[Vec2], colour: Color) {
        self.ink.hard = self.is_small();
        self.fill(points, colour);
        self.ink.hard = false;
    }

    fn fill(&mut self, points: &[Vec2], colour: Color) {
        let (low, high) = points
            .iter()
            .fold((points[0], points[0]), |(low, high), &at| {
                (low.min(at), high.max(at))
            });
        if !self.shows((high - low).max_element()) {
            return;
        }
        let points: Vec<P> = points.iter().map(|at| (at.x, at.y)).collect();
        self.ink.shape(&Shape::new(&points), &self.place, colour);
    }

    pub fn ball(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        self.ink.hard = self.is_small() && wide.max(high) * self.scale() < 6.0;
        self.pen().ball(vec2(at.0, at.1), vec2(wide, high), colour);
        self.ink.hard = false;
    }

    /// A flat round spot.
    pub fn dot(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        if self.shows(wide.max(high) * 2.0) {
            self.ink.hard = self.is_small();
            self.pen().dot(vec2(at.0, at.1), vec2(wide, high), colour);
            self.ink.hard = false;
        }
    }

    /// A spot in a coat, with fewer corners than a [`Sketch::dot`]. Its place gives it a lean of
    /// its own. In a small picture it is as large as it must be to be seen there.
    pub fn fleck(&mut self, at: P, wide: f32, high: f32, colour: Color) {
        let count = if wide.max(high) * self.scale() < 8.0 {
            4
        } else {
            5
        };
        let lean = at.0 * 0.7 + at.1 * 0.3;
        let least = if self.is_small() && wide > 2.5 {
            2.2 / self.scale()
        } else {
            0.0
        };
        let (wide, high) = (wide.max(least), high.max(least * 0.7));
        let round: Vec<P> = (0..count)
            .map(|k| Vec2::from_angle(lean + k as f32 / count as f32 * TAU))
            .map(|way| (at.0 + way.x * wide * 1.12, at.1 + way.y * high * 1.12))
            .collect();
        self.chip(&round, colour);
    }

    /// A soft line, as thick all along.
    pub fn line(&mut self, points: &[P], wide: f32, colour: Color) {
        self.taper(points, wide, wide, colour);
    }

    /// A soft line that is thicker at one end.
    pub fn taper(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        if !self.shows(from.max(to) * if self.is_small() { 2.0 } else { 3.2 }) {
            return;
        }
        let points = self.path(points);
        self.pen()
            .ribbon(&points, |t| from + (to - from) * t, colour);
    }

    /// A leg or a marking of straight lengths. In a small picture its edges are hard, which
    /// takes half the corners of a [`Sketch::line`].
    pub fn stroke(&mut self, points: &[P], wide: f32, colour: Color) {
        if !self.is_small() {
            self.line(points, wide, colour);
            return;
        }
        for pair in points.windows(2) {
            let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
            let (x, y) = (bx - ax, by - ay);
            let half = wide / 2.0 / x.hypot(y).max(0.01);
            let (u, v) = (-y * half, x * half);
            self.chip(
                &[
                    (ax + u, ay + v),
                    (bx + u, by + v),
                    (bx - u, by - v),
                    (ax - u, ay - v),
                ],
                colour,
            );
        }
    }

    /// A tail, a trunk, a neck or an arm: a soft line with a lit side and a round end.
    pub fn tube(&mut self, points: &[P], from: f32, to: f32, colour: Color) {
        let line = self.path(points);
        let wide = move |t: f32| from + (to - from) * t;
        let tones = self.tones(colour);
        // Its other end is always inside something.
        if to * self.scale() > if self.is_small() { 8.0 } else { 6.0 } {
            let end = line[line.len() - 1];
            let paint = mix(tones.base, tones.shade, 0.5);
            self.dot((end.x, end.y), to / 2.0, to / 2.0, paint);
        }
        if from.max(to) * self.scale() < if self.is_small() { 9.0 } else { 5.0 } {
            self.pen()
                .ribbon(&line, wide, mix(tones.base, tones.shade, 0.3));
            return;
        }
        self.pen().ribbon(&line, wide, tones.shade);
        let way = vec2(FROM.x * self.place.scale.x.signum(), -FROM.y);
        let last = (line.len() - 1) as f32;
        let shifted = |share: f32| -> Vec<Vec2> {
            let near = |(i, at): (usize, &Vec2)| *at + way * wide(i as f32 / last) * share;
            line.iter().enumerate().map(near).collect()
        };
        // In a small picture its inner edges are hard.
        self.ink.hard = self.is_small();
        self.pen()
            .ribbon(&shifted(0.13), |t| wide(t) * 0.72, tones.base);
        if from.max(to) * self.scale() > 25.0 {
            // It starts as a point, so that a trunk grows out of a face.
            let lit = |t: f32| wide(t) * 0.28 * (t * 5.0).min(1.0);
            self.pen().ribbon(&shifted(0.31), lit, tones.light);
        }
        self.ink.hard = false;
    }

    /// A length of arm or leg, round at both ends.
    pub fn limb(&mut self, from: P, to: P, start: f32, end: f32, colour: Color) {
        if self.is_small() && start.max(end) * self.scale() < 3.6 {
            self.taper(&[from, to], start * 2.0, end * 2.0, self.tones(colour).base);
            return;
        }
        let points = limb(vec2(from.0, from.1), vec2(to.0, to.1), start, end);
        let thick = start.max(end) * self.scale() > 14.0;
        if thick {
            self.pen().bold(&points, colour);
        } else {
            self.pen().form(&points, colour);
        }
    }

    /// The same, but only a plain stripe in a small portrait. For the legs of an animal that
    /// has much else to show.
    pub fn leg(&mut self, from: P, to: P, start: f32, end: f32, colour: Color) {
        if self.is_small() {
            let tones = self.tones(colour);
            let colour = mix(tones.base, tones.shade, 0.3);
            self.taper(&[from, to], start * 2.0, end * 2.0, colour);
        } else {
            self.limb(from, to, start, end, colour);
        }
    }

    /// Points of fur, spines or feathers that stand out round an ellipse, from one angle to
    /// another. `inner` and `outer` are half its width and height; each point is as wide as
    /// `broad` shares of the way to the next. Each is lit for the way that it leans.
    #[allow(clippy::too_many_arguments)]
    pub fn tufts(
        &mut self,
        at: P,
        inner: P,
        outer: P,
        count: usize,
        (from, to): (f32, f32),
        broad: f32,
        colour: Color,
    ) {
        let (at, inner, outer) = (
            vec2(at.0, at.1),
            vec2(inner.0, inner.1),
            vec2(outer.0, outer.1),
        );
        // Small pictures have fewer, and broader.
        let most = ((outer.max_element() * self.scale()).sqrt()
            * if self.is_small() { 1.9 } else { 2.7 }) as usize;
        let thinned = count.min(most.max(6));
        let step = (to - from) / thinned as f32;
        let tones = self.tones(colour);
        let whole = (to - from - TAU).abs() < 0.01;
        for k in 0..thinned + usize::from(!whole) {
            let turn = from + step * k as f32;
            let half = step * broad / 2.0;
            let long = if k % 2 == 0 { 1.0 } else { 0.9 };
            let way = Vec2::from_angle(turn + step * 0.3);
            let [a, b] = [turn - half, turn + half].map(|t| at + Vec2::from_angle(t) * inner);
            let tip = at + way * outer * long;
            let facing = way.dot(vec2(FROM.x * self.place.scale.x.signum(), -FROM.y));
            let paint = match facing {
                f if f > 0.72 => tones.light,
                f if f > -0.1 => tones.base,
                f if f > -0.75 => mix(tones.base, tones.shade, 0.6),
                _ => tones.shade,
            };
            self.ink.hard = self.is_small();
            self.pen().flat(&[a, tip, b], paint);
            self.ink.hard = false;
        }
    }

    /// Whiskers from one place, on the right.
    pub fn whiskers(&mut self, at: P, long: f32, colour: Color) {
        if self.scale() < 0.6 {
            return;
        }
        for (k, rise) in [0.34, 0.05, -0.24].into_iter().enumerate() {
            let y = at.1 - 4.0 * k as f32;
            self.line(
                &[
                    (at.0, y),
                    (at.0 + long * 0.55, y + long * rise * 0.7),
                    (at.0 + long, y + long * rise * 0.8),
                ],
                0.9,
                colour,
            );
        }
    }

    /// An eye. On the right half of a face, or within [`Sketch::both`], its nose is to the
    /// left.
    pub fn eye(&mut self, at: P, wide: f32, high: f32, look: EyeLook) {
        self.tilted_eye(at, wide, high, 0.0, look);
    }

    pub fn tilted_eye(&mut self, at: P, wide: f32, high: f32, angle: f32, look: EyeLook) {
        let side = self.place.scale.x.signum();
        self.eyes.push(Eye {
            at: self.place.apply(vec2(at.0, at.1)),
            size: vec2(wide, high) * self.place.scale,
            angle: self.place.angle + angle * side,
            look,
        });
    }
}

fn long_cap(size: Vec2) -> f32 {
    size.max_element() * 0.7
}

fn lamp() -> Lamp {
    Lamp {
        light: LAMP,
        way: FROM,
    }
}

/// How an animal feels about being looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Temper {
    /// Following the pointer, in its own way.
    Itself,
    /// Pointed at.
    Keen,
    /// Asked whether it was here on the night in question.
    Shifty,
    /// It was not.
    Offended,
    Glad,
}

#[derive(Debug, Clone, Copy)]
pub struct Gaze {
    pub temper: Temper,
    /// Where the pointer is, in the picture.
    pub towards: Vec2,
    pub time: f32,
}

/// Draws an eye of a portrait whose middle is at `card`, and which is `card.scale` times as
/// large as its stored picture.
pub fn draw_eye(ink: &mut Ink, card: &Place, eye: &Eye, gaze: &Gaze, salt: f32) {
    let place = Place {
        at: card.apply(vec2(eye.at.x, -eye.at.y)),
        angle: card.angle + eye.angle,
        scale: eye.size * card.scale,
    };
    let side = eye.size.x.signum();
    let size = eye.size.y * card.scale.y;
    let look = &eye.look;
    let mut pen = Pen {
        ink,
        lamp: lamp(),
        place,
    };
    let blinks = (gaze.time + salt * 7.0) % (3.4 + salt * 2.0) < 0.12;
    let arc = |lift: f32| -> Vec<Vec2> {
        (0..=5)
            .map(|k| {
                let t = k as f32 / 5.0;
                vec2(t * 2.0 - 1.0, (t * PI).sin() * lift)
            })
            .collect()
    };
    if gaze.temper == Temper::Glad || blinks {
        orb(&mut pen, Vec2::ZERO, vec2(1.1, 1.1), look.lid);
        let lift = if blinks { -0.45 } else { 0.75 };
        pen.ribbon(&arc(lift), |_| 0.34, DARK);
        return;
    }
    let mut way = (gaze.towards - place.at) / 210.0;
    if way.length() > 1.0 {
        way = way.normalize();
    }
    let mut way = vec2(way.x, -way.y);
    let (mut droop, mut frown) = (look.droop, look.frown);
    match gaze.temper {
        Temper::Keen => droop = (droop - 0.14).max(0.0),
        Temper::Shifty => {
            // To one side, then to the other, and never at the detective.
            way = vec2((gaze.time * 5.0).sin().signum(), -0.1);
            droop = droop.max(0.34);
            frown = -0.22;
        }
        Temper::Offended => {
            way = vec2(0.0, 0.1);
            droop = droop.max(0.36);
            frown = 0.5;
        }
        _ => {}
    }
    let ball = vec2(way.x * side, way.y);
    orb(
        &mut pen,
        Vec2::ZERO,
        Vec2::splat(1.0 + 1.1 / size.max(4.0)),
        DARK,
    );
    let glint = |pen: &mut Pen, at: Vec2, size: f32| {
        orb(
            pen,
            at + vec2(-0.3 * side, 0.34),
            Vec2::splat(size),
            hex(0xffffff),
        );
    };
    if look.pupil == Pupil::Bead {
        if size > 5.0 {
            orb(&mut pen, ball * 0.22, Vec2::splat(0.74), look.iris);
            orb(
                &mut pen,
                ball * 0.3 + vec2(-0.05, 0.02),
                Vec2::splat(0.58),
                DARK,
            );
        }
        glint(&mut pen, ball * 0.34, 0.3);
    } else {
        orb(&mut pen, Vec2::ZERO, Vec2::ONE, hex(0xfffaf0));
        let at = ball * vec2(0.36, 0.3);
        orb(&mut pen, at, Vec2::splat(0.74), look.iris);
        let pupil = match look.pupil {
            Pupil::Slit => vec2(0.17, 0.62),
            Pupil::Bar => vec2(0.56, 0.2),
            _ => Vec2::splat(0.43),
        };
        orb(&mut pen, at + ball * 0.05, pupil, DARK);
        glint(&mut pen, at, 0.2);
    }
    if droop > 0.03 || frown.abs() > 0.03 {
        // The top of the ball, cut off along a sloping edge.
        let edge = |x: f32| 1.0 - 2.0 * droop + frown * x;
        let bow = |x: f32| (1.14_f32.powi(2) - x * x).max(0.0).sqrt();
        let steps = if size < 7.0 { 4 } else { 6 };
        let mut lid: Vec<Vec2> = (0..=steps)
            .map(|k| 1.14 * -(k as f32 / steps as f32 * PI).cos())
            .map(|x| vec2(x, bow(x).max(edge(x))))
            .collect();
        let (left, right) = (vec2(-1.12, edge(-1.12)), vec2(1.12, edge(1.12)));
        lid.extend([right, left]);
        pen.flat(&lid, look.lid);
        if size > 7.0 {
            pen.ribbon(&[left, right], |_| 0.17, mix(look.lid, DARK, 0.72));
        }
    }
}

/// A round part of an eye, which needs more corners than its size would give it.
fn orb(pen: &mut Pen, at: Vec2, radii: Vec2, colour: Color) {
    let small = pen.place.scale.y.abs() < 7.0;
    let size = radii.max_element() * pen.place.scale.y.abs();
    if size < 0.7 {
        return;
    }
    let least = if !small {
        7.0
    } else if size < 1.6 {
        4.0
    } else {
        5.0
    };
    let count = (size.sqrt() * if small { 2.9 } else { 3.6 }).clamp(least, 22.0) as usize;
    let round: Vec<Vec2> = (0..count)
        .map(|k| at + Vec2::from_angle(k as f32 / count as f32 * TAU) * radii)
        .collect();
    pen.ink.hard = small && colour != DARK;
    pen.flat(&round, colour);
    pen.ink.hard = false;
}

/// A soft shadow under something that stands.
pub fn shadow(p: &mut Sketch, at: P, wide: f32) {
    p.dot(at, wide, wide * 0.13, fade(DARK, 0.4));
}

/// Whatever something stands on, across the whole picture, with its top at `y`.
pub fn ground(p: &mut Sketch, y: f32, colour: Color) {
    p.coat(
        &[
            (-112.0, y - 4.0),
            (-40.0, y + 2.0),
            (40.0, y - 2.0),
            (112.0, y + 3.0),
            (112.0, -112.0),
            (-112.0, -112.0),
        ],
        colour,
    );
}
