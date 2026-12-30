//! Whatever flies about: splats, bits of pumpkin, splashes and boxes knocked loose.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::fort::{carton, paint};
use super::gun::bang;
use super::palette::{BARK, GOLD, ORANGE, RUST, WHITE};
use super::paper::{card, words};
use super::scenery::water;
use crate::castle_cannon::{BOX_TALL, BOX_WIDE, Castle, Event, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

const FALL: f32 = 620.0;
const MOST_BITS: usize = 220;
const MOST_SPLATS: usize = 40;

struct Bit {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

/// A box on its way down.
struct Loose {
    at: Vec2,
    vel: Vec2,
    angle: f32,
    spin: f32,
    colour: Color,
    age: f32,
}

struct Prize {
    at: Vec2,
    points: u32,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    loose: Vec<Loose>,
    splats: Vec<(Vec2, u64)>,
    prize: Option<Prize>,
    /// Where the cannon last fired, and how long ago.
    flash: Option<(Vec2, f32)>,
    pub shake: f32,
    /// 1 as the cannon fires, and then less.
    pub kick: f32,
    count: u64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(17, self.count as i64)
    }

    fn scatter(&mut self, at: Vec2, count: usize, speed: f32, colours: &[Color]) {
        for k in 0..count {
            if self.bits.len() >= MOST_BITS {
                return;
            }
            let angle = -TAU * 0.5 * self.chance();
            let quick = speed * (0.35 + 0.65 * self.chance());
            let bit = Bit {
                at,
                vel: Vec2::from_angle(angle) * quick,
                age: 0.0,
                life: 0.5 + 0.6 * self.chance(),
                size: 3.0 + 5.0 * self.chance(),
                colour: colours[k % colours.len()],
            };
            self.bits.push(bit);
        }
    }

    fn knock(&mut self, at: Vec2, vel: Vec2, colour: Color) {
        let spin = (self.chance() - 0.5) * 12.0;
        self.loose.push(Loose {
            at,
            vel,
            angle: 0.0,
            spin,
            colour,
            age: 0.0,
        });
    }

    pub fn react(&mut self, event: &Event, world: &World, fort: &Castle) {
        match *event {
            Event::CastleStarted => {
                self.splats.clear();
                self.loose.clear();
            }
            Event::Fired { at, .. } => {
                self.flash = Some((at, 0.0));
                self.kick = 1.0;
                self.shake = self.shake.max(0.5);
                self.scatter(at, 8, 160.0, &[WHITE, hex(0xd8d0cc)]);
            }
            Event::Split { at } => self.scatter(at, 12, 190.0, &[GOLD, WHITE]),
            Event::Bounced { at } => self.scatter(at, 5, 130.0, &[WHITE]),
            Event::WallHit { at } => {
                self.scatter(at, 8, 180.0, &[hex(0x9a94a0), hex(0xc9c4cc)]);
            }
            Event::BoxHit { at, column } => {
                self.shake = self.shake.max(0.7);
                let sideways = 120.0 + 140.0 * self.chance();
                self.knock(
                    at + vec2(10.0, 0.0),
                    vec2(sideways, -260.0),
                    paint(column, 0),
                );
            }
            Event::Splat { at } => {
                if water(world.castle).is_some_and(|level| at.y > level - 6.0) {
                    self.scatter(at, 22, 330.0, &[WHITE, hex(0x7fc4ec)]);
                } else {
                    self.scatter(at, 16, 260.0, &[ORANGE, RUST, GOLD]);
                    let low = at.y > world.ground(at.x) - 24.0;
                    if low && self.splats.len() < MOST_SPLATS {
                        self.splats.push((at + vec2(0.0, 8.0), self.count));
                    }
                }
                self.shake = self.shake.max(0.35);
            }
            Event::CastleDown { at, points } => {
                self.shake = 1.0;
                self.prize = Some(Prize {
                    at,
                    points,
                    age: 0.0,
                });
                self.scatter(at, 40, 420.0, &[ORANGE, GOLD, WHITE, RUST]);
                for (index, column) in fort.columns.iter().enumerate() {
                    for row in 0..column.boxes {
                        let place = vec2(
                            column.x + BOX_WIDE / 2.0,
                            fort.base - (row as f32 + 0.5) * BOX_TALL,
                        );
                        let away = (place.x - at.x) * 1.5 + 160.0 * (self.chance() - 0.5);
                        let up = -120.0 - 90.0 * row as f32 * self.chance();
                        self.knock(place, vec2(away, up), paint(index, row));
                    }
                }
            }
            _ => {}
        }
    }

    pub fn step(&mut self, world: &World, dt: f32) {
        self.shake = (self.shake - 2.4 * dt).max(0.0);
        self.kick = (self.kick - 3.2 * dt).max(0.0);
        if let Some((_, age)) = &mut self.flash {
            *age += dt;
        }
        self.flash = self.flash.filter(|(_, age)| *age < 0.16);

        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel.y += FALL * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);

        for item in &mut self.loose {
            item.age += dt;
            item.vel.y += FALL * dt;
            item.at += item.vel * dt;
            item.angle += item.spin * dt;
            let floor = world.ground(item.at.x) - 15.0;
            if item.at.y > floor {
                item.at.y = floor;
                item.vel = vec2(item.vel.x * 0.5, -item.vel.y.abs() * 0.3);
                item.spin *= 0.4;
            }
        }
        self.loose.retain(|item| item.age < 4.0);

        if let Some(prize) = &mut self.prize {
            prize.age += dt;
        }
        if self.prize.as_ref().is_some_and(|prize| prize.age > 2.6) {
            self.prize = None;
        }
    }

    /// Splats lie on the ground, behind everything that moves.
    pub fn draw_low(&self, ink: &mut Ink) {
        for &(at, seed) in &self.splats {
            for k in 0..5 {
                let chance = |i: i64| hash(seed, k * 4 + i);
                let off = vec2(chance(0) - 0.5, 0.3 * (chance(1) - 0.5)) * 34.0;
                let radii = vec2(6.0 + 8.0 * chance(2), 3.0 + 4.0 * chance(3));
                ink.ellipse(at + off, radii, mix(ORANGE, RUST, chance(1)));
            }
        }
    }

    pub fn draw(&self, ink: &mut Ink) {
        for item in &self.loose {
            let clear = (4.0 - item.age).min(1.0);
            carton(ink, item.at, item.angle, fade(item.colour, clear));
        }
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            let half = vec2(bit.size, bit.size * 0.7) * (0.4 + 0.6 * left);
            card(ink, bit.at, half, bit.age * 9.0 + bit.size, bit.colour);
        }
        if let Some((at, age)) = self.flash {
            bang(ink, at, 30.0 + 160.0 * age);
        }
    }

    pub fn draw_prize(&self, ink: &mut Ink, letters: &Lettering) {
        let Some(prize) = &self.prize else { return };
        let grown = (prize.age * 6.0).min(1.0);
        let clear = ((2.6 - prize.age) * 2.0).clamp(0.0, 1.0);
        let at = prize.at + vec2(0.0, -40.0 - 40.0 * grown);
        let at = vec2(at.x.clamp(120.0, 1_160.0), at.y.max(70.0));
        let style = Style::new(46.0 * grown.max(0.1), fade(GOLD, clear))
            .weight(0.22)
            .centred();
        words(
            ink,
            letters,
            &prize.points.to_string(),
            at,
            &style,
            fade(BARK, clear),
        );
    }
}
