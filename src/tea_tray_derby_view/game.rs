//! The running game: from keys to the rules, and from the rules to pictures and sound.

use macroquad::math::{Vec2, vec2};

use super::captions::Captions;
use super::crowd::fan;
use super::effects::Effects;
use super::fair::{self, Fair, Kind as SightKind, Sight};
use super::goose::walker;
use super::kitten::YOU;
use super::palette::{GOLD, Mountain, NIGHT, PAPER, RUBY, WHITE, mountain, pen};
use super::riders::{Riders, sled};
use super::things::{self, Flags};
use super::view::{ACROSS, View};
use super::{panel, piste, props, screens, sound};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::{hash, noise};
use crate::shared::screens::Theme;
use crate::shared::stage::{STEP, WIDTH};
use crate::tea_tray_derby::autopilot::Player;
use crate::tea_tray_derby::{Event, Input, Kind, NAMES, Phase, RIVALS, World};

/// The run that is held at night, by lantern light.
const LANTERNS: usize = 4;

pub struct TeaTrayDerby {
    world: World,
    /// Somebody who knows the way, kept in step with the game for tests and captures.
    guide: Player,
    fair: Fair,
    riders: Riders,
    effects: Effects,
    captions: Captions,
    /// When each two trays last touched, the player's being the last.
    touched: [[f32; RIVALS + 1]; RIVALS],
    time: f32,
}

/// Seconds that two trays must be apart before they can be said to touch again.
const APART: f32 = 0.5;

/// Anything that stands up, and hides what is further up the mountain.
enum Standing<'a> {
    Sight(&'a Sight),
    Thing(usize),
    Flag { x: f32, side: f32, state: Flags },
    Rider(usize),
    Arch,
}

impl TeaTrayDerby {
    /// A game that begins at a later run, for tests and pictures.
    pub fn at_run(level: u8, seed: u64, number: usize) -> Self {
        let world = World::at_run(level, seed, number);
        Self {
            guide: Player::steady(level, seed),
            fair: Fair::new(&world.course, world.number),
            riders: Riders::default(),
            effects: Effects::default(),
            captions: Captions::default(),
            touched: [[f32::MIN; RIVALS + 1]; RIVALS],
            time: 0.0,
            world,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        self.guide.decide(&self.world);
        self.world.step(input, STEP);
        self.time += STEP;
        let view = View::new(&self.world.course, self.world.player.along);
        let there = view.at(self.world.player.x, 0.0).x;
        let clear = if there < WIDTH / 2.0 { 1.0 } else { -1.0 };
        for event in self.world.take_events() {
            // The rules speak of a touch at every step of it.
            if let Event::Bumped { who, with, .. } = event {
                let last = &mut self.touched[with][who.unwrap_or(YOU)];
                let lately = self.time - *last < APART;
                *last = self.time;
                if lately {
                    continue;
                }
            }
            if event == Event::RunStarted {
                self.fair = Fair::new(&self.world.course, self.world.number);
            }
            let mountain = mountain(self.world.number);
            self.effects.react(&event, &self.world, mountain);
            self.riders.react(&event);
            sound::react(&event, &self.world, audio);
            if self.captions.react(&event, &self.world, clear) {
                sound::gabble(audio, hash(5, (self.time * 60.0) as i64));
            }
        }
        sound::steady(&self.world, audio, STEP);
        self.effects.spray(&self.world, input.upward < 0.0);
        self.effects.step(STEP);
        self.riders.step(&self.world, STEP);
        self.captions.step(&self.world, clear, STEP);
    }

    fn flags(&self, gate: usize) -> Flags {
        match self.world.passed.get(gate) {
            Some(Some(true)) => Flags::Through,
            Some(Some(false)) => Flags::Missed,
            _ => Flags::Waiting,
        }
    }

    /// What lies flat on the snow.
    fn ground(&self, ink: &mut Ink, view: &View, mountain: &Mountain, sights: &[Sight]) {
        let course = &self.world.course;
        let (top, bottom) = view.stretch();
        let seen = |along: f32, size: f32| along + size > top && along - size < bottom;
        piste::draw(ink, view, course, mountain);
        if self.world.number == LANTERNS {
            for sight in sights
                .iter()
                .filter(|sight| matches!(sight.kind, SightKind::Prop(_)))
            {
                piste::pool(ink, view.at(sight.x, sight.along), 132.0);
            }
        }
        if seen(course.length, 50.0) {
            things::finish_line(ink, view, course);
        }
        for (k, gate) in course.gates.iter().enumerate() {
            if seen(gate.along, 20.0) {
                things::threshold(ink, view, gate, self.flags(k));
            }
        }
        piste::heaps(ink, view, course, mountain);
        self.riders.grooves(ink, view, mountain);
        for ramp in &course.ramps {
            if seen(ramp.along, 90.0) {
                things::ramp(ink, view, ramp);
            }
        }
    }

    /// Everything that stands in the picture, from the furthest up to the nearest.
    fn standing<'a>(&self, view: &View, sights: &'a [Sight]) -> Vec<(f32, Standing<'a>)> {
        let world = &self.world;
        let (top, bottom) = view.stretch();
        let mut all: Vec<(f32, Standing)> = sights
            .iter()
            .filter(|sight| {
                let size = match sight.kind {
                    SightKind::Prop(_) => props::TALL,
                    _ => 60.0,
                };
                view.shows(sight.x, sight.along, size)
            })
            .map(|sight| (sight.along, Standing::Sight(sight)))
            .collect();
        for (k, thing) in world.course.things.iter().enumerate() {
            if view.shows(thing.at(world.run_time), thing.along, 90.0) {
                all.push((thing.along, Standing::Thing(k)));
            }
        }
        for (k, gate) in world.course.gates.iter().enumerate() {
            if (top - 20.0..bottom + 110.0).contains(&gate.along) {
                for side in [-1.0, 1.0] {
                    let (x, state) = (gate.x + side * gate.half, self.flags(k));
                    all.push((gate.along, Standing::Flag { x, side, state }));
                }
            }
        }
        for who in 0..=RIVALS {
            let sled = sled(world, who);
            if view.shows(sled.x, sled.along, 190.0) {
                all.push((sled.along, Standing::Rider(who)));
            }
        }
        if (top..bottom + 240.0).contains(&world.course.length) {
            all.push((world.course.length, Standing::Arch));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all
    }

    fn sight(&self, ink: &mut Ink, view: &View, mountain: &Mountain, sight: &Sight) {
        let at = view.at(sight.x, sight.along);
        match sight.kind {
            SightKind::Prop(prop) => {
                let time = self.time + sight.along * 0.01;
                props::draw(
                    &mut pen(ink, mountain.light, at, 1.0),
                    self.world.number,
                    prop,
                    time,
                );
            }
            SightKind::Fan { kind, which } => {
                let apart = (sight.along - self.world.player.along).abs();
                let keen = match self.world.phase {
                    Phase::Home | Phase::Won => 1.0,
                    Phase::Racing => (1.0 - apart / 260.0).clamp(0.12, 1.0),
                    _ => 0.3,
                };
                fan(
                    &mut pen(ink, mountain.light, at, 0.96),
                    kind,
                    which,
                    keen,
                    self.time,
                );
                let snow = at + vec2(0.0, 1.0);
                ink.hard = true;
                ink.ellipse(snow, vec2(21.0, 9.0), mountain.heap[1]);
                ink.hard = false;
                ink.ellipse(snow - vec2(2.0, 1.5), vec2(19.0, 8.0), mountain.heap[0]);
            }
            SightKind::Pole { side, which } => {
                const TALL: f32 = 48.0;
                let (x, along) = fair::pole(&self.world.course, side, which + 1);
                let (top, next) = (at - vec2(0.0, TALL), view.at(x, along) - vec2(0.0, TALL));
                things::bunting(ink, top, next, 11.0, &mountain.bunting, which);
                ink.line(at, top, 6.0, NIGHT);
                ink.line(at, top, 3.4, PAPER);
                ink.circle(top, 4.0, GOLD);
            }
        }
    }

    fn thing(&self, ink: &mut Ink, view: &View, mountain: &Mountain, which: usize) {
        let thing = &self.world.course.things[which];
        let now = self.world.run_time;
        let at = view.at(thing.at(now), thing.along);
        let knock = self.effects.knock(which);
        things::shadow(ink, mountain, at, View::flat(thing.kind.radius()), 0.42);
        let mut pen = pen(ink, mountain.light, at, ACROSS);
        match thing.kind {
            Kind::Tree => things::tree(&mut pen, self.world.number, knock, self.time),
            Kind::Rock => things::rock(&mut pen, knock, self.time),
            Kind::Goose => {
                pen.place.scale.x *= thing.facing(now);
                walker(&mut pen, (thing.at(now) - thing.x) / 9.0, knock);
            }
        }
    }
}

impl Act for TeaTrayDerby {
    const FOLDER: &'static str = "tea-tray-derby";
    const START: &'static str = "RACE";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("LEFT, RIGHT", "STEER"),
        ("UP", "FASTER"),
        ("DOWN", "BRAKE"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: PAPER,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: RUBY,
        lit: GOLD,
        bright: WHITE,
    };

