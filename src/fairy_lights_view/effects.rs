//! Sparks, smoke, petals, and the two great leaves that close over the picture.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, EMERALD, GILT, GOLD, MINT, MOSS, PAPER, ROSE, SKY, SOOT, WHITE};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::poster::chip;
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

enum Look {
    Chip,
    Star,
    Smoke,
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
    pub shake: f32,
    count: i64,
}

/// A star with four points.
pub fn star(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    for (x, y) in [(size, size * 0.22), (size * 0.22, size)] {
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

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(67, self.count)
    }

    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(TAU * self.chance())
    }

    /// A wire has come alight.
    pub fn lit(&mut self, from: Vec2, to: Vec2) {
        for k in 0..3 {
            let at = from.lerp(to, (k as f32 + self.chance()) / 3.0);
            let size = 12.0 + 8.0 * self.chance();
            self.bits.push(Bit {
                at,
                vel: Vec2::ZERO,
                fall: 0.0,
                age: -0.1 * k as f32,
                life: 0.5,
                size,
                colour: WHITE,
                look: Look::Star,
            });
        }
    }

    /// A lamp is set down, or an old one will not budge.
    pub fn thud(&mut self, at: Vec2, colour: Color) {
        for _ in 0..8 {
            let way = self.way();
            let speed = 50.0 + 80.0 * self.chance();
            let size = 5.0 + 4.0 * self.chance();
            self.bits.push(Bit {
                at: at + way * 24.0,
                vel: way * speed,
                fall: 260.0,
                age: 0.0,
                life: 0.4,
                size,
                colour,
                look: Look::Chip,
            });
        }
    }

    /// The fuse goes, in front of the electrician.
    pub fn bang(&mut self, at: Vec2) {
        self.shake = 0.8;
        for k in 0..26 {
            let way = self.way();
            let speed = 130.0 + 330.0 * self.chance();
            let size = 7.0 + 9.0 * self.chance();
            self.bits.push(Bit {
                at,
                vel: way * speed - vec2(0.0, 150.0),
                fall: 640.0,
                age: 0.0,
                life: 0.9,
                size,
                colour: [GOLD, WHITE, CORAL][k % 3],
                look: if k % 2 == 0 { Look::Star } else { Look::Chip },
            });
        }
        for k in 0..12 {
            let off = vec2(self.chance() - 0.5, self.chance() - 0.5) * vec2(70.0, 60.0);
            let size = 15.0 + 15.0 * self.chance();
            let rise = 46.0 + 30.0 * self.chance();
            self.bits.push(Bit {
                at: at + off - vec2(0.0, 52.0),
                vel: vec2(off.x * 0.5, -rise),
                fall: -20.0,
                age: -0.11 * k as f32,
                life: 1.3,
                size,
                colour: if k % 2 == 0 {
                    hex(0x8c84b4)
                } else {
                    hex(0x6a6296)
                },
                look: Look::Smoke,
            });
        }
    }

    /// Petals fall over the whole garden.
    pub fn alight(&mut self) {
        self.shake = 0.3;
        let colours = [ROSE, GOLD, PAPER, MINT, SKY, CORAL];
        for k in 0..54 {
            let at = vec2(WIDTH * self.chance(), -30.0);
            let vel = vec2(40.0 * (self.chance() - 0.5), 150.0 + 90.0 * self.chance());
            let size = 9.0 + 8.0 * self.chance();
            let age = -2.4 * self.chance();
            self.bits.push(Bit {
                at,
                vel,
                fall: 12.0,
                age,
                life: 3.4,
                size,
                colour: colours[k % colours.len()],
                look: Look::Chip,
            });
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.2 * dt).max(0.0);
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
                Look::Star => star(
                    ink,
                    bit.at,
                    bit.size * (t * TAU / 2.0).sin().max(0.0) * 1.5,
                    bit.colour,
                ),
                Look::Smoke => puff(
                    ink,
                    bit.at,
                    bit.size * (0.6 + 0.9 * t),
                    fade(bit.colour, (1.0 - t) * 0.9),
                ),
            }
        }
    }
}

fn puff(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    ink.circle(at, size, colour);
    ink.circle(
        at - vec2(size * 0.25, size * 0.3),
        size * 0.55,
        mix(colour, fade(WHITE, colour.a), 0.28),
    );
}

/// Two great leaves that meet in the middle. 1 is shut, and 0 is out of sight.
pub fn leaves(ink: &mut Ink, shut: f32) {
    let shut = shut.clamp(0.0, 1.0);
    if shut <= 0.0 {
        return;
    }
    let ease = shut * shut * (3.0 - 2.0 * shut);
    for way in [1.0, -1.0] {
        let edge = if way > 0.0 { -40.0 } else { WIDTH + 40.0 };
        // Each leaf bulges, so it must go further than the middle for its corners to meet.
        let reach = ease * (WIDTH / 2.0 + 330.0);
        let at = |x: f32, y: f32| vec2(edge + way * x, y);
        let (top, foot) = (-20.0, HEIGHT + 20.0);
        let rim = [
            (0.0, 0.72),
            (0.18, 0.9),
            (0.38, 1.0),
            (0.62, 1.0),
            (0.82, 0.9),
            (1.0, 0.72),
        ];
        let (light, dark) = if way > 0.0 {
            (MOSS, EMERALD)
        } else {
            (EMERALD, hex(0x0c6c54))
        };
        for (grow, paint) in [(0.0, mix(dark, SOOT, 0.5)), (-16.0, light)] {
            let mut blade: Vec<Vec2> = rim
                .iter()
                .map(|&(t, far)| at((reach * far + grow).max(0.0), top + (foot - top) * t))
                .collect();
            blade.extend([at(-20.0, foot), at(-20.0, top)]);
            ink.convex(&blade, paint);
        }
        // The half that is in shadow, the rib and the veins.
        let low: Vec<Vec2> = [(0.5, 1.0), (0.62, 1.0), (0.82, 0.9), (1.0, 0.72)]
            .iter()
            .map(|&(t, far)| at((reach * far - 16.0).max(0.0), top + (foot - top) * t))
            .chain([at(-20.0, foot), at(-20.0, HEIGHT * 0.5)])
            .collect();
        ink.convex(&low, dark);
        let rib = mix(GILT, light, 0.35);
        ink.line(
            at(-20.0, HEIGHT * 0.5),
            at((reach - 30.0).max(0.0), HEIGHT * 0.5),
            10.0,
            rib,
        );
        for k in 1..6 {
            let x = reach * 0.17 * k as f32;
            for side in [-1.0, 1.0] {
                let out = at(
                    (x + reach * 0.16).min(reach * 0.9),
                    HEIGHT * (0.5 + side * (0.47 - 0.05 * k as f32)),
                );
                ink.line(at(x, HEIGHT * 0.5), out, 5.0, rib);
            }
        }
    }
}
