//! The running game: from keys to the rules, and from the rules to pictures and sound.

use std::cell::RefCell;
use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::bonny::{self, Bonny, Doing};
use super::effects::Effects;
use super::page::{self, Page};
use super::paint::{CREAM, GOLD, INK, NIGHT, Slim, TEAL, flower};
use super::rooms::{self, ROOMS, Watcher};
use super::screens::{self, Lost, Stages};
use super::skeleton::Skeleton;
use super::{MUSEUM, gauges, hall, pickups, sleepers, sound, watchers};
use crate::museum_night::autopilot::Player;
use crate::museum_night::{
    Bumper, Event, Footing, HALLS, HEIGHT, Input, KEEPER, LYING, NAMES, Phase, WIDTH, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::random::{hash, noise};
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// Seconds that everybody on the walls cheers for a bone, or winces at a bump.
const CHEER: f32 = 1.1;
/// Seconds of waiting before they all look at a bone.
const HINT: f32 = 2.4;
const SQUASH: f32 = 0.16;
/// How far off a snore is heard.
const EARSHOT: f32 = 330.0;

/// Seconds of each dinosaur on the sheet of them all.
const SHOWN: f32 = 8.0;

/// What is said on the walls when a bone is found, and at a bump.
const CHEERS: [&str; 7] = [
    "BRAVO!", "OOH!", "GOT IT!", "HOORAY!", "LOVELY!", "CLEVER!", "ENCORE!",
];
const WINCES: [&str; 4] = ["OUCH!", "OH DEAR.", "OOF!", "I FELT THAT."];
const HINTS: [&str; 3] = ["PSST! OVER THERE.", "LOOK WHERE WE LOOK.", "THAT WAY!"];

/// Everything that is printed once.
pub struct Props {
    rooms: Vec<(Slim, Vec<Watcher>)>,
    /// The floors of each hall, with ladders in the shafts and with lifts.
    floors: Vec<[Print; 2]>,
    skeletons: Vec<Skeleton>,
    pickups: Vec<Vec<Slim>>,
    backs: Vec<Print>,
    stages: Stages,
}

pub struct MuseumNight {
    world: World,
    /// Plays for the captures and tests. It is made when it is first asked, since it takes a
    /// moment to learn a hall.
    pilot: RefCell<Option<Player>>,
    seed: u64,
    /// Whether the jump key was tapped in a frame that ran no steps.
    tapped: bool,
    effects: Effects,
    time: f32,
    count: u32,
    /// How far round her walk or climb Bonny is, in radians.
    round: f32,
    idle: f32,
    since_landing: f32,
    since_bone: f32,
    bumped: Option<Bumper>,
    points: u32,
}

impl MuseumNight {
    /// A game that begins at a later hall, for tests and pictures.
    pub fn at_hall(level: u8, seed: u64, hall: usize) -> Self {
        Self::going_on(World::in_museum(MUSEUM, level, seed, hall), seed)
    }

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
            round: 0.0,
            idle: 0.0,
            since_landing: 9.0,
            since_bone: 9.0,
            bumped: None,
            points: 0,
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn is_on_page(&self) -> bool {
        matches!(self.world.phase, Phase::Showing | Phase::Won)
    }

    /// Seconds since the last bone of this hall was found.
    fn page_age(&self) -> f32 {
        self.since_bone
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let before = self.world.keeper.clone();
        let page = self.page_age();
        let awake: Vec<bool> = self
            .world
            .armours
            .iter()
            .map(|it| it.snoring <= 0.0)
            .collect();
        self.world.step(input, STEP);
        self.time += STEP;
        self.since_landing += STEP;
        self.since_bone += STEP;

        for event in self.world.take_events() {
            self.count += 1;
            sound::react(&event, &self.world, self.count, audio);
            self.show(event);
        }
        for (it, awake) in self.world.armours.iter().zip(awake) {
            // Only those near her are heard.
            if awake && it.snoring > 0.0 && it.at.distance(self.world.keeper.at) < EARSHOT {
                self.count += 1;
                sound::snore(it.at, self.count, audio);
            }
        }
        if self.is_on_page() {
            let now = self.page_age();
            sound::dinosaur(self.world.hall, page, now, audio);
            if page::clicks(page, now) || page::thumps(self.world.hall, page, now) {
                self.effects.shake = self.effects.shake.max(0.4);
            }
        }

        let keeper = &self.world.keeper;
        let moved = keeper.at - before.at;
        let far = match keeper.footing {
            Footing::Ladder => moved.y.abs() / 7.5,
            // A lift carries her, but does not make her walk.
            Footing::Floor if keeper.velocity.x.abs() > 15.0 => moved.x.abs() / 8.5,
            _ => 0.0,
        };
        let now = self.round + far;
        if self.world.phase == Phase::Playing {
            if (now / PI).floor() > (self.round / PI).floor() {
                self.count += 1;
                sound::step(keeper.at, keeper.is_climbing(), self.count, audio);
            }
            let still = far == 0.0 && keeper.footing != Footing::Air;
            self.idle = if still { self.idle + STEP } else { 0.0 };
            if self.idle > HINT && self.idle - STEP <= HINT {
                self.whisper(&HINTS);
            }
        } else {
            self.idle = 0.0;
        }
        self.round = now % (PI * 200.0);
        self.effects.step(STEP);
    }

    fn show(&mut self, event: Event) {
        let effects = &mut self.effects;
        match event {
            Event::HallBegan => {
                *effects = Effects::default();
                self.bumped = None;
            }
            Event::Jumped { at } => effects.dust(at, 0.0),
            Event::Landed { at, drop } => {
                // Coming down from a hop on the same floor counts as well.
                self.since_landing = 0.0;
                effects.dust(at, (drop / 260.0).clamp(0.1, 1.0));
            }
            Event::Bone { which, at, points } => {
                self.since_bone = 0.0;
                effects.found(which, at, points);
                self.whisper(&CHEERS);
            }
            Event::Bumped { at, by } => {
                self.bumped = Some(by);
                let text = match by {
                    Bumper::Armour => "CLANK!",
                    Bumper::Goose => "HONK!",
                    Bumper::Fall => "CRASH!",
                    Bumper::Clock => "BONG!",
                };
                effects.bumped(at, text);
                self.whisper(&WINCES);
            }
            Event::Back { at } => {
                effects.petals(at - vec2(0.0, 24.0), 10, 130.0);
                effects.burst(at - vec2(0.0, 24.0), 60.0, TEAL);
            }
            Event::HallCleared { points } => self.points = points,
            Event::GooseCame { .. }
            | Event::GooseLeft
            | Event::LiftStopped { .. }
            | Event::Hurry
            | Event::Won
            | Event::Over => {}
        }
    }

    /// Somebody on the wall, near to Bonny if there is anybody, says something.
    fn whisper(&mut self, words: &[&str]) {
        let chance = |salt: u64| hash(salt, i64::from(self.count));
        let word = words[(chance(31) * words.len() as f32) as usize % words.len()];
        self.effects.whisper(word, self.world.keeper.at);
    }

    /// The nearest bone that is left.
    fn nearest_bone(&self) -> Option<Vec2> {
        let from = self.world.keeper.at;
        let left = self.world.bones.iter().filter(|bone| !bone.found);
        left.map(|bone| bone.at)
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    /// The nearest thing that could bump her soon.
    fn danger(&self) -> Option<Vec2> {
        let from = self.world.keeper.at;
        let armours = self.world.armours.iter().map(|it| it.at);
        let geese = self.world.goose.iter().map(|it| it.at);
        armours
            .chain(geese)
            .filter(|at| (at.y - from.y).abs() < 70.0 && (at.x - from.x).abs() < 105.0)
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    fn her(&self) -> Bonny {
        let keeper = &self.world.keeper;
        let danger = self.danger();
        let falls = keeper.at.y - keeper.stood() > 165.0 && self.world.skill.falls;
        let doing = match keeper.footing {
            Footing::Ladder => Doing::Climbing(self.round),
            Footing::Air if falls => Doing::Falling,
            Footing::Air => Doing::Jumping(keeper.velocity.y),
            Footing::Floor if keeper.velocity.x.abs() > 15.0 => Doing::Walking(self.round),
            Footing::Floor => Doing::Waiting(self.idle),
        };
        let mood = if doing == Doing::Falling || danger.is_some() {
            bonny::Mood::Shock
        } else if self.since_bone < 0.6 {
            bonny::Mood::Glad
        } else {
            bonny::Mood::Bright
        };
        let ahead = keeper.at + vec2(keeper.facing * 200.0, -20.0);
        let looks = danger.or_else(|| self.nearest_bone()).unwrap_or(ahead);
        let squash = 1.0 - 0.2 * (1.0 - self.since_landing / SQUASH).max(0.0);
        Bonny {
            doing,
            mood,
            facing: keeper.facing,
            looks,
            time: self.time,
            squash,
            lit: true,
        }
    }

    /// How far below a place the next floor is.
    fn ground_under(&self, at: Vec2) -> f32 {
        let floors = &self.world.layout().floors;
        let under = floors.iter().filter(|floor| {
            floor.y >= at.y - 1.0 && (floor.left - 9.0..floor.right + 9.0).contains(&at.x)
        });
        under.map(|floor| floor.y).fold(HEIGHT, f32::min).min(680.0) - at.y
    }

    fn draw_hall(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        let (wall, seen) = &props.rooms[world.hall - 1];
        wall.show(ink, Vec2::ZERO, 1.0);
        let (to, mood) = match world.phase {
            Phase::Bumped | Phase::Over if world.phase_time < CHEER => {
                (world.keeper.at, watchers::Mood::Wincing)
            }
            Phase::Playing if self.since_bone < CHEER => {
                (world.keeper.at, watchers::Mood::Cheering)
            }
            Phase::Playing if self.idle > HINT => {
                let bone = self.nearest_bone().unwrap_or(world.keeper.at);
                (bone, watchers::Mood::Watching)
            }
            _ => (world.keeper.at - vec2(0.0, 24.0), watchers::Mood::Watching),
        };
        watchers::draw(ink, seen, ROOMS[world.hall - 1].wall, to, mood, self.time);
        ink.print(&props.floors[world.hall - 1][usize::from(world.skill.lifts)]);
        for lift in &world.lifts {
            hall::lift(ink, lift);
        }
        for it in &world.armours {
            sleepers::armour(ink, letters, it, 1.0, self.time);
        }
        // In front of the armour, so that none is ever hidden.
        for (k, bone) in world
            .bones
            .iter()
            .enumerate()
            .filter(|(_, bone)| !bone.found)
        {
            let bob = 2.4 * (self.time * 2.6 + k as f32 * 1.1).sin();
            let print = &props.pickups[world.hall - 1][k];
            print.show(ink, bone.at + vec2(0.0, bob - 2.0), 1.0);
        }
        self.effects.draw(ink);
        self.draw_her(ink);
        if let Some(goose) = &world.goose {
            sleepers::goose(ink, letters, goose, self.time);
        }
    }

    fn draw_her(&self, ink: &mut Ink) {
        let world = &self.world;
        let at = world.keeper.at;
        if matches!(world.phase, Phase::Bumped | Phase::Over) {
            // At the end she stays as she is.
            let lasts = if world.phase == Phase::Over {
                99.0
            } else {
                LYING
            };
            let ground = self.ground_under(at);
            bonny::in_bits(ink, at, ground, world.phase_time, lasts, 1.0, self.time);
            return;
        }
        if world.keeper.safe > 0.0 && world.phase == Phase::Playing {
            // Petals round her, while nothing can bump her.
            let clear = (world.keeper.safe * 2.0).min(1.0) * 0.5;
            let middle = at - vec2(0.0, KEEPER.y * 0.55);
            flower(ink, middle, 46.0, 10, self.time * 1.5, fade(TEAL, clear));
        }
        self.her().draw(ink, at, 1.0);
    }

    fn page<'a>(&self, props: &'a Props) -> Page<'a> {
        Page {
            hall: self.world.hall,
            age: self.page_age(),
            time: self.time,
            points: self.points,
            goes_on: self.world.phase == Phase::Showing,
            skeleton: &props.skeletons[self.world.hall - 1],
            back: &props.backs[self.world.hall - 1],
        }
    }
}

impl Act for MuseumNight {
    const FOLDER: &'static str = "museum-night-3";
    const START: &'static str = "WAKE UP";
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
        paper: NIGHT,
        shade: hex(0x54308c),
        accent: hex(0xe01c70),
        lit: GOLD,
        bright: hex(0xffffff),
    };
    const NOBODY: &'static str = "NOBODY YET";

    type Props = Props;

    fn props(_testing: bool) -> Props {
        let floors = |hall: usize| {
            [1, 3].map(|skill| {
                hall::structure(hall, World::in_museum(MUSEUM, skill, 1, hall).layout())
            })
        };
        Props {
            rooms: (1..=HALLS).map(rooms::paint).collect(),
            floors: (1..=HALLS).map(floors).collect(),
            skeletons: Skeleton::all(),
            pickups: pickups::all(),
            backs: page::backs(),
            stages: Stages::new(),
        }
    }

    fn new(level: u8, seed: u64, _props: &Props) -> Self {
        Self::at_hall(level, seed, 1)
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        // Enter goes on from a dinosaur, and does nothing else.
        let goes_on = keys.enter && self.world.phase == Phase::Showing;
        let mut input = Input {
            across: keys.across,
            climb: keys.upward,
            jump: keys.fire || goes_on || self.tapped,
        };
        self.tapped = steps == 0 && input.jump;
        for _ in 0..steps {
            self.step(&input, audio);
            input.jump = keys.fire;
        }
    }

    fn autopilot(&self) -> Keys {
        let mut pilot = self.pilot.borrow_mut();
        let input = pilot
            .get_or_insert_with(|| Player::steady(self.seed))
            .decide(&self.world);
        Keys {
            across: input.across,
            upward: input.climb,
            fire: input.jump,
            ..Keys::default()
        }
    }

    fn give_up(&self) -> Keys {
        // Up to the nearest suit of armour, and give it a hug.
        let at = self.world.keeper.at;
        let level = |y: f32| (y - at.y).abs() < 20.0;
        let nearest = |places: &mut dyn Iterator<Item = f32>| {
            places.min_by(|a, b| (a - at.x).abs().total_cmp(&(b - at.x).abs()))
        };
        let armours = &mut self
            .world
            .armours
            .iter()
            .filter(|it| level(it.at.y))
            .map(|it| it.at.x);
        let ladders = &self.world.layout().ladders;
        let up = &mut ladders.iter().filter(|it| level(it.bottom)).map(|it| it.x);
        let mut keys = Keys::default();
        if self.world.keeper.is_climbing() {
            keys.upward = 1.0;
        } else if let Some(x) = nearest(armours) {
            keys.across = (x - at.x).signum();
        } else if let Some(x) = nearest(up) {
            if (x - at.x).abs() < 12.0 {
                keys.upward = 1.0;
            } else {
                keys.across = (x - at.x).signum();
            }
        }
        keys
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
        vec2(noise(1, self.time * 26.0), noise(2, self.time * 26.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        screens::title(ink, letters, &props.stages, &props.skeletons, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        if self.is_on_page() {
            page::scene(ink, &self.page(props));
        } else {
            self.draw_hall(ink, letters, props);
        }
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, props: &Props) {
        let world = &self.world;
        if self.is_on_page() {
            page::words(ink, letters, &self.page(props));
            return;
        }
        gauges::draw(
            ink,
            letters,
            world,
            &props.skeletons,
            &self.effects,
            self.time,
        );
        self.effects
            .draw_found(ink, &props.pickups[world.hall - 1], gauges::NEST);
        let floors = &world.layout().floors;
        self.effects
            .draw_words(ink, letters, &props.rooms[world.hall - 1].1, floors);
        gauges::banner(ink, letters, world, self.bumped);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, props: &Props, age: f32) {
        if self.is_won() {
            screens::won(
                ink,
                letters,
                &props.stages,
                &props.skeletons,
                &self.world,
                age,
            );
        } else {
            let hall = self.world.hall;
            let lost = Lost {
                world: &self.world,
                by: self.bumped.unwrap_or(Bumper::Armour),
                wall: &props.rooms[hall - 1].0,
                seen: &props.rooms[hall - 1].1,
                colour: ROOMS[hall - 1].wall,
            };
            screens::lost(ink, letters, &props.skeletons, &lost, age);
        }
        // Up from the dark.
        let dark = (1.0 - age / 0.4).max(0.0);
        ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, fade(INK, dark));
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, _props: &Props) {
        screens::icon(ink);
    }

    /// The page of each dinosaur in turn.
    const SHEET: Option<&'static str> = Some("dinosaurs");

    fn draw_sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
        let which = (time / SHOWN) as usize % HALLS;
        let page = Page {
            hall: which + 1,
            age: time % SHOWN,
            time,
            points: 150,
            goes_on: true,
            skeleton: &props.skeletons[which],
            back: &props.backs[which],
        };
        page::scene(ink, &page);
        page::words(ink, letters, &page);
    }
}
