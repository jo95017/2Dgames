//! Dust, feathers, confetti, words that pop up, bones on their way to the gauge, and slippers
//! that have come off.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DARK, GOLD};
use super::dinosaurs::GAUGE;
use super::kid::slipper;
use crate::museum_night::{Bumper, WIDTH};
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// More bits than this would be a mess, and too much for a Raspberry Pi.
const MOST: usize = 70;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Puff,
    Star,
    Feather,
    Chip,
}

struct Bit {
    look: Look,
    at: Vec2,
    vel: Vec2,
    /// How fast it falls, or floats up.
    pull: f32,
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

/// A bone that has been found, on its way up to the gauge.
struct Trophy {
    which: usize,
    from: Vec2,
    age: f32,
}

struct Slipper {
    at: Vec2,
    vel: Vec2,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    rings: Vec<Ring>,
    words: Vec<Word>,
    trophies: Vec<Trophy>,
    slippers: Vec<Slipper>,
    pub shake: f32,
    count: i64,
}

const RING: f32 = 0.4;
const TROPHY: f32 = 0.75;
const SLIPPER: f32 = 1.5;

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(707, self.count)
    }

    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.chance() * TAU)
    }

    #[allow(clippy::too_many_arguments)]
    fn throw(
        &mut self,
        look: Look,
        at: Vec2,
        vel: Vec2,
        pull: f32,
        size: f32,
        life: f32,
        colour: Color,
    ) {
        if self.bits.len() < MOST {
            self.bits.push(Bit {
                look,
                at,
                vel,
                pull,
                age: 0.0,
                life,
                size,
                colour,
            });
        }
    }

    pub fn ring(&mut self, at: Vec2, reach: f32, colour: Color) {
        self.rings.push(Ring {
            at,
            age: 0.0,
            reach,
            colour,
        });
    }

    pub fn say(&mut self, text: String, at: Vec2, size: f32, life: f32, colour: Color) {
        // Near an edge it is moved in, so that all of it can be read.
        let half = 0.42 * size * text.len() as f32 + 12.0;
        let at = at.clamp(vec2(half, 84.0), vec2(WIDTH - half, 690.0));
        self.words.push(Word {
            text,
            at,
            age: 0.0,
            life,
            size,
            colour,
        });
    }

    /// Dust from under the slippers, more of it after a longer fall.
    pub fn dust(&mut self, at: Vec2, strength: f32) {
        let count = (2.0 + strength * 8.0) as usize;
        for k in 0..count {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let vel = vec2(
                side * (30.0 + 90.0 * strength * self.chance()),
                -14.0 - 26.0 * self.chance(),
            );
            let size = 3.0 + 4.0 * strength + 2.0 * self.chance();
            self.throw(
                Look::Puff,
                at + vec2(side * 7.0, -2.0),
                vel,
                0.0,
                size,
                0.45,
                hex(0xf0dcf0),
            );
        }
    }

    pub fn found(&mut self, which: usize, at: Vec2, points: u32) {
        self.trophies.push(Trophy {
            which,
            from: at,
            age: 0.0,
        });
        for k in 0..9 {
            let vel = Vec2::from_angle(k as f32 / 9.0 * TAU) * (90.0 + 60.0 * self.chance());
            self.throw(Look::Star, at, vel, 0.0, 7.0, 0.5, GOLD);
        }
        self.ring(at, 48.0, GOLD);
        self.say(format!("+{points}"), at - vec2(0.0, 34.0), 21.0, 0.9, GOLD);
    }

    pub fn bumped(&mut self, at: Vec2, by: Bumper) {
        self.shake = 1.0;
        let head = at - vec2(0.0, 30.0);
        let word = match by {
            Bumper::Armour => "CLONK!",
            Bumper::Goose => "HONK!",
            Bumper::Fall => "SPLAT!",
            Bumper::Clock => "BRRRING!",
        };
        self.say(word.to_owned(), at - vec2(0.0, 92.0), 36.0, 1.2, CREAM);
        self.ring(head, 90.0, CREAM);
        for k in 0..14 {
            let vel = self.way() * (90.0 + 150.0 * self.chance()) - vec2(0.0, 60.0);
            let (look, pull, life, colour) = match by {
                Bumper::Goose => (Look::Feather, 60.0, 1.6, CREAM),
                Bumper::Armour => (Look::Star, 200.0, 0.7, [GOLD, CREAM][k % 2]),
                _ => (
                    Look::Star,
                    200.0,
                    0.8,
                    [GOLD, hex(0x60e0f0), hex(0xff70b0)][k % 3],
                ),
            };
            let size = 7.0 + 5.0 * self.chance();
            self.throw(look, head, vel, pull, size, life, colour);
        }
        if by != Bumper::Clock {
            for side in [-1.0, 1.0] {
                let vel = vec2(side * (120.0 + 60.0 * self.chance()), -420.0);
                self.slippers.push(Slipper { at, vel, age: 0.0 });
            }
        }
    }

    pub fn woke(&mut self, at: Vec2) {
        self.dust(at, 0.8);
        self.say("OOF".to_owned(), at + vec2(24.0, -72.0), 17.0, 1.0, CREAM);
    }

    pub fn snore(&mut self, at: Vec2, big: bool) {
        self.say(
            "Z".to_owned(),
            at,
            if big { 19.0 } else { 14.0 },
            1.0,
            hex(0xb8d8ff),
        );
    }

    pub fn honk(&mut self, at: Vec2) {
        let inside = vec2(at.x.clamp(70.0, WIDTH - 70.0), at.y - 74.0);
        self.say("HONK!".to_owned(), inside, 32.0, 1.2, hex(0xff8890));
    }

    /// Paper over a finished dinosaur.
    pub fn party(&mut self) {
        for k in 0..46 {
            let at = vec2(WIDTH * self.chance(), 40.0 + 120.0 * self.chance());
            let vel = vec2(80.0 * (self.chance() - 0.5), 30.0 + 60.0 * self.chance());
            let colour = [GOLD, hex(0xff5c9c), hex(0x58e0c0), hex(0x70a8ff), CREAM][k % 5];
            let size = 9.0 + 7.0 * self.chance();
            self.throw(Look::Chip, at, vel, 90.0, size, 2.6, colour);
        }
    }

    pub fn clear(&mut self) {
        self.bits.clear();
        self.trophies.clear();
        self.words.clear();
        self.slippers.clear();
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.6 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel *= 1.0 - 1.9 * dt;
            bit.vel.y += bit.pull * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for ring in &mut self.rings {
            ring.age += dt;
        }
        self.rings.retain(|ring| ring.age < RING);
        for word in &mut self.words {
            word.age += dt;
            word.at.y -= 24.0 * dt;
        }
        self.words.retain(|word| word.age < word.life);
        for trophy in &mut self.trophies {
            trophy.age += dt;
        }
        self.trophies.retain(|trophy| trophy.age < TROPHY);
        for slipper in &mut self.slippers {
            slipper.age += dt;
            slipper.vel.y += 1_100.0 * dt;
            slipper.at += slipper.vel * dt;
        }
        self.slippers.retain(|slipper| slipper.age < SLIPPER);
    }

    /// Whether this bone is still on its way to the gauge.
    pub fn is_flying(&self, which: usize) -> bool {
        self.trophies.iter().any(|it| it.which == which)
    }

    pub fn draw(&self, ink: &mut Ink) {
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
            let turn = Vec2::from_angle(bit.at.x * 0.03 + bit.age * 5.0);
            let size = bit.size * (0.4 + 0.6 * left);
            match bit.look {
                Look::Puff => {
                    let size = bit.size * (0.6 + 0.9 * (1.0 - left));
                    ink.circle(bit.at, size, fade(bit.colour, left.sqrt() * 0.75));
                }
                Look::Star => {
                    for way in [turn, turn.perp()] {
                        let (long, thin) = (way * size, way.perp() * size * 0.28);
                        ink.convex(
                            &[bit.at - long, bit.at - thin, bit.at + long, bit.at + thin],
                            bit.colour,
                        );
                    }
                }
                Look::Feather => {
                    let (long, thin) = (turn * size, turn.perp() * size * 0.36);
                    ink.convex(
                        &[bit.at - long, bit.at - thin, bit.at + long, bit.at + thin],
                        fade(bit.colour, left.min(0.3) / 0.3),
                    );
                }
                Look::Chip => {
                    let flat = 0.3 + 0.7 * (bit.age * 6.0 + bit.size).sin().abs();
                    let (long, thin) = (turn * bit.size * 0.5, turn.perp() * bit.size * 0.5 * flat);
                    ink.convex(
                        &[
                            bit.at - long - thin,
                            bit.at + long - thin,
                            bit.at + long + thin,
                            bit.at - long + thin,
                        ],
                        fade(bit.colour, left.min(0.2) / 0.2),
                    );
                }
            }
        }
        for it in &self.slippers {
            let mut brush = Brush::new(ink, it.at, 0.46).turned(it.age * 11.0);
            brush.outlined(&[(2.0, CREAM), (1.0, DARK)], |b| {
                slipper(b, (0.0, -6.0), 0.0, false)
            });
        }
    }

    /// The bones on their way up, which pass in front of the gauges.
    pub fn draw_trophies(&self, ink: &mut Ink, tokens: &[Print]) {
        for it in &self.trophies {
            // A jump first, for everybody to see, and then away.
            let t = it.age / TROPHY;
            let hop = (t / 0.45).min(1.0);
            let up = it.from - vec2(0.0, 34.0 * (hop * std::f32::consts::PI * 0.62).sin());
            let go = ((t - 0.45) / 0.55).clamp(0.0, 1.0).powi(2);
            let at = up.lerp(GAUGE - vec2(0.0, 24.0), go);
            let size =
                (1.0 + 0.7 * (hop * std::f32::consts::PI).sin().max(0.0)) * (1.0 - 0.55 * go);
            let turn = Vec2::from_angle(0.5 * (t * 14.0).sin() * (1.0 - go));
            ink.print_by(&tokens[it.which], |corner| at + turn.rotate(corner * size));
        }
    }

    pub fn draw_words(&self, ink: &mut Ink, letters: &Lettering) {
        for word in &self.words {
            let grow = (word.age / 0.1).min(1.0);
            let grow = grow * (1.0 + 0.35 * (1.0 - (word.age / 0.25).min(1.0)));
            let left = ((word.life - word.age) / 0.2).clamp(0.0, 1.0);
            let size = word.size * grow;
            let style = |weight: f32, spread: f32, colour| {
                Style::new(size, fade(colour, left))
                    .weight(weight)
                    .spread(spread)
                    .light()
                    .centred()
            };
            let at = word.at - vec2(0.0, size / 2.0);
            // A dark edge all round it, since it may be over anything.
            letters.write(
                ink,
                &word.text,
                at + vec2(0.0, 1.0),
                &style(0.42, -0.055, DARK),
            );
            letters.write(ink, &word.text, at, &style(0.2, 0.045, word.colour));
        }
    }
}
