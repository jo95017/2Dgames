//! Blocks that fly from whatever breaks, rings of light, and points that float up.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::sprites::Sprite;
use crate::moon_guard::GROUND;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::Random;

/// Most blocks in the air at once.
const LIMIT: usize = 380;

#[derive(Debug, Clone, Copy)]
struct Block {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    weight: f32,
}

#[derive(Debug, Clone, Copy)]
struct Ring {
    at: Vec2,
    age: f32,
    life: f32,
    reach: f32,
    colour: Color,
}

struct Note {
    text: String,
    at: Vec2,
    age: f32,
    size: f32,
    colour: Color,
}

pub struct Effects {
    blocks: Vec<Block>,
    rings: Vec<Ring>,
    notes: Vec<Note>,
    random: Random,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            blocks: Vec::new(),
            rings: Vec::new(),
            notes: Vec::new(),
            random: Random::new(17),
        }
    }

    pub fn step(&mut self, dt: f32) {
        for block in &mut self.blocks {
            block.age += dt;
            block.at += block.vel * dt;
            block.vel.y += block.weight * dt;
            block.vel *= 1.0 - 1.5 * dt;
            // The Moon's pull is weak: they bounce once or twice.
            if block.at.y > GROUND && block.vel.y > 0.0 {
                block.at.y = GROUND;
                block.vel *= vec2(0.6, -0.4);
            }
        }
        self.blocks.retain(|block| block.age < block.life);
        for ring in &mut self.rings {
            ring.age += dt;
        }
        self.rings.retain(|ring| ring.age < ring.life);
        for note in &mut self.notes {
            note.age += dt;
        }
        self.notes.retain(|note| note.age < 1.3);
    }

    fn add(&mut self, block: Block) {
        if self.blocks.len() < LIMIT {
            self.blocks.push(block);
        }
    }

    /// Breaks a picture into the blocks it is made of, `most` at the most.
    pub fn shatter(
        &mut self,
        sprite: &Sprite,
        at: Vec2,
        block: f32,
        colours: [Color; 2],
        most: usize,
    ) {
        let every = (sprite.blocks.len() / most.max(1)).max(1);
        for (i, &place) in sprite.blocks.iter().enumerate().step_by(every) {
            let off = (place - sprite.size / 2.0) * block;
            let speed = self.random.range(1.5, 5.5);
            let vel = off * speed + vec2(self.random.spread(70.0), self.random.spread(70.0) - 20.0);
            let life = self.random.range(0.35, 0.85);
            let size = block * self.random.range(1.0, 1.9);
            self.add(Block {
                at: at + off,
                vel,
                age: 0.0,
                life,
                size,
                colour: colours[i / every % 2],
                weight: 160.0,
            });
        }
    }

    /// Sparks from one place. `up` sends them that way more than any other.
    pub fn burst(&mut self, at: Vec2, colour: Color, count: u32, speed: f32, up: f32) {
        for _ in 0..count {
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let vel = way * speed * self.random.range(0.3, 1.0) - vec2(0.0, up);
            let (size, life) = (self.random.range(3.0, 7.0), self.random.range(0.2, 0.6));
            self.add(Block {
                at,
                vel,
                age: 0.0,
                life,
                size,
                colour,
                weight: 240.0,
            });
        }
    }

    pub fn ring(&mut self, at: Vec2, reach: f32, colour: Color) {
        self.rings.push(Ring {
            at,
            age: 0.0,
            life: 0.25 + reach / 700.0,
            reach,
            colour,
        });
    }

    pub fn note(&mut self, text: String, at: Vec2, size: f32, colour: Color) {
        self.notes.push(Note {
            text,
            at,
            age: 0.0,
            size,
            colour,
        });
    }

    pub fn draw(&self, ink: &mut Ink) {
        for ring in &self.rings {
            let t = ring.age / ring.life;
            let grown = 1.0 - (1.0 - t) * (1.0 - t);
            let width = 7.0 * (1.0 - t) + 0.5;
            let colour = fade(ring.colour, 1.0 - t);
            ink.ring(ring.at, 6.0 + ring.reach * grown, width, colour);
        }
        for block in &self.blocks {
            let t = block.age / block.life;
            // They shrink in steps, like an old machine's.
            let size = block.size * (1.0 - (t * 4.0).floor() / 5.0);
            let colour = mix(block.colour, super::palette::NIGHT, 0.5 * t);
            let corner = block.at - size / 2.0;
            ink.rect(corner.x, corner.y, size, size, colour);
        }
    }

    pub fn draw_notes(&self, ink: &mut Ink, letters: &Lettering) {
        for note in &self.notes {
            let clear = ((1.3 - note.age) * 3.0).min(1.0);
            let at = note.at - vec2(0.0, 40.0 * (note.age * 1.4).min(1.0));
            shout(ink, letters, &note.text, at, note.size, note.colour, clear);
        }
    }
}

/// Bright words with a dark edge, centred on `at`, readable over anything. They come and
/// go at once as `clear` passes a third: half faded, their strokes would show.
pub fn shout(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    size: f32,
    colour: Color,
    clear: f32,
) {
    if clear < 0.34 {
        return;
    }
    let face = Style::new(size, colour).weight(0.2).spread(0.09).centred();
    let edge = Style {
        colour: super::palette::NIGHT,
        ..face
    };
    for way in [
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
        (0.0, 1.6),
    ] {
        letters.write(ink, text, at + Vec2::from(way) * size * 0.055, &edge);
    }
    letters.write(ink, text, at, &face);
}
