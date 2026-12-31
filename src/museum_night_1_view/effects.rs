//! Dust, stars, feathers and points that float up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::guard::star;
use super::kit::{Brush, CREAM, DARK, GOLD, SCARLET};
use crate::museum_night::{Bumper, WIDTH};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// More bits than this would be a mess, and too much for a Raspberry Pi.
const MOST: usize = 130;
const RING: f32 = 0.42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Dust,
    Star,
    /// A scrap of paper, or a chip of plaster.
    Scrap,
    Feather,
}

struct Bit {
    look: Look,
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

struct Ring {
    at: Vec2,
    age: f32,
    reach: f32,
    colour: Color,
}

struct Word {
    text: String,
    at: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    rings: Vec<Ring>,
    words: Vec<Word>,
    pub shake: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(707, self.count)
    }

    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.chance() * TAU)
    }

    fn throw(&mut self, look: Look, at: Vec2, vel: Vec2, size: f32, life: f32, colour: Color) {
        if self.bits.len() < MOST {
            self.bits.push(Bit {
                look,
                at,
                vel,
                age: 0.0,
                life,
                size,
                colour,
            });
        }
    }

    fn ring(&mut self, at: Vec2, reach: f32, colour: Color) {
        self.rings.push(Ring {
            at,
            age: 0.0,
            reach,
            colour,
        });
    }

    pub fn say(&mut self, text: String, at: Vec2, size: f32, life: f32, colour: Color) {
        // Near an edge it is moved in, so that all of it can be read.
        let half = 0.5 * size * text.len() as f32 + 12.0;
        let at = at.clamp(vec2(half, 84.0), vec2((WIDTH - half).max(half), 690.0));
        self.words.push(Word {
            text,
            at,
            age: 0.0,
            life,
            size,
            colour,
        });
    }

    /// Dust from under both boots: a little at every step, and a cloud after a long drop.
    pub fn dust(&mut self, at: Vec2, strength: f32) {
        let count = (2.0 + 9.0 * strength) as usize;
        for k in 0..count {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let vel = vec2(side * (30.0 + 130.0 * strength * self.chance()), -18.0);
            let from = at + vec2(side * 7.0, -3.0);
            let size = 3.0 + 5.0 * strength * (0.5 + self.chance());
            self.throw(Look::Dust, from, vel, size, 0.42, hex(0xcfd8ff));
        }
    }

    pub fn bone(&mut self, at: Vec2, points: u32) {
        for _ in 0..12 {
            let vel = self.way() * (60.0 + 150.0 * self.chance());
            let size = 5.0 + 4.0 * self.chance();
            self.throw(Look::Star, at, vel, size, 0.5, hex(0xfff08c));
        }
        self.ring(at, 48.0, GOLD);
        self.say(
            format!("+{points}"),
            at + vec2(46.0, -34.0),
            23.0,
            0.9,
            GOLD,
        );
    }

    pub fn bumped(&mut self, at: Vec2, by: Bumper, turn: usize) {
        let middle = at - vec2(0.0, 24.0);
        let cries: [&str; 3] = match by {
            Bumper::Armour => ["CLANG!", "PARDON ME!", "BONK!"],
            Bumper::Goose => ["HONK!", "HOW RUDE!", "GOOSED!"],
            Bumper::Fall => ["OOF!", "SPLAT!", "THUD!"],
            Bumper::Clock => ["TOO LATE!", "BEDTIME!", "YAWN!"],
        };
        self.shake = match by {
            Bumper::Clock => 0.3,
            Bumper::Fall => 1.0,
            _ => 0.8,
        };
        for k in 0..16 {
            let vel = self.way() * (70.0 + 190.0 * self.chance());
            let (look, paint) = match (by, k % 3) {
                (Bumper::Goose, _) => (Look::Feather, CREAM),
                (Bumper::Fall, 0) => (Look::Scrap, hex(0xd8c8e8)),
                (Bumper::Fall, _) => (Look::Dust, hex(0xcfd8ff)),
                (_, 0) => (Look::Star, CREAM),
                _ => (Look::Star, GOLD),
            };
            let (size, life) = match look {
                Look::Feather => (9.0, 1.5),
                Look::Dust => (9.0, 0.6),
                _ => (6.0 + 5.0 * self.chance(), 0.6),
            };
            self.throw(look, middle, vel, size, life, paint);
        }
        if by != Bumper::Clock {
            self.throw(Look::Star, middle, Vec2::ZERO, 46.0, 0.13, CREAM);
            self.ring(middle, 86.0, CREAM);
            self.ring(middle, 54.0, SCARLET);
        }
        let cry = cries[turn % cries.len()];
        self.say(cry.into(), at - vec2(0.0, 96.0), 36.0, 1.5, GOLD);
    }

    /// The guard is back at the door, and as keen as ever.
    pub fn back(&mut self, at: Vec2) {
        for _ in 0..9 {
            let vel = self.way() * (50.0 + 90.0 * self.chance());
            self.throw(Look::Star, at - vec2(0.0, 26.0), vel, 6.0, 0.5, GOLD);
        }
        self.ring(at - vec2(0.0, 26.0), 60.0, GOLD);
    }

    /// The skeleton is whole.
    pub fn whole(&mut self) {
        self.shake = 0.6;
        const PAPER: [u32; 5] = [0xffc848, 0xe8243c, 0x30d8c0, 0x8cb0ff, 0xfff2d4];
        for k in 0..70 {
            let side = if k % 2 == 0 { 0.0 } else { WIDTH };
            let up = 330.0 + 420.0 * self.chance();
            let across = (120.0 + 560.0 * self.chance()) * if side > 0.0 { -1.0 } else { 1.0 };
            let size = 9.0 + 8.0 * self.chance();
            let life = 2.2 + 1.3 * self.chance();
            let paint = hex(PAPER[k % PAPER.len()]);
            self.throw(
                Look::Scrap,
                vec2(side, 430.0),
                vec2(across, -up),
                size,
                life,
                paint,
            );
        }
    }

    pub fn clear(&mut self) {
        self.bits.clear();
        self.rings.clear();
        self.words.clear();
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.6 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            let (drag, pull) = match bit.look {
                Look::Dust => (3.4, -20.0),
                Look::Star => (2.2, 60.0),
                Look::Scrap => (0.9, 330.0),
                Look::Feather => (2.8, 70.0),
            };
            bit.vel *= 1.0 - drag * dt;
            bit.vel.y += pull * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for ring in &mut self.rings {
            ring.age += dt;
        }
        self.rings.retain(|ring| ring.age < RING);
        for word in &mut self.words {
            word.age += dt;
            word.at.y -= 30.0 * dt;
        }
        self.words.retain(|word| word.age < word.life);
    }

    pub fn draw(&self, ink: &mut Ink) {
        for ring in &self.rings {
            let t = ring.age / RING;
            let reach = ring.reach * (1.0 - (1.0 - t).powi(3));
            let paint = fade(ring.colour, 1.0 - t * t);
            ink.ring(ring.at, reach, 6.0 * (1.0 - t), paint);
        }
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            let turn = bit.at.x * 0.03 + bit.age * 5.0;
            match bit.look {
                Look::Dust => {
                    let size = bit.size * (0.6 + 0.9 * (1.0 - left));
                    ink.circle(bit.at, size, fade(bit.colour, left.sqrt() * 0.7));
                }
                Look::Star => {
                    let mut brush = Brush::new(ink, bit.at, Vec2::ONE);
                    brush.place.angle = turn;
                    star(
                        &mut brush,
                        (0.0, 0.0),
                        bit.size * (0.3 + 0.7 * left),
                        bit.colour,
                    );
                }
                Look::Scrap => {
                    let half = bit.size * 0.5;
                    let way = Vec2::from_angle(turn);
                    // It tumbles, and is narrower when it is edge on.
                    let side = way.perp() * half * (0.25 + 0.75 * (turn * 1.7).sin().abs());
                    let long = way * half;
                    let at = bit.at;
                    ink.hard = true;
                    ink.convex(
                        &[
                            at - long - side,
                            at + long - side,
                            at + long + side,
                            at - long + side,
                        ],
                        bit.colour,
                    );
                    ink.convex(
                        &[at - long - side, at + long + side, at - long + side],
                        mix(bit.colour, DARK, 0.3),
                    );
                    ink.hard = false;
                }
                Look::Feather => {
                    let mut brush = Brush::new(ink, bit.at, Vec2::splat(bit.size / 14.0));
                    brush.place.angle = 1.3 * (bit.age * 4.0 + bit.at.x * 0.1).sin();
                    super::guard::feather(&mut brush);
                }
            }
        }
    }

    pub fn draw_words(&self, ink: &mut Ink, letters: &Lettering) {
        for word in &self.words {
            let grow = (word.age / 0.1).min(1.0);
            let grow = grow * (1.0 + 0.35 * (1.0 - (word.age / 0.25).min(1.0)));
            let left = ((word.life - word.age) / 0.2).clamp(0.0, 1.0);
            outlined(
                ink,
                letters,
                &word.text,
                word.at,
                word.size * grow,
                fade(word.colour, left),
            );
        }
    }
}

/// Words in the middle of a scene, with a dark edge all round them.
pub fn outlined(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, size: f32, paint: Color) {
    let (weight, spread) = (0.2, 0.045);
    // The edge is the same letters, thicker by this much all round, and set closer so that
    // each still lies under its own.
    let edge = (size * 0.12).min(4.5);
    let grown = size + edge * 2.0;
    let under = Style::new(grown, fade(DARK, paint.a))
        .weight((size * weight + edge * 2.0) / grown)
        .spread((size * spread - edge * 2.28) / grown)
        .light()
        .centred();
    let over = Style::new(size, paint)
        .weight(weight)
        .spread(spread)
        .light()
        .centred();
    let at = at - vec2(0.0, size / 2.0);
    letters.write(ink, text, at + vec2(0.0, 1.5 - edge), &under);
    letters.write(ink, text, at, &over);
}
