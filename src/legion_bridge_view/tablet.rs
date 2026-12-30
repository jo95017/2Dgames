//! The wall below the river: the sum on its marble, the numbers to press, and how the march
//! is going.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::folk::Cast;
use super::mosaic::{PITCH, carved};
use super::palette::{GOLD, LEAF, MARBLE, PLAIN, PLASTER, RED, SOOT, TEAL, TERRACOTTA, WHITE};
use super::river::FLOOR;
use crate::legion_bridge::{BRIDGES, Count, Input, NUMERALS, Phase, RIVERS, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::pictures::Pictures;

const CORNER: Vec2 = vec2(300.0, 494.0);
const SIZE: Vec2 = vec2(PITCH * 46.0, PITCH * 17.0);
const MIDDLE: f32 = CORNER.x + SIZE.x / 2.0;
/// The widest any line on the marble may be.
const ROOM: f32 = SIZE.x - PITCH * 6.0;

const PAD: Vec2 = vec2(922.0, 498.0);
const KEY: Vec2 = vec2(104.0, 45.0);
const GAP: Vec2 = vec2(114.0, 54.0);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Key {
    Digit(u8),
    Rub,
    Go,
}

const KEYS: [Key; 12] = [
    Key::Digit(7),
    Key::Digit(8),
    Key::Digit(9),
    Key::Digit(4),
    Key::Digit(5),
    Key::Digit(6),
    Key::Digit(1),
    Key::Digit(2),
    Key::Digit(3),
    Key::Rub,
    Key::Digit(0),
    Key::Go,
];

fn corner(index: usize) -> Vec2 {
    PAD + vec2((index % 3) as f32, (index / 3) as f32) * GAP
}

fn key_at(at: Vec2) -> Option<usize> {
    (0..KEYS.len()).find(|&index| {
        let off = at - corner(index);
        (0.0..KEY.x).contains(&off.x) && (0.0..KEY.y).contains(&off.y)
    })
}

/// What a click at a place in the picture presses.
pub fn press(at: Vec2) -> Option<Input> {
    let key = KEYS[key_at(at)?];
    let mut input = Input::default();
    match key {
        Key::Digit(digit) => input.digit = Some(digit),
        Key::Rub => input.rub = true,
        Key::Go => input.enter = true,
    }
    Some(input)
}

pub struct Tablet<'a> {
    pub letters: &'a Lettering,
    pub pictures: &'a Pictures,
    pub world: &'a World,
    pub pointer: Vec2,
    /// 1 as an answer is sent, and then less.
    pub flash: f32,
    pub time: f32,
}

/// The wall itself, for every screen that has one.
pub fn wall(ink: &mut Ink, pictures: &Pictures) {
    pictures.put(ink, "wall", vec2(0.0, FLOOR), Vec2::ONE, PLAIN);
}

