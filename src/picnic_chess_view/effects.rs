//! Crumbs, dust and stars: small things that fly about for a moment and are gone.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{BERRY, CHEESE, CORAL, CRUST, GOLD, MINT, PAPER, SKY, SOOT};
use crate::shared::ink::{Ink, fade};
use crate::shared::poster::chip;
use crate::shared::random::Random;

/// More than this are never in the air at once.
const MOST: usize = 90;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Crumb,
    Dust,
    Star,
}

#[derive(Debug, Clone, Copy)]
struct Bit {
    at: Vec2,
    speed: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    look: Look,
}

pub struct Effects {
    bits: Vec<Bit>,
    random: Random,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            bits: Vec::new(),
            random: Random::new(1),
        }
    }

    pub fn step(&mut self, dt: f32) {
        for bit in &mut self.bits {
            bit.age += dt;
            bit.at += bit.speed * dt;
            match bit.look {
                Look::Dust => bit.speed *= 1.0 - 4.0 * dt,
                _ => bit.speed.y += 620.0 * dt,
            }
        }
        self.bits.retain(|bit| bit.age < bit.life);
    }

    fn throw(&mut self, at: Vec2, count: usize, force: f32, look: Look, colours: &[Color]) {
        for k in 0..count {
            if self.bits.len() >= MOST {
                return;
            }
            let random = &mut self.random;
            let turn = match look {
                // Dust goes along the ground, and the rest goes up.
                Look::Dust => TAU * k as f32 / count as f32,
                _ => PI * (1.1 + 0.8 * random.unit()),
            };
            let force = force * (0.5 + 0.5 * random.unit());
            self.bits.push(Bit {
                at,
                speed: Vec2::from_angle(turn) * force,
                age: 0.0,
                life: 0.5 + 0.5 * random.unit(),
                size: 5.0 + 6.0 * random.unit(),
                colour: colours[k % colours.len()],
                look,
            });
        }
    }

    /// Somebody has been taken, pie first.
    pub fn crumbs(&mut self, at: Vec2) {
        self.throw(at, 16, 330.0, Look::Crumb, &[CRUST, BERRY, CHEESE, PAPER]);
    }

    /// Something has been put down.
    pub fn dust(&mut self, at: Vec2) {
        self.throw(at, 8, 130.0, Look::Dust, &[PAPER]);
    }

    pub fn stars(&mut self, at: Vec2) {
        self.throw(at, 14, 420.0, Look::Star, &[GOLD, MINT, CORAL, SKY]);
    }

    pub fn draw(&self, ink: &mut Ink) {
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            match bit.look {
                Look::Crumb => chip(ink, bit.at, bit.size * left.sqrt(), bit.colour),
                Look::Dust => {
                    let size = bit.size * (1.4 - 0.4 * left);
                    ink.circle(bit.at, size, fade(bit.colour, 0.6 * left));
                }
                Look::Star => star(
                    ink,
                    bit.at,
                    bit.size * 1.5 * left.sqrt(),
                    bit.age,
                    bit.colour,
                ),
            }
        }
    }
}

/// A star with four points and a dark edge.
pub fn star(ink: &mut Ink, at: Vec2, size: f32, turn: f32, colour: Color) {
    for (grow, paint) in [(1.35, SOOT), (1.0, colour)] {
        for k in 0..2 {
            let way = Vec2::from_angle(turn + PI / 2.0 * k as f32) * size * grow;
            let side = way.perp() * 0.3;
            ink.convex(&[at - way, at + side, at + way, at - side], paint);
        }
    }
}

/// Where something is on its way through the air from one place to another.
pub fn arc(from: Vec2, to: Vec2, t: f32, lift: f32) -> Vec2 {
    from.lerp(to, t) - vec2(0.0, lift * (t * PI).sin())
}
