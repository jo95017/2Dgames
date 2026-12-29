//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use macroquad::math::{Vec2, vec2};

use super::bricks::{self, Light};
use super::effects::Effects;
use super::gifts::Pictures;
use super::palette::{self, PALE, Palette};
use super::panels::Panels;
use super::sound::Ringing;
use super::{backdrop, court, screens};
use crate::brick_bounce::autopilot::Player;
use crate::brick_bounce::{BAT_Y, Event, Input, Kind, LEFT, NAMES, Phase, RIGHT, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// How far the mouse must go before the bat answers it, so that a resting mouse that
/// trembles leaves the bat to the keys.
const STIR: f32 = 1.5;

/// Seconds a run stays on show after the ball meets the bat.
const LINGER: f32 = 0.9;

pub struct BrickBounce {
    world: World,
    seed: u64,
    effects: Effects,
    ringing: Ringing,
    /// Taps and mouse moves since the last step.
    waiting: Input,
    /// Where the mouse last stirred the bat. None until it has been seen once.
    mouse: Option<Vec2>,
    /// Steps for which the action holds still after a burst.
    held: u32,
    fresh: bool,
    run: u32,
    run_glow: f32,
    /// Seconds since the run ended.
    run_over: f32,
    time: f32,
}

impl BrickBounce {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn palette(&self) -> &'static Palette {
        palette::of_wall(self.world.wall)
    }

    fn listen(&mut self, keys: &Keys) {
        self.waiting.launch |= keys.confirm || keys.click;
        if keys.across != 0.0 {
            self.waiting.steer = keys.across;
        }
        match self.mouse {
            Some(last) if last.distance(keys.pointer) > STIR => {
                self.waiting.pointer = Some(keys.pointer.x);
                self.mouse = Some(keys.pointer);
            }
            Some(_) => {}
            None => self.mouse = Some(keys.pointer),
        }
    }

    /// The mouse at `x`, and always a little up or down from where it was, so that the
    /// bat answers it.
    fn stirred(&self, x: f32) -> Vec2 {
        let high = self.mouse.is_some_and(|last| last.y > 300.0);
        vec2(x, if high { 290.0 } else { 310.0 })
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.world.step(input, STEP);
        self.time += STEP;
        self.run_glow = (self.run_glow - 4.0 * STEP).max(0.0);
        self.ringing.step();

        for event in self.world.take_events() {
            // A new wall has already been built, but these belong to it.
            let palette = self.palette();
            self.effects.react(&event, &self.world, palette);
            self.ringing.react(&event, audio);
            match event {
                Event::WallStarted => self.fresh = true,
                Event::Launched { .. } => self.fresh = false,
                Event::Burst { .. } => self.held = 2,
                Event::Unlocked { .. } => self.held = 4,
                _ => {}
            }
        }
        self.effects.step(&self.world, STEP);
        self.follow_run();
    }

    fn follow_run(&mut self) {
        if self.world.run > 0 {
            if self.world.run != self.run {
                self.run_glow = 1.0;
            }
            self.run = self.world.run;
            self.run_over = 0.0;
        } else {
            self.run_over += STEP;
            if self.run_over > LINGER {
                self.run = 0;
            }
        }
    }

    /// How far the vault has opened, once its heart is free: 1 as the heart breaks, and
    /// soon 2.
    fn vault_opening(&self) -> Option<f32> {
        if self.world.phase == Phase::Won {
            let t = (self.world.phase_time / 1.8).min(1.0);
            return Some(1.0 + t * t * (3.0 - 2.0 * t));
        }
        let mut bricks = self.world.bricks.iter();
        let heart = bricks.find(|brick| brick.kind == Kind::Core && brick.lock == 0)?;
        Some(1.0 - f32::from(heart.hits) / f32::from(heart.full.max(1)))
    }

    /// How a brick arrives: the wall lights up from its middle.
    fn arrival(&self, at: Vec2) -> f32 {
        if !self.fresh || self.world.phase != Phase::Serve {
            return 1.0;
        }
        let delay = at.distance(vec2(640.0, 250.0)) / 900.0;
        let t = ((self.world.phase_time - delay) * 4.0).clamp(0.0, 1.0);
        // A little too big, and back.
        t * (1.0 + 0.5 * (1.0 - t))
    }
}

