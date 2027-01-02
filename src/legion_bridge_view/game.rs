//! The running game: from keys and mouse to the rules, and from the rules to atlas and
//! sound.

use macroquad::math::{Vec2, vec2};

use super::effects::Effects;
use super::folk::{Cast, Pose};
use super::land::{Atlas, FLOOR, GROUND};
use super::palette::{GOLD, PAPER, RED, SOOT, WHITE, palette};
use super::romans::Kind;
use super::tablet::{self, Key, Tablet};
use super::{bridge, screens, sound};
use crate::legion_bridge::autopilot::Player;
use crate::legion_bridge::{CROSSING, Event, Input, NAMES, Phase, RAID, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// The basket's place, and where the leading barbarian stands when he can reach it, and
/// when he is as far off as can be.
const BASKET: f32 = 262.0;
const REACHED: f32 = 186.0;
const DISTANT: f32 = 72.0;

/// Seconds for which a key on the wall stays down.
const DOWN: f32 = 0.12;

const LEGION: usize = 3;
const BARBARIANS: usize = 4;
/// How far the legion marches onto the screen, and then over a bridge.
const BEFORE: f32 = 460.0;
const OVER: f32 = 712.0;
/// How far it goes in a second, on both.
const PACE: f32 = OVER / (CROSSING - 1.7);

/// Where the soldier at the back stands before the bridge, and how far each step goes.
const LEADER: f32 = 316.0;
const STRIDE: f32 = 56.0;
/// The footfall that the legion sets off on, which is a left one: "sin".
const SET_OFF: i32 = (LEADER / STRIDE) as i32;

pub struct LegionBridge {
    /// How many footfalls have been heard on this crossing.
    trodden: Option<i32>,
    world: World,
    seed: u64,
    effects: Effects,
    /// Keys pressed since the last step.
    waiting: Input,
    pointer: Vec2,
    /// The last key that did something, and how long ago.
    pressed: Option<(Key, f32)>,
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
        // Leaning on a key types its digit once.
        let typed = keys.digit.filter(|_| keys.fresh);
        self.waiting.digit = typed.or(clicked.digit).or(self.waiting.digit);
        self.waiting.rub |= keys.backspace || clicked.rub;
        self.waiting.enter |= keys.confirm || clicked.enter || (keys.click && shown);
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.world.step(input, STEP);
        self.time += STEP;
        if let Some((_, age)) = &mut self.pressed {
            *age += STEP;
        }
        for event in self.world.take_events() {
            let key = match event {
                Event::Typed => input.digit.map(Key::Digit),
                Event::Rubbed => Some(Key::Rub),
                Event::StoneLaid { .. }
                | Event::Missed
                | Event::NumeralRead { .. }
                | Event::NumeralMissed => Some(Key::Go),
                _ => None,
            };
            self.pressed = key.map(|key| (key, 0.0)).or(self.pressed);
            self.effects.react(&event);
            sound::react(&event, audio);
        }
        self.tramp(audio);
        self.effects.step(STEP);
        let off = self.world.gap() - self.gap;
        self.gap += off * (4.0 * STEP).min(1.0);
    }

    /// The key on the wall that has just gone down.
    pub(super) fn key_down(&self) -> Option<Key> {
        self.pressed
            .filter(|&(_, age)| age < DOWN)
            .map(|(key, _)| key)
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
                let left = (BEFORE - PACE * since).max(0.0);
                (-left, left > 0.0)
            }
            Phase::Crossing => {
                let t = ((since - 1.5) / (CROSSING - 1.7)).clamp(0.0, 1.0);
                (OVER * t, t > 0.0 && t < 1.0)
            }
            Phase::Bonus | Phase::Reading | Phase::Won => (OVER, false),
            _ => (0.0, false),
        }
    }

    /// How many times the legion has put a foot down, while it marches. Fewer than none are
    /// off the screen.
    fn footfalls(&self) -> Option<i32> {
        let (over, walks) = self.marched();
        walks.then_some(((LEADER + over) / STRIDE).floor() as i32)
    }

    /// Sandals and shouts, as each foot comes down in the picture.
    fn tramp(&mut self, audio: &mut Audio) {
        let now = self.footfalls();
        if let Some(count) = now
            && self.trodden != now
        {
            sound::tramp(count - SET_OFF, LEADER + self.marched().0, audio);
        }
        self.trodden = now;
    }

    /// How a soldier stands or marches. They march in step, but cheer, breathe and blink each
    /// in his own time.
    fn soldier(&self, k: usize) -> Pose {
        let (_, walks) = self.marched();
        let glad = matches!(self.world.phase, Phase::Reading) && self.world.was_right()
            || self.world.phase == Phase::Won;
        Pose {
            walks,
            cheers: glad,
            // Undoes the places between them, so that every left foot falls at once.
            phase: -(78.0 * k as f32) / (2.0 * STRIDE),
            ..Pose::standing(self.time + 0.11 * k as f32)
        }
    }

    fn draw_legion(&self, ink: &mut Ink, cast: &Cast) {
        let (over, _) = self.marched();
        for k in 0..LEGION {
            let x = LEADER + 78.0 * k as f32 + over;
            let pose = self.soldier(k);
            let kind = if k == 0 { Kind::Eagle } else { Kind::Legionary };
            cast.roman(ink, vec2(x, GROUND), pose, kind);
        }
        if self.world.phase != Phase::Raid && self.world.phase != Phase::Lost {
            cast.lunch(ink, vec2(BASKET + over, GROUND + 10.0), 1.0);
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
            let x = front - 116.0 * k as f32;
            let pose = Pose {
                way,
                walks,
                cheers: shut_out || !walks && stolen.is_some(),
                ..Pose::standing(self.time + 0.17 * k as f32)
            };
            cast.barbarian(ink, vec2(x, GROUND), k, pose);
        }
        if let Some(x) = stolen {
            cast.lunch(ink, vec2(x, GROUND - 70.0), 0.85);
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
        paper: PAPER,
        shade: hex(0xdcc9a0),
        accent: RED,
        lit: GOLD,
        bright: WHITE,
    };
    const MOUSE: bool = true;

    type Props = Atlas;

    fn props(_testing: bool) -> Atlas {
        Atlas::new()
    }

    fn new(level: u8, seed: u64, _: &Atlas) -> Self {
        let world = World::new(level, seed);
        Self {
            gap: world.gap(),
            world,
            seed,
            effects: Effects::default(),
            waiting: Input::default(),
            pointer: Vec2::ZERO,
            pressed: None,
            trodden: None,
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
            fresh: true,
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
            fresh: true,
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

    fn draw_title(ink: &mut Ink, letters: &Lettering, atlas: &Atlas, time: f32) {
        screens::title(ink, letters, atlas, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, atlas: &Atlas) {
        let world = &self.world;
        let colours = palette(world.bridge);
        let cast = Cast::of(colours);
        atlas.draw(ink, world.bridge, self.time);
        self.alarm(ink);
        let deck = match world.phase {
            Phase::Crossing => ((world.phase_time - 0.4) / 0.9).clamp(0.0, 1.0),
            Phase::Bonus | Phase::Reading | Phase::Won => 1.0,
            _ => 0.0,
        };
        bridge::draw(
            ink,
            colours,
            world.stones,
            self.effects.drop(),
            deck,
            self.time,
        );

        let steps = world.skill.steps as usize;
        bridge::stakes(
            ink,
            &cast,
            (1..=steps).map(|k| (self.front(k as f32) + 46.0, self.gap < k as f32 - 0.5)),
            self.time,
        );
        self.draw_legion(ink, &cast);
        self.draw_barbarians(ink, &cast);
        self.effects.draw(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, _: &Atlas) {
        Tablet {
            letters,
            world: &self.world,
            pointer: self.pointer,
            pressed: self.key_down(),
            flash: self.effects.flash,
            time: self.time,
        }
        .draw(ink);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, atlas: &Atlas, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, atlas, &self.world, age);
        } else {
            screens::lost(ink, letters, atlas, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _: &Lettering, _: &Atlas) {
        screens::icon(ink);
    }
}

#[cfg(test)]
mod tests {
    use super::super::folk::Gait;
    use super::*;
    use crate::legion_bridge::ARRIVING;

    #[test]
    fn every_footfall_has_its_sound() {
        let folder = crate::shared::assets_dir(LegionBridge::FOLDER).join("audio");
        for name in sound::TRAMPS.into_iter().chain(sound::SHOUTS) {
            assert!(folder.join(format!("{name}.ogg")).is_file(), "{name}");
        }
    }

    #[test]
    fn marching_is_heard_all_the_way_on_and_all_the_way_across_and_at_no_other_time() {
        let mut game = LegionBridge::new(1, 1, &Atlas::new());
        let mut audio = Audio::silent();
        let (mut on, mut across) = (Vec::new(), Vec::new());
        while game.world.phase != Phase::Bonus {
            let before = game.trodden;
            let keys = game.autopilot();
            game.play(&keys, 1, &mut audio);
            if game.trodden.is_some() && game.trodden != before {
                match game.world.phase {
                    Phase::Arriving => on.push(game.world.phase_time),
                    Phase::Crossing => across.push(game.world.phase_time),
                    phase => panic!("they march while {phase:?}"),
                }
            }
        }
        for (heard, start, end) in [(on, 0.0, ARRIVING), (across, 1.5, CROSSING)] {
            let (first, last) = (heard[0], heard[heard.len() - 1]);
            assert!(first < start + 0.2 && last > end - 0.8, "{first} to {last}");
            // The first may be the end of a step already begun.
            let gaps: Vec<f32> = heard
                .windows(2)
                .skip(1)
                .map(|two| two[1] - two[0])
                .collect();
            assert!(
                gaps.iter().all(|gap| (0.25..0.35).contains(gap)),
                "{gaps:?}"
            );
        }
    }

    #[test]
    fn soldiers_march_in_step_with_their_eyes_open_and_their_cloaks_moving() {
        let mut game = LegionBridge::new(1, 1, &Atlas::new());
        let mut audio = Audio::silent();
        let (mut steps, mut open) = (0, [0; LEGION]);
        let mut times = [(); LEGION].map(|()| Vec::new());
        while game.world.phase != Phase::Bonus {
            let keys = game.autopilot();
            game.play(&keys, 1, &mut audio);
            let (over, walks) = game.marched();
            if !walks {
                continue;
            }
            steps += 1;
            let mut feet = Vec::new();
            for k in 0..LEGION {
                let pose = game.soldier(k);
                open[k] += usize::from(pose.eyes() > 0.5);
                times[k].push(pose.time);
                let x = LEADER + 78.0 * k as f32 + over;
                feet.push(Gait::new(x, &pose, STRIDE, 13.0).feet);
            }
            for pair in &feet {
                for (foot, first) in pair.iter().zip(&feet[0]) {
                    assert!(foot.distance(*first) < 0.1, "out of step: {feet:?}");
                }
            }
        }
        for k in 0..LEGION {
            assert!(
                open[k] * 10 > steps * 9,
                "soldier {k} has his eyes open for {} of {steps} steps",
                open[k]
            );
            assert!(
                times[k].windows(2).all(|two| two[1] > two[0]),
                "soldier {k}'s cloak hangs still"
            );
        }
    }
}
