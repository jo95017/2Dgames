//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use macroquad::math::{Vec2, vec2};

use super::effects::Effects;
use super::folk::{Cast, Pose, ROMAN_STRIDE};
use super::palette::{GOLD, PLASTER, RED, SOOT, TERRACOTTA, WHITE, light};
use super::river::{self, COUNTRIES, FLOOR, GROUND};
use super::tablet::{self, Tablet};
use super::{screens, sound};
use crate::legion_bridge::autopilot::Player;
use crate::legion_bridge::{CROSSING, Input, NAMES, Phase, RAID, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::pictures::Pictures;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// The basket's place, and where the leading barbarian stands when he can reach it, and
/// when he is as far off as can be.
const BASKET: f32 = 262.0;
const REACHED: f32 = 186.0;
const DISTANT: f32 = 24.0;

const LEGION: usize = 3;
const BARBARIANS: usize = 4;
/// How far the legion marches over a bridge.
const OVER: f32 = 712.0;

pub struct LegionBridge {
    world: World,
    seed: u64,
    effects: Effects,
    /// Keys pressed since the last step.
    waiting: Input,
    pointer: Vec2,
    /// The barbarians' distance as drawn, which follows the true one.
    gap: f32,
    time: f32,
}

impl LegionBridge {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn listen(&mut self, keys: &Keys) {
        self.pointer = keys.pointer;
        let clicked = if keys.click {
            tablet::press(keys.pointer)
        } else {
            None
        };
        let clicked = clicked.unwrap_or_default();
        // A click anywhere moves on from an answer that is being shown.
        let shown = matches!(self.world.phase, Phase::Showing | Phase::Reading);
        self.waiting.digit = keys.digit.or(clicked.digit).or(self.waiting.digit);
        self.waiting.rub |= keys.backspace || clicked.rub;
        self.waiting.enter |= keys.confirm || clicked.enter || (keys.click && shown);
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.world.step(input, STEP);
        self.time += STEP;
        for event in self.world.take_events() {
            self.effects.react(&event);
            sound::react(&event, audio);
        }
        self.effects.step(STEP);
        let off = self.world.gap() - self.gap;
        self.gap += off * (4.0 * STEP).min(1.0);
    }

    /// Where the leading barbarian stands with so many steps to go.
    fn front(&self, gap: f32) -> f32 {
        REACHED + (DISTANT - REACHED) * gap / self.world.skill.steps
    }

    /// How far across the legion is, and whether it is on the move.
    fn marched(&self) -> (f32, bool) {
        let since = self.world.phase_time;
        match self.world.phase {
            Phase::Arriving => {
                let left = (1.0 - since / 1.5).max(0.0);
                (-460.0 * left, left > 0.0)
            }
            Phase::Crossing => {
                let t = ((since - 1.5) / (CROSSING - 1.7)).clamp(0.0, 1.0);
                (OVER * t, t > 0.0 && t < 1.0)
            }
            Phase::Bonus | Phase::Reading | Phase::Won => (OVER, false),
            _ => (0.0, false),
        }
    }

    fn draw_legion(&self, ink: &mut Ink, cast: &Cast) {
        let (over, walks) = self.marched();
        cast.standard(ink, vec2(314.0 + over, GROUND - 3.0), walks, self.time);
        let glad = matches!(self.world.phase, Phase::Reading) && self.world.was_right()
            || self.world.phase == Phase::Won;
        for k in 0..LEGION {
            let x = 346.0 + 60.0 * k as f32 + over;
            // They march in step, but cheer and breathe each in his own time.
            let pose = Pose {
                walks,
                cheers: glad,
                ..Pose::standing(if walks {
                    (over - x) / ROMAN_STRIDE
                } else {
                    self.time + 0.11 * k as f32
                })
            };
            cast.roman(ink, vec2(x, GROUND), pose);
        }
        if self.world.phase != Phase::Raid && self.world.phase != Phase::Lost {
            cast.lunch(ink, vec2(BASKET + over, GROUND + 5.0), 0.9);
        }
    }

    /// Red light from the left once the barbarians are nearly there.
    fn alarm(&self, ink: &mut Ink) {
        if self.gap > 2.1 || self.world.phase != Phase::Asking {
            return;
        }
        let throb = 0.42 + 0.16 * (self.time * 6.0).sin();
        // Deepest at the edge of the screen, and gone by the legion.
        ink.skyline(-14.0, 330.0, &[-14.0, -14.0], |side| {
            let glow = fade(RED, if side == 0 { throb } else { 0.0 });
            (FLOOR, glow, glow)
        });
    }

    fn draw_barbarians(&self, ink: &mut Ink, cast: &Cast) {
        let world = &self.world;
        let mut front = self.front(self.gap);
        let mut way: f32 = 1.0;
        let mut walks = (self.gap - world.gap()).abs() > 0.05;
        let mut stolen = None;
        if matches!(world.phase, Phase::Raid | Phase::Lost) {
            // In, a moment to gloat, and away with it.
            let t = if world.phase == Phase::Lost {
                1.0
            } else {
                world.phase_time / RAID
            };
            walks = !(0.18..0.4).contains(&t);
            front = if t < 0.4 {
                front + (REACHED - front) * (t / 0.18).min(1.0)
            } else {
                way = -1.0;
                REACHED - 900.0 * (t - 0.4)
            };
            stolen = Some(front + 60.0 * way.max(0.2));
        }
        let shut_out = matches!(
            world.phase,
            Phase::Crossing | Phase::Bonus | Phase::Reading | Phase::Won
        );
        for k in (0..BARBARIANS).rev() {
            let x = front - 92.0 * k as f32;
            let pose = Pose {
                way,
                walks,
                cheers: shut_out || !walks && stolen.is_some(),
                time: self.time + 0.17 * k as f32,
            };
            cast.barbarian(ink, vec2(x, GROUND), k, pose);
        }
        if let Some(x) = stolen {
            cast.lunch(ink, vec2(x, GROUND - 62.0), 0.9);
        }
    }
}

impl Act for LegionBridge {
    const FOLDER: &'static str = "legion-bridge";
    const START: &'static str = "MARCH";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("0 TO 9", "TYPE"),
        ("ENTER", "ANSWER"),
        ("BACKSPACE", "RUB OUT"),
        ("MOUSE", "CLICK"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: SOOT,
        paper: PLASTER,
        shade: hex(0xdcc9a0),
        accent: TERRACOTTA,
        lit: GOLD,
        bright: WHITE,
    };
    const MOUSE: bool = true;

    type Props = Pictures;

    fn props(_testing: bool) -> Pictures {
        Pictures::new(Self::FOLDER, &COUNTRIES)
    }

    fn new(level: u8, seed: u64, _: &Pictures) -> Self {
        let world = World::new(level, seed);
        Self {
            gap: world.gap(),
            world,
            seed,
            effects: Effects::default(),
            waiting: Input::default(),
            pointer: Vec2::ZERO,
            time: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            let input = std::mem::take(&mut self.waiting);
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = Player::steady(self.world.skill.level, self.seed).decide(&self.world);
        Keys {
            digit: input.digit,
            confirm: input.enter,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Plays for a while, then answers with nothing but nines.
        if self.world.bridge < 3 || self.world.phase != Phase::Asking {
            return self.autopilot();
        }
        Keys {
            digit: self.world.typed().is_empty().then_some(9),
            confirm: !self.world.typed().is_empty(),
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
        let size = self.effects.shake * self.effects.shake * 5.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, pictures: &Pictures, time: f32) {
        screens::title(ink, letters, pictures, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, pictures: &Pictures) {
        let world = &self.world;
        let cast = Cast {
            pictures,
            light: light(world.bridge),
        };
        river::country(ink, pictures, world.bridge, self.time);
        let deck = match world.phase {
            Phase::Crossing => ((world.phase_time - 0.4) / 0.9).clamp(0.0, 1.0),
            Phase::Bonus | Phase::Reading | Phase::Won => 1.0,
            _ => 0.0,
        };
        river::bridge(
            ink,
            &cast,
            world.stones,
            self.effects.drop(),
            deck,
            self.time,
        );

        let steps = world.skill.steps as usize;
        river::stakes(
            ink,
            &cast,
            (1..=steps).map(|k| (self.front(k as f32) + 46.0, self.gap < k as f32 - 0.5)),
            self.time,
        );
        self.draw_legion(ink, &cast);
        self.draw_barbarians(ink, &cast);
        self.alarm(ink);
        self.effects.draw(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, pictures: &Pictures) {
        Tablet {
            letters,
            pictures,
            world: &self.world,
            pointer: self.pointer,
            flash: self.effects.flash,
            time: self.time,
        }
        .draw(ink);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, pictures: &Pictures, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, pictures, &self.world, age);
        } else {
            screens::lost(ink, letters, pictures, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, pictures: &Pictures) {
        screens::icon(ink, pictures);
    }
}
