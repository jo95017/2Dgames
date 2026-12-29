//! Draws a picture as a sticker: every shape first in the outline's colour and a little
//! larger, then every shape in its own colour. One dark line then runs round the whole.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{OUTLINE, WHITE};
use crate::shared::ink::{Ink, Place, Shape};

/// Where a picture goes. Its own units have y down.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub at: Vec2,
    pub scale: Vec2,
    /// Clockwise, in radians.
    pub turn: f32,
}

impl Spot {
    pub fn new(at: Vec2, scale: f32) -> Self {
        Self {
            at,
            scale: vec2(scale, scale),
            turn: 0.0,
        }
    }

    pub fn turned(self, turn: f32) -> Self {
        Self { turn, ..self }
    }

    pub fn squashed(self, x: f32, y: f32) -> Self {
        Self {
            scale: self.scale * vec2(x, y),
            ..self
        }
    }

    pub fn apply(&self, x: f32, y: f32) -> Vec2 {
        self.at + Vec2::from_angle(self.turn).rotate(vec2(x, y) * self.scale)
    }
}

/// What the faces in a picture are doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Awake,
    /// How wide the mouth is open, from 0 to 1.
    Yawning(f32),
    Asleep,
}

pub struct Pen<'a> {
    ink: &'a mut Ink,
    spot: Spot,
    /// Width of the outline in canvas units, while the outline is being drawn.
    outline: Option<f32>,
    /// For blinking and other small movements.
    pub time: f32,
    pub mood: Mood,
}

/// Draws a picture with an outline `width` units wide around it.
pub fn sticker(ink: &mut Ink, spot: Spot, width: f32, time: f32, draw: impl Fn(&mut Pen)) {
    for outline in [Some(width), None] {
        draw(&mut Pen {
            ink,
            spot,
            outline,
            time,
            mood: Mood::Awake,
        });
    }
}