impl Act for BrickBounce {
    const FOLDER: &'static str = "brick-bounce";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("MOUSE", "MOVE THE BAT"),
        ("LEFT, RIGHT", "MOVE THE BAT"),
        ("SPACE", "LAUNCH"),
        ("CLICK", "LAUNCH"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PALE,
        paper: hex(0x3b2c80),
        shade: hex(0x54429e),
        accent: hex(0xff3d86),
        lit: hex(0xffb300),
        bright: hex(0xffffff),
    };
    const MOUSE: bool = true;

    type Props = Pictures;

    fn props(_testing: bool) -> Pictures {
        Pictures::new()
    }

    fn new(level: u8, seed: u64, _props: &Pictures) -> Self {
        Self {
            world: World::new(level, seed),
            seed,
            effects: Effects::new(),
            ringing: Ringing::default(),
            waiting: Input::default(),
            mouse: None,
            held: 0,
            fresh: true,
            run: 0,
            run_glow: 0.0,
            run_over: 0.0,
            time: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        self.listen(keys);
        for _ in 0..steps {
            if self.held > 0 {
                self.held -= 1;
                continue;
            }
            let tapped = std::mem::take(&mut self.waiting);
            let input = Input {
                // A held key goes on; a tap that is already over counts for one step.
                steer: if keys.across == 0.0 {
                    tapped.steer
                } else {
                    keys.across
                },
                ..tapped
            };
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = Player::steady(self.world.skill.level, self.seed).decide(&self.world);
        Keys {
            pointer: self.stirred(input.pointer.unwrap_or(self.world.bat.x)),
            confirm: input.launch,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Plays for a while, then keeps away from the ball.
        if self.world.wall < 4 {
            return self.autopilot();
        }
        let ball = self.world.balls.first().map_or(LEFT, |ball| ball.at.x);
        Keys {
            pointer: self.stirred(if ball > 640.0 { LEFT } else { RIGHT }),
            confirm: true,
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
        let size = self.effects.shake * self.effects.shake * 4.0;
        vec2(noise(1, self.time * 27.0), noise(2, self.time * 27.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, _props: &Pictures, time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Pictures) {
        let world = &self.world;
        let palette = self.palette();
        backdrop::draw(ink, world.wall, palette, self.time);
        court::edge(ink, palette);
        court::net(ink, world.net, self.effects.net_struck, self.time);

        if let Some(open) = self.vault_opening() {
            screens::opening(ink, open, self.time);
        }

        let few = world.is_ending() && world.phase == Phase::Play;
        for brick in &world.bricks {
            let light = Light {
                grown: self.arrival(brick.at),
                flash: self.effects.flash(brick.id),
                beacon: f32::from(u8::from(few && brick.is_open())),
                time: self.time,
            };
            bricks::draw(ink, brick, palette, &light);
        }

        for gift in &world.gifts {
            let sway = vec2(3.0 * (gift.age * 5.0).sin(), 0.0);
            let colour = palette::of_gift(gift.kind);
            ink.circle(gift.at + sway, 32.0, fade(colour, 0.22));
            props.medal(ink, gift.kind, gift.at + sway, (gift.age * 6.0).min(1.0));
        }
        let pose = court::Pose {
            struck: self.effects.struck,
            off: self.effects.struck_off,
            magnet: world.magnet > 0,
            rush: world.rush > 0.0,
        };
        court::bat(ink, world.bat.x, world.bat.half, BAT_Y, palette, pose);
        for (ball, tail) in world.balls.iter().zip(&self.effects.tails) {
            let colour = if world.rush > 0.0 {
                palette::of_gift(crate::brick_bounce::GiftKind::Rush)
            } else {
                palette.neon
            };
            court::ball(ink, ball.at, &tail.places, tail.squash, tail.normal, colour);
        }
        self.effects.draw(ink, letters);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Pictures) {
        Panels {
            letters,
            pictures: props,
            palette: self.palette(),
            world: &self.world,
            run: self.run,
            run_glow: self.run_glow,
            fresh: self.fresh,
            time: self.time,
        }
        .draw(ink);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, _props: &Pictures, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _props: &Pictures) {
        screens::icon(ink);
    }
}
