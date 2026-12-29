//! The letters to choose from, the word, its clue and the countdown clock.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::*;
use super::pen::{Pen, Spot, sticker};
use super::rocket;
use super::worlds::{self, PLACES};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::WIDTH;
use crate::word_rocket::words::Clue;
use crate::word_rocket::{Mark, TRIPS, World};
use crate::word_rocket_view::pictures;

/// Letters in a row of the alphabet.
pub const COLUMNS: usize = 13;

const TILE: Vec2 = vec2(80.0, 68.0);
const PITCH: Vec2 = vec2(92.0, 78.0);
const ALPHABET: Vec2 = vec2(44.0, 552.0);

/// Middle of the word while it is being guessed.
const WORD: Vec2 = vec2(440.0, 428.0);

const CLOCK: Vec2 = vec2(142.0, 214.0);
const CARD: Vec2 = vec2(482.0, 218.0);

/// A rectangle with round corners.
pub fn plate(ink: &mut Ink, corner: Vec2, size: Vec2, round: f32, colour: Color) {
    let mut points = Vec::with_capacity(28);
    for (i, middle) in [
        corner + size - round,
        corner + vec2(round, size.y - round),
        corner + round,
        corner + vec2(size.x - round, round),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..7 {
            let turn = (i as f32 + k as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            points.push(middle + Vec2::from_angle(turn) * round);
        }
    }
    ink.convex(&points, colour);
}

fn tile_corner(slot: usize) -> Vec2 {
    ALPHABET + vec2((slot % COLUMNS) as f32, (slot / COLUMNS) as f32) * PITCH
}

pub fn tile_middle(slot: usize) -> Vec2 {
    tile_corner(slot) + TILE / 2.0
}

/// The letter under a place in the picture, from 0 for A.
pub fn letter_at(at: Vec2) -> Option<usize> {
    (0..26).find(|&slot| {
        let off = at - tile_corner(slot);
        // The gaps between tiles belong to the nearest one, so that no click is wasted.
        let gap = (PITCH - TILE) / 2.0;
        off.cmpge(-gap).all() && off.cmplt(TILE + gap).all()
    })
}

/// Seconds since things last moved.
#[derive(Debug, Clone, Copy)]
pub struct Moves {
    /// Since each letter of the alphabet was pressed.
    pub pressed: [f32; 26],
    /// Since the countdown last dropped.
    pub drained: f32,
}

impl Moves {
    pub fn new() -> Self {
        Self {
            pressed: [10.0; 26],
            drained: 10.0,
        }
    }

    pub fn step(&mut self, dt: f32) {
        for age in self.pressed.iter_mut().chain([&mut self.drained]) {
            *age += dt;
        }
    }
}

pub struct Board<'a> {
    pub world: &'a World,
    pub letters: &'a Lettering,
    pub moves: &'a Moves,
    pub cursor: usize,
    pub time: f32,
}

