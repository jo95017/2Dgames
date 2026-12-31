//! Everything there is to read: the wall's number, the score, the trowels, the finished
//! picture, the moves, the clock and the keys.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::mole::trowel;
use super::palette::{CORAL, GOLD, MINT, NIGHT, Nest, PAPER, SOOT, WARM, WHITE, pen};
use super::pictures::{Cuts, SMALL};
use super::wall::frame;
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{button, panel, pressed, raised};
use crate::tile_palace::{WALLS, World};

const LEFT: Vec2 = vec2(14.0, 12.0);
const LEFT_SIZE: Vec2 = vec2(288.0, 196.0);

/// The finished picture, to look at.
const COPY: Vec2 = vec2(1_020.0, 26.0);

const RIGHT: Vec2 = vec2(1_004.0, 252.0);

/// The hint button, and how big it is.
const HINT: Vec2 = vec2(1_176.0, 556.0);
const HINT_SIZE: Vec2 = vec2(94.0, 92.0);

/// Top of the strip of keys.
const KEYS: f32 = 672.0;

const TROWELS: u32 = 3;

pub fn on_hint(point: Vec2) -> bool {
    let off = point - HINT;
    off.cmpge(Vec2::ZERO).all() && off.cmple(HINT_SIZE).all()
}

pub struct Gauges<'a> {
    pub letters: &'a Lettering,
    pub world: &'a World,
    pub time: f32,
}

