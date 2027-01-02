//! Shards, sparks, rings and rising points: what a hit leaves in the air.

use std::collections::HashMap;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{EMBER, HOT, NIGHT, Palette, WHITE};
use super::words::layered;
use crate::brick_bounce::{Event, Kind, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::Random;

/// The most shards and sparks alive at once.
const MOST: usize = 260;

/// Places remembered behind each ball.
const TRAIL: usize = 16;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Shard,
    Spark,
}

struct Bit {
    look: Look,
    at: Vec2,
    vel: Vec2,
    turn: f32,
    spin: f32,
    size: f32,
    age: f32,
    life: f32,
    colour: Color,
}

struct Ring {
    at: Vec2,
    age: f32,
    reach: f32,
    colour: Color,
}

struct Points {
    at: Vec2,
    age: f32,
    text: String,
    size: f32,
}

/// A bolt of light from the top of the court to a brick.
struct Bolt {
    to: Vec2,
    age: f32,
}

/// What a ball has left behind it, and how it is squashed.
#[derive(Clone)]
pub struct Tail {
    pub places: Vec<Vec2>,
    pub squash: f32,
    /// Which way the surface it last met faces. The ball is drawn along it, so it is never zero.
    pub normal: Vec2,
}

impl Default for Tail {
    fn default() -> Self {
        Self {
            places: Vec::new(),
            squash: 0.0,
            normal: Vec2::NEG_Y,
        }
    }
}

