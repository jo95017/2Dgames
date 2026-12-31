//! A whole game in one of the museums: eight halls, and a dinosaur in each.

use macroquad::math::{Vec2, vec2};

use super::armour::{ARMOUR, Armour};
use super::dinosaurs::{Dinosaur, PARTS, Part, dinosaurs};
use super::events::{Bumper, Event};
use super::goose::{GOOSE, Goose};
use super::halls::{HALLS, HEIGHT, Layout, MUSEUMS, hall_names};
use super::keeper::{KEEPER, Keeper};
use super::lift::Lift;
use super::skill::Skill;
use crate::shared::random::Random;

/// Seconds that a new hall is shown before anything moves, and that a bump lasts.
pub const ARRIVING: f32 = 1.6;
pub const LYING: f32 = 1.8;
/// Seconds of a finished dinosaur before a key goes on, and before the ending.
const ADMIRING: f32 = 1.0;
const ENDING: f32 = 2.6;

/// Seconds at the door in which nothing can bump the player.
const SAFE: f32 = 2.6;

/// A fall longer than this hurts. It is more than from one floor to the next, and less than
/// from there to the one after.
const LONG: f32 = 250.0;

/// Seconds left when the clock begins to hurry the player.
const HURRY: f32 = 10.0;

const BONE_WORTH: u32 = 20;
const HALL_WORTH: u32 = 50;
/// For a hall in which no torch was lost, and for each second left on the clock.
const CAREFUL_WORTH: u32 = 100;
const SECOND_WORTH: u32 = 5;

/// How far from the middle of a bone the player's body can be, to pick it up.
const PICK: Vec2 = vec2(24.0, 14.0);