impl Tablet<'_> {
    pub fn draw(&self, ink: &mut Ink) {
        wall(ink, self.pictures);
        self.march(ink);
        let missed = self.world.phase == Phase::Showing;
        let light = if missed { RED } else { GOLD };
        for k in 0..4 {
            let grow = 26.0 * self.flash * (k + 1) as f32 / 4.0;
            let corner = CORNER - Vec2::splat(grow);
            let size = SIZE + Vec2::splat(grow * 2.0);
            ink.rect(
                corner.x,
                corner.y,
                size.x,
                size.y,
                fade(light, 0.3 * self.flash),
            );
        }
        let paper = mix(PLAIN, light, 0.4 * self.flash);
        // Wrong answers shake it.
        let jolt = if missed {
            9.0 * self.flash * (self.time * 60.0).sin()
        } else {
            0.0
        };
        self.pictures
            .put(ink, "tablet", CORNER + vec2(jolt, 0.0), Vec2::ONE, paper);
        let world = self.world;
        match world.phase {
            Phase::Arriving => {
                let river = format!("THE {}", RIVERS[world.bridge - 1]);
                self.line(ink, &river, 548.0, 64.0, TERRACOTTA);
                let which = format!("BRIDGE {} OF {BRIDGES}", world.bridge);
                self.line(ink, &which, 638.0, 24.0, SOOT);
            }
            Phase::Asking | Phase::Showing => self.sum(ink),
            Phase::Raid if world.is_last() => {
                self.line(ink, "THE LAST LUNCH", 548.0, 52.0, RED);
                self.line(ink, "IS GONE", 624.0, 40.0, SOOT);
            }
            Phase::Raid => {
                self.line(ink, "LUNCH THIEVES!", 548.0, 52.0, RED);
                self.line(ink, "THE BRIDGE STARTS AGAIN", 630.0, 26.0, SOOT);
            }
            Phase::Crossing => {
                self.line(ink, "BRIDGE BUILT!", 548.0, 60.0, LEAF);
                self.line(ink, "FORWARD MARCH", 636.0, 26.0, SOOT);
            }
            Phase::Bonus | Phase::Reading => self.numeral(ink),
            Phase::Won => self.line(ink, "EVERY RIVER CROSSED!", 580.0, 50.0, LEAF),
            Phase::Lost => self.line(ink, "THE MARCH IS OVER", 580.0, 50.0, SOOT),
        }
        self.pad(ink);
    }

    /// A line in the middle of the marble, smaller if it would not fit.
    fn line(&self, ink: &mut Ink, text: &str, y: f32, size: f32, colour: Color) {
        let mut style = Style::new(size, colour).weight(0.18).spread(0.03).centred();
        style.size *= (ROOM / self.letters.width(text, &style)).min(1.0);
        carved(
            ink,
            self.letters,
            text,
            vec2(MIDDLE, y),
            &style,
            mix(MARBLE, SOOT, 0.2),
        );
    }

    /// Words with a gap in them, which holds what has been typed.
    fn filled(&self, ink: &mut Ink, text: &str, y: f32, size: f32, answer: u32) {
        let world = self.world;
        let shown = matches!(world.phase, Phase::Showing | Phase::Reading);
        let (inside, colour) = if shown {
            (
                answer.to_string(),
                if world.was_right() { LEAF } else { TEAL },
            )
        } else if world.typed().is_empty() {
            ("?".to_owned(), mix(RED, MARBLE, 0.12))
        } else {
            (world.typed().to_owned(), RED)
        };
        let (before, after) = text.split_once('?').unwrap_or((text, ""));
        let mut style = Style::new(size, SOOT).weight(0.17).spread(0.02);
        let whole = |style: &Style| {
            self.letters
                .width(&format!("{before}{inside}{after}"), style)
        };
        style.size *= (ROOM / whole(&style)).min(1.0);

        let gap = style.size * (0.14 + style.spread);
        let mut x = MIDDLE - whole(&style) / 2.0;
        for (part, colour) in [(before, SOOT), (&inside, colour), (after, SOOT)] {
            if part.is_empty() {
                continue;
            }
            let wide = self.letters.width(part, &style);
            if colour != SOOT {
                let blink = 0.6 + 0.4 * (self.time * 5.0).sin();
                let clear = if shown { 1.0 } else { blink };
                ink.rect(
                    x - 8.0,
                    y - 12.0,
                    wide + 16.0,
                    style.size + 24.0,
                    fade(GOLD, 0.3),
                );
                ink.rect(
                    x - 8.0,
                    y + style.size + 12.0,
                    wide + 16.0,
                    5.0,
                    fade(colour, clear),
                );
            }
            let style = Style { colour, ..style };
            carved(
                ink,
                self.letters,
                part,
                vec2(x, y),
                &style,
                mix(MARBLE, SOOT, 0.2),
            );
            x += wide + gap;
        }
        if shown && !world.was_right() {
            let said = format!("YOU SAID {}", world.sent);
            self.line(ink, &said, 664.0, 18.0, mix(SOOT, MARBLE, 0.25));
        }
    }

    fn sum(&self, ink: &mut Ink) {
        let sum = self.world.sum();
        if let Some(count) = &sum.count {
            self.objects(ink, count);
            self.filled(ink, &sum.text, 586.0, 56.0, sum.answer);
        } else {
            self.filled(ink, &sum.text, 568.0, 72.0, sum.answer);
        }
    }

    /// Apples to count: the second lot in green, or crossed out if they are taken away.
    fn objects(&self, ink: &mut Ink, count: &Count) {
        let total = if count.takes_away {
            count.first
        } else {
            count.first + count.second
        };
        let gap = if count.takes_away { 0.0 } else { 26.0 };
        let wide = 45.0 * total.saturating_sub(1) as f32 + gap;
        for k in 0..total {
            let later = !count.takes_away && k >= count.first;
            let x = MIDDLE - wide / 2.0 + 45.0 * k as f32 + if later { gap } else { 0.0 };
            let at = vec2(x, 548.0);
            let gone = count.takes_away && k >= count.first - count.second;
            let name = if later { "apple_green" } else { "apple_red" };
            let tint = fade(PLAIN, if gone { 0.35 } else { 1.0 });
            self.pictures.put(ink, name, at, Vec2::splat(1.15), tint);
            if gone {
                for way in [-1.0, 1.0] {
                    let arm = vec2(15.0, 15.0 * way);
                    ink.line(at - arm, at + arm, 5.0, SOOT);
                }
            }
        }
    }

    fn numeral(&self, ink: &mut Ink) {
        let Some(numeral) = self.world.numeral() else {
            return;
        };
        for k in 0..NUMERALS {
            let read = k < self.world.numerals_read();
            let paint = if read { TEAL } else { mix(MARBLE, SOOT, 0.2) };
            ink.circle(vec2(CORNER.x + 50.0, 578.0 + 26.0 * k as f32), 7.0, paint);
        }
        self.line(ink, &numeral.text, 526.0, 50.0, TERRACOTTA);
        self.filled(ink, "= ?", 594.0, 40.0, numeral.value);
        if self.world.phase == Phase::Bonus {
            // What each letter stands for, as far as this skill goes.
            let most = self.world.skill.numerals.1;
            let key = [
                ("I", 1),
                ("V", 5),
                ("X", 10),
                ("L", 50),
                ("C", 100),
                ("D", 500),
                ("M", 1_000),
            ];
            let words: Vec<String> = key
                .iter()
                .filter(|(_, value)| *value <= most)
                .map(|(letter, value)| format!("{letter} {value}"))
                .collect();
            self.line(ink, &words.join("   "), 660.0, 19.0, mix(SOOT, MARBLE, 0.2));
        }
    }

    fn pad(&self, ink: &mut Ink) {
        let over = key_at(self.pointer);
        let just = self.world.since_key < 0.12;
        for (index, key) in KEYS.iter().enumerate() {
            let at = corner(index);
            let (text, name) = match key {
                Key::Digit(digit) => (digit.to_string(), "button_cream"),
                Key::Rub => ("RUB".to_owned(), "button_clay"),
                Key::Go => ("GO".to_owned(), "button_gold"),
            };
            let last = self.world.typed().bytes().last();
            let pressed = just && matches!(key, Key::Digit(d) if last == Some(b'0' + d));
            let down = if pressed { 4.0 } else { 0.0 };
            let shade = at + vec2(4.0, 6.0);
            ink.rect(shade.x, shade.y, KEY.x, KEY.y, fade(SOOT, 0.35));
            let tint = mix(PLAIN, SOOT, if pressed { 0.25 } else { 0.0 });
            let place = at + vec2(0.0, down);
            self.pictures.put(ink, name, place, Vec2::ONE, tint);
            if over == Some(index) {
                ink.rect(
                    place.x + 5.0,
                    place.y + 5.0,
                    KEY.x - 10.0,
                    KEY.y - 10.0,
                    fade(WHITE, 0.4),
                );
            }
            let size = if text.len() > 1 { 20.0 } else { 30.0 };
            let style = Style::new(size, SOOT).weight(0.19).centred();
            let top = at + vec2(KEY.x / 2.0, (KEY.y - size) / 2.0 + down);
            self.letters.write(ink, &text, top, &style);
        }
    }

    /// The left of the wall: which bridge, the score and the spare lunches.
    fn march(&self, ink: &mut Ink) {
        let world = self.world;
        let label = |ink: &mut Ink, text: &str, y: f32| {
            let style = Style::new(16.0, mix(GOLD, PLASTER, 0.4))
                .weight(0.15)
                .spread(0.1);
            self.letters.write(ink, text, vec2(24.0, y), &style);
        };
        label(ink, "SCORE", 506.0);
        let style = Style::new(36.0, WHITE).weight(0.19);
        let score = world.score.to_string();
        self.letters.write(ink, &score, vec2(24.0, 526.0), &style);

        label(ink, "BRIDGES", 576.0);
        for k in 1..=BRIDGES {
            let at = vec2(44.0 + 40.0 * (k - 1) as f32, 620.0);
            let done = k < world.bridge
                || k == world.bridge
                    && matches!(world.phase, Phase::Crossing | Phase::Bonus | Phase::Reading)
                || world.phase == Phase::Won;
            let name = if done {
                "count_gold"
            } else if k == world.bridge {
                "count_pale"
            } else {
                "count_dark"
            };
            self.pictures
                .put(ink, name, at - vec2(18.0, 20.0), Vec2::ONE, PLAIN);
        }

        label(ink, "SPARE LUNCHES", 638.0);
        let cast = Cast {
            pictures: self.pictures,
            light: PLAIN,
        };
        for k in 0..world.spares {
            cast.lunch(ink, vec2(48.0 + 54.0 * k as f32, 710.0), 0.72);
        }
    }
}
