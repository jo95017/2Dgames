//! Splashes, dust, rings on the water, hearts and points that float up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::land::row_y;
use super::palette::{CORAL, GOLD, PAPER, PINK, SKY, SOOT, WHITE};
use crate::river_hop::{Event, HOME, MIDDLE, Mishap, World, basket_x};
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::chip;
use crate::shared::random::hash;

const FALL: f32 = 620.0;
/// The colours of hearts, in turn.
const HEARTS: [Color; 2] = [CORAL, PINK];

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
    /// Rings that spread on the water, and how old each is.
    rings: Vec<(Vec2, f32)>,
    hearts: Vec<(Vec2, f32, Color)>,
    words: Vec<Words>,
    pub shake: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(24, self.count)
    }

    fn scatter(&mut self, at: Vec2, count: usize, speed: f32, colours: &[Color]) {
        for k in 0..count {
            let angle = -TAU / 2.0 * self.chance();
            let quick = speed * (0.4 + 0.6 * self.chance());
            let bit = Bit {
                at,
                vel: Vec2::from_angle(angle) * quick,
                age: 0.0,
                life: 0.4 + 0.6 * self.chance(),
                size: 5.0 + 6.0 * self.chance(),
                colour: colours[k % colours.len()],
            };
            self.bits.push(bit);
        }
    }

    pub fn react(&mut self, event: &Event, world: &World) {
        let kitten = vec2(world.kitten.x, row_y(world.kitten.row as f32) + 14.0);
        match *event {
            Event::Hopped { .. } if world.kitten.from.0 < MIDDLE => {
                let from = vec2(
                    world.kitten.from.1,
                    row_y(world.kitten.from.0 as f32) + 20.0,
                );
                self.scatter(from, 4, 90.0, &[PAPER]);
            }
            Event::Boarded => self.rings.push((kitten + vec2(0.0, 6.0), 0.0)),
            Event::Splashed { at } => {
                let at = vec2(at.x.clamp(30.0, 1_250.0), row_y(at.y) + 12.0);
                self.scatter(at, 34, 420.0, &[WHITE, SKY, WHITE]);
                self.rings.extend([(at, 0.0), (at, -0.22), (at, -0.44)]);
            }
            Event::Bumped { by, .. } => {
                self.shake = if by == Mishap::Dog { 0.4 } else { 0.8 };
                self.scatter(kitten, 16, 280.0, &[PAPER, GOLD, WHITE]);
            }
            Event::Home { basket, points } => {
                let at = vec2(basket_x(basket), row_y(HOME as f32));
                self.words.push(Words {
                    text: points.to_string(),
                    at: at + vec2(0.0, 74.0),
                    age: 0.0,
                });
                for k in 0..5 {
                    let off = vec2(-36.0 + 18.0 * k as f32, 20.0 * self.chance());
                    self.hearts
                        .push((at + off, -0.12 * k as f32, HEARTS[k % 2]));
                }
            }
            Event::FarmDone { .. } => {
                for k in 0..30 {
                    let at = vec2(1_280.0 * self.chance(), 80.0 + 540.0 * self.chance());
                    self.hearts.push((at, -0.06 * k as f32, HEARTS[k % 2]));
                }
            }
            _ => {}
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
        for (_, age) in &mut self.rings {
            *age += dt;
        }
        for (_, age, _) in &mut self.hearts {
            *age += dt;
        }
        self.rings.retain(|(_, age)| *age < 0.9);
        self.hearts.retain(|(_, age, _)| *age < 1.6);
        for words in &mut self.words {
            words.age += dt;
        }
        self.words.retain(|words| words.age < 1.3);
    }

    /// What lies on the water, under everything that floats.
    pub fn draw_low(&self, ink: &mut Ink) {
        for &(at, age) in self.rings.iter().filter(|(_, age)| *age > 0.0) {
            let t = age / 0.9;
            let points: Vec<Vec2> = (0..28)
                .map(|k| at + Vec2::from_angle(TAU * k as f32 / 28.0) * vec2(78.0, 28.0) * t)
                .collect();
            ink.stroke(&points, 4.0 * (1.0 - t) + 1.0, fade(WHITE, 1.0 - t), true);
        }
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        ink.hard = true;
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            chip(ink, bit.at, bit.size * (0.4 + 0.6 * left), bit.colour);
        }
        ink.hard = false;
        for &(at, age, colour) in &self.hearts {
            if age > 0.0 {
                let size = 11.0 * (age * 6.0).min(1.0) * ((1.6 - age) * 3.0).min(1.0);
                heart(
                    ink,
                    at - vec2(6.0 * (age * 5.0).sin(), 38.0 * age),
                    size,
                    colour,
                );
            }
        }
        for words in &self.words {
            let clear = ((1.3 - words.age) * 2.0).min(1.0);
            let at = words.at - vec2(0.0, 26.0 * words.age);
            let edge = Style::new(38.0, fade(SOOT, clear)).weight(0.38).centred();
            letters.write(ink, &words.text, at, &edge);
            let style = Style::new(38.0, fade(GOLD, clear)).weight(0.2).centred();
            letters.write(ink, &words.text, at, &style);
        }
    }
}

pub fn heart(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let half = |side: f32| {
        [
            (0.0, -0.45),
            (0.3, -0.9),
            (0.75, -0.95),
            (1.05, -0.55),
            (0.95, 0.0),
            (0.0, 1.0),
        ]
        .map(|(x, y)| at + vec2(x * side, y) * size)
    };
    ink.convex(&half(1.0), colour);
    ink.convex(&half(-1.0), colour);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ink::Print;

    #[test]
    fn a_heart_keeps_its_colour_when_older_ones_go() {
        let letters = Lettering::new();
        let mut effects = Effects::default();
        effects.react(&Event::FarmDone { points: 0 }, &World::new(1, 1));
        // Until the last of them is in the air.
        while effects.hearts.last().unwrap().1 <= 0.0 {
            effects.step(1.0 / 60.0);
        }
        // It is drawn last.
        let colour = |effects: &Effects| {
            let print = Print::new(1.0, |ink| effects.draw(ink, &letters));
            print.colours().last().unwrap()
        };
        let (first, others) = (colour(&effects), effects.hearts.len());
        while effects.hearts.len() > 1 {
            assert_eq!(colour(&effects), first, "{} left", effects.hearts.len());
            effects.step(1.0 / 60.0);
        }
        assert!(others > 10);
    }
}
