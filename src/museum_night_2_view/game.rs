//! The running game: from keys to the rules, and from the rules to pictures and sound.

use std::cell::{OnceCell, RefCell};

use macroquad::math::{Vec2, vec2};

use super::armour::Sleeper;
use super::brush::{CREAM, DANGER, DARK, GOLD};
use super::dinosaurs::{Bits, Stand};
use super::effects::Effects;
use super::goose::Goose;
use super::kid::{Doing, Kid};
use super::page::{self, Page};
use super::{MUSEUM, building, dinosaurs, gauges, screens, sound};
use crate::museum_night::autopilot::Player;
use crate::museum_night::{
    ARMOUR, Armour, Bumper, Event, Footing, GOOSE, HALLS, Input, KEEPER, LYING, NAMES, PARTS,
    Phase, WIDTH, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// How far the player and a suit of armour go in a pair of steps, and the player up a ladder.
const STRIDE: f32 = 52.0;
const MARCH: f32 = 40.0;
const RUNGS: f32 = 40.0;

/// Seconds that a landing bends the knees.
const SQUASH: f32 = 0.16;

/// Pictures that are printed once, each when it is first wanted.
pub struct Props {
    letters: Lettering,
    halls: [[OnceCell<Print>; HALLS]; 2],
    bits: [OnceCell<Bits>; HALLS],
    pages: [OnceCell<Page>; HALLS],
    stages: OnceCell<screens::Stages>,
}

impl Props {
    fn stages(&self) -> &screens::Stages {
        self.stages.get_or_init(screens::Stages::new)
    }

    fn hall(&self, world: &World) -> &Print {
        let lifts = usize::from(world.skill.lifts);
        self.halls[lifts][world.hall - 1]
            .get_or_init(|| building::print(world.hall, world.layout(), &self.letters))
    }

    fn bits(&self, hall: usize) -> &Bits {
        self.bits[hall - 1].get_or_init(|| Bits::new(hall))
    }

    fn page(&self, hall: usize) -> &Page {
        self.pages[hall - 1].get_or_init(|| Page::new(hall))
    }
}

pub struct MuseumNight {
    world: World,
    /// Plays for the captures and tests. It is made when it is first asked.
    pilot: RefCell<Option<Player>>,
    seed: u64,
    /// Whether jump was tapped in a frame that ran no steps.
    tapped: bool,
    effects: Effects,
    time: f32,
    count: u32,
    /// Seconds since the player last did anything, landed, or was bumped into by something.
    idle: f32,
    since_landing: f32,
    by: Bumper,
}

impl MuseumNight {
    /// Any game at all, for tests and pictures.
    pub fn going_on(world: World, seed: u64) -> Self {
        Self {
            world,
            pilot: RefCell::new(None),
            seed,
            tapped: false,
            effects: Effects::default(),
            time: 0.0,
            count: 0,
            idle: 0.0,
            since_landing: 9.0,
            by: Bumper::Armour,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let before = (
            self.world.keeper.at,
            self.world.phase,
            self.world.phase_time,
        );
        let snoring: Vec<bool> = self
            .world
            .armours
            .iter()
            .map(|it| it.snoring > 0.0)
            .collect();
        self.world.step(input, STEP);
        self.time += STEP;
        self.since_landing += STEP;
        let still = self.world.keeper.at == before.0;
        self.idle = if still { self.idle + STEP } else { 0.0 };

        for event in self.world.take_events() {
            self.count += 1;
            sound::react(&event, &self.world, self.count, audio);
            let effects = &mut self.effects;
            match event {
                Event::HallBegan => effects.clear(),
                Event::Jumped { at } => effects.dust(at, 0.2),
                Event::Landed { at, drop } => {
                    self.since_landing = 0.0;
                    effects.dust(at, (drop / 200.0).clamp(0.15, 1.0));
                }
                Event::Bone { which, at, points } => effects.found(which, at, points),
                Event::Bumped { at, by } => {
                    self.by = by;
                    effects.bumped(at, by);
                }
                Event::Back { at } => effects.woke(at),
                Event::GooseCame { at } => effects.honk(at),
                Event::Hurry => {
                    effects.say(
                        "TEN SECONDS!".to_owned(),
                        vec2(800.0, 100.0),
                        26.0,
                        1.6,
                        DANGER,
                    );
                }
                Event::HallCleared { .. } => effects.clear(),
                Event::GooseLeft | Event::LiftStopped { .. } | Event::Won | Event::Over => {}
            }
        }
        self.listen(before, &snoring, audio);
        self.effects.step(STEP);
    }

    /// The small sounds: slippers, rungs, snores, and bones that click together.
    fn listen(&mut self, before: (Vec2, Phase, f32), snoring: &[bool], audio: &mut Audio) {
        let (was, phase, moment) = before;
        let world = &self.world;
        if phase != world.phase {
            return;
        }
        match phase {
            Phase::Playing => {
                let at = world.keeper.at;
                let half = |x: f32, stride: f32| (x / stride * 2.0).floor();
                if world.keeper.is_standing() && half(at.x, STRIDE) != half(was.x, STRIDE) {
                    sound::slipper(at, half(at.x, STRIDE) as i32 % 2 == 0, audio);
                }
                if world.keeper.is_climbing() && half(at.y, RUNGS) != half(was.y, RUNGS) {
                    sound::rung(at, audio);
                }
                for (it, before) in world.armours.iter().zip(snoring) {
                    if it.snoring > 0.0 && !before {
                        sound::snore(it.at, audio);
                        self.effects
                            .snore(it.at + vec2(10.0 * it.facing, -70.0), true);
                        self.effects
                            .snore(it.at + vec2(24.0 * it.facing, -62.0), false);
                    }
                }
            }
            Phase::Showing => {
                let now = world.phase_time;
                for which in 0..PARTS.len() {
                    let at = page::clicks_at(which);
                    if moment < at && now >= at {
                        sound::click(which, audio);
                        self.effects.shake = 0.35;
                    }
                }
                if moment < page::whole_at() && now >= page::whole_at() {
                    sound::finished(audio);
                    self.effects.party();
                    self.effects.ring(vec2(640.0, 380.0), 460.0, GOLD);
                }
            }
            _ => {}
        }
    }

    fn doing(&self) -> Doing {
        let world = &self.world;
        let keeper = &world.keeper;
        match (world.phase, keeper.footing) {
            (Phase::Bumped | Phase::Over, _) => Doing::Bumped(world.phase_time),
            (Phase::Won, _) => Doing::Cheering,
            (_, Footing::Ladder) => Doing::Climbing(keeper.at.y / RUNGS),
            (_, Footing::Air) if keeper.velocity.y < 60.0 => Doing::Rising,
            (_, Footing::Air) => Doing::Falling,
            (_, Footing::Floor) if keeper.velocity.x.abs() > 12.0 => {
                Doing::Walking(keeper.at.x / STRIDE * keeper.facing)
            }
            _ => Doing::Waiting(self.idle),
        }
    }

    fn draw_kid(&self, ink: &mut Ink) {
        let world = &self.world;
        let keeper = &world.keeper;
        let mut kid = Kid::new(self.doing(), keeper.facing, self.time);
        kid.squash = (1.0 - self.since_landing / SQUASH).clamp(0.0, 1.0);
        let mut at = keeper.at;
        if matches!(world.phase, Phase::Bumped | Phase::Over) {
            at += self.tumble(&mut kid);
        } else if keeper.safe > 0.0 && world.phase == Phase::Playing {
            // A bubble, for as long as nothing can happen.
            let left = keeper.safe.min(1.0);
            let blink = if left < 1.0 {
                0.5 + 0.5 * (self.time * 22.0).sin()
            } else {
                1.0
            };
            let middle = at - vec2(0.0, 24.0);
            ink.circle(middle, 36.0, fade(hex(0x8ce8ff), 0.2 * blink));
            ink.ring(middle, 36.0, 2.4, fade(hex(0xc8f4ff), 0.9 * blink));
        } else if !keeper.is_climbing() {
            gauges::head_torch(ink, at, KEEPER.y, keeper.facing);
        }
        kid.draw(ink, at, KEEPER.y, true);
    }

    /// What a bump does to somebody. Returns how far from their place they are.
    fn tumble(&self, kid: &mut Kid) -> Vec2 {
        let age = self.world.phase_time;
        kid.barefoot = self.by != Bumper::Clock;
        match self.by {
            Bumper::Fall => {
                // As flat as a rug, and then as tall as a post.
                let spring = (age * 13.0).sin() * (-age * 2.4).exp();
                let flat = 1.0
                    - 0.72 * (1.0 - (age / 0.5).min(1.0)).powi(2)
                    - 0.42 * spring * f32::from(u8::from(age > 0.3));
                kid.stretch = vec2(1.0 / flat.max(0.4).sqrt(), flat.max(0.2));
                Vec2::ZERO
            }
            Bumper::Clock => {
                // Bedtime, wherever they are.
                let t = (age / 0.7).min(1.0);
                kid.spin = std::f32::consts::FRAC_PI_2 * t * t;
                vec2(0.0, 16.0 * t * t)
            }
            Bumper::Armour | Bumper::Goose => {
                let turns = if self.by == Bumper::Goose { 3.0 } else { 1.0 };
                let t = (age / 0.8).min(1.0);
                let whole = std::f32::consts::TAU * turns + std::f32::consts::FRAC_PI_2;
                kid.spin = whole * t;
                let high = 4.0 * 62.0 * t * (1.0 - t);
                // One bounce, on their back.
                let after = ((age - 0.8) / 0.3).clamp(0.0, 1.0);
                let bounce = 4.0 * 12.0 * after * (1.0 - after);
                vec2(-34.0 * kid.facing * t, 14.0 * t - high - bounce)
            }
        }
    }

    /// Stars that go round a sore head.
    fn draw_stars(&self, ink: &mut Ink) {
        let world = &self.world;
        if !matches!(world.phase, Phase::Bumped | Phase::Over) || world.phase_time < 0.7 {
            return;
        }
        let shown = ((world.phase_time - 0.7) / 0.2).min((LYING + 1.0 - world.phase_time) / 0.2);
        let side = if self.by == Bumper::Fall {
            0.0
        } else {
            -56.0 * world.keeper.facing
        };
        let head = world.keeper.at + vec2(side, if side == 0.0 { -62.0 } else { -30.0 });
        for k in 0..4 {
            let turn = self.time * 5.0 + k as f32 * std::f32::consts::FRAC_PI_2;
            let at = head + vec2(22.0 * turn.cos(), 7.0 * turn.sin());
            for way in [Vec2::from_angle(turn), Vec2::from_angle(turn).perp()] {
                let (long, thin) = (way * 7.0 * shown.clamp(0.0, 1.0), way.perp() * 2.2);
                ink.convex(&[at - long, at - thin, at + long, at + thin], GOLD);
            }
        }
    }

    /// The bones still to be found: which, where it bobs to, and how far up that is.
    fn bones(&self) -> impl Iterator<Item = (usize, Vec2, f32)> {
        let bones = self.world.bones.iter().enumerate();
        bones.filter(|(_, bone)| !bone.found).map(|(which, bone)| {
            let beat = (self.time * 3.0 + which as f32 * 1.3).sin();
            (which, bone.at + vec2(0.0, 2.6 * beat - 2.0), beat)
        })
    }

    /// A light behind each bone, that turns, and that nothing else has.
    fn draw_lights(&self, ink: &mut Ink) {
        for (_, at, beat) in self.bones() {
            for turn in 0..2 {
                let spokes: Vec<Vec2> = (0..12)
                    .map(|k| {
                        let way = Vec2::from_angle(
                            k as f32 * std::f32::consts::FRAC_PI_6
                                + self.time * 0.5
                                + turn as f32 * 0.26,
                        );
                        at + way * if k % 2 == 0 { 37.0 + 2.0 * beat } else { 24.0 }
                    })
                    .collect();
                super::brush::fill(ink, &spokes, fade(GOLD, 0.24));
            }
        }
    }

    fn draw_armour(&self, ink: &mut Ink, it: &Armour) {
        let near = (it.at - self.world.keeper.at).abs();
        let hit = self.world.phase == Phase::Bumped
            && self.by == Bumper::Armour
            && near.x < ARMOUR.x + KEEPER.x + 30.0
            && near.y < ARMOUR.y;
        let sleeper = Sleeper {
            facing: it.facing,
            turn: it.at.x / MARCH * it.facing,
            snoring: it.snoring > 0.0,
            rattled: if hit {
                (1.0 - self.world.phase_time).max(0.0)
            } else {
                0.0
            },
            time: self.time + it.at.y,
        };
        sleeper.draw(ink, it.at, ARMOUR.y);
    }

    fn draw_goose(&self, ink: &mut Ink) {
        let Some(it) = &self.world.goose else {
            return;
        };
        let waits = it.honking > 0.0;
        let mut at = it.at;
        if waits {
            gauges::warning(ink, at, it.way, self.time);
            // It looks round the edge, stamping.
            at.x = at.x.clamp(0.0, WIDTH) + 3.0 * it.way * (self.time * 30.0).sin();
        }
        let goose = Goose {
            facing: it.way,
            time: self.time,
            honk: if waits {
                (self.time * 9.0).sin().abs()
            } else {
                0.8
            },
            stands: false,
        };
        goose.draw(ink, at, GOOSE.y);
    }

    /// What to press to walk into armour: along its floor, or up to another.
    fn blunder(&self) -> Input {
        let world = &self.world;
        let at = world.keeper.at;
        let toward = |x: f32| {
            if (x - at.x).abs() < 6.0 {
                0.0
            } else {
                (x - at.x).signum()
            }
        };
        let nearest = |all: &mut dyn Iterator<Item = f32>| {
            all.min_by(|a, b| (a - at.x).abs().total_cmp(&(b - at.x).abs()))
        };
        let mut here = world
            .armours
            .iter()
            .filter(|it| (it.at.y - at.y).abs() < 4.0)
            .map(|it| it.at.x);
        if world.keeper.is_climbing() {
            return Input {
                climb: 1.0,
                ..Input::default()
            };
        }
        if let Some(x) = nearest(&mut here) {
            return Input {
                across: toward(x),
                ..Input::default()
            };
        }
        let mut ladders = world
            .layout()
            .ladders
            .iter()
            .filter(|it| (it.bottom - at.y).abs() < 4.0)
            .map(|it| it.x);
        nearest(&mut ladders).map_or(Input::default(), |x| Input {
            across: toward(x),
            climb: f32::from(u8::from(toward(x) == 0.0)),
            jump: false,
        })
    }
}

fn pressed(input: Input) -> Keys {
    Keys {
        across: input.across,
        upward: input.climb,
        fire: input.jump,
        ..Keys::default()
    }
}

impl Act for MuseumNight {
    const FOLDER: &'static str = "museum-night-2";
    const START: &'static str = "STAY UP";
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
        paper: hex(0x241668),
        shade: hex(0x3d2f92),
        accent: hex(0xe02c58),
        lit: GOLD,
        bright: CREAM,
    };
    const NOBODY: &'static str = "EVERYBODY WENT TO BED";

    type Props = Props;

    fn props(_testing: bool) -> Props {
        Props {
            letters: Lettering::new(),
            halls: [const { [const { OnceCell::new() }; HALLS] }; 2],
            bits: [const { OnceCell::new() }; HALLS],
            pages: [const { OnceCell::new() }; HALLS],
            stages: OnceCell::new(),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::going_on(World::in_museum(MUSEUM, level, seed, 1), seed)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        // Enter goes on from a finished dinosaur, and does not jump.
        let jump = keys.fire || (keys.enter && self.world.phase == Phase::Showing);
        let mut input = Input {
            across: keys.across,
            climb: keys.upward,
            jump: jump || self.tapped,
        };
        self.tapped = steps == 0 && input.jump;
        for _ in 0..steps {
            self.step(&input, audio);
            input.jump = keys.fire;
        }
    }

    fn autopilot(&self) -> Keys {
        let mut pilot = self.pilot.borrow_mut();
        let pilot = pilot.get_or_insert_with(|| Player::steady(self.seed));
        pressed(pilot.decide(&self.world))
    }

    fn give_up(&self) -> Keys {
        pressed(self.blunder())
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
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, props.stages(), time);
    }

    fn draw_scene(&self, ink: &mut Ink, _letters: &Lettering, props: &Props) {
        let world = &self.world;
        if matches!(world.phase, Phase::Showing | Phase::Won) {
            props.page(world.hall).draw(ink, world, self.time);
            self.effects.draw(ink);
            return;
        }
        ink.print(props.hall(world));
        for lift in &world.lifts {
            building::lift(ink, lift, self.time);
        }
        self.draw_lights(ink);
        for it in &world.armours {
            self.draw_armour(ink, it);
        }
        // Armour walks past behind a bone, and hides no more than its light.
        let bits = props.bits(world.hall);
        for (which, at, _) in self.bones() {
            ink.print_at(&bits.tokens[which], at, 1.0);
        }
        self.draw_goose(ink);
        self.draw_kid(ink);
        self.draw_stars(ink);
        self.effects.draw(ink);
        gauges::lights(ink, world);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        gauges::draw(ink, letters, world, self.time);
        let bits = props.bits(world.hall);
        bits.gauge(ink, |which| {
            world.bones[which].found && !self.effects.is_flying(which)
        });
        if matches!(world.phase, Phase::Showing | Phase::Won) {
            page::words(ink, letters, world, self.time);
        } else {
            self.effects.draw_trophies(ink, &bits.tokens);
            gauges::banner(ink, letters, world);
        }
        self.effects.draw_words(ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        if self.is_won() {
            screens::won(ink, letters, props.stages(), &self.world, age);
        } else {
            screens::lost(ink, letters, props.stages(), &self.world, age);
        }
        let dark = (1.0 - age / 0.4).max(0.0);
        ink.rect(-20.0, -20.0, 1_320.0, 760.0, fade(DARK, dark));
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, props: &Props) {
        screens::icon(ink, props.stages());
    }

    const SHEET: Option<&'static str> = Some("dinosaurs");

    /// All eight, for whoever draws them.
    fn draw_sheet(ink: &mut Ink, _letters: &Lettering, _props: &Props, _time: f32) {
        ink.rect(0.0, 0.0, 1_280.0, 720.0, hex(0x34186c));
        for hall in 1..=HALLS {
            let (column, row) = ((hall - 1) % 2, (hall - 1) / 2);
            let foot = vec2(320.0 + 640.0 * column as f32, 168.0 + 178.0 * row as f32);
            let stand = Stand::new(hall, foot, vec2(560.0, 158.0));
            dinosaurs::draw(ink, hall, &stand, |_| true);
        }
    }
}