impl Board<'_> {
    fn text(&self, ink: &mut Ink, text: &str, at: Vec2, size: f32, colour: Color) {
        let style = Style::new(size, colour).weight(0.21).spread(0.05).centred();
        self.letters.write(ink, text, at, &style);
    }

    /// Everything but the word. `away` runs from 0, in place, to 1, off the picture.
    pub fn draw(&self, ink: &mut Ink, away: f32) {
        if away >= 1.0 {
            return;
        }
        let slide = away * away;
        self.alphabet(ink, slide * 200.0);
        self.beside(ink, vec2(-slide * 820.0, 0.0));
    }

    /// The clock and the clue alone.
    pub fn draw_beside(&self, ink: &mut Ink) {
        self.beside(ink, Vec2::ZERO);
    }

    fn beside(&self, ink: &mut Ink, aside: Vec2) {
        self.clock(ink, CLOCK + aside);
        self.spares(ink, vec2(CLOCK.x, 333.0) + aside);
        self.clue(ink, CARD + aside);
    }

    fn alphabet(&self, ink: &mut Ink, down: f32) {
        for slot in 0..26 {
            let letter = b'A' + slot as u8;
            let mark = self.world.mark(letter);
            let age = self.moves.pressed[slot];
            let shiver = 5.0 * (age * 42.0).sin() * (1.0 - age / 0.3).max(0.0);
            let corner = tile_corner(slot) + vec2(shiver, down);
            self.tile(ink, corner, letter, mark, slot == self.cursor);
        }
    }

    fn tile(&self, ink: &mut Ink, corner: Vec2, letter: u8, mark: Mark, chosen: bool) {
        let (face, side, word) = match mark {
            Mark::Fresh => (CREAM, hex(0xc9a877), OUTLINE),
            Mark::Right => (GREEN, GREEN_SHADE, WHITE),
            Mark::Wrong => (hex(0x4a5178), hex(0x363c60), hex(0x8f98bd)),
            Mark::Faded => (hex(0x2c3260), hex(0x2c3260), hex(0x555d8c)),
        };
        let fresh = mark == Mark::Fresh;
        // An unused letter stands proud like a key; a used one stays pressed.
        let up = if fresh { 0.0 } else { 6.0 };
        let grown = if chosen { 7.0 } else { 3.0 };
        let rim = if chosen { YELLOW } else { OUTLINE };
        plate(ink, corner - grown, TILE + grown * 2.0, 15.0, rim);
        plate(ink, corner, TILE, 12.0, side);
        plate(
            ink,
            corner + vec2(0.0, up),
            TILE - vec2(0.0, 7.0),
            12.0,
            face,
        );

        let middle = corner + vec2(TILE.x / 2.0, up + 11.0);
        self.text(ink, &char::from(letter).to_string(), middle, 39.0, word);
        let badge = corner + vec2(TILE.x - 14.0, up + 14.0);
        match mark {
            Mark::Right => tick(ink, badge, 8.0),
            Mark::Wrong => {
                let (a, b) = (
                    corner + vec2(12.0, up + 8.0),
                    corner + TILE - vec2(12.0, 9.0),
                );
                for (from, to) in [(a, b), (vec2(b.x, a.y), vec2(a.x, b.y))] {
                    ink.line(from, to, 4.5, hex(0xe8705f));
                }
            }
            Mark::Fresh | Mark::Faded => {}
        }
    }

    /// The word's own tiles. `lift` runs from 0, beside the rocket, to 1, below its launch.
    pub fn word(&self, ink: &mut Ink, lift: f32) {
        let word = self.world.word();
        let middle = WORD.lerp(vec2(WIDTH / 2.0, 640.0), lift);
        let (size, pitch) = tile_size(word.len());
        for (i, letter) in word.bytes().enumerate() {
            let found = self.world.found(i);
            let age = self.moves.pressed[usize::from(letter - b'A')];
            let hop = if found {
                -26.0 * (age * 7.0).sin().max(0.0) * (1.0 - age / 0.45).max(0.0)
            } else {
                0.0
            };
            // A finished word waves goodbye.
            let wave = if lift > 0.0 {
                -7.0 * (self.time * 5.0 - i as f32 * 0.7).sin().max(0.0)
            } else {
                0.0
            };
            let x = middle.x + (i as f32 - (word.len() as f32 - 1.0) / 2.0) * pitch;
            let corner = vec2(x - size / 2.0, middle.y - size * 0.55 + hop + wave);
            let face = vec2(size, size * 1.1);

            if !self.world.shows(i) {
                plate(ink, corner - 3.0, face + 6.0, 14.0, fade(SKY, 0.8));
                plate(ink, corner, face, 12.0, hex(0x202b63));
                let foot = corner + vec2(size * 0.22, size * 0.86);
                plate(ink, foot, vec2(size * 0.56, size * 0.07), size * 0.035, SKY);
                continue;
            }
            let (paper, side, ink_colour) = if found {
                (CREAM, hex(0xc9a877), OUTLINE)
            } else {
                (hex(0xc9d6f5), hex(0x8b9bcb), hex(0x3c4a86))
            };
            plate(ink, corner - 4.0, face + 8.0, 15.0, OUTLINE);
            plate(ink, corner, face, 12.0, side);
            plate(ink, corner, face - vec2(0.0, 7.0), 12.0, paper);
            let tall = size * 0.6;
            let at = vec2(x, corner.y + (face.y - 7.0 - tall) / 2.0);
            self.text(ink, &char::from(letter).to_string(), at, tall, ink_colour);
        }
    }

    /// An alarm clock that counts wrong letters instead of minutes.
    fn clock(&self, ink: &mut Ink, at: Vec2) {
        let (left, whole) = (self.world.left, self.world.skill.countdown);
        let colour = match left {
            0..=2 => RED,
            _ if left * 2 <= whole => ORANGE,
            _ => TEAL,
        };
        let jolt = (1.0 - self.moves.drained / 0.45).max(0.0);
        let nerves = if left <= 2 { 0.025 } else { 0.0 };
        let turn =
            0.16 * (self.moves.drained * 38.0).sin() * jolt + nerves * (self.time * 9.0).sin();
        let spot = Spot::new(at, 1.0 + 0.1 * jolt).turned(turn);

        sticker(ink, spot, 5.0, self.time, |pen: &mut Pen| {
            for side in [-1.0, 1.0] {
                pen.line(&[(side * 44.0, 66.0), (side * 60.0, 90.0)], 13.0, colour);
                pen.egg(side * 50.0, -76.0, 29.0, 19.0, side * 0.6, YELLOW);
            }
            pen.line(&[(0.0, -80.0), (0.0, -98.0)], 9.0, YELLOW);
            pen.oval(0.0, 0.0, 84.0, 84.0, colour);
            pen.oval(0.0, 0.0, 70.0, 70.0, CREAM);
            if pen.is_outlining() {
                return;
            }
            // A light for each number, put out clockwise from the top.
            for k in 0..whole {
                let turn = (k as f32 + 0.5) / whole as f32 * std::f32::consts::TAU;
                let (sin, cos) = turn.sin_cos();
                let lit = k >= whole - left;
                let shade = if lit { colour } else { hex(0xd9cbb0) };
                pen.oval(sin * 57.0, -cos * 57.0, 7.5, 7.5, shade);
            }
        });

        let size = 58.0 * (1.0 + 0.3 * jolt);
        self.text(
            ink,
            &left.to_string(),
            at - vec2(0.0, size / 2.0),
            size,
            OUTLINE,
        );
    }

    fn spares(&self, ink: &mut Ink, at: Vec2) {
        let whole = self.world.skill.chances;
        for k in 0..whole {
            let x = (k as f32 - (whole as f32 - 1.0) / 2.0) * 36.0;
            rocket::tiny(ink, at + vec2(x, 0.0), 30.0, 0.35, k < self.world.chances);
        }
    }

    fn clue(&self, ink: &mut Ink, at: Vec2) {
        let size = vec2(306.0, 252.0);
        let corner = at - size / 2.0;
        plate(
            ink,
            corner - 5.0 + vec2(0.0, 4.0),
            size + 10.0,
            27.0,
            OUTLINE,
        );
        plate(ink, corner, size, 24.0, hex(0xffe9c0));
        plate(ink, corner + 12.0, size - 24.0, 16.0, hex(0xcfeaf5));

        match self.world.clue() {
            Clue::Picture => {
                let sway = 0.03 * (self.time * 1.6).sin();
                if let Some(draw) = pictures::drawing(self.world.word()) {
                    sticker(ink, Spot::new(at, 1.0).turned(sway), 4.5, self.time, draw);
                }
            }
            Clue::Kind(kind) => {
                let sway = 0.08 * (self.time * 1.8).sin();
                let spot = Spot::new(at - vec2(0.0, 22.0), 0.8).turned(sway);
                sticker(ink, spot, 5.0, self.time, mystery);
                // Long clues are written smaller, to stay on the card.
                let style = Style::new(30.0, OUTLINE).weight(0.2).spread(0.05).centred();
                let width = self.letters.width(kind, &style);
                let tall = 30.0 * (258.0 / width).min(1.0);
                let line = vec2(at.x, corner.y + size.y - 48.0 - tall / 2.0);
                self.text(ink, kind, line, tall, OUTLINE);
            }
        }
    }
}

