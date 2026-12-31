//! Bits of cheese, sparks, smoke, pieces of rocket, and points that float up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::lands::Land;
use super::rocket::{self, PARTS, part, spark};
use crate::moon_cheese::{Rocket, Size, WIDTH, wrap};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::Lamp;
use crate::shared::poster::{GOLD, SOOT, WHITE};
use crate::shared::random::hash;

/// More bits than this would be a mess, and too much for a Raspberry Pi.
const MOST: usize = 170;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Chunk,
    Puff,
    Star,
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

struct Piece {
    kind: usize,
    at: Vec2,
    vel: Vec2,
    spin: f32,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    rings: Vec<Ring>,
    words: Vec<Word>,
    pieces: Vec<Piece>,
    pub shake: f32,
    count: i64,
}

const RING: f32 = 0.4;
const PIECE: f32 = 2.3;

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(303, self.count)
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
        let at = at.clamp(vec2(half, 60.0), vec2(WIDTH - half, 690.0));
        self.words.push(Word {
            text,
            at,
            age: 0.0,
            life,
            size,
            colour,
        });
    }

    /// Smoke from the tail, once every few steps.
    pub fn thrust(&mut self, rocket: &Rocket) {
        let back = -rocket.nose();
        let at = rocket.at + back * 34.0;
        let vel = rocket.velocity * 0.3 + back * 90.0 + self.way() * 22.0;
        let size = 5.0 + 4.0 * self.chance();
        let paint = [GOLD, hex(0xff7a40), hex(0xf05878)][(self.count % 3) as usize];
        self.throw(Look::Puff, at, vel, size, 0.55, paint);
    }

    pub fn fired(&mut self, rocket: &Rocket) {
        let at = rocket.at + rocket.nose() * 40.0;
        self.throw(Look::Star, at, rocket.velocity, 17.0, 0.11, WHITE);
        for _ in 0..3 {
            let vel = rocket.nose() * 120.0 + self.way() * 70.0;
            self.throw(Look::Star, at, vel, 5.0, 0.25, GOLD);
        }
    }

    pub fn broken(&mut self, at: Vec2, size: Size, land: &Land, points: u32) {
        let radius = size.radius();
        let (count, shake) = match size {
            Size::Big => (26, 0.55),
            Size::Middling => (17, 0.38),
            Size::Small => (11, 0.22),
        };
        self.shake = self.shake.max(shake);
        for k in 0..count {
            let way = self.way();
            let from = at + way * radius * (0.2 + 0.6 * self.chance());
            let vel = way * (60.0 + 230.0 * self.chance());
            let big = radius * (0.1 + 0.16 * self.chance());
            let paint = match k % 4 {
                0 => land.rind,
                1 => mix(land.flesh, WHITE, 0.4),
                _ => land.flesh,
            };
            let life = 0.45 + 0.5 * self.chance();
            self.throw(Look::Chunk, from, vel, big.max(4.0), life, paint);
        }
        for _ in 0..count / 4 {
            let vel = self.way() * (180.0 + 160.0 * self.chance());
            self.throw(Look::Star, at, vel, 8.0, 0.35, WHITE);
        }
        self.throw(Look::Star, at, Vec2::ZERO, radius * 1.25, 0.12, WHITE);
        self.ring(at, radius * 1.7, mix(land.flesh, WHITE, 0.5));
        self.say(points.to_string(), at, 15.0, 0.6, WHITE);
    }

    pub fn scooped(&mut self, at: Vec2, points: u32, run: u32) {
        for _ in 0..7 {
            let vel = self.way() * (50.0 + 110.0 * self.chance());
            self.throw(Look::Star, at, vel, 7.0, 0.4, hex(0xfff08c));
        }
        self.ring(at, 34.0, GOLD);
        let size = 19.0 + 2.0 * run.min(6) as f32;
        self.say(
            format!("+{points}"),
            at - vec2(0.0, 48.0 + 20.0 * (run % 3) as f32),
            size,
            0.8,
            GOLD,
        );
    }

    pub fn bumped(&mut self, at: Vec2, turn: usize) {
        self.shake = 1.0;
        for kind in 0..PARTS {
            let way = Vec2::from_angle((kind as f32 + 0.6 * self.chance()) / PARTS as f32 * TAU);
            let piece = Piece {
                kind,
                at: at + way * 12.0,
                vel: way * (110.0 + 120.0 * self.chance()) - vec2(0.0, 60.0),
                spin: 9.0 * (self.chance() - 0.5) + 3.0,
                age: 0.0,
            };
            self.pieces.push(piece);
        }
        for k in 0..18 {
            let vel = self.way() * (40.0 + 150.0 * self.chance());
            let (look, paint) = match k % 3 {
                0 => (Look::Star, GOLD),
                1 => (Look::Puff, WHITE),
                _ => (Look::Puff, hex(0xc0b0e8)),
            };
            let size = 9.0 + 8.0 * self.chance();
            self.throw(look, at, vel, size, 0.7, paint);
        }
        self.ring(at, 110.0, WHITE);
        self.ring(at, 70.0, rocket::RED);
        const CRIES: [&str; 5] = ["BONK!", "OH, CRUMBS!", "KERPLUNK!", "HOW RUDE!", "CLONK!"];
        let cry = CRIES[turn % CRIES.len()];
        self.say(cry.into(), at + vec2(0.0, 84.0), 36.0, 1.25, GOLD);
    }

    /// A ball of wool, or a new rocket, or anything else that goes pop.
    pub fn pop(&mut self, at: Vec2, reach: f32, colour: Color) {
        for _ in 0..10 {
            let vel = self.way() * reach * (1.0 + 2.0 * self.chance());
            self.throw(Look::Chunk, at, vel, 5.0, 0.45, colour);
        }
        self.ring(at, reach, WHITE);
    }

    pub fn cat_hit(&mut self, at: Vec2, points: u32) {
        self.shake = self.shake.max(0.5);
        for k in 0..24 {
            let vel = self.way() * (80.0 + 200.0 * self.chance());
            let paint = [hex(0xc838b0), GOLD, hex(0xff4090), WHITE][k % 4];
            let look = if k % 3 == 0 { Look::Star } else { Look::Chunk };
            let size = 6.0 + 7.0 * self.chance();
            self.throw(look, at, vel, size, 0.9, paint);
        }
        self.ring(at, 90.0, hex(0xff90d8));
        self.say(
            format!("CURSES! +{points}"),
            at - vec2(0.0, 60.0),
            28.0,
            1.4,
            WHITE,
        );
    }

    pub fn cleared(&mut self, at: Vec2) {
        for k in 0..40 {
            let vel = self.way() * (100.0 + 330.0 * self.chance());
            let paint = [GOLD, rocket::RED, hex(0x58e8d0), WHITE][k % 4];
            let size = 6.0 + 8.0 * self.chance();
            self.throw(Look::Star, at, vel, size, 1.3, paint);
        }
        self.ring(at, 260.0, GOLD);
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.6 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel *= 1.0 - 1.9 * dt;
            bit.at = wrap(bit.at + bit.vel * dt);
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for ring in &mut self.rings {
            ring.age += dt;
        }
        self.rings.retain(|ring| ring.age < RING);
        for word in &mut self.words {
            word.age += dt;
            word.at.y -= 26.0 * dt;
        }
        self.words.retain(|word| word.age < word.life);
        for piece in &mut self.pieces {
            piece.age += dt;
            piece.vel.y += 120.0 * dt;
            piece.at += piece.vel * dt;
        }
        self.pieces.retain(|piece| piece.age < PIECE);
    }

    /// What goes under the rocket.
    pub fn draw(&self, ink: &mut Ink, lamp: Lamp) {
        for ring in &self.rings {
            let t = ring.age / RING;
            let reach = ring.reach * (1.0 - (1.0 - t).powi(3));
            ink.ring(
                ring.at,
                reach,
                7.0 * (1.0 - t),
                fade(ring.colour, 1.0 - t * t),
            );
        }
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            match bit.look {
                Look::Chunk => chunk(ink, bit.at, bit.size * (0.45 + 0.55 * left), bit.colour),
                Look::Puff => {
                    let size = bit.size * (0.5 + 0.9 * (1.0 - left));
                    ink.circle(bit.at, size, fade(bit.colour, left.sqrt() * 0.8));
                }
                Look::Star => {
                    let turn = bit.at.x * 0.02 + bit.age * 3.0;
                    spark(ink, bit.at, bit.size * (0.3 + 0.7 * left), turn, bit.colour);
                }
            }
        }
        for piece in &self.pieces {
            let size = 1.25 * (1.0 - (piece.age / PIECE).powi(4)).max(0.05);
            let turn = piece.kind as f32 + piece.spin * piece.age;
            part(ink, lamp, piece.kind, piece.at, turn, size);
        }
    }

    pub fn draw_words(&self, ink: &mut Ink, letters: &Lettering) {
        for word in &self.words {
            let grow = (word.age / 0.1).min(1.0);
            let grow = grow * (1.0 + 0.35 * (1.0 - (word.age / 0.25).min(1.0)));
            let left = ((word.life - word.age) / 0.2).clamp(0.0, 1.0);
            let size = word.size * grow;
            let under = Style::new(size, fade(SOOT, left))
                .weight(0.4)
                .spread(-0.055)
                .light()
                .centred();
            let over = Style::new(size, fade(word.colour, left))
                .weight(0.2)
                .spread(0.045)
                .light()
                .centred();
            let at = word.at - vec2(0.0, size / 2.0);
            // A dark edge all round it, since it may be over cheese.
            letters.write(ink, &word.text, at + vec2(0.0, 1.0), &under);
            letters.write(ink, &word.text, at, &over);
        }
    }
}

/// A flying piece with a light side and a dark one.
fn chunk(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let turn = Vec2::from_angle((at.x + at.y) * 0.035);
    let corners = [
        vec2(-0.6, -0.45),
        vec2(0.5, -0.6),
        vec2(0.62, 0.3),
        vec2(-0.3, 0.62),
    ]
    .map(|corner| at + turn.rotate(corner) * size);
    ink.stroke(&corners, 3.0, SOOT, true);
    ink.convex(&corners, colour);
    ink.convex(
        &[corners[0], corners[2], corners[3]],
        mix(colour, hex(0x8c3050), 0.4),
    );
}
