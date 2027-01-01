//! Roses, stars and bits of leaf, and the garden gate that shuts between scenes.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{AMBER, CORAL, EMERALD, GOLD, LIME, ROSE, RUBY, SKY, SOOT, SPROUT, WHITE};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::poster::chip;
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

enum Look {
    Chip,
    Star,
    Flower,
}

struct Bit {
    at: Vec2,
    vel: Vec2,
    fall: f32,
    /// Below nothing, it has not appeared yet.
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    look: Look,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    count: i64,
}

/// A star with four points.
pub fn star(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    for (x, y) in [(size, size * 0.2), (size * 0.2, size)] {
        ink.convex(
            &[
                at - vec2(x, 0.0),
                at - vec2(0.0, y),
                at + vec2(x, 0.0),
                at + vec2(0.0, y),
            ],
            colour,
        );
    }
}

/// A disc too small for anybody to count its sides.
fn disc(ink: &mut Ink, at: Vec2, radius: f32, colour: Color) {
    let round: [Vec2; 6] =
        std::array::from_fn(|k| at + Vec2::from_angle(TAU * k as f32 / 6.0) * radius);
    ink.convex(&round, colour);
}

/// A flower thrown to an artist.
pub fn flower(ink: &mut Ink, at: Vec2, size: f32, turn: f32, colour: Color) {
    let way = Vec2::from_angle(turn);
    ink.line(at, at - way * size * 2.1, size * 0.24, EMERALD);
    for k in 0..5 {
        let petal = at + Vec2::from_angle(turn + TAU * k as f32 / 5.0) * size * 0.5;
        disc(ink, petal, size * 0.44, colour);
    }
    disc(ink, at, size * 0.36, mix(colour, SOOT, 0.35));
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(83, self.count)
    }

    /// A few stars round a place.
    pub fn sparkle(&mut self, at: Vec2, count: usize, wide: f32) {
        for k in 0..count {
            let out = Vec2::from_angle(TAU * self.chance()) * wide * self.chance();
            let size = 12.0 + 9.0 * self.chance();
            self.bits.push(Bit {
                at: at + out,
                vel: Vec2::ZERO,
                fall: 0.0,
                age: -0.07 * k as f32,
                life: 0.55,
                size,
                colour: WHITE,
                look: Look::Star,
            });
        }
    }

    /// Dust off the paving, or the crumbs of a lettuce.
    pub fn burst(&mut self, at: Vec2, count: usize, colours: [Color; 2], speed: f32) {
        for k in 0..count {
            let way = Vec2::from_angle(TAU * self.chance());
            let fast = speed * (0.5 + 0.7 * self.chance());
            let size = 6.0 + 7.0 * self.chance();
            self.bits.push(Bit {
                at,
                vel: way * fast - vec2(0.0, speed * 0.6),
                fall: 520.0,
                age: 0.0,
                life: 0.75,
                size,
                colour: colours[k % 2],
                look: Look::Chip,
            });
        }
    }

    pub fn crumbs(&mut self, at: Vec2) {
        self.burst(at, 14, [LIME, SPROUT], 190.0);
    }

    /// Flowers from the vegetable bed, thrown up over the paving.
    pub fn bouquet(&mut self) {
        for k in 0..26 {
            let from = vec2(60.0 + 640.0 * self.chance(), HEIGHT);
            let vel = vec2(
                180.0 * (self.chance() - 0.5),
                -560.0 - 260.0 * self.chance(),
            );
            let (age, size) = (-1.3 * self.chance(), 9.0 + 6.0 * self.chance());
            self.bits.push(Bit {
                at: from,
                vel,
                fall: 720.0,
                age,
                life: 2.2,
                size,
                colour: [RUBY, GOLD, ROSE, WHITE, CORAL, SKY, AMBER][k % 7],
                look: Look::Flower,
            });
        }
    }

    pub fn step(&mut self, dt: f32) {
        for bit in &mut self.bits {
            bit.age += dt;
            if bit.age > 0.0 {
                bit.vel.y += bit.fall * dt;
                bit.at += bit.vel * dt;
            }
        }
        self.bits.retain(|bit| bit.age < bit.life);
    }

    pub fn draw(&self, ink: &mut Ink) {
        for bit in self.bits.iter().filter(|bit| bit.age > 0.0) {
            let t = bit.age / bit.life;
            match bit.look {
                Look::Chip => chip(ink, bit.at, bit.size * (1.0 - t * t), bit.colour),
                Look::Star => star(ink, bit.at, bit.size * (t * PI).sin() * 1.5, bit.colour),
                Look::Flower => {
                    flower(ink, bit.at, bit.size, bit.age * 4.0 + bit.size, bit.colour);
                }
            }
        }
    }
}

/// Two halves of a green gate, which come together over the picture. 1 is shut.
pub fn gate(ink: &mut Ink, shut: f32) {
    if shut <= 0.0 {
        return;
    }
    let t = shut.min(1.0);
    let wide = WIDTH / 2.0 * (1.0 - (1.0 - t) * (1.0 - t));
    for side in [-1.0, 1.0] {
        let edge = WIDTH / 2.0 + side * (WIDTH / 2.0 - wide);
        let at = |x: f32| edge + side * x;
        let board = |ink: &mut Ink, from: f32, to: f32, top: f32, low: f32, colour: Color| {
            let (a, b) = (at(from), at(to));
            ink.rect(a.min(b), top, (b - a).abs(), low - top, colour);
        };
        ink.rect(at(0.0).min(at(-14.0)), 0.0, 14.0, HEIGHT, fade(SOOT, 0.35));
        for k in 0..6 {
            let from = 108.0 * k as f32;
            board(ink, from, from + 108.0, 0.0, HEIGHT, EMERALD);
            board(ink, from, from + 7.0, 0.0, HEIGHT, mix(EMERALD, LIME, 0.55));
            board(
                ink,
                from + 101.0,
                from + 108.0,
                0.0,
                HEIGHT,
                mix(EMERALD, SOOT, 0.5),
            );
        }
        for top in [110.0, 540.0] {
            board(ink, 0.0, 640.0, top, top + 66.0, mix(EMERALD, SOOT, 0.25));
            board(ink, 0.0, 640.0, top, top + 6.0, mix(EMERALD, LIME, 0.6));
        }
        ink.circle(vec2(at(50.0), 360.0), 21.0, SOOT);
        ink.circle(vec2(at(50.0), 357.0), 18.0, GOLD);
        ink.circle(vec2(at(50.0) - 5.0, 351.0), 6.0, WHITE);
    }
}
