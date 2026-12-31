//! Dust, petals, words that pop up, and bones on their way to the gauges.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::paint::{CREAM, DANGER, GAY, GOLD, INK, NIGHT, Slim, inked, star};
use super::rooms::Watcher;
use crate::museum_night::{Floor, WIDTH};

use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// More bits than this would be a mess, and too much for a Raspberry Pi.
const MOST: usize = 90;

/// Seconds that a found bone takes to the gauges.
const FLIGHT: f32 = 0.85;

struct Bit {
    at: Vec2,
    speed: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    /// A puff grows and fades; a petal falls and tumbles.
    puff: bool,
}

struct Word {
    text: String,
    at: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
    /// Whether it is on a dark slip of paper, as what is whispered is.
    paper: bool,
}

struct Found {
    which: usize,
    from: Vec2,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    words: Vec<Word>,
    found: Vec<Found>,
    /// Stars that burst: where, and for how long so far.
    bursts: Vec<(Vec2, f32, f32, Color)>,
    pub shake: f32,
    count: i64,
}

/// Over the head of whoever is nearest, if they are not hidden behind what is there.
fn speaker(seen: &[Watcher], near: Vec2) -> Vec2 {
    seen.iter()
        .filter_map(|watcher| watcher.eyes.first())
        .map(|&(eye, size)| eye - vec2(0.0, 30.0 + 2.0 * size))
        .filter(|at| at.distance(near) > 100.0)
        .min_by(|a, b| a.distance(near).total_cmp(&b.distance(near)))
        .unwrap_or(near)
}