    type Props = ();

    fn props(_testing: bool) {}

    fn new(level: u8, seed: u64, (): &()) -> Self {
        Self::at_run(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        let input = Input {
            across: keys.across,
            upward: keys.upward,
        };
        for _ in 0..steps {
            self.step(&input, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let input = self.guide.clone().decide(&self.world);
        Keys {
            across: input.across,
            upward: input.upward,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Off into the deep snow, and no way out of it.
        Keys {
            across: 1.0,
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
        let size = self.effects.shake * self.effects.shake * 9.0;
        vec2(noise(1, self.time * 14.0), noise(2, self.time * 14.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, (): &(), time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        let world = &self.world;
        let mountain = mountain(world.number);
        let view = View::new(&world.course, world.player.along);
        let (top, bottom) = view.stretch();
        let sights = self.fair.between(top - 20.0, bottom + 300.0);
        self.ground(ink, &view, mountain, sights);
        self.effects.draw_snow(ink, &view, mountain);
        for (along, standing) in self.standing(&view, sights) {
            match standing {
                Standing::Sight(sight) => self.sight(ink, &view, mountain, sight),
                Standing::Thing(which) => self.thing(ink, &view, mountain, which),
                Standing::Flag { x, side, state } => {
                    let mut pen = pen(ink, mountain.light, view.at(x, along), ACROSS);
                    things::flag(&mut pen, side, state, self.time);
                }
                Standing::Rider(who) => self
                    .riders
                    .draw(ink, &view, world, who, mountain, self.time),
                Standing::Arch => {
                    things::finish_arch(ink, letters, &view, &world.course, self.time)
                }
            }
        }
        self.effects.draw(ink, letters, &view, mountain);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        let world = &self.world;
        panel::gauges(ink, letters, world);
        panel::remark(ink, letters, &self.captions, world.number, self.time);
        panel::poster(ink, letters, world);
        panel::results(ink, letters, world, self.time);
        panel::curtains(ink, panel::shut(world));
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, (): &(), age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _: &Lettering, (): &()) {
        screens::icon(ink);
    }

    const SHEET: Option<&'static str> = Some("cast");

    fn draw_sheet(ink: &mut Ink, _: &Lettering, (): &(), time: f32) {
        panel::cast(ink, time);
    }
}
