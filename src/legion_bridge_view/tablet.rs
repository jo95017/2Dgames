//! The wall below the river: the sum on its marble, the numbers to press, and how the march
//! is going.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::folk::Cast;
use super::land::FLOOR;
use super::palette::{
    CORAL, EMERALD, GOLD, LEAF, LEATHER, MINT, NIGHT, PAPER, RED, RUBY, SAPPHIRE, SKY, SOOT, WHITE,
    palette,
};
use crate::legion_bridge::{BRIDGES, Count, Input, NUMERALS, Phase, RIVERS, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::{Lamp, oval};
use crate::shared::poster::{button, panel, pressed, raised};
use crate::shared::stage::{HEIGHT, WIDTH};

const CORNER: Vec2 = vec2(300.0, 494.0);
const SIZE: Vec2 = vec2(598.0, 218.0);
const MIDDLE: f32 = CORNER.x + SIZE.x / 2.0;
/// The widest any line on the marble may be.
const ROOM: f32 = SIZE.x - 78.0;

const PAD: Vec2 = vec2(922.0, 498.0);
const KEY: Vec2 = vec2(104.0, 45.0);
const GAP: Vec2 = vec2(114.0, 54.0);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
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
    pub world: &'a World,
    pub pointer: Vec2,
    /// The key that has just gone down.
    pub pressed: Option<Key>,
    /// 1 as an answer is sent, and then less.
    pub flash: f32,
    pub time: f32,
}

/// The wall itself, for every screen that has one, in the colours of a country.
pub fn wall(ink: &mut Ink, bridge: usize) {
    let colours = palette(bridge);
    let edge = WIDTH + 40.0;
    ink.rect(-20.0, FLOOR, edge, HEIGHT + 20.0 - FLOOR, colours.wall);
    // Rays, cut off by the scene above, that lead the eye to the sum.
    let heart = vec2(MIDDLE, HEIGHT + 60.0);
    for k in 0..12 {
        let spoke = |k: f32| {
            let turn = Vec2::from_angle(-0.05 - k * 0.265);
            let long = ((heart.y - FLOOR) / -turn.y).min(900.0);
            heart + turn * long
        };
        let ray = [heart, spoke(k as f32), spoke(k as f32 + 0.5)];
        ink.convex(&ray, mix(colours.wall, colours.sky[5], 0.13));
    }
    ink.rect(-20.0, FLOOR - 3.0, edge, 3.0, SOOT);
    ink.rect(-20.0, FLOOR, edge, 4.0, GOLD);
}