pub struct Effects {
    bits: Vec<Bit>,
    rings: Vec<Ring>,
    points: Vec<Points>,
    bolts: Vec<Bolt>,
    pub tails: Vec<Tail>,
    /// Bricks lately hit, by number, from 1 down to 0.
    flashes: HashMap<usize, f32>,
    /// The bat lately hit, from 1 down to 0, and where.
    pub struck: f32,
    pub struck_off: f32,
    pub net_struck: f32,
    pub shake: f32,
    random: Random,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            bits: Vec::new(),
            rings: Vec::new(),
            points: Vec::new(),
            bolts: Vec::new(),
            tails: Vec::new(),
            flashes: HashMap::new(),
            struck: 0.0,
            struck_off: 0.0,
            net_struck: 0.0,
            shake: 0.0,
            random: Random::new(41),
        }
    }

    pub fn flash(&self, id: usize) -> f32 {
        self.flashes.get(&id).copied().unwrap_or(0.0)
    }

    fn throw(&mut self, look: Look, at: Vec2, count: usize, speed: f32, colour: Color) {
        for _ in 0..count {
            if self.bits.len() >= MOST {
                return;
            }
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let shard = look == Look::Shard;
            let tint = self.random.unit() * 0.5;
            self.bits.push(Bit {
                look,
                at: at + way * self.random.range(0.0, if shard { 18.0 } else { 3.0 }),
                vel: way * speed * self.random.range(0.3, 1.0),
                turn: self.random.range(0.0, 6.0),
                spin: self.random.spread(9.0),
                size: self.random.range(5.0, 12.0),
                age: 0.0,
                life: if shard {
                    self.random.range(0.5, 0.95)
                } else {
                    self.random.range(0.18, 0.4)
                },
                colour: mix(colour, WHITE, tint),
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

    /// Squashes the ball nearest a bounce.
    fn squash(&mut self, at: Vec2, world: &World) {
        let near = (0..world.balls.len())
            .min_by(|&a, &b| {
                let far = |i: usize| world.balls[i].at.distance_squared(at);
                far(a).total_cmp(&far(b))
            })
            .filter(|&i| i < self.tails.len());
        if let Some(i) = near {
            self.tails[i].squash = 1.0;
            self.tails[i].normal = (world.balls[i].at - at).normalize_or(Vec2::Y);
        }
    }

    pub fn react(&mut self, event: &Event, world: &World, palette: &Palette) {
        match *event {
            Event::WallStarted => self.tails.clear(),
            Event::Launched { at } => self.throw(Look::Spark, at, 8, 220.0, palette.neon),
            Event::EdgeHit { at } => {
                self.throw(Look::Spark, at, 5, 190.0, palette.neon);
                self.squash(at, world);
            }
            Event::BatHit { at, off } => {
                self.struck = 1.0;
                self.struck_off = off;
                self.throw(Look::Spark, at + vec2(0.0, 9.0), 8, 240.0, palette.neon);
                self.squash(at + vec2(0.0, 20.0), world);
            }
            Event::Stuck { at } => {
                self.struck = 0.7;
                self.ring(at, 34.0, palette.neon);
            }
            Event::BrickHit { at, id, kind, .. } => {
                self.flashes.insert(id, 1.0);
                let colour = if kind == Kind::Core {
                    WHITE
                } else {
                    palette.neon
                };
                self.throw(Look::Spark, at, 12, 260.0, colour);
                self.throw(Look::Shard, at, 4, 200.0, colour);
                self.squash(at, world);
                if kind == Kind::Core {
                    self.ring(at, 110.0, palette.neon);
                }
            }
            Event::Clang { at, id } => {
                self.flashes.insert(id, 1.0);
                self.throw(Look::Spark, at, 7, 230.0, WHITE);
                self.squash(at, world);
            }
            Event::BrickBroken {
                at,
                kind,
                colour,
                run,
                points,
                ..
            } => {
                let glass = if kind == Kind::Burst {
                    HOT
                } else {
                    palette.glass[usize::from(colour % 4)]
                };
                let many = if kind == Kind::Core { 90 } else { 11 };
                self.throw(Look::Shard, at, many, 250.0, glass);
                self.throw(Look::Spark, at, 6, 260.0, WHITE);
                self.squash(at, world);
                if run > 1 && self.points.len() < 14 {
                    self.points.push(Points {
                        at,
                        age: 0.0,
                        text: points.to_string(),
                        size: 13.0 + 1.3 * run.min(10) as f32,
                    });
                }
            }
            Event::Burst { at } => {
                self.shake = 1.0;
                self.throw(Look::Spark, at, 20, 460.0, EMBER);
                self.ring(at, 104.0, EMBER);
                self.ring(at, 70.0, HOT);
            }
            Event::Zapped { at } => self.bolts.push(Bolt { to: at, age: 0.0 }),
            Event::GiftTaken { at, kind } => {
                let colour = super::palette::of_gift(kind);
                self.ring(at, 80.0, colour);
                self.throw(Look::Spark, at, 16, 280.0, colour);
            }
            Event::NetCaught { at } => {
                self.net_struck = 1.0;
                let green = super::palette::of_gift(crate::brick_bounce::GiftKind::Net);
                self.throw(Look::Spark, at, 12, 260.0, green);
                self.squash(at + vec2(0.0, 20.0), world);
            }
            Event::Unlocked { .. } => {
                self.shake = 1.0;
                self.ring(crate::brick_bounce::VAULT, 260.0, palette.neon);
                self.ring(crate::brick_bounce::VAULT, 170.0, WHITE);
            }
            Event::BallLost { .. }
            | Event::LifeLost
            | Event::LifeWon
            | Event::GiftDropped { .. }
            | Event::WallCleared
            | Event::Won
            | Event::Lost => {}
        }
    }

    pub fn step(&mut self, world: &World, dt: f32) {
        self.struck = (self.struck - dt * 7.0).max(0.0);
        self.net_struck = (self.net_struck - dt * 3.0).max(0.0);
        self.shake = (self.shake - dt * 4.5).max(0.0);
        self.flashes.retain(|_, flash| {
            *flash -= dt * 6.0;
            *flash > 0.0
        });

        self.tails.resize(world.balls.len(), Tail::default());
        for (tail, ball) in self.tails.iter_mut().zip(&world.balls) {
            tail.squash = (tail.squash - dt * 9.0).max(0.0);
            // A ball lost from the middle of the list moves the others up.
            let jumped = tail
                .places
                .first()
                .is_some_and(|place| place.distance(ball.at) > 60.0);
            if jumped || ball.resting.is_some() {
                tail.places.clear();
            }
            tail.places.insert(0, ball.at);
            tail.places.truncate(TRAIL);
        }

        for bit in &mut self.bits {
            bit.age += dt;
            bit.at += bit.vel * dt;
            bit.turn += bit.spin * dt;
            match bit.look {
                Look::Shard => bit.vel.y += 620.0 * dt,
                Look::Spark => bit.vel *= 1.0 - 3.5 * dt,
            }
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for age in self
            .rings
            .iter_mut()
            .map(|ring| &mut ring.age)
            .chain(self.points.iter_mut().map(|points| &mut points.age))
            .chain(self.bolts.iter_mut().map(|bolt| &mut bolt.age))
        {
            *age += dt;
        }
        self.rings.retain(|ring| ring.age < 0.4);
        self.points.retain(|points| points.age < 0.8);
        self.bolts.retain(|bolt| bolt.age < 0.35);
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        for ring in &self.rings {
            let t = ring.age / 0.4;
            let far = ring.reach * (1.0 - (1.0 - t) * (1.0 - t));
            ink.ring(
                ring.at,
                far,
                9.0 * (1.0 - t) + 1.0,
                fade(ring.colour, 1.0 - t),
            );
        }
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            match bit.look {
                Look::Shard => shard(
                    ink,
                    bit.at,
                    bit.turn,
                    bit.size * (0.4 + 0.6 * left),
                    bit.colour,
                ),
                Look::Spark => {
                    let tail = bit.at - bit.vel * 0.035;
                    ink.line(tail, bit.at, 3.4 * left, fade(bit.colour, left.sqrt()));
                }
            }
        }
        for bolt in &self.bolts {
            self.draw_bolt(ink, bolt);
        }
        for points in &self.points {
            let rise = 34.0 * (1.0 - (1.0 - points.age / 0.8).powi(2));
            let alpha = ((0.8 - points.age) * 4.0).min(1.0);
            let at = points.at - vec2(0.0, rise + points.size / 2.0);
            let style = Style::new(points.size, fade(WHITE, alpha)).weight(0.19);
            let shadow = [(6.0, fade(NIGHT, alpha * 0.8))];
            layered(ink, letters, &points.text, at, &style, &shadow);
        }
    }

    fn draw_bolt(&self, ink: &mut Ink, bolt: &Bolt) {
        let alpha = 1.0 - bolt.age / 0.35;
        let top = vec2(bolt.to.x + 30.0, crate::brick_bounce::TOP);
        let path: Vec<Vec2> = (0..=6)
            .map(|k| {
                let bend = if k == 0 || k == 6 {
                    0.0
                } else {
                    (k as f32 * 2.4 + bolt.to.x).sin() * 14.0
                };
                top.lerp(bolt.to, k as f32 / 6.0) + vec2(bend, 0.0)
            })
            .collect();
        ink.stroke(&path, 16.0, fade(EMBER, 0.3 * alpha), false);
        ink.stroke(&path, 5.0, fade(WHITE, alpha), false);
        ink.circle(bolt.to, 30.0 * alpha, fade(EMBER, 0.5 * alpha));
    }
}

/// A splinter of glass.
pub fn shard(ink: &mut Ink, at: Vec2, turn: f32, size: f32, colour: Color) {
    let corner = |angle: f32, far: f32| at + Vec2::from_angle(turn + angle) * size * far;
    ink.convex(
        &[corner(0.0, 1.1), corner(2.1, 0.6), corner(3.9, 0.8)],
        colour,
    );
    ink.convex(
        &[corner(0.0, 1.1), corner(2.1, 0.6), at],
        mix(colour, WHITE, 0.45),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::stage::STEP;

    #[test]
    fn a_ball_that_has_yet_to_bounce_has_a_shape() {
        let mut effects = Effects::new();
        effects.step(&World::new(1, 1), STEP);
        assert!(effects.tails[0].normal.is_normalized());
    }
}