impl Pen<'_> {
    fn size(&self) -> f32 {
        (self.spot.scale.x.abs() + self.spot.scale.y.abs()) / 2.0
    }

    /// Whether this is the first time round, for the outline alone.
    pub fn is_outlining(&self) -> bool {
        self.outline.is_some()
    }

    /// Draws a smaller picture inside this one, `scale` times its own size.
    pub fn inside(&mut self, x: f32, y: f32, scale: f32, draw: impl Fn(&mut Pen)) {
        let whole = self.spot;
        self.spot.at = whole.apply(x, y);
        self.spot.scale = whole.scale * scale;
        draw(self);
        self.spot = whole;
    }

    pub fn oval(&mut self, x: f32, y: f32, across: f32, down: f32, colour: Color) {
        self.egg(x, y, across, down, 0.0, colour);
    }

    /// An oval turned clockwise.
    pub fn egg(&mut self, x: f32, y: f32, across: f32, down: f32, turn: f32, colour: Color) {
        let largest = across.max(down) * self.size();
        let count = (largest.abs().sqrt() * 5.0).clamp(10.0, 64.0) as usize;
        let grown = self.outline.unwrap_or(0.0) / self.size().max(0.01);
        let radii = vec2(across + grown, down + grown);
        let tilt = Vec2::from_angle(turn);
        let points: Vec<Vec2> = (0..count)
            .map(|i| {
                let way = Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU);
                let at = vec2(x, y) + tilt.rotate(way * radii);
                self.spot.apply(at.x, at.y)
            })
            .collect();
        let colour = if self.outline.is_some() {
            OUTLINE
        } else {
            colour
        };
        self.ink.convex(&points, colour);
    }

    /// Any outline that does not cross itself.
    pub fn patch(&mut self, points: &[(f32, f32)], colour: Color) {
        if let Some(width) = self.outline {
            let placed: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot.apply(x, y)).collect();
            self.ink.stroke(&placed, width * 2.0, OUTLINE, true);
            return;
        }
        if bulges(points) {
            let placed: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot.apply(x, y)).collect();
            self.ink.convex(&placed, colour);
            return;
        }
        // A shape's own units have y up, and turn the other way.
        let upright: Vec<(f32, f32)> = points.iter().map(|&(x, y)| (x, -y)).collect();
        let place = Place {
            at: self.spot.at,
            angle: -self.spot.turn,
            scale: self.spot.scale,
        };
        self.ink.shape(&Shape::new(&upright), &place, colour);
    }

    /// A soft outline through the points.
    pub fn blob(&mut self, points: &[(f32, f32)], colour: Color) {
        self.patch(&curve(points, true), colour);
    }

    pub fn block(&mut self, x: f32, y: f32, width: f32, height: f32, colour: Color) {
        let (right, foot) = (x + width, y + height);
        self.patch(&[(x, y), (right, y), (right, foot), (x, foot)], colour);
    }

    /// A line with round ends.
    pub fn line(&mut self, points: &[(f32, f32)], width: f32, colour: Color) {
        let placed: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot.apply(x, y)).collect();
        let (grown, colour) = match self.outline {
            Some(outline) => (outline * 2.0, OUTLINE),
            None => (0.0, colour),
        };
        let thick = width * self.size() + grown;
        self.ink.stroke(&placed, thick, colour, false);
        for end in [placed.first(), placed.last()].into_iter().flatten() {
            self.ink.circle(*end, thick / 2.0, colour);
        }
    }

    /// A soft line through the points.
    pub fn bend(&mut self, points: &[(f32, f32)], width: f32, colour: Color) {
        self.line(&curve(points, false), width, colour);
    }

    /// A dot for an eye, which blinks now and then.
    pub fn eye(&mut self, x: f32, y: f32, radius: f32) {
        if self.is_outlining() {
            return;
        }
        let blinking = (self.time + 1.4) % 3.4 < 0.13;
        if self.mood != Mood::Awake || blinking {
            let ends = [(x - radius, y), (x, y + radius * 0.5), (x + radius, y)];
            self.bend(&ends, radius * 0.5, OUTLINE);
            return;
        }
        let shine = radius * 0.34;
        self.oval(x, y, radius, radius, OUTLINE);
        self.oval(x - shine, y - shine, shine, shine, WHITE);
    }

    /// Waves along the foot of a picture, with their surface at `y`.
    pub fn water(&mut self, y: f32, half: f32, colour: Color, glint: Color) {
        let sea: Vec<(f32, f32)> = (0..=12)
            .map(|i| {
                let x = half * (i as f32 / 6.0 - 1.0);
                (x, y + 5.0 * (x * 0.1 - self.time * 2.0).sin())
            })
            .chain([(half * 0.92, y + 28.0), (-half * 0.92, y + 28.0)])
            .collect();
        self.patch(&sea, colour);
        self.line(
            &[(-half * 0.6, y + 16.0), (-half * 0.26, y + 16.0)],
            5.0,
            glint,
        );
        self.line(
            &[(half * 0.16, y + 18.0), (half * 0.5, y + 18.0)],
            5.0,
            glint,
        );
    }

    pub fn smile(&mut self, x: f32, y: f32, width: f32) {
        if self.is_outlining() {
            return;
        }
        let half = width / 2.0;
        if let Mood::Yawning(open) = self.mood {
            self.oval(
                x,
                y + half * 0.3,
                half * 0.8,
                half * (0.2 + 0.9 * open),
                OUTLINE,
            );
            return;
        }
        let curl = if self.mood == Mood::Asleep {
            0.25
        } else {
            0.62
        };
        self.bend(
            &[(x - half, y), (x, y + half * curl), (x + half, y)],
            width * 0.17,
            OUTLINE,
        );
    }
}

/// Whether an outline has no hollows, and so can be filled the quick way.
fn bulges(points: &[(f32, f32)]) -> bool {
    let count = points.len();
    let at = |i: usize| Vec2::from(points[i % count]);
    let mut turned = 0.0;
    let mut whole = 0.0;
    for i in 0..count {
        let (came, onward) = (at(i + 1) - at(i), at(i + 2) - at(i + 1));
        let turn = came.perp_dot(onward);
        if turn * turned < -1e-3 {
            return false;
        }
        if turn != 0.0 {
            turned = turn;
        }
        whole += came.angle_between(onward);
    }
    // A star drawn in one line turns the same way throughout, but more than once round.
    whole.abs() < std::f32::consts::TAU + 0.1
}

/// More points between the given ones, so that a curve passes through them all.
pub fn curve(points: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    const PIECES: usize = 5;
    let count = points.len() as i32;
    let at = |i: i32| {
        let i = if closed {
            i.rem_euclid(count)
        } else {
            i.clamp(0, count - 1)
        };
        Vec2::from(points[i as usize])
    };

    let spans = if closed { count } else { count - 1 };
    let mut soft = Vec::with_capacity(spans.max(0) as usize * PIECES + 1);
    for i in 0..spans {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..PIECES {
            let t = k as f32 / PIECES as f32;
            let point = (b * 2.0
                + (c - a) * t
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
                / 2.0;
            soft.push((point.x, point.y));
        }
    }
    if !closed && let Some(&last) = points.last() {
        soft.push(last);
    }
    soft
}