/// Width of a word's tiles, and the distance between them.
fn tile_size(letters: usize) -> (f32, f32) {
    let pitch = (806.0 / letters.max(1) as f32).min(118.0);
    (pitch * 0.89, pitch)
}

/// Middle of a letter's place in the word.
pub fn place_middle(letters: usize, place: usize) -> Vec2 {
    let (_, pitch) = tile_size(letters);
    WORD + vec2((place as f32 - (letters as f32 - 1.0) / 2.0) * pitch, 0.0)
}

/// A cheerful question mark.
fn mystery(pen: &mut Pen) {
    pen.bend(
        &[
            (-42.0, -34.0),
            (-28.0, -72.0),
            (14.0, -78.0),
            (42.0, -48.0),
            (28.0, -16.0),
            (2.0, 4.0),
            (0.0, 26.0),
        ],
        25.0,
        PURPLE,
    );
    pen.oval(0.0, 58.0, 15.0, 15.0, PURPLE);
    for (x, y, size) in [(-76.0, 6.0, 11.0), (74.0, 18.0, 14.0), (-58.0, 52.0, 7.0)] {
        pen.patch(&pictures::five_points(x, y, size), YELLOW);
    }
}

fn tick(ink: &mut Ink, at: Vec2, size: f32) {
    ink.circle(at, size * 1.55, WHITE);
    let points = [
        at + vec2(-size * 0.75, 0.0),
        at + vec2(-size * 0.2, size * 0.6),
        at + vec2(size * 0.8, -size * 0.6),
    ];
    ink.stroke(&points, size * 0.42, GREEN_SHADE, false);
}

