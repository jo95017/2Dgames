//! Smoke, sparks and paper confetti, and the points that float off a word.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::*;
use super::scene::shout;
use super::worlds::spark;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::Lettering;
use crate::shared::random::Random;

/// Most bits in the air at once.
const LIMIT: usize = 320;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// Drawn with the scene, behind the words.
    Smoke,
    Spark,
    Paper,
}

#[derive(Debug, Clone, Copy)]
struct Bit {
    kind: Kind,
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

struct Note {
    text: String,
    at: Vec2,
    age: f32,
}

pub struct Effects {
    bits: Vec<Bit>,
    notes: Vec<Note>,
    random: Random,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            bits: Vec::new(),
            notes: Vec::new(),
            random: Random::new(9),
        }
    }

    fn add(&mut self, bit: Bit) {
        if self.bits.len() < LIMIT {
            self.bits.push(bit);
        }
    }

    /// Moves everything on. `fall` is how far the scenery dropped in this step.
    pub fn step(&mut self, dt: f32, fall: f32) {
        for bit in &mut self.bits {
            bit.age += dt;
            bit.at += bit.vel * dt;
            match bit.kind {
                Kind::Smoke => {
                    bit.vel *= 1.0 - 1.6 * dt;
                    bit.at.y += fall;
                }
                Kind::Spark => bit.vel *= 1.0 - 2.4 * dt,
                Kind::Paper => {
                    bit.vel.y = (bit.vel.y + 260.0 * dt).min(120.0);
                    bit.vel.x *= 1.0 - 1.2 * dt;
                }
            }
        }
        self.bits
            .retain(|bit| bit.age < bit.life && bit.at.y < 780.0 + bit.size);
        for note in &mut self.notes {
            note.age += dt;
        }
        self.notes.retain(|note| note.age < 1.4);
    }

    /// Smoke that rolls away along the ground on both sides.
    pub fn billow(&mut self, at: Vec2, strength: f32) {
        for side in [-1.0, 1.0] {
            let push = self.random.range(60.0, 420.0) * strength;
            let lift = self.random.range(-60.0, 10.0);
            let (size, life) = (self.random.range(22.0, 46.0), self.random.range(1.3, 2.6));
            let warm = self.random.unit() * 0.4;
            self.add(Bit {
                kind: Kind::Smoke,
                at: at + vec2(side * 20.0, 0.0),
                vel: vec2(side * push, lift),
                age: 0.0,
                life,
                size,
                colour: mix(hex(0xe9ecf8), hex(0xffc89a), warm),
            });
        }
    }

    /// Smoke left behind in the air.
    pub fn trail(&mut self, at: Vec2, size: f32) {
        let vel = vec2(self.random.spread(30.0), self.random.range(40.0, 120.0));
        let size = size * self.random.range(0.7, 1.2);
        self.add(Bit {
            kind: Kind::Smoke,
            at,
            vel,
            age: 0.0,
            life: 0.9,
            size,
            colour: hex(0xdfe3f5),
        });
    }

    /// Dust where a part has landed.
    pub fn puff(&mut self, at: Vec2) {
        for _ in 0..5 {
            let vel = vec2(self.random.spread(150.0), self.random.range(-50.0, 10.0));
            let size = self.random.range(7.0, 14.0);
            self.add(Bit {
                kind: Kind::Smoke,
                at,
                vel,
                age: 0.0,
                life: 0.5,
                size,
                colour: CREAM,
            });
        }
    }

    pub fn burst(&mut self, at: Vec2, colour: Color, count: u32) {
        for _ in 0..count {
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let speed = self.random.range(80.0, 300.0);
            let (size, life) = (self.random.range(6.0, 13.0), self.random.range(0.4, 0.8));
            self.add(Bit {
                kind: Kind::Spark,
                at,
                vel: way * speed,
                age: 0.0,
                life,
                size,
                colour,
            });
        }
    }

    pub fn confetti(&mut self, count: u32) {
        for _ in 0..count {
            let at = vec2(
                self.random.range(80.0, 1200.0),
                self.random.range(-60.0, -10.0),
            );
            let vel = vec2(self.random.spread(90.0), self.random.range(20.0, 160.0));
            let colours = [RED, YELLOW, TEAL, PINK, SKY, ORANGE];
            let colour = colours[(self.random.unit() * 6.0) as usize % 6];
            let size = self.random.range(6.0, 11.0);
            self.add(Bit {
                kind: Kind::Paper,
                at,
                vel,
                age: 0.0,
                life: 5.0,
                size,
                colour,
            });
        }
    }

    pub fn note(&mut self, text: String, at: Vec2) {
        self.notes.push(Note { text, at, age: 0.0 });
    }

    /// Makes room for bigger words.
    pub fn clear_notes(&mut self) {
        self.notes.clear();
    }

    pub fn draw_smoke(&self, ink: &mut Ink) {
        for bit in self.bits.iter().filter(|bit| bit.kind == Kind::Smoke) {
            let t = bit.age / bit.life;
            let size = bit.size * (0.6 + 1.1 * t);
            ink.circle(bit.at, size, fade(bit.colour, 0.85 * (1.0 - t * t)));
        }
    }

    pub fn draw_bits(&self, ink: &mut Ink) {
        for bit in &self.bits {
            let t = bit.age / bit.life;
            match bit.kind {
                Kind::Smoke => {}
                Kind::Spark => {
                    spark(ink, bit.at, bit.size * (1.0 - t), bit.colour);
                }
                Kind::Paper => {
                    // Each piece turns over as it falls.
                    let turn = bit.age * 5.0 + bit.size * 9.0;
                    let along = Vec2::from_angle(turn * 0.4) * bit.size;
                    let across = along.perp() * 0.7 * turn.cos();
                    let colour = fade(bit.colour, ((1.0 - t) * 5.0).min(1.0));
                    let corners = [
                        bit.at - along - across,
                        bit.at + along - across,
                        bit.at + along + across,
                        bit.at - along + across,
                    ];
                    ink.convex(&corners, colour);
                }
            }
        }
    }

    pub fn draw_notes(&self, ink: &mut Ink, letters: &Lettering) {
        for note in &self.notes {
            let clear = ((1.4 - note.age) * 3.0).min(1.0);
            let at = note.at - vec2(0.0, 46.0 * (note.age * 1.4).min(1.0));
            shout(ink, letters, &note.text, at, 28.0, clear);
        }
    }
}
