//! Sparks, puffs of dust and rising words, and the weather over a playground.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::{Color, WHITE};

use super::palette::{LINE, Look, STAR, Weather};
use super::star;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{Random, hash};
use crate::shared::stage::{HEIGHT, WIDTH};

/// More than this at once would slow a small computer, and add nothing.
const MOST: usize = 260;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Spark,
    Star,
    Puff,
}

struct Bit {
    kind: Kind,
    at: Vec2,
    speed: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

struct Words {
    text: String,
    at: Vec2,
    age: f32,
    colour: Color,
}

pub struct Effects {
    bits: Vec<Bit>,
    words: Vec<Words>,
    random: Random,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            bits: Vec::new(),
            words: Vec::new(),
            random: Random::new(5),
        }
    }
}

impl Effects {
    pub fn clear(&mut self) {
        self.bits.clear();
        self.words.clear();
    }

    fn add(&mut self, kind: Kind, at: Vec2, speed: Vec2, life: f32, size: f32, colour: Color) {
        if self.bits.len() < MOST {
            self.bits.push(Bit {
                kind,
                at,
                speed,
                age: 0.0,
                life,
                size,
                colour,
            });
        }
    }

    pub fn sparkle(&mut self, at: Vec2, colours: &[Color], count: usize, force: f32) {
        for i in 0..count {
            let turn = Vec2::from_angle(self.random.unit() * TAU);
            let speed = turn * self.random.range(0.35, 1.0) * force;
            let life = self.random.range(0.35, 0.8);
            let size = self.random.range(2.5, 5.5);
            self.add(
                Kind::Spark,
                at,
                speed,
                life,
                size,
                colours[i % colours.len()],
            );
        }
    }

    pub fn stars(&mut self, at: Vec2, count: usize) {
        for i in 0..count {
            let turn = Vec2::from_angle(i as f32 / count as f32 * TAU);
            let speed = turn * self.random.range(110.0, 210.0);
            self.add(Kind::Star, at, speed, 0.8, 9.0, STAR);
        }
    }

    pub fn puff(&mut self, at: Vec2, colour: Color) {
        let speed = vec2(self.random.spread(24.0), self.random.range(-26.0, -4.0));
        let size = self.random.range(4.0, 7.5);
        self.add(Kind::Puff, at, speed, 0.45, size, colour);
    }

    pub fn say(&mut self, text: String, at: Vec2, colour: Color) {
        self.words.push(Words {
            text,
            at,
            age: 0.0,
            colour,
        });
    }

    pub fn pass_time(&mut self, dt: f32) {
        for bit in &mut self.bits {
            bit.age += dt;
            bit.at += bit.speed * dt;
            bit.speed *= 1.0 - 3.2 * dt;
            if bit.kind != Kind::Puff {
                bit.speed.y += 160.0 * dt;
            }
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for words in &mut self.words {
            words.age += dt;
        }
        self.words.retain(|words| words.age < 1.0);
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        for bit in &self.bits {
            let t = bit.age / bit.life;
            let left = 1.0 - t * t;
            match bit.kind {
                Kind::Spark => ink.circle(bit.at, bit.size * left, bit.colour),
                Kind::Star => {
                    let turn = bit.age * 6.0;
                    star(ink, bit.at, (bit.size + 2.5) * left, turn, LINE);
                    star(ink, bit.at, bit.size * left, turn, bit.colour);
                }
                Kind::Puff => {
                    let colour = fade(bit.colour, 0.7 * (1.0 - t));
                    ink.circle(bit.at, bit.size * (0.7 + t), colour);
                }
            }
        }
        for words in &self.words {
            let at = words.at - vec2(0.0, 26.0 * words.age.sqrt());
            shadowed(ink, letters, &words.text, at, 17.0, words.colour);
        }
    }
}

/// How thick edged letters are. Headings are thinner, or the edge closes up the "G".
pub fn edged_weight(size: f32) -> f32 {
    if size < 60.0 { 0.22 } else { 0.16 }
}

/// Centred words with a dark edge, readable over anything.
pub fn shadowed(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    size: f32,
    colour: Color,
) {
    let style = Style::new(size, colour)
        .weight(edged_weight(size))
        .spread(0.05);
    let edge = (2.0 + size * 0.05).min(size * 0.14);
    let fat = Style {
        size: size + edge * 2.0,
        weight: (size * style.weight + edge * 2.0) / (size + edge * 2.0),
        colour: LINE,
        ..style
    };
    // Letter by letter, so that the dark copy stays exactly behind the bright one.
    let gap = size * (0.14 + style.spread);
    let start = at.x - letters.width(text, &style) / 2.0;
    for (style, off) in [(&fat, edge), (&style, 0.0)] {
        let mut x = start;
        for letter in text.chars() {
            let mut buffer = [0; 4];
            let letter: &str = letter.encode_utf8(&mut buffer);
            letters.write(ink, letter, vec2(x - off, at.y - off), style);
            x += letters.width(
                letter,
                &Style {
                    size,
                    weight: edged_weight(size),
                    ..*style
                },
            ) + gap;
        }
    }
}

/// Petals, leaves or snow drifting over everything.
pub fn weather(ink: &mut Ink, look: &Look, time: f32) {
    let (count, fall, drift) = match look.weather {
        Weather::Petals => (14, 34.0, 26.0),
        Weather::Leaves => (22, 46.0, 40.0),
        Weather::Snow => (70, 60.0, 18.0),
        Weather::Clear | Weather::Bunting => return,
    };
    for i in 0..count {
        let quick = 0.7 + 0.6 * hash(71, i);
        let y = (hash(72, i) * 800.0 + time * fall * quick) % 800.0 - 40.0;
        let swing = (time * (0.7 + hash(73, i)) + i as f32).sin();
        let x = (hash(74, i) * 1400.0 + time * drift * quick) % 1400.0 - 60.0 + swing * 26.0;
        if !(-20.0..WIDTH + 20.0).contains(&x) || y > HEIGHT + 20.0 {
            continue;
        }
        let at = vec2(x, y);
        match look.weather {
            Weather::Snow => ink.circle(at, 2.2 + 2.6 * hash(75, i), fade(WHITE, 0.9)),
            Weather::Leaves => {
                let colour = [hex(0xe8652b), hex(0xf4b23c), hex(0xc2412c)][i as usize % 3];
                leaf(ink, at, 9.0, time * 1.6 * quick + i as f32, colour);
            }
            _ => leaf(ink, at, 5.5, time * 1.3 * quick + i as f32, hex(0xffc9de)),
        }
    }
}

/// A leaf turning over as it falls.
pub fn leaf(ink: &mut Ink, at: Vec2, size: f32, turn: f32, colour: Color) {
    let along = Vec2::from_angle(turn) * size;
    let across = along.perp() * 0.5 * (turn * 1.7).cos().abs().max(0.25);
    ink.convex(
        &[
            at - along,
            at - along * 0.2 + across,
            at + along,
            at - along * 0.2 - across,
        ],
        colour,
    );
}
