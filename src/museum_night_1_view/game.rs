//! The running game: from keys to the rules, and from the rules to pictures and sound.

use std::cell::RefCell;

use macroquad::math::{Vec2, vec2};

use super::cabinet::Exhibit;
use super::effects::Effects;
use super::guard::{Doing, Guard, beam};
use super::kit::{CREAM, DARK, GOLD, SCARLET};
use super::sleepers::{HOT, Sleeper, goose};
use super::{gauges, halls, page, scenery, screens, sheet, sound};
use crate::museum_night::autopilot::Player;
use crate::museum_night::{
    Bumper, Event, Footing, HALLS, HONKING, Input, NAMES, PARTS, Phase, WIDTH, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::options::RENDER_SCALE;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// Units of the picture for each unit of a figure, in play.
const GUARD: f32 = 0.48;
/// How far the top of the cap is over the feet, stretched by a jump.
const CAP: f32 = 56.0;
const ARMOUR: f32 = 0.47;
const GOOSE: f32 = 0.5;
/// How thick the dark edge of a figure is.
const EDGE: f32 = 1.5;

/// How far a turn of the legs, or of the hands on a ladder, takes the guard.
const STRIDE: f32 = 62.0;
const RUNGS: f32 = 44.0;
const PLOD: f32 = 40.0;

/// Seconds for a landing to spring back, and for a bone to fly up to the gauges.
const SPRING: f32 = 0.2;
const FLY: f32 = 0.62;

/// Everything that is printed once.
pub struct Props {
    /// Each hall twice: with ladders in its shafts, and with lifts.
    halls: Vec<[Print; 2]>,
    exhibits: Vec<Exhibit>,
    stage: Print,
    stages: screens::Stages,
}

/// A bone on its way from the hall to the gauges.
struct Loose {
    which: usize,
    from: Vec2,
    age: f32,
}

pub struct MuseumNight {
    world: World,
    /// Finds its way for the captures and tests. It maps each hall first, which takes a while,
    /// so nothing else may ask it.
    pilot: RefCell<Player>,
    /// Whether jump or Enter was tapped in a frame that ran no steps.
    tapped: bool,
    effects: Effects,
    loose: Vec<Loose>,
    time: f32,
    count: u32,
    stride: f32,
    /// Seconds since the feet came down, and how hard they did.
    since_landing: f32,
    landing: f32,
    /// Seconds without a key, which makes the guard fidget.
    idle: f32,
    bumped_by: Bumper,
    bumps: usize,
    /// How far under a bump there is something to lie on.
    drop: f32,
    clicked: usize,
}

impl MuseumNight {
    /// Any game at all, for tests and pictures.
    pub fn going_on(world: World, seed: u64) -> Self {
        Self {
            world,
            pilot: RefCell::new(Player::steady(seed)),
            tapped: false,
            effects: Effects::default(),
            loose: Vec::new(),
            time: 0.0,
            count: 0,
            stride: 0.0,
            since_landing: 9.0,
            landing: 0.0,
            idle: 0.0,
            bumped_by: Bumper::Armour,
            bumps: 0,
            drop: 0.0,
            clicked: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let before = self.world.keeper.at;
        let snored: Vec<bool> = self
            .world
            .armours
            .iter()
            .map(|it| it.snoring > 0.0)
            .collect();
        self.world.step(input, STEP);
        self.time += STEP;
        self.since_landing += STEP;
        self.idle = if *input == Input::default() {
            self.idle + STEP
        } else {
            0.0
        };

        for event in self.world.take_events() {
            self.count += 1;
            sound::react(&event, &self.world, self.count, audio);
            self.show(&event);
        }
        for (which, armour) in self.world.armours.iter().enumerate() {
            if armour.snoring > 0.0 && snored.get(which) == Some(&false) {
                sound::snore(armour.at, which, audio);
            }
        }
        if self.world.phase == Phase::Playing {
            self.stride_on(before, audio);
        }
        if self.world.phase == Phase::Showing {
            self.click(audio);
        }
        for bone in &mut self.loose {
            bone.age += STEP;
        }
        self.loose.retain(|bone| bone.age < FLY);
        self.effects.step(STEP);
    }

    fn show(&mut self, event: &Event) {
        let effects = &mut self.effects;
        match *event {
            Event::HallBegan => {
                effects.clear();
                self.loose.clear();
                self.clicked = 0;
            }
            Event::Jumped { at } => effects.dust(at, 0.1),
            Event::Landed { at, drop } => {
                self.landing = (drop / 170.0).clamp(0.25, 1.0);
                self.since_landing = 0.0;
                effects.dust(at, self.landing);
            }
            Event::Bone { which, at, points } => {
                effects.bone(at, points);
                self.loose.push(Loose {
                    which,
                    from: at,
                    age: 0.0,
                });
            }
            Event::Bumped { at, by } => {
                effects.bumped(at, by, self.bumps);
                self.bumped_by = by;
                self.bumps += 1;
                let floors = &self.world.layout().floors;
                let under = floors
                    .iter()
                    .filter(|it| {
                        (it.left - 8.0..it.right + 8.0).contains(&at.x) && it.y >= at.y - 1.0
                    })
                    .map(|it| it.y - at.y)
                    .fold(f32::INFINITY, f32::min);
                self.drop = if under.is_finite() {
                    under.max(0.0)
                } else {
                    0.0
                };
            }
            Event::Back { at } => effects.back(at),
            Event::GooseCame { at } => {
                let x = if at.x < 0.0 { 120.0 } else { WIDTH - 120.0 };
                effects.say("HONK!".into(), vec2(x, at.y - 56.0), 32.0, HONKING, HOT);
            }
            Event::Hurry => {
                effects.say(
                    "TEN SECONDS!".into(),
                    vec2(640.0, 150.0),
                    34.0,
                    1.6,
                    SCARLET,
                );
            }
            Event::HallCleared { points } => {
                self.clicked = 0;
                self.loose.clear();
                effects.clear();
                effects.say(format!("+{points}"), vec2(640.0, 330.0), 40.0, 0.3, GOLD);
            }
            Event::GooseLeft | Event::LiftStopped { .. } | Event::Won | Event::Over => {}
        }
    }

    /// Moves the legs as far as the guard went, and hears them.
    fn stride_on(&mut self, before: Vec2, audio: &mut Audio) {
        let keeper = &self.world.keeper;
        let moved = (keeper.at - before).abs();
        let (went, climbing) = match keeper.footing {
            Footing::Floor => (moved.x / STRIDE, false),
            Footing::Ladder => (moved.y / RUNGS, true),
            Footing::Air => return,
        };
        // Coming back to the door is not a step.
        if went > 0.5 {
            return;
        }
        let was = (self.stride * 2.0) as u32;
        self.stride += went;
        let now = (self.stride * 2.0) as u32;
        if now != was {
            sound::step(keeper.at, climbing, now, audio);
            if !climbing {
                self.effects.dust(keeper.at, 0.0);
            }
        }
    }

    /// The parts of the skeleton click in, one after another, while its page is open.
    fn click(&mut self, audio: &mut Audio) {
        let age = self.world.phase_time;
        while self.clicked < PARTS.len() && age >= page::clicks_at(self.clicked) {
            sound::click(self.clicked, audio);
            self.effects.shake = self.effects.shake.max(0.3);
            self.clicked += 1;
        }
        if self.clicked == PARTS.len() && age >= page::whole_at() {
            sound::whole(audio);
            self.effects.whole();
            self.clicked += 1;
        }
    }

    fn doing(&self) -> Doing {
        let (world, keeper) = (&self.world, &self.world.keeper);
        let age = world.phase_time;
        match world.phase {
            Phase::Bumped | Phase::Over => match self.bumped_by {
                Bumper::Armour => Doing::Bonked(age),
                Bumper::Goose => Doing::Spun(age),
                Bumper::Fall => Doing::Flat(age),
                Bumper::Clock => Doing::Asleep,
            },
            Phase::Arriving => Doing::Salute,
            Phase::Won => Doing::Cheer,
            _ => match keeper.footing {
                Footing::Ladder => Doing::Climb,
                Footing::Air if keeper.velocity.y > 330.0 => Doing::Fall,
                Footing::Air => Doing::Jump,
                Footing::Floor if keeper.velocity.x.abs() > 12.0 => Doing::Walk,
                // Nothing to report.
                Footing::Floor if self.idle % 7.0 > 5.8 => Doing::Salute,
                Footing::Floor => Doing::Stand,
            },
        }
    }

    fn draw_guard(&self, ink: &mut Ink) {
        let (world, keeper) = (&self.world, &self.world.keeper);
        let mut guard = Guard::new(self.doing(), self.time);
        guard.stride = self.stride;
        let mut at = keeper.at;
        if matches!(world.phase, Phase::Bumped | Phase::Over) {
            // Down to whatever is underneath.
            at.y += (0.5 * 1_500.0 * world.phase_time.powi(2)).min(self.drop);
        }
        let spring = 1.0 - (self.since_landing / SPRING).min(1.0);
        guard.squash = match guard.doing {
            Doing::Jump | Doing::Fall => -0.35 * (keeper.velocity.y.abs() / 550.0).min(1.0),
            _ => self.landing * spring,
        };
        if guard.doing == Doing::Stand && self.idle > 1.5 {
            // Did something move over there?
            let slow = (self.idle * 0.9).sin();
            guard.look = vec2(if slow > 0.0 { 1.0 } else { -1.0 }, 0.5 * slow);
        }
        let facing = if keeper.is_climbing() {
            1.0
        } else {
            keeper.facing
        };

        if world.phase == Phase::Playing && !keeper.is_climbing() && guard.doing != Doing::Salute {
            let (x, y) = guard.torch_at();
            let from = at + vec2(x * facing, -y) * GUARD;
            let dip = if guard.doing == Doing::Fall {
                0.5
            } else {
                0.05
            };
            let way = vec2(facing, dip + 0.03 * (self.time * 5.0).sin()).normalize();
            beam(ink, from, way, 165.0);
        }
        if keeper.safe > 0.0 && world.phase == Phase::Playing {
            // Nothing can bump the guard yet: a ring that shrinks says for how long.
            let left = (keeper.safe / 2.6).min(1.0);
            let middle = at - vec2(0.0, 26.0);
            ink.circle(middle, 38.0, fade(CREAM, 0.10));
            let turn = |k: usize| {
                Vec2::from_angle(
                    -std::f32::consts::FRAC_PI_2 + k as f32 / 40.0 * std::f32::consts::TAU,
                )
            };
            let arc: Vec<Vec2> = (0..=(40.0 * left) as usize)
                .map(|k| middle + turn(k) * 38.0)
                .collect();
            if arc.len() > 1 {
                ink.stroke(&arc, 3.0, fade(GOLD, 0.9), false);
            }
        }
        guard.draw(ink, at, vec2(GUARD * facing, GUARD), EDGE);
    }

    /// Whether a jump from the highest floor takes the cap in front of the gauges.
    fn over_the_strip(&self) -> bool {
        self.world.phase == Phase::Playing && self.world.keeper.at.y < gauges::STRIP + CAP
    }

    fn draw_goose(&self, ink: &mut Ink) {
        let Some(it) = &self.world.goose else {
            return;
        };
        if it.honking > 0.0 {
            // Where it will go, before it goes.
            let blink = 0.16 + 0.1 * (self.time * 14.0).sin();
            ink.rect(-24.0, it.at.y - 32.0, WIDTH + 48.0, 32.0, fade(HOT, blink));
            ink.hard = true;
            for k in 0..9 {
                let x = (k as f32 * 150.0 + self.time * 260.0) % (WIDTH + 70.0) - 35.0;
                let x = if it.way > 0.0 { x } else { WIDTH - x };
                let at = vec2(x, it.at.y - 16.0);
                let tip = vec2(16.0 * it.way, 0.0);
                ink.convex(
                    &[
                        at - vec2(0.0, 11.0),
                        at + tip,
                        at + vec2(0.0, 11.0),
                        at + tip * 0.35,
                    ],
                    fade(HOT, 0.75),
                );
            }
            ink.hard = false;
        }
        // It puts its head in first, to have a good honk.
        let peek = (it.honking / HONKING * std::f32::consts::PI).sin().max(0.0) * 34.0 * it.way;
        let honks = if it.honking > 0.0 {
            (self.time * 16.0).sin().abs()
        } else {
            0.25
        };
        goose(
            ink,
            it.at + vec2(peek, 0.0),
            vec2(GOOSE * it.way, GOOSE),
            self.time,
            honks,
            EDGE,
        );
    }

    /// How far the curtains are shut.
    fn shut(&self) -> f32 {
        let age = self.world.phase_time;
        match self.world.phase {
            Phase::Showing if age < page::CURTAIN => age / page::CURTAIN,
            Phase::Showing => 2.0 - age / page::CURTAIN,
            Phase::Arriving => 1.0 - age / (page::CURTAIN * 2.0),
            _ => 0.0,
        }
    }

    /// Whether the page of the finished dinosaur is what is behind the curtains.
    fn on_page(&self) -> bool {
        self.world.phase == Phase::Showing && self.world.phase_time >= page::CURTAIN
    }
}

impl Act for MuseumNight {
    const FOLDER: &'static str = "museum-night-1";
    const START: &'static str = "GO ON DUTY";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("LEFT RIGHT", "WALK"),
        ("UP DOWN", "CLIMB"),
        ("SPACE", "JUMP"),
        ("P", "PAUSE"),
        ("W A S D", "WALK TOO"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
        ("ESC", "LEAVE"),
    ];
    const THEME: Theme = Theme {
        ink: CREAM,
        paper: hex(0x1a1450),
        shade: hex(0xc8bcd0),
        accent: SCARLET,
        lit: GOLD,
        bright: CREAM,
    };
    const NOBODY: &'static str = "NO GUARD YET";

    type Props = Props;

    fn props(_testing: bool) -> Props {
        let halls = (1..=HALLS).map(|hall| {
            [1, 5].map(|level| {
                let world = World::at_hall(level, 1, hall);
                halls::print(RENDER_SCALE, hall, world.layout())
            })
        });
        Props {
            halls: halls.collect(),
            exhibits: Exhibit::all(RENDER_SCALE),
            stage: page::stage(RENDER_SCALE),
            stages: screens::Stages::new(RENDER_SCALE),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::going_on(World::new(level, seed), seed)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        // Enter goes on from a dinosaur, and does nothing else.
        let enter = keys.enter && self.world.phase == Phase::Showing;
        let mut input = Input {
            across: keys.across,
            climb: keys.upward,
            jump: keys.fire || enter || self.tapped,
        };
        self.tapped = steps == 0 && input.jump;
        for _ in 0..steps {
            self.step(&input, audio);
            input.jump = keys.fire;
        }
    }

    fn autopilot(&self) -> Keys {
        let planned = self.pilot.borrow_mut().decide(&self.world);
        Keys {
            across: planned.across,
            upward: planned.climb,
            fire: planned.jump,
            ..Keys::default()
        }
    }

    /// Up the first ladder, if there is no armour down here, and straight into the first suit.
    fn give_up(&self) -> Keys {
        let keeper = &self.world.keeper;
        let nearest = |places: &mut dyn Iterator<Item = f32>| {
            places
                .map(|x| x - keeper.at.x)
                .min_by(|a, b| a.abs().total_cmp(&b.abs()))
        };
        let armours = self.world.armours.iter();
        let mut armours = armours
            .filter(|it| (it.at.y - keeper.at.y).abs() < 4.0)
            .map(|it| it.at.x);
        let ladders = self.world.layout().ladders.iter();
        let mut ladders = ladders
            .filter(|it| (it.bottom - keeper.at.y).abs() < 4.0)
            .map(|it| it.x);
        let (across, upward) = if keeper.is_climbing() {
            (0.0, 1.0)
        } else if let Some(off) = nearest(&mut armours) {
            (off.signum(), 0.0)
        } else {
            match nearest(&mut ladders) {
                Some(off) if off.abs() < 6.0 => (0.0, 1.0),
                Some(off) => (off.signum(), 0.0),
                None => (1.0, 0.0),
            }
        };
        Keys {
            across,
            upward,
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
        let size = self.effects.shake * self.effects.shake * 11.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, &props.stages, &props.exhibits, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let exhibit = &props.exhibits[world.hall - 1];
        if self.on_page() || world.phase == Phase::Won {
            page::draw(ink, letters, &props.stage, exhibit, world);
            self.effects.draw(ink);
            return;
        }
        ink.print(&props.halls[world.hall - 1][usize::from(world.skill.lifts)]);
        for lift in &world.lifts {
            scenery::lift(ink, lift);
        }
        if world.skill.lifts {
            halls::over_lifts(ink, world.hall, world.layout());
        }
        for (which, bone) in world.bones.iter().enumerate() {
            if !bone.found {
                exhibit.draw_bone(ink, which, bone.at, self.time);
            }
        }
        for (which, it) in world.armours.iter().enumerate() {
            let walks = it.snoring <= 0.0;
            let sleeper = Sleeper {
                time: self.time + which as f32 * 0.37,
                stride: walks.then_some(it.at.x * it.facing / PLOD),
                which,
            };
            sleeper.draw(ink, it.at, vec2(ARMOUR * it.facing, ARMOUR), EDGE);
        }
        self.draw_goose(ink);
        self.effects.draw(ink);
        if !self.over_the_strip() {
            self.draw_guard(ink);
        }
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        if self.on_page() || world.phase == Phase::Won {
            page::curtains(ink, self.shut());
            return;
        }
        // The strip does not shake, so that it can be read.
        let exhibit = &props.exhibits[world.hall - 1];
        gauges::draw(ink, letters, world, exhibit);
        if self.over_the_strip() {
            self.draw_guard(ink);
        }
        gauges::banner(ink, letters, world);
        self.effects.draw_words(ink, letters);
        for bone in &self.loose {
            let t = bone.age / FLY;
            // A hop first, and then away to the gauges.
            let hop = vec2(0.0, -70.0 * (t * std::f32::consts::PI).sin());
            let at = bone.from.lerp(gauges::TRAY, t * t * t) + hop * (1.0 - t);
            exhibit.draw_loose(ink, bone.which, at, 1.25 - 0.55 * t);
        }
        page::curtains(ink, self.shut());
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        let (stages, exhibits) = (&props.stages, &props.exhibits);
        if self.is_won() {
            screens::won(ink, letters, stages, exhibits, &self.world, age);
        } else {
            screens::lost(ink, letters, stages, exhibits, &self.world, age);
        }
        let dark = (1.0 - age / 0.4).max(0.0);
        ink.rect(-24.0, -24.0, 1_328.0, 768.0, fade(DARK, dark));
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, props: &Props) {
        screens::icon(ink, &props.exhibits);
    }

    const SHEET: Option<&'static str> = Some("sheet");

    fn draw_sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        sheet::draw(ink, letters, props, time as usize);
    }
}

impl Props {
    /// A small picture of a hall, for the sheet of them all.
    pub(super) fn hall(&self, ink: &mut Ink, hall: usize, lifts: bool, at: Vec2, size: f32) {
        ink.print_at(&self.halls[hall - 1][usize::from(lifts)], at, size);
    }
}
