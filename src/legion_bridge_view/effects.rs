//! Dust, chips of stone and points that float up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::bridge::stone_at;
use super::palette::{GOLD, PAPER, RED, SOOT, TEAL, WHITE};
use crate::legion_bridge::Event;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::chip;
use crate::shared::random::hash;

const FALL: f32 = 620.0;
/// Seconds a stone takes to come down.
pub const LANDS: f32 = 0.24;

struct Bit {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

struct Words {
    text: String,
    at: Vec2,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    words: Vec<Words>,
    pub shake: f32,
    /// Seconds since the last stone was let go, which it is, and what it is worth.
    laid: Option<f32>,
    stone: usize,
    worth: (u32, u32),
    puffs: Vec<(Vec2, f32)>,
    /// 1 as an answer is sent, and then less.
    pub flash: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(23, self.count)
    }

    fn scatter(&mut self, at: Vec2, count: usize, speed: f32, colours: &[Color]) {
        for k in 0..count {
            let angle = -TAU / 2.0 * self.chance();
            let quick = speed * (0.4 + 0.6 * self.chance());
            let bit = Bit {
                at,
                vel: Vec2::from_angle(angle) * quick,
                age: 0.0,
                life: 0.5 + 0.7 * self.chance(),
                size: 5.0 + 6.0 * self.chance(),
                colour: colours[k % colours.len()],
            };
            self.bits.push(bit);
        }
    }

    fn say(&mut self, text: String, at: Vec2) {
        self.words.push(Words { text, at, age: 0.0 });
    }

    pub fn react(&mut self, event: &Event) {
        match *event {
            Event::BridgeStarted => self.laid = None,
            Event::StoneLaid { stone, points, run } => {
                self.stone = stone;
                self.worth = (points, run);
                self.flash = 1.0;
                self.laid = Some(0.0);
            }
            Event::BridgeBuilt { points } => {
                let at = vec2(720.0, 230.0);
                self.shake = 0.7;
                self.scatter(at, 40, 620.0, &[GOLD, RED, TEAL, WHITE]);
                self.say(points.to_string(), at - vec2(0.0, 40.0));
            }
            Event::NumeralRead { points } => {
                let at = vec2(599.0, 420.0);
                self.scatter(at, 16, 240.0, &[GOLD, TEAL, WHITE]);
                self.say(points.to_string(), at);
            }
            Event::Missed => self.flash = 1.0,
            Event::Raided => self.shake = 0.8,
            _ => {}
        }
    }

    /// The falling stone meets its place.
    fn land(&mut self) {
        let at = stone_at(self.stone);
        let (points, run) = self.worth;
        self.shake = self.shake.max(0.75);
        self.scatter(at, 22, 330.0, &[PAPER, WHITE, GOLD]);
        for k in 0..7 {
            let off = vec2(-54.0 + 18.0 * k as f32, 14.0 - 6.0 * (k % 3) as f32);
            let age = 0.12 * self.chance();
            self.puffs.push((at + off, age));
        }
        let text = if run > 2 {
            format!("{points}  RUN {run}")
        } else {
            points.to_string()
        };
        // Clear of the legion, which stands to the left.
        self.say(text, vec2(at.x.clamp(705.0, 800.0), at.y - 110.0));
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.2 * dt).max(0.0);
        self.flash = (self.flash - 2.6 * dt).max(0.0);
        if let Some(laid) = &mut self.laid {
            let before = *laid;
            *laid += dt;
            if before < LANDS && *laid >= LANDS {
                self.land();
            }
        }
        for (_, age) in &mut self.puffs {
            *age += dt;
        }
        self.puffs.retain(|(_, age)| *age < 0.8);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel.y += FALL * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for words in &mut self.words {
            words.age += dt;
        }
        self.words.retain(|words| words.age < 1.5);
    }

    /// How far above its place the newest stone still is.
    pub fn drop(&self) -> f32 {
        let left = (1.0 - self.laid.unwrap_or(1.0) / LANDS).max(0.0);
        330.0 * left * (2.0 - left)
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        for &(at, age) in &self.puffs {
            let t = age / 0.8;
            let radius = 10.0 + 34.0 * t;
            // Each puff is a flat disc with its lit side set into it.
            let at = at - vec2(0.0, 22.0 * t);
            let clear = (1.6 * (1.0 - t)).min(0.9);
            ink.circle(at, radius, fade(mix(PAPER, SOOT, 0.3), clear));
            ink.hard = true;
            ink.circle(
                at + vec2(radius * 0.12, -radius * 0.14),
                radius * 0.82,
                fade(PAPER, clear),
            );
            ink.hard = false;
        }
        ink.hard = true;
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            chip(ink, bit.at, bit.size * (0.4 + 0.6 * left), bit.colour);
        }
        ink.hard = false;
        for words in &self.words {
            let clear = ((1.5 - words.age) * 2.0).min(1.0);
            let at = words.at - vec2(0.0, 34.0 * words.age);
            // A dark edge all round keeps them clear of any sky.
            let edge = Style::new(42.0, fade(SOOT, clear)).weight(0.38).centred();
            letters.write(ink, &words.text, at, &edge);
            let style = Style::new(42.0, fade(GOLD, clear)).weight(0.2).centred();
            letters.write(ink, &words.text, at, &style);
        }
    }
}
