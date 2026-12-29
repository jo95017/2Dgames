//! What Word Rocket looks and sounds like.

mod board;
mod effects;
mod palette;
pub mod pen;
pub mod pictures;
mod rocket;
mod scene;
mod screens;
mod worlds;

use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::math::{Vec2, vec2};

use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;
use crate::word_rocket::{Event, Input, Mark, Phase, World};
use board::{Board, COLUMNS, Moves};
use effects::Effects;
use palette::*;
use rocket::PARTS;

/// Seconds between one part of the rocket and the next.
const STAGGER: f32 = 0.11;

/// Seconds into a word before Space chooses a letter, so that a press meant to hurry a
/// launch along does not guess one.
const GRACE: f32 = 0.3;

pub struct WordRocket {
    world: World,
    /// Letters pressed and not yet answered.
    pressed: VecDeque<u8>,
    hurry: bool,
    /// The letter chosen with the arrows or the mouse, from 0 for A.
    cursor: usize,
    pointer: Vec2,
    time: f32,
    moves: Moves,
    /// Seconds since each part of the rocket was let go, and below 0 before that.
    parts: [f32; PARTS],
    since_part: f32,
    effects: Effects,
}

impl WordRocket {
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The letter the arrows have chosen.
    pub fn chosen(&self) -> u8 {
        b'A' + self.cursor as u8
    }

    /// Takes note of what was pressed, to be answered in the next step.
    fn listen(&mut self, keys: &Keys, audio: &mut Audio) {
        let guessing = self.world.phase == Phase::Guessing;
        let mut chosen = None;

        if keys.pointer != self.pointer || keys.click {
            self.pointer = keys.pointer;
            if let Some(slot) = board::letter_at(keys.pointer) {
                self.choose(slot, guessing, audio);
                chosen = keys.click.then_some(slot);
            }
        }

        let across = i32::from(keys.right) - i32::from(keys.left);
        if across != 0 {
            let slot = (self.cursor as i32 + across).rem_euclid(26) as usize;
            self.choose(slot, guessing, audio);
        }
        if keys.up != keys.down {
            self.choose((self.cursor + COLUMNS) % 26, guessing, audio);
        }

        if !guessing {
            self.hurry |= keys.confirm || keys.click;
            return;
        }
        if let Some(letter) = keys.letter.filter(u8::is_ascii_uppercase) {
            self.cursor = usize::from(letter - b'A');
            self.pressed.push_back(letter);
        } else if self.world.since > GRACE
            && let Some(slot) = chosen.or(keys.confirm.then_some(self.cursor))
        {
            self.pressed.push_back(b'A' + slot as u8);
        }
    }

    fn choose(&mut self, slot: usize, aloud: bool, audio: &mut Audio) {
        if slot != self.cursor && aloud {
            audio.play("ui_move", 0.4, 0.0, 1.0);
        }
        self.cursor = slot;
    }

    fn step(&mut self, audio: &mut Audio) {
        let input = Input {
            guess: self.pressed.pop_front(),
            hurry: std::mem::take(&mut self.hurry),
        };
        let before = self.world.since;
        self.world.step(&input, STEP);
        self.time += STEP;
        self.moves.step(STEP);
        for event in self.world.take_events() {
            self.react(&event, audio);
        }

        self.build(audio);
        let mut fall = 0.0;
        if self.world.phase == Phase::Launching {
            fall = self.burn(before, audio);
        }
        if self.world.phase == Phase::Scrubbed && before < 1.6 && self.world.since >= 1.6 {
            audio.play("yawn", 0.6, 0.3, 1.0);
        }
        self.effects.step(STEP, fall);
    }

    fn react(&mut self, event: &Event, audio: &mut Audio) {
        match event {
            Event::Right {
                letter,
                run,
                points,
            } => {
                self.touch(*letter);
                // Each right letter in a run rings a step higher.
                let rate = [1.0, 1.122, 1.26, 1.498, 1.682][(*run as usize).clamp(1, 5) - 1];
                audio.play("right", 0.7, 0.0, rate);

                let word = self.world.word();
                let places = word.bytes().enumerate().filter(|(_, l)| l == letter);
                for (i, (place, _)) in places.enumerate() {
                    let at = board::place_middle(word.len(), place);
                    self.effects.burst(at, YELLOW, 9);
                    if i == 0 {
                        let below = at + vec2(0.0, 106.0);
                        self.effects.note(format!("+{points}"), below);
                    }
                }
            }
            Event::Wrong { letter } => {
                self.touch(*letter);
                self.moves.drained = 0.0;
                audio.play("wrong", 0.7, -0.3, 1.0);
            }
            Event::Again { letter } => {
                self.touch(*letter);
                audio.play("again", 0.5, 0.0, 1.0);
            }
            Event::Hint(letters) => {
                audio.play("hint", 0.6, 0.0, 1.0);
                for &letter in letters {
                    let slot = usize::from(letter - b'A');
                    self.effects.burst(board::tile_middle(slot), SKY, 10);
                }
            }
            Event::Launched { points } => {
                self.pressed.clear();
                self.effects.clear_notes();
                self.effects.note(format!("+{points}"), vec2(850.0, 170.0));
            }
            Event::Scrubbed => {
                self.pressed.clear();
                audio.play("rain", 0.6, 0.3, 1.0);
            }
            Event::NewWord => {
                self.pressed.clear();
                self.moves = Moves::new();
                self.parts = [-1.0; PARTS];
                self.since_part = -0.5;
                self.effects = Effects::new();
            }
            Event::Won | Event::Over => {}
        }
    }