/// Up or down a little, so that nothing whispered hides a floor.
fn clear_of(floors: &[Floor], at: Vec2, half: f32, size: f32) -> Vec2 {
    let (above, below) = (12.0, size + 20.0);
    let hides = |y: f32| {
        floors.iter().find(|floor| {
            floor.left < at.x + half
                && floor.right > at.x - half
                && (y - above - 24.0..y + below).contains(&floor.y)
        })
    };
    match hides(at.y) {
        Some(floor) if floor.y > at.y + size / 2.0 => vec2(at.x, floor.y - below - 1.0),
        // Under a floor it goes beside whoever says it, and not over their eyes.
        Some(floor) => {
            let aside = if at.x < WIDTH / 2.0 {
                half + 30.0
            } else {
                -half - 30.0
            };
            vec2(at.x + aside, floor.y + above + 25.0)
        }
        None => at,
    }
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(77, self.count)
    }

    fn throw(&mut self, bit: Bit) {
        if self.bits.len() < MOST {
            self.bits.push(bit);
        }
    }

    /// Dust from under the feet, more of it from a longer fall.
    pub fn dust(&mut self, at: Vec2, much: f32) {
        let count = 4 + (much * 8.0) as usize;
        for k in 0..count {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let speed = vec2(
                side * (40.0 + 90.0 * self.chance()),
                -14.0 - 34.0 * self.chance(),
            );
            let bit = Bit {
                at: at + vec2(side * 5.0, -2.0),
                speed: speed * (0.6 + much),
                age: 0.0,
                life: 0.34 + 0.2 * self.chance(),
                size: 4.0 + 4.0 * self.chance() + 3.0 * much,
                colour: mix(CREAM, INK, 0.22),
                puff: true,
            };
            self.throw(bit);
        }
    }

    pub fn petals(&mut self, at: Vec2, count: usize, force: f32) {
        for k in 0..count {
            let way = Vec2::from_angle(self.chance() * TAU);
            let bit = Bit {
                at,
                speed: way * force * (0.5 + 0.6 * self.chance()) - vec2(0.0, force * 0.6),
                age: 0.0,
                life: 0.7 + 0.5 * self.chance(),
                size: 5.0 + 4.0 * self.chance(),
                colour: GAY[k % GAY.len()],
                puff: false,
            };
            self.throw(bit);
        }
    }

    pub fn burst(&mut self, at: Vec2, reach: f32, colour: Color) {
        self.bursts.push((at, 0.0, reach, colour));
    }

    pub fn say(&mut self, text: &str, at: Vec2, size: f32, life: f32, colour: Color) {
        self.word(text, at, size, life, colour, false);
    }

    /// From somebody on the wall who is close to this place, but not behind it.
    pub fn whisper(&mut self, text: &str, near: Vec2) {
        self.words.retain(|word| !word.paper);
        self.word(text, near, 15.0, 1.6, CREAM, true);
    }

    fn word(&mut self, text: &str, at: Vec2, size: f32, life: f32, colour: Color, paper: bool) {
        self.words.push(Word {
            text: text.to_owned(),
            at,
            age: 0.0,
            life,
            size,
            colour,
            paper,
        });
    }

    pub fn found(&mut self, which: usize, at: Vec2, points: u32) {
        self.found.push(Found {
            which,
            from: at,
            age: 0.0,
        });
        self.petals(at, 12, 190.0);
        self.burst(at, 58.0, GOLD);
        // Beside the bone, which jumps straight up.
        let aside = if at.x < WIDTH / 2.0 { 62.0 } else { -62.0 };
        self.say(
            &format!("+{points}"),
            at + vec2(aside, -26.0),
            25.0,
            1.1,
            GOLD,
        );
    }

    pub fn bumped(&mut self, at: Vec2, text: &str) {
        self.shake = 1.0;
        let at = at - vec2(0.0, 26.0);
        self.burst(at, 96.0, DANGER);
        self.dust(at + vec2(0.0, 26.0), 0.7);
        self.say(text, at - vec2(0.0, 74.0), 40.0, 1.3, CREAM);
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - dt * 2.6).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.at += bit.speed * dt;
            if bit.puff {
                bit.speed *= 1.0 - 4.0 * dt;
            } else {
                bit.speed.y += 420.0 * dt;
                bit.speed.x *= 1.0 - 1.5 * dt;
            }
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for word in &mut self.words {
            word.age += dt;
        }
        self.words.retain(|word| word.age < word.life);
        for found in &mut self.found {
            found.age += dt;
        }
        self.found.retain(|found| found.age < FLIGHT);
        for burst in &mut self.bursts {
            burst.1 += dt;
        }
        self.bursts.retain(|burst| burst.1 < 0.32);
    }

    /// Whether this bone is still on its way to the gauges.
    pub fn is_flying(&self, which: usize) -> bool {
        self.found.iter().any(|found| found.which == which)
    }

    pub fn draw(&self, ink: &mut Ink) {
        for &(at, age, reach, colour) in &self.bursts {
            let t = age / 0.32;
            let out = 1.0 - (1.0 - t).powi(3);
            star(ink, at, reach * out, 12, t * 0.4, fade(colour, 1.0 - t));
            star(
                ink,
                at,
                reach * 0.6 * out,
                12,
                0.26 + t * 0.4,
                fade(CREAM, 1.0 - t),
            );
        }
        for bit in &self.bits {
            let t = bit.age / bit.life;
            if bit.puff {
                let r = bit.size * (0.6 + 0.8 * t);
                let ring = super::figure::ring(bit.at, r, 9);
                ink.convex(&ring, fade(bit.colour, 0.75 * (1.0 - t)));
            } else {
                let turn = Vec2::from_angle(bit.age * 9.0 + bit.size);
                let squash = 0.35 + 0.65 * (bit.age * 13.0).cos().abs();
                let (r, s) = (turn * bit.size, turn.perp() * bit.size * 0.6 * squash);
                let shape = [bit.at - r, bit.at + s, bit.at + r, bit.at - s];
                ink.convex(&shape, fade(bit.colour, (3.0 * (1.0 - t)).min(1.0)));
            }
        }
    }

    /// The bones that go up to the gauges, at `to`.
    pub fn draw_found(&self, ink: &mut Ink, prints: &[Slim], to: Vec2) {
        for found in &self.found {
            // It jumps up for joy first.
            let t = found.age / FLIGHT;
            let hop = found.from - vec2(0.0, 62.0 * (t * 2.6).min(1.0).powf(0.6));
            let go = ((t - 0.42) / 0.58).clamp(0.0, 1.0);
            let at = hop.lerp(to, go * go);
            let swell = 1.0 + 0.7 * (t * 2.6).min(1.0) - 1.2 * go;
            prints[found.which].show(ink, at, swell);
        }
    }

    pub fn draw_words(
        &self,
        ink: &mut Ink,
        letters: &Lettering,
        seen: &[Watcher],
        floors: &[Floor],
    ) {
        for word in &self.words {
            let t = word.age / word.life;
            let pop = (word.age / 0.12).min(1.0);
            let pop = pop * (1.0 + 0.5 * (1.0 - pop));
            let size = word.size * pop;
            let from = if word.paper {
                speaker(seen, word.at)
            } else {
                word.at
            };
            // Near an edge it is moved in, so that all of it can be read.
            let half = 0.42 * word.size * word.text.len() as f32 + 14.0;
            let from = from.clamp(vec2(half, 104.0), vec2(WIDTH - half, 690.0));
            let at = from - vec2(0.0, 24.0 * t + size / 2.0);
            let clear = (4.0 * (1.0 - t)).min(1.0);
            let style = Style::new(size, fade(word.colour, clear))
                .weight(0.2)
                .spread(0.04)
                .centred()
                .light();
            if word.paper {
                let half = letters.width(&word.text, &style) / 2.0 + 11.0;
                let at = clear_of(floors, at + vec2(0.0, 24.0 * t), half, word.size);
                let slip = [
                    at + vec2(-half, -8.0),
                    at + vec2(half, -9.0),
                    at + vec2(half - 5.0, size + 8.0),
                    at + vec2(6.0, size + 8.0),
                    at + vec2(0.0, size + 17.0),
                    at + vec2(-8.0, size + 8.0),
                    at + vec2(-half + 5.0, size + 9.0),
                ];
                super::figure::fill(ink, &slip, fade(NIGHT, 0.94 * clear));
                letters.write(ink, &word.text, at, &style);
            } else {
                inked(ink, letters, &word.text, at, &style, fade(INK, clear));
            }
        }
    }
}
