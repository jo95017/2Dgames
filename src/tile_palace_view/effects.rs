//! Chips, dust and stars.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, MINT, PAPER, PLASTER, SKY, WARM, WHITE, pen};
use super::pictures::star;
use super::wall::Wall;
use crate::shared::ink::Ink;
use crate::shared::poster::chip;
use crate::shared::random::hash;
use crate::tile_palace::Way;

const FALL: f32 = 720.0;

struct Bit {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    twinkles: Vec<(Vec2, f32)>,
    pub shake: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(61, self.count)
    }

    fn throw(&mut self, at: Vec2, vel: Vec2, size: f32, life: f32, colour: Color) {
        self.bits.push(Bit {
            at,
            vel,
            age: 0.0,
            life,
            size,
            colour,
        });
    }

    /// Dust from the edge that a tile has come to rest against.
    pub fn slid(&mut self, wall: &Wall, tile: Vec2, way: Way) {
        let out = match way {
            Way::Up => vec2(0.0, -1.0),
            Way::Down => vec2(0.0, 1.0),
            Way::Left => vec2(-1.0, 0.0),
            Way::Right => vec2(1.0, 0.0),
        };
        for _ in 0..5 {
            let along = self.chance() - 0.5;
            let at = wall.middle(tile) + (out * 0.48 + out.perp() * along) * wall.cell();
            let vel = -out * 60.0 * self.chance() + vec2(0.0, -60.0 * self.chance());
            let size = 4.0 + 4.0 * self.chance();
            self.throw(at, vel, size, 0.35, PLASTER);
        }
    }

    pub fn stuck(&mut self) {
        self.shake = self.shake.max(0.25);
    }

    /// The last tile goes home.
    pub fn mended(&mut self, wall: &Wall) {
        self.shake = 0.5;
        let colours = [GOLD, CORAL, MINT, SKY, PAPER, WHITE];
        for k in 0..70 {
            // Out of the frame on every side.
            let along = self.chance() * 4.0;
            let (side, t) = (along as usize, along.fract());
            let edge = [vec2(t, 0.0), vec2(1.0, t), vec2(t, 1.0), vec2(0.0, t)][side.min(3)];
            let out = [
                vec2(0.0, -1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.4),
                vec2(-1.0, 0.0),
            ][side.min(3)];
            let at = wall.corner + edge * wall.wide;
            let vel = out * (120.0 + 260.0 * self.chance()) - vec2(0.0, 260.0 * self.chance());
            let (size, life) = (8.0 + 9.0 * self.chance(), 0.8 + 0.9 * self.chance());
            self.throw(at, vel, size, life, colours[k % colours.len()]);
        }
        for k in 0..16 {
            let off = vec2(self.chance(), self.chance());
            let at = wall.corner + off * wall.wide;
            self.twinkles.push((at, -0.05 * k as f32));
        }
    }

    /// A dollop of plaster arrives.
    pub fn splat(&mut self, at: Vec2) {
        self.shake = 0.6;
        for _ in 0..22 {
            let angle = -TAU * 0.5 * self.chance();
            let vel = Vec2::from_angle(angle) * (90.0 + 300.0 * self.chance());
            let size = 5.0 + 10.0 * self.chance();
            self.throw(at, vel, size, 0.8, PLASTER);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.4 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel.y += FALL * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for (_, age) in &mut self.twinkles {
            *age += dt;
        }
        self.twinkles.retain(|(_, age)| *age < 0.7);
    }

    pub fn draw(&self, ink: &mut Ink) {
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            chip(ink, bit.at, bit.size * (0.4 + 0.6 * left), bit.colour);
        }
        for &(at, age) in self.twinkles.iter().filter(|(_, age)| *age > 0.0) {
            let size = 34.0 * (age / 0.7 * TAU / 2.0).sin();
            star(&mut pen(ink, WARM, at, 1.0), Vec2::ZERO, size, WHITE);
        }
    }
}