    /// Shakes a letter's tile.
    fn touch(&mut self, letter: u8) {
        self.moves.pressed[usize::from(letter - b'A')] = 0.0;
    }

    /// Lets down the next part of the rocket when the word has earned it.
    fn build(&mut self, audio: &mut Audio) {
        self.since_part += STEP;
        for (i, age) in self
            .parts
            .iter_mut()
            .enumerate()
            .filter(|(_, a)| **a >= 0.0)
        {
            let before = *age;
            *age += STEP;
            if before < rocket::DROP && *age >= rocket::DROP {
                let rate = 0.9 + 0.06 * i as f32;
                audio.play("part", 0.55, 0.4, rate);
                self.effects.puff(scene::PAD - vec2(0.0, 30.0 * i as f32));
            }
        }

        let earned = (self.world.built() * PARTS as f32 + 0.001) as usize;
        let standing = self.parts.iter().filter(|&&age| age >= 0.0).count();
        if standing < earned.min(PARTS) && self.since_part >= STAGGER {
            self.parts[standing] = 0.0;
            self.since_part = 0.0;
        }
    }

    /// The smoke and noise of a launch. Returns how far the scenery drops in this step.
    fn burn(&mut self, before: f32, audio: &mut Audio) -> f32 {
        let now = self.world.since;
        let passed = |moment: f32| before < moment && now >= moment;

        for (i, moment) in scene::COUNT.into_iter().enumerate() {
            if passed(moment) {
                audio.play("count", 0.5, 0.0, if i == 3 { 1.5 } else { 1.0 });
            }
        }
        if passed(scene::COUNT[1]) {
            audio.play("launch", 0.8, 0.0, 1.0);
        }
        if passed(scene::ARRIVAL) {
            audio.play("arrive", 0.7, 0.0, 1.0);
            self.effects.confetti(90);
        }

        let flight = scene::Flight::at(now);
        let alternate = ((self.time / STEP) as u32).is_multiple_of(2);
        if now > scene::COUNT[1] && now < scene::IGNITION + 0.9 && alternate {
            let foot = vec2(flight.spot.at.x, worlds::GROUND + flight.rise);
            self.effects.billow(foot, flight.power);
        } else if flight.rise > 60.0 && now < 5.0 && alternate {
            let foot = flight.spot.apply(0.0, 150.0);
            self.effects.trail(foot, 34.0 * flight.spot.scale.y);
        }
        flight.rise - scene::Flight::at(before).rise
    }

    fn board<'a>(&'a self, letters: &'a Lettering) -> Board<'a> {
        Board {
            world: &self.world,
            letters,
            moves: &self.moves,
            cursor: self.cursor,
            time: self.time,
        }
    }
}

impl Act for WordRocket {
    const FOLDER: &'static str = "word-rocket";
    const SKILLS: [&'static str; 5] = ["EASY", "STEADY", "BRIGHT", "CLEVER", "GENIUS"];
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("A TO Z", "GUESS A LETTER"),
        ("ARROWS", "CHOOSE ONE"),
        ("SPACE / ENTER", "PRESS IT"),
        ("MOUSE", "POINT AND CLICK"),
        ("ESC", "PAUSE"),
        ("M", "MUTE - IN MENUS"),
        ("F11", "FULL SCREEN"),
    ];
    const THEME: Theme = Theme {
        ink: hex(0x232a63),
        paper: CREAM,
        shade: CREAM_SHADE,
        accent: hex(0xd8432f),
        lit: YELLOW,
        bright: WHITE,
    };
    const NOBODY: &'static str = "NOBODY HAS FLOWN YET";
    const MOUSE: bool = true;
    const TYPING: bool = true;

    /// Added to the seed. The shell counts seeds from 1 each time the program opens, which
    /// would bring the same words every day; tests and captures still need that.
    type Props = u64;

    fn props(testing: bool) -> u64 {
        if testing {
            return 0;
        }
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis() as u64)
    }

    fn new(level: u8, seed: u64, stir: &u64) -> Self {
        Self {
            world: World::new(level, seed.wrapping_add(*stir)),
            pressed: VecDeque::new(),
            hurry: false,
            cursor: 0,
            pointer: Vec2::ZERO,
            time: 0.0,
            moves: Moves::new(),
            parts: [-1.0; PARTS],
            since_part: 0.0,
            effects: Effects::new(),
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys, audio);
        for _ in 0..steps {
            self.step(audio);
        }
    }

    fn autopilot(&self) -> Keys {
        Keys {
            letter: self.world.autopilot().guess,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        let wrong = (b'A'..=b'Z').find(|&letter| {
            self.world.mark(letter) == Mark::Fresh
                && !self.world.word().contains(char::from(letter))
        });
        // The first launches go well, so that there is something to look back on.
        if self.world.launches < 2 {
            return self.autopilot();
        }
        Keys {
            letter: wrong.filter(|_| self.world.since_guess > 0.8),
            ..Keys::default()
        }
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.phase == Phase::Won
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        if self.world.phase != Phase::Launching {
            return Vec2::ZERO;
        }
        let size = 6.0 * scene::rumble(self.world.since);
        let sway = |seed| noise(seed, self.time * 19.0) * size;
        vec2(sway(1), sway(2))
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, _: &u64, time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, _: &u64) {
        scene::draw(self, ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _: &u64) {
        scene::draw_front(self, ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, _: &u64, age: f32) {
        if self.is_won() {
            screens::home(ink, letters, &self.world, age);
        } else {
            screens::bedtime(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _: &Lettering, _: &u64) {
        screens::icon(ink);
    }
}