impl Tablet<'_> {
    pub fn draw(&self, ink: &mut Ink) {
        wall(ink, self.world.bridge);
        self.march(ink);
        let missed = self.world.phase == Phase::Showing;
        let light = if missed { RED } else { GOLD };
        // A sent answer sends out a frame of light.
        for k in 0..3 {
            let grow = 24.0 * self.flash * (k + 1) as f32 / 3.0;
            let corner = CORNER - Vec2::splat(grow);
            let size = SIZE + Vec2::splat(grow * 2.0);
            ink.rect(
                corner.x,
                corner.y,
                size.x,
                size.y,
                fade(light, 0.4 * self.flash),
            );
        }
        let paper = mix(NIGHT, light, 0.4 * self.flash);
        // Wrong answers shake it.
        let jolt = if missed {
            9.0 * self.flash * (self.time * 60.0).sin()
        } else {
            0.0
        };
        panel(ink, CORNER + vec2(jolt, 0.0), SIZE, paper);
        let world = self.world;
        match world.phase {
            Phase::Arriving => {
                let river = format!("THE {}", RIVERS[world.bridge - 1]);
                self.line(ink, &river, 548.0, 64.0, CORAL);
                let which = format!("BRIDGE {} OF {BRIDGES}", world.bridge);
                self.line(ink, &which, 638.0, 24.0, PAPER);
            }
            Phase::Asking | Phase::Showing => self.sum(ink),
            Phase::Raid if world.is_last() => {
                self.line(ink, "THE LAST LUNCH", 548.0, 52.0, CORAL);
                self.line(ink, "IS GONE", 624.0, 40.0, PAPER);
            }
            Phase::Raid => {
                self.line(ink, "LUNCH THIEVES!", 548.0, 52.0, CORAL);
                self.line(ink, "THE BRIDGE STARTS AGAIN", 630.0, 26.0, PAPER);
            }
            Phase::Crossing => {
                self.line(ink, "BRIDGE BUILT!", 548.0, 60.0, MINT);
                self.line(ink, "FORWARD MARCH", 636.0, 26.0, PAPER);
            }
            Phase::Bonus | Phase::Reading => self.numeral(ink),
            Phase::Won => self.line(ink, "EVERY RIVER CROSSED!", 580.0, 50.0, MINT),
            Phase::Lost => self.line(ink, "THE MARCH IS OVER", 580.0, 50.0, PAPER),
        }
        self.pad(ink);
    }

    /// A line in the middle of the marble, smaller if it would not fit.
    fn line(&self, ink: &mut Ink, text: &str, y: f32, size: f32, colour: Color) {
        let mut style = Style::new(size, colour).weight(0.18).spread(0.03).centred();
        style.size *= (ROOM / self.letters.width(text, &style)).min(1.0);
        raised(ink, self.letters, text, vec2(MIDDLE, y), &style, pressed());
    }

    /// Words with a gap in them, which holds what has been typed.
    fn filled(&self, ink: &mut Ink, text: &str, y: f32, size: f32, answer: u32) {
        let world = self.world;
        let shown = matches!(world.phase, Phase::Showing | Phase::Reading);
        let (inside, colour) = if shown {
            (
                answer.to_string(),
                if world.was_right() { MINT } else { SKY },
            )
        } else if world.typed().is_empty() {
            ("?".to_owned(), GOLD)
        } else {
            (world.typed().to_owned(), GOLD)
        };
        let (before, after) = text.split_once('?').unwrap_or((text, ""));
        let mut style = Style::new(size, PAPER).weight(0.17).spread(0.02);
        let whole = |style: &Style| {
            self.letters
                .width(&format!("{before}{inside}{after}"), style)
        };
        style.size *= (ROOM / whole(&style)).min(1.0);

        let gap = style.size * (0.14 + style.spread);
        let mut x = MIDDLE - whole(&style) / 2.0;
        for (part, colour) in [(before, PAPER), (&inside, colour), (after, PAPER)] {
            if part.is_empty() {
                continue;
            }
            let wide = self.letters.width(part, &style);
            if colour != PAPER {
                let blink = 0.6 + 0.4 * (self.time * 5.0).sin();
                let clear = if shown { 1.0 } else { blink };
                ink.rect(
                    x - 8.0,
                    y - 12.0,
                    wide + 16.0,
                    style.size + 24.0,
                    fade(GOLD, 0.2),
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
            raised(ink, self.letters, part, vec2(x, y), &style, pressed());
            x += wide + gap;
        }
        if shown && !world.was_right() {
            let said = format!("YOU SAID {}", world.sent);
            self.line(ink, &said, 664.0, 18.0, mix(PAPER, NIGHT, 0.25));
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
            apple(ink, at, if later { LEAF } else { RED }, gone);
            if gone {
                for way in [-1.0, 1.0] {
                    let arm = vec2(15.0, 15.0 * way);
                    ink.line(at - arm, at + arm, 5.0, PAPER);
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
            let paint = if read { MINT } else { mix(NIGHT, PAPER, 0.25) };
            ink.circle(vec2(CORNER.x + 50.0, 578.0 + 26.0 * k as f32), 7.0, paint);
        }
        self.line(ink, &numeral.text, 526.0, 50.0, CORAL);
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
            self.line(ink, &words.join("   "), 660.0, 19.0, mix(PAPER, NIGHT, 0.2));
        }
    }

    fn pad(&self, ink: &mut Ink) {
        let over = key_at(self.pointer);
        for (index, key) in KEYS.iter().enumerate() {
            let at = corner(index);
            let (text, colour) = match key {
                Key::Digit(digit) => (digit.to_string(), SAPPHIRE),
                Key::Rub => ("RUB".to_owned(), RUBY),
                Key::Go => ("GO".to_owned(), EMERALD),
            };
            let pressed = self.pressed == Some(*key);
            let down = if pressed { 4.0 } else { 0.0 };
            let lit = if over == Some(index) {
                mix(colour, WHITE, 0.3)
            } else {
                colour
            };
            button(ink, at, KEY, lit, pressed);
            let size = if text.len() > 1 { 20.0 } else { 30.0 };
            let style = Style::new(size, WHITE).weight(0.19).centred();
            let top = at + vec2(KEY.x / 2.0, (KEY.y - size) / 2.0 + down);
            self.letters.write(ink, &text, top, &style);
        }
    }

    /// The left of the wall: which bridge, the score and the spare lunches.
    fn march(&self, ink: &mut Ink) {
        let world = self.world;
        let label = |ink: &mut Ink, text: &str, y: f32| {
            let style = Style::new(16.0, mix(GOLD, PAPER, 0.4))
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
            let paint = if done {
                GOLD
            } else if k == world.bridge {
                WHITE
            } else {
                mix(palette(world.bridge).wall, PAPER, 0.28)
            };
            small_bridge(ink, at, paint);
        }

        label(ink, "SPARE LUNCHES", 638.0);
        let cast = Cast {
            light: palette(1).light,
            shadow: mix(palette(world.bridge).wall, SOOT, 0.5),
        };
        for k in 0..world.spares {
            cast.lunch(ink, vec2(48.0 + 56.0 * k as f32, 706.0), 0.68);
        }
    }
}

/// An apple to count. One that is taken away is only a mark on the paper.
fn apple(ink: &mut Ink, at: Vec2, colour: Color, gone: bool) {
    if gone {
        ink.circle(at + vec2(0.0, 1.0), 15.0, mix(NIGHT, colour, 0.35));
        return;
    }
    let lamp = Lamp::at(palette(1).light, at.x);
    lamp.small(ink, &oval(at + vec2(-5.0, 1.0), vec2(11.5, 14.5)), colour);
    lamp.small(ink, &oval(at + vec2(5.0, 1.0), vec2(11.5, 14.5)), colour);
    ink.ellipse(
        at + vec2(0.0, 1.0),
        vec2(8.0, 12.0),
        lamp.tones(colour).base,
    );
    ink.ellipse(at + vec2(8.0, -5.0), vec2(2.6, 4.2), WHITE);
    ink.line(at + vec2(0.0, -10.0), at + vec2(2.0, -19.0), 3.0, LEATHER);
    let leaf = [
        vec2(2.0, -15.0),
        vec2(8.0, -21.0),
        vec2(15.0, -19.0),
        vec2(9.0, -14.0),
    ];
    ink.convex(&leaf.map(|off| at + off), LEAF);
}

/// A bridge no larger than a thumbnail, to count with.
fn small_bridge(ink: &mut Ink, at: Vec2, colour: Color) {
    ink.rect(at.x - 18.0, at.y - 17.0, 36.0, 5.0, colour);
    let arch: Vec<Vec2> = (0..=6)
        .map(|k| {
            let turn = Vec2::from_angle(k as f32 / 6.0 * std::f32::consts::PI);
            at + vec2(turn.x * 13.0, 3.0 - turn.y * 13.0)
        })
        .collect();
    ink.stroke(&arch, 6.0, colour, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legion_bridge_view::LegionBridge;
    use crate::legion_bridge_view::land::Atlas;
    use crate::shared::arcade::Act;
    use crate::shared::audio::Audio;
    use crate::shared::keys::Keys;

    #[test]
    fn the_key_that_goes_down_is_the_one_that_was_pressed() {
        let mut game = LegionBridge::new(1, 1, &Atlas::new());
        let mut audio = Audio::silent();
        while game.world().phase != Phase::Asking {
            game.play(&Keys::default(), 1, &mut audio);
        }
        let click = |index: usize| Keys {
            pointer: corner(index) + KEY / 2.0,
            click: true,
            ..Keys::default()
        };
        let (one, two, three) = (Key::Digit(1), Key::Digit(2), Key::Digit(3));
        for key in [one, two, Key::Rub, three, Key::Go] {
            let index = KEYS.iter().position(|&one| one == key).unwrap();
            game.play(&click(index), 1, &mut audio);
            assert_eq!(game.key_down(), Some(key));
        }
    }
}