/// What the player is pressing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// From -1 for left to 1 for right.
    pub across: f32,
    /// From -1 for down to 1 for up.
    pub climb: f32,
    /// Also goes on from a finished dinosaur.
    pub jump: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A new hall is coming into view, and nothing moves yet.
    Arriving,
    Playing,
    /// The player has been bumped, and will wake at the door.
    Bumped,
    /// The dinosaur is built. It stays until a key is pressed.
    Showing,
    Won,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    /// Its middle.
    pub at: Vec2,
    pub part: Part,
    pub found: bool,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    /// Torches left, with the one in use.
    pub torches: u32,
    /// From 1 to [`MUSEUMS`]. Each has halls and dinosaurs of its own.
    pub museum: usize,
    /// From 1 to [`HALLS`].
    pub hall: usize,
    pub keeper: Keeper,
    /// In the order of [`PARTS`].
    pub bones: Vec<Bone>,
    pub armours: Vec<Armour>,
    pub lifts: Vec<Lift>,
    pub goose: Option<Goose>,
    /// Seconds before the museum opens.
    pub clock: Option<f32>,
    until_goose: f32,
    /// Whether a torch was lost in this hall.
    careless: bool,
    /// Whether jump has been let go since the dinosaur was built.
    let_go: bool,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_hall(level, seed, 1)
    }

    /// A game in the first museum that begins at a later hall, for tests and pictures.
    pub fn at_hall(level: u8, seed: u64, hall: usize) -> Self {
        Self::in_museum(1, level, seed, hall)
    }

    pub fn in_museum(museum: usize, level: u8, seed: u64, hall: usize) -> Self {
        let skill = Skill::new(level);
        let museum = museum.clamp(1, MUSEUMS);
        let hall = hall.clamp(1, HALLS);
        let mut world = Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            torches: skill.torches,
            museum,
            hall,
            keeper: Keeper::new(Vec2::ZERO),
            bones: Vec::new(),
            armours: Vec::new(),
            lifts: Vec::new(),
            goose: None,
            clock: None,
            until_goose: 0.0,
            careless: false,
            let_go: false,
            random: Random::new(seed ^ (hall as u64) << 32 ^ u64::from(level) << 40),
            events: Vec::new(),
        };
        world.begin_hall();
        world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Over) && self.phase_time > ENDING
    }

    /// Everything in this hall that keeps still.
    pub fn layout(&self) -> &'static Layout {
        Layout::of(self.museum, self.hall, self.skill.lifts)
    }

    /// The one whose bones are in this hall.
    pub fn dinosaur(&self) -> &'static Dinosaur {
        &dinosaurs(self.museum)[self.hall - 1]
    }

    pub fn hall_name(&self) -> &'static str {
        hall_names(self.museum)[self.hall - 1]
    }

    /// Leaves the player alone in the hall with every bone in its place, for finding the way.
    pub(super) fn open(&mut self) {
        self.phase = Phase::Playing;
        self.armours.clear();
        self.goose = None;
        self.clock = None;
        self.skill.goose = None;
        self.events.clear();
        for bone in &mut self.bones {
            bone.found = false;
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    fn earn(&mut self, worth: u32) -> u32 {
        let points = self.skill.points(worth);
        self.score += points;
        points
    }

    fn begin_hall(&mut self) {
        let layout = self.layout();
        let bones = layout.bones.iter().zip(PARTS);
        self.bones = bones
            .map(|(&at, part)| Bone {
                at,
                part,
                found: false,
            })
            .collect();
        self.lifts = layout.shafts.iter().map(Lift::new).collect();

        let haste = 1.0 + 0.03 * (self.hall - 1) as f32;
        self.armours.clear();
        for post in &layout.posts {
            if post.from_skill > self.skill.level {
                continue;
            }
            let speed = self.skill.armour * haste * self.random.range(0.9, 1.0);
            let x = (post.at.x + self.random.spread(60.0)).clamp(post.left, post.right);
            let mut armour = Armour::new(vec2(x, post.at.y), post.left, post.right, speed);
            armour.facing = if self.random.unit() < 0.5 { -1.0 } else { 1.0 };
            self.armours.push(armour);
        }
        self.clock = self.skill.clock;
        self.careless = false;
        self.stand_at_door();
        self.enter(Phase::Arriving);
        self.events.push(Event::HallBegan);
    }

    fn stand_at_door(&mut self) {
        self.keeper = Keeper::new(self.layout().door);
        self.keeper.footing = super::keeper::Footing::Floor;
        self.keeper.safe = SAFE;
        self.goose = None;
        self.await_goose();
    }

    fn await_goose(&mut self) {
        let (soonest, latest, _) = self.skill.goose.unwrap_or_default();
        self.until_goose = self.random.range(soonest, latest);
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        let tidy = |it: f32| {
            if it.is_finite() {
                it.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let input = Input {
            across: tidy(input.across),
            climb: tidy(input.climb),
            jump: input.jump,
        };
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Playing),
            Phase::Playing => self.play(&input, dt),
            Phase::Bumped => {
                self.patrol(dt);
                if self.phase_time > LYING {
                    self.stand_at_door();
                    self.enter(Phase::Playing);
                    self.events.push(Event::Back { at: self.keeper.at });
                }
            }
            Phase::Showing => {
                self.let_go |= !input.jump;
                if self.let_go && input.jump && self.phase_time > ADMIRING {
                    self.go_on();
                }
            }
            _ => {}
        }
    }

    fn go_on(&mut self) {
        if self.hall == HALLS {
            self.enter(Phase::Won);
            self.events.push(Event::Won);
        } else {
            self.hall += 1;
            self.begin_hall();
        }
    }

    /// Moves everything that moves by itself.
    fn patrol(&mut self, dt: f32) {
        for armour in &mut self.armours {
            armour.walk(dt);
        }
        for lift in &mut self.lifts {
            if lift.run(dt) {
                self.events.push(Event::LiftStopped { at: lift.at });
            }
        }
        if let Some(goose) = &mut self.goose {
            goose.fly(dt);
            if goose.has_left() {
                self.goose = None;
                self.events.push(Event::GooseLeft);
                self.await_goose();
            }
        }
    }

    fn play(&mut self, input: &Input, dt: f32) {
        self.patrol(dt);
        if let (Some((_, _, speed)), None) = (self.skill.goose, &self.goose) {
            self.until_goose -= dt;
            if self.until_goose <= 0.0 {
                let feet = vec2(self.keeper.at.x, self.keeper.stood());
                let goose = Goose::honk(feet, speed);
                self.events.push(Event::GooseCame { at: goose.at });
                self.goose = Some(goose);
            }
        }

        let layout = self.layout();
        let drop = self
            .keeper
            .go(input, layout, &self.lifts, dt, &mut self.events);
        self.keeper.at.y = self.keeper.at.y.min(HEIGHT);
        self.pick_up();
        if let Some(drop) = drop {
            let at = self.keeper.at;
            self.events.push(Event::Landed { at, drop });
        }

        if self.bones.iter().all(|bone| bone.found) {
            self.clear();
        } else if self.skill.falls && drop.is_some_and(|drop| drop > LONG) {
            self.bump(Bumper::Fall);
        } else if let Some(by) = self.met() {
            self.bump(by);
        } else if self.run_clock(dt) {
            self.bump(Bumper::Clock);
        }
    }

    fn pick_up(&mut self) {
        let middle = self.keeper.at - vec2(0.0, KEEPER.y / 2.0);
        let reach = PICK + vec2(0.0, KEEPER.y / 2.0);
        for which in 0..self.bones.len() {
            let bone = self.bones[which];
            let away = (bone.at - middle).abs();
            if !bone.found && away.x < reach.x && away.y < reach.y {
                self.bones[which].found = true;
                let points = self.earn(BONE_WORTH);
                self.events.push(Event::Bone {
                    which,
                    at: bone.at,
                    points,
                });
            }
        }
    }

    /// What the player has walked into, if anything.
    fn met(&self) -> Option<Bumper> {
        if self.keeper.safe > 0.0 {
            return None;
        }
        let feet = self.keeper.at;
        let touches = |at: Vec2, size: Vec2| {
            (feet.x - at.x).abs() < KEEPER.x + size.x
                && feet.y > at.y - size.y
                && at.y > feet.y - KEEPER.y
        };
        if self.armours.iter().any(|it| touches(it.at, ARMOUR)) {
            return Some(Bumper::Armour);
        }
        let goose = self.goose.as_ref()?;
        (goose.honking <= 0.0 && touches(goose.at, GOOSE)).then_some(Bumper::Goose)
    }

    /// Returns whether the time is up.
    fn run_clock(&mut self, dt: f32) -> bool {
        let Some(clock) = &mut self.clock else {
            return false;
        };
        let before = *clock;
        *clock = (before - dt).max(0.0);
        if before > HURRY && *clock <= HURRY {
            self.events.push(Event::Hurry);
        }
        *clock <= 0.0
    }

    fn bump(&mut self, by: Bumper) {
        self.torches = self.torches.saturating_sub(1);
        self.careless = true;
        if by == Bumper::Clock {
            self.clock = self.skill.clock;
        }
        self.events.push(Event::Bumped {
            at: self.keeper.at,
            by,
        });
        if self.torches == 0 {
            self.enter(Phase::Over);
            self.events.push(Event::Over);
        } else {
            self.enter(Phase::Bumped);
        }
    }

    fn clear(&mut self) {
        let careful = if self.careless { 0 } else { CAREFUL_WORTH };
        let seconds = self.clock.unwrap_or_default() as u32;
        let points = self.earn(HALL_WORTH + careful + seconds * SECOND_WORTH);
        self.goose = None;
        self.let_go = false;
        self.enter(Phase::Showing);
        self.events.push(Event::HallCleared { points });
    }
}
