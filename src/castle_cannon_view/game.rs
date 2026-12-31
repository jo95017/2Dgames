//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use macroquad::math::{Vec2, vec2};

use super::effects::Effects;
use super::fort::{self, Mood, ogre};
use super::gun::{self, cannon, cart, pumpkin};
use super::palette::{BARK, CREAM, ORANGE, RED, WHITE};
use super::panels::{self, Panels};
use super::{scenery, screens, sound};
use crate::castle_cannon::autopilot::Player;
use crate::castle_cannon::{Aim, BOX_WIDE, Event, Input, NAMES, PUMPKIN, Phase, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

pub struct CastleCannon {
    world: World,
    seed: u64,
    effects: Effects,
    /// Taps and pulls since the last step.
    waiting: Input,
    /// Where the mouse button went down.
    grip: Option<Vec2>,
    pointer: Vec2,
    /// The aim of the shot in the air, and of the last one to land.
    fired: Aim,
    last: Option<Aim>,
    /// Seconds since a box was hit.
    cross: f32,
    time: f32,
}

impl CastleCannon {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn listen(&mut self, keys: &Keys) {
        self.pointer = keys.pointer;
        self.waiting.fire |= keys.confirm;
        if keys.upward != 0.0 {
            self.waiting.raise = keys.upward;
        }
        if keys.across != 0.0 {
            self.waiting.push = keys.across;
        }

        if self.world.phase != Phase::Aiming {
            self.grip = None;
            return;
        }
        if keys.click {
            self.grip = Some(keys.pointer);
        }
        let Some(from) = self.grip else { return };
        let pulled = panels::pulled(from, keys.pointer);
        if pulled.is_some() {
            self.waiting.aim = pulled;
        }
        if !keys.button {
            self.waiting.fire |= pulled.is_some();
            self.grip = None;
        }
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        // A falling castle leaves its boxes to the effects.
        let fort = self.world.fort.clone();
        self.world.step(input, STEP);
        self.time += STEP;
        self.cross += STEP;

        for event in self.world.take_events() {
            self.effects.react(&event, &self.world, &fort);
            sound::react(&event, &self.world, audio);
            match event {
                Event::Fired { .. } => self.fired = self.world.aim,
                Event::BoxHit { .. } => self.cross = 0.0,
                Event::CastleStarted => self.last = None,
                _ => {}
            }
        }
        if self.world.phase == Phase::Landed {
            self.last = Some(self.fired);
        }
        self.effects.step(&self.world, STEP);
    }

    fn mood(&self) -> Mood {
        match self.world.phase {
            Phase::Falling | Phase::Won => Mood::Dismayed,
            Phase::Lost | Phase::Restocking => Mood::Merry,
            _ if self.cross < 1.2 => Mood::Cross,
            _ => Mood::Smug,
        }
    }

    fn castle(&self, ink: &mut Ink) {
        let world = &self.world;
        let right = world.fort.columns.last().map_or(0.0, |c| c.x + BOX_WIDE);
        let at = vec2(right + 40.0, world.fort.base + 3.0);
        ogre(ink, at, 0.92, self.mood(), self.time);

        if matches!(world.phase, Phase::Falling | Phase::Won) {
            return;
        }
        let keep = &world.fort.columns[world.fort.keep];
        fort::flag(
            ink,
            world.flag(),
            world.fort.top(keep),
            world.skill.flag,
            self.time,
        );
        fort::castle(ink, &world.fort);
    }

    /// The path of the last shot, as a line of cut dots.
    fn paths(&self, ink: &mut Ink) {
        for path in &self.world.paths {
            for &at in path.iter().step_by(2) {
                ink.circle(at + vec2(1.5, 2.0), 4.4, fade(BARK, 0.3));
                ink.circle(at, 4.0, fade(ORANGE, 0.9));
            }
            if let Some(&end) = path.last() {
                for turn in [0.8_f32, 2.4] {
                    let arm = Vec2::from_angle(turn) * 9.0;
                    ink.line(end - arm, end + arm, 5.0, RED);
                }
            }
        }
    }

    fn pumpkins(&self, ink: &mut Ink) {
        for ball in &self.world.flying {
            for &at in ball.path.iter().step_by(2) {
                ink.circle(at, 3.0, fade(WHITE, 0.75));
            }
            pumpkin(ink, ball.at, PUMPKIN + 3.0, ball.age * 7.0, ball.kind);
        }
    }

    fn cart(&self, ink: &mut Ink) {
        let world = &self.world;
        // A fresh cart rolls in from the left.
        let away = if world.phase == Phase::Restocking {
            (1.0 - world.phase_time / 1.4).max(0.0) * 150.0
        } else {
            0.0
        };
        let at = vec2(38.0 - away, world.ground(38.0) + 2.0);
        cart(ink, at, 0.72, &world.waiting, -away / 9.0);
    }
}

impl Act for CastleCannon {
    const FOLDER: &'static str = "castle-cannon";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("UP, DOWN", "ANGLE"),
        ("LEFT, RIGHT", "POWER"),
        ("SPACE", "FIRE"),
        ("MOUSE", "PULL, LET GO"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: BARK,
        paper: CREAM,
        shade: hex(0xe8d3ac),
        accent: ORANGE,
        lit: hex(0xffb300),
        bright: WHITE,
    };
    const MOUSE: bool = true;

    type Props = ();

    fn props(_testing: bool) {}

    fn new(level: u8, seed: u64, (): &()) -> Self {
        let world = World::new(level, seed);
        Self {
            fired: world.aim,
            world,
            seed,
            effects: Effects::default(),
            waiting: Input::default(),
            grip: None,
            pointer: Vec2::ZERO,
            last: None,
            cross: f32::INFINITY,
            time: 0.0,
        }
    }

    /// The button may be let go during the pause, which must not fire.
    fn paused(&mut self) {
        self.grip = None;
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            let tapped = std::mem::take(&mut self.waiting);
            // A held key goes on; a tap that is already over counts for one step.
            let held = |held: f32, tapped: f32| if held == 0.0 { tapped } else { held };
            let input = Input {
                raise: held(keys.upward, tapped.raise),
                push: held(keys.across, tapped.push),
                ..tapped
            };
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = Player::steady(self.world.skill.level, self.seed).decide(&self.world);
        Keys {
            upward: input.raise,
            across: input.push,
            confirm: input.fire,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Plays for a while, then fires into the sky.
        if self.world.castle < 4 {
            return self.autopilot();
        }
        Keys {
            upward: 1.0,
            across: -1.0,
            confirm: self.world.aim.power < 30.0,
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
        let size = self.effects.shake * self.effects.shake * 6.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, (): &(), time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        let world = &self.world;
        scenery::distance(ink, world.castle, world.wind, self.time);
        self.castle(ink);
        if let Some(wall) = &world.wall {
            scenery::wall(ink, wall, &world.land);
        }
        scenery::ground(ink, world.castle, &world.land, self.time);
        self.effects.draw_low(ink);
        self.cart(ink);
        self.paths(ink);

        if world.phase == Phase::Aiming {
            for (k, at) in world.preview().into_iter().enumerate() {
                ink.circle(at, 5.4 - 0.2 * k as f32, fade(BARK, 0.35));
                ink.circle(at, 4.2 - 0.2 * k as f32, WHITE);
            }
        }
        self.pumpkins(ink);
        cannon(ink, world.hinge(), world.aim.angle, self.effects.kick, 1.0);
        if world.phase == Phase::Aiming
            && let Some(&next) = world.waiting.first()
        {
            // What is loaded peeps out of the barrel.
            let turn = Vec2::from_angle(-world.aim.angle.to_radians());
            let at = world.hinge() + turn * 58.0;
            ink.circle(at, 11.0, gun::colour(next));
        }
        self.effects.draw(ink);
        if let Some(from) = self.grip {
            ink.line(from, self.pointer, 4.0, fade(WHITE, 0.7));
            ink.circle(from, 8.0, fade(WHITE, 0.8));
            ink.circle(self.pointer, 6.0, ORANGE);
        }
        self.effects.draw_prize(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        for ball in self.world.flying.iter().filter(|ball| ball.at.y < 0.0) {
            panels::overhead(ink, ball.at.x);
        }
        Panels {
            letters,
            world: &self.world,
            last: self.last,
            time: self.time,
        }
        .draw(ink);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, (): &(), age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, (): &()) {
        screens::icon(ink);
    }
}
