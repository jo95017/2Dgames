//! Gem Drop as the shell runs it: the player's keys and mouse on one side, the rules'
//! events on the other, with pictures and sound made from them.

use macroquad::math::{Vec2, vec2};

use super::board::{self, cell_at, centre};
use super::cavern;
use super::effects::Effects;
use super::gems::Gems;
use super::palette::{THEME, tint};
use super::panels;
use super::screens;
use super::sound::Sound;
use crate::gem_drop::board::Way;
use crate::gem_drop::{Event, Input, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::Ink;
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// Seconds an arrow is held before the cursor runs on, and between its steps then.
const HOLD: f32 = 0.32;
const RUN: f32 = 0.09;

/// Seconds the autopilot thinks before each move.
const THINKING: f32 = 0.7;

const WAYS: [Way; 4] = [Way::Left, Way::Right, Way::Up, Way::Down];

pub struct GemDrop {
    world: World,
    effects: Effects,
    sound: Sound,
    /// What was asked for since the last step.
    tapped: Input,
    /// Arrows held at the last frame, and for how long.
    held: [bool; 4],
    holding: f32,
    time: f32,
    /// Seconds since the level opened.
    opened: f32,
}

impl GemDrop {
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The arrow pressed this frame. The letters W, A, S and D are only known as held, so
    /// they count when they go down.
    fn arrow(&mut self, keys: &Keys) -> Option<Way> {
        let taps = [keys.left, keys.right, keys.up, keys.down];
        let held = [
            keys.across < 0.0,
            keys.across > 0.0,
            keys.upward > 0.0,
            keys.upward < 0.0,
        ];
        let pressed = (0..WAYS.len()).find(|&i| taps[i] || (held[i] && !self.held[i]));
        if pressed.is_some() || held != self.held {
            self.holding = 0.0;
        }
        self.held = held;
        pressed.map(|i| WAYS[i])
    }

    /// Moves the cursor on while an arrow is held. A picked gem is swapped only by a press.
    fn run_on(&mut self) -> Option<Way> {
        let way = self.held.iter().position(|&held| held)?;
        if self.world.hand.picked.is_some() {
            self.holding = 0.0;
            return None;
        }
        self.holding += STEP;
        if self.holding < HOLD {
            return None;
        }
        self.holding -= RUN;
        Some(WAYS[way])
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.world.step(input, STEP);
        self.time += STEP;
        self.opened += STEP;
        self.sound.step(STEP);
        for event in self.world.take_events() {
            if let Event::LevelBegun { .. } = event {
                self.opened = 0.0;
            }
            self.effects.react(&event, &self.world);
            self.sound.react(&event, audio);
        }
        self.effects.step(STEP);
    }

    /// The mouse, as it would be used to give an input.
    fn clicking(input: &Input) -> Keys {
        match input.press {
            Some(cell) => Keys {
                pointer: centre(cell),
                click: true,
                button: true,
                ..Keys::default()
            },
            None => Keys::default(),
        }
    }
}

impl Act for GemDrop {
    const FOLDER: &'static str = "gem-drop";
    const SKILLS: [&'static str; 5] = ["GENTLE", "EASY", "STEADY", "FOURS", "MASTER"];
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("CLICK", "PICK, THEN SWAP"),
        ("DRAG", "SWAP"),
        ("ARROWS", "MOVE"),
        ("SPACE", "PICK UP"),
        ("P / ESC", "PAUSE"),
        ("M", "MUTE"),
        ("F11", "FULL SCREEN"),
    ];
    const THEME: Theme = THEME;
    const NOBODY: &'static str = "NO TREASURE FOUND YET";
    const MOUSE: bool = true;

    type Props = Gems;

    fn props(_testing: bool) -> Gems {
        Gems::new()
    }

    fn new(level: u8, seed: u64, _props: &Gems) -> Self {
        Self {
            world: World::new(level, seed),
            effects: Effects::new(),
            sound: Sound::default(),
            tapped: Input::default(),
            held: [false; 4],
            holding: 0.0,
            time: 0.0,
            opened: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        let under = cell_at(keys.pointer);
        let arrow = self.arrow(keys);
        self.tapped.arrow = arrow.or(self.tapped.arrow);
        self.tapped.pick |= keys.space || keys.enter;
        if keys.click {
            self.tapped.press = under;
        }
        self.tapped.drag = under.filter(|_| keys.button);

        for _ in 0..steps {
            let mut input = self.tapped;
            input.arrow = input.arrow.or_else(|| self.run_on());
            // A tap acts once, but a drag goes on.
            self.tapped = Input {
                drag: self.tapped.drag,
                ..Input::default()
            };
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        Self::clicking(&self.world.autopilot(THINKING))
    }

    fn give_up(&self) -> Keys {
        Self::clicking(&self.world.squanderer())
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.is_won()
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        let size = self.effects.shake * self.effects.shake * 9.0;
        vec2(noise(81, self.time * 24.0), noise(82, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, gems: &Gems, time: f32) {
        screens::title(ink, letters, gems, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, gems: &Gems) {
        cavern::draw(ink, gems, &tint(self.world.level), self.time);
        board::draw(ink, gems, &self.world, self.time);
        self.effects.draw(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, gems: &Gems) {
        panels::draw(ink, letters, gems, &self.world, &self.effects, self.time);
        self.effects.draw_motes(ink);
        panels::draw_banner(ink, letters, gems, &self.world, self.opened, self.time);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, gems: &Gems, age: f32) {
        screens::end(ink, letters, gems, &self.world, age);
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, gems: &Gems) {
        screens::icon(ink, gems);
    }
}
