//! Draws small parts of a figure around its own origin, with y up.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::LINE;
use crate::shared::ink::Ink;

pub struct Pen<'a> {
    pub ink: &'a mut Ink,
    pub at: Vec2,
    pub scale: f32,
    /// -1 to face the other way.
    pub flip: f32,
    /// Width of the outline, before scaling.
    pub line: f32,
}

impl Pen<'_> {
    pub fn spot(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(x * self.flip, -y) * self.scale
    }

    pub fn disc(&mut self, x: f32, y: f32, rx: f32, ry: f32, colour: Color) {
        let at = self.spot(x, y);
        self.ink.ellipse(at, vec2(rx, ry) * self.scale, colour);
    }

    /// A disc with an outline round it.
    pub fn lined_disc(&mut self, x: f32, y: f32, rx: f32, ry: f32, colour: Color) {
        self.disc(x, y, rx + self.line, ry + self.line, LINE);
        self.disc(x, y, rx, ry, colour);
    }

    /// The part of a disc above a height, no wider than the disc is there.
    pub fn cap(&mut self, x: f32, y: f32, rx: f32, ry: f32, floor: f32, colour: Color) {
        const PIECES: usize = 14;
        let low = ((floor - y) / ry).clamp(-1.0, 1.0).asin();
        let points: Vec<(f32, f32)> = (0..=PIECES)
            .map(|i| {
                let turn = low + (PI - 2.0 * low) * i as f32 / PIECES as f32;
                (x + turn.cos() * rx, y + turn.sin() * ry)
            })
            .collect();
        self.convex(&points, colour);
    }

    pub fn stroke(&mut self, points: &[(f32, f32)], width: f32, colour: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot(x, y)).collect();
        self.ink.stroke(&points, width * self.scale, colour, false);
    }

    /// An arm or a leg: a thick line with round ends and an outline.
    pub fn limb(&mut self, points: &[(f32, f32)], width: f32, colour: Color) {
        let ends = [points[0], points[points.len() - 1]];
        for (extra, colour) in [(self.line * 2.0, LINE), (0.0, colour)] {
            self.stroke(points, width + extra, colour);
            for (x, y) in ends {
                let radius = (width + extra) / 2.0;
                self.disc(x, y, radius, radius, colour);
            }
        }
    }

    pub fn convex(&mut self, points: &[(f32, f32)], colour: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot(x, y)).collect();
        self.ink.convex(&points, colour);
    }

    /// A polygon with no hollows and an outline round it.
    pub fn lined_convex(&mut self, points: &[(f32, f32)], colour: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| self.spot(x, y)).collect();
        self.ink
            .stroke(&points, self.line * 2.0 * self.scale, LINE, true);
        self.ink.convex(&points, colour);
    }
}