impl Gauges<'_> {
    fn label(&self, ink: &mut Ink, text: &str, at: Vec2) {
        let style = Style::new(15.0, GOLD).weight(0.2).light().spread(0.07);
        self.letters.write(ink, text, at, &style);
    }

    fn figure(&self, ink: &mut Ink, text: &str, at: Vec2, size: f32, colour: Color) {
        let style = Style::new(size, colour).weight(0.2).light().spread(0.03);
        raised(ink, self.letters, text, at, &style, pressed());
    }

    pub fn draw(&self, ink: &mut Ink, cuts: &Cuts) {
        self.left(ink);
        self.right(ink, cuts);
        self.keys(ink);
    }

    fn left(&self, ink: &mut Ink) {
        let world = self.world;
        panel(ink, LEFT, LEFT_SIZE, NIGHT);
        let x = LEFT.x + 26.0;
        let wall = format!("WALL {} OF {WALLS}", world.number);
        self.label(ink, &wall, vec2(x, LEFT.y + 25.0));
        for k in 0..WALLS {
            let at = vec2(x + 40.0 * k as f32, LEFT.y + 47.0);
            self.stamp(ink, at, k + 1);
        }
        self.label(ink, "SCORE", vec2(x, LEFT.y + 96.0));
        let score = world.score.to_string();
        self.figure(ink, &score, vec2(x, LEFT.y + 118.0), 40.0, WHITE);
        self.label(ink, "TROWELS", vec2(x + 134.0, LEFT.y + 96.0));
        for k in 0..TROWELS {
            let at = vec2(x + 148.0 + 38.0 * k as f32, LEFT.y + 164.0);
            let spent = k >= world.trowels;
            let mut pen = pen(ink, WARM, at, 0.56);
            pen.within(Vec2::ZERO, -0.12, Vec2::ONE, |pen| trowel(pen, spent));
            if spent {
                let at = at - vec2(0.0, 12.0);
                for way in [-1.0, 1.0] {
                    let arm = vec2(12.0, 12.0 * way);
                    ink.line(at - arm, at + arm, 5.0, CORAL);
                }
            }
        }
    }

    /// One small picture for each wall: mended, being mended, or still to come.
    fn stamp(&self, ink: &mut Ink, at: Vec2, wall: usize) {
        let now = self.world.number;
        let (rim, paper) = match wall {
            _ if wall < now => (GOLD, MINT),
            _ if wall == now => (WHITE, CORAL),
            _ => (mix(NIGHT, WHITE, 0.3), mix(NIGHT, SOOT, 0.4)),
        };
        ink.rect(at.x, at.y, 32.0, 32.0, rim);
        ink.rect(at.x + 3.5, at.y + 3.5, 25.0, 25.0, paper);
        if wall < now {
            let tick = [vec2(9.0, 16.0), vec2(14.5, 22.0), vec2(23.5, 10.0)];
            ink.stroke(&tick.map(|p| at + p), 4.6, SOOT, false);
        } else if wall == now {
            // A tile that has slid out of its corner.
            for (x, y) in [(6.0, 6.0), (17.0, 6.0), (6.0, 17.0)] {
                ink.rect(at.x + x, at.y + y, 9.0, 9.0, WHITE);
            }
        }
    }

    fn right(&self, ink: &mut Ink, cuts: &Cuts) {
        let world = self.world;
        ink.print_at(cuts.small(), COPY, 1.0);
        frame(ink, COPY, SMALL, 13.0);

        let limit = world.limit();
        let high = if limit.is_some() { 142.0 } else { 88.0 };
        panel(ink, RIGHT, vec2(244.0, high), NIGHT);
        let x = RIGHT.x + 24.0;
        let (words, count, short) = match (world.moves_left(), world.allowed()) {
            (Some(left), Some(all)) => (["MOVES", "LEFT"], left, left * 6 < all),
            _ => (["MOVES", "MADE"], world.moves, false),
        };
        self.label(ink, words[0], vec2(x, RIGHT.y + 27.0));
        self.label(ink, words[1], vec2(x, RIGHT.y + 49.0));
        let style = Style::new(44.0, self.alarm(short))
            .weight(0.2)
            .spread(0.03)
            .right();
        let at = vec2(RIGHT.x + 222.0, RIGHT.y + 23.0);
        raised(ink, self.letters, &count.to_string(), at, &style, pressed());

        if let (Some(limit), Some(left)) = (limit, world.time_left()) {
            let share = left / limit;
            let y = RIGHT.y + 84.0;
            let short = share < 0.17;
            let seconds = left.ceil() as u32;
            let clock = format!("{}:{:02}", seconds / 60, seconds % 60);
            self.label(ink, "TIME", vec2(x, y + 9.0));
            let style = Style::new(26.0, self.alarm(short))
                .weight(0.2)
                .light()
                .spread(0.03)
                .right();
            self.letters
                .write(ink, &clock, vec2(RIGHT.x + 222.0, y + 2.0), &style);
            ink.rect(x, y + 36.0, 197.0, 9.0, SOOT);
            let paint = if short { CORAL } else { MINT };
            ink.rect(x, y + 36.0, 197.0 * share, 9.0, paint);
        }

        let lit = world.hint.is_some();
        button(
            ink,
            HINT,
            HINT_SIZE,
            if lit { GOLD } else { hex(0x0f8f58) },
            lit,
        );
        let sunk = if lit { 4.0 } else { 0.0 };
        let paint = if lit { SOOT } else { WHITE };
        let middle = HINT.x + HINT_SIZE.x / 2.0;
        let cost = match world.skill.hint_cost * world.skill.points() {
            0 => "FREE".to_string(),
            points => format!("COSTS {points}"),
        };
        for (text, y, size) in [("H", 11.0, 32.0), ("HINT", 50.0, 14.0), (&cost, 72.0, 11.5)] {
            let style = Style::new(size, paint)
                .weight(0.21)
                .light()
                .spread(0.05)
                .centred();
            self.letters
                .write(ink, text, vec2(middle, HINT.y + y + sunk), &style);
        }
    }

    /// Numbers that are running out beat like a heart.
    fn alarm(&self, short: bool) -> Color {
        if short {
            mix(CORAL, WHITE, 0.35 + 0.35 * (self.time * 7.0).sin())
        } else {
            WHITE
        }
    }

    fn keys(&self, ink: &mut Ink) {
        ink.rect(-4.0, KEYS, 1_288.0, 60.0, mix(NIGHT, SOOT, 0.55));
        ink.rect(-4.0, KEYS, 1_288.0, 3.0, GOLD);
        // The hint's key is on its button.
        const HELP: [(&str, &str); 4] = [
            ("ARROWS", "SLIDE"),
            ("MOUSE", "CLICK"),
            ("P", "PAUSE"),
            ("M", "SOUND"),
        ];
        let cap = Style::new(12.0, NIGHT).weight(0.2).light().spread(0.05);
        let job = Style::new(14.0, PAPER).weight(0.19).light().spread(0.05);
        let gap = 34.0;
        let long = |key: &str, what: &str| {
            self.letters.width(key, &cap) + 31.0 + self.letters.width(what, &job)
        };
        let whole: f32 = HELP.iter().map(|(key, what)| long(key, what) + gap).sum();
        let mut x = 640.0 - (whole - gap) / 2.0;
        for (key, what) in HELP {
            let wide = self.letters.width(key, &cap) + 20.0;
            ink.rect(x, KEYS + 13.0, wide, 25.0, PAPER);
            self.letters
                .write(ink, key, vec2(x + 10.0, KEYS + 19.5), &cap);
            self.letters
                .write(ink, what, vec2(x + wide + 11.0, KEYS + 18.5), &job);
            x += long(key, what) + gap;
        }
    }
}