/// The way from Earth, through every world, to home, and how far the crew has come.
pub fn journey(ink: &mut Ink, corner: Vec2, launches: usize, time: f32) {
    const STEP: f32 = 74.0;
    for i in 0..TRIPS {
        for k in 1..4 {
            let at = corner + vec2(STEP * (i as f32 + 0.16 + k as f32 * 0.17), 0.0);
            let done = i < launches;
            ink.circle(at, 3.0, if done { YELLOW } else { fade(SKY, 0.5) });
        }
    }
    for i in 0..PLACES.len() {
        let at = corner + vec2(STEP * i as f32, 0.0);
        let next = i == launches + 1;
        let size = if next {
            17.0 + 1.5 * (time * 4.0).sin()
        } else {
            14.0
        };
        if next {
            ink.ring(at, size + 8.0, 3.0, YELLOW);
        }
        worlds::planet(ink, i, at, size, time);
    }
    let hop = 26.0 + 6.0 * (time * 3.0).sin();
    rocket::tiny(
        ink,
        corner + vec2(STEP * launches as f32, hop),
        25.0,
        0.0,
        true,
    );
}

/// Two lines on a dark band where the alphabet was.
pub fn message(ink: &mut Ink, letters: &Lettering, first: &str, second: &str, shown: f32) {
    let y = 548.0 + 190.0 * (1.0 - shown).powi(2);
    let band = mix(NIGHT, OUTLINE, 0.3);
    plate(
        ink,
        vec2(116.0, y - 5.0),
        vec2(1048.0, 142.0),
        30.0,
        fade(SKY, 0.9),
    );
    plate(ink, vec2(121.0, y), vec2(1038.0, 132.0), 26.0, band);
    let style = Style::new(34.0, YELLOW).weight(0.2).spread(0.06).centred();
    letters.write(ink, first, vec2(WIDTH / 2.0, y + 26.0), &style);
    let style = Style::new(21.0, CREAM).weight(0.19).spread(0.06).centred();
    letters.write(ink, second, vec2(WIDTH / 2.0, y + 84.0), &style);
}
