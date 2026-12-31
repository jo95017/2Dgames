//! A whole game: eight patches of sky to clear.

use macroquad::math::{Vec2, vec2};

use super::cat::{CAT, CAT_WORTH, Cat, WOOL, Wool};
use super::events::Event;
use super::lump::{CRUMB_WORTH, Crumb, LUMP_WORTH, Lump, Size, crumble};
use super::rocket::{CRACKER, Cracker, ROCKET, Rocket, SCOOP};
use super::skill::Skill;
use super::sky::{HEIGHT, WIDTH, apart, nearest, wrap};
use crate::shared::random::Random;

pub const PATCHES: usize = 8;

/// Seconds that a new patch, a mouse on its parachute and a cleared patch are shown.
pub const ARRIVING: f32 = 1.8;
pub const FLOATING: f32 = 2.4;
const CLEARED: f32 = 4.0;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.6;

/// Points for clearing the first patch. The second is worth twice as much, and so on.
const CLEARING: u32 = 20;

/// How far from the rocket a new patch's lumps begin.
const CLEAR_OF: f32 = 230.0;
/// Seconds for which a new rocket would be missed by everything if it kept still, and by how
/// much. A place as good as that is waited for this long before the best there is will do.
const FORESIGHT: f32 = 1.8;
const ROOM: f32 = 24.0;

/// What the player is pressing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// From -1 for left to 1 for right.
    pub turn: f32,
    pub thrust: bool,
    pub fire: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A new patch of cheese is coming into view. The rocket can fly, and nothing can hurt it.
    Arriving,
    Flying,
    /// The rocket is lost, and the mouse is on its parachute.
    Floating,
    /// The cheese is gone. There is time to scoop up the last crumbs.
    Cleared,
    Won,
    Over,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    /// Rockets left, with the one in use.
    pub rockets: u32,
    /// From 1 to [`PATCHES`].
    pub patch: usize,
    /// Where the last one was, while the mouse floats.
    pub rocket: Rocket,
    pub lumps: Vec<Lump>,
    pub crumbs: Vec<Crumb>,
    pub crackers: Vec<Cracker>,
    pub cat: Option<Cat>,
    pub wools: Vec<Wool>,
    reload: f32,
    until_cat: f32,
    next_id: u32,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_patch(level, seed, 1)
    }

    /// A game that begins at a later patch, for tests and pictures.
    pub fn at_patch(level: u8, seed: u64, patch: usize) -> Self {
        let skill = Skill::new(level);
        let patch = patch.clamp(1, PATCHES);
        let mut world = Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            rockets: skill.rockets,
            patch,
            rocket: Rocket::new(vec2(WIDTH, HEIGHT) / 2.0, 0.0),
            lumps: Vec::new(),
            crumbs: Vec::new(),
            crackers: Vec::new(),
            cat: None,
            wools: Vec::new(),
            reload: 0.0,
            until_cat: 0.0,
            next_id: 0,
            random: Random::new(seed ^ (patch as u64) << 32 ^ u64::from(level) << 40),
            events: Vec::new(),
        };
        world.begin_patch();
        world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Over) && self.phase_time > ENDING
    }

    /// Whether there is a rocket to fly.
    pub fn is_flying(&self) -> bool {
        matches!(
            self.phase,
            Phase::Arriving | Phase::Flying | Phase::Cleared | Phase::Won
        )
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

    fn begin_patch(&mut self) {
        let along = (self.patch - 1) as f32 / (PATCHES - 1) as f32;
        let (first, last) = self.skill.lumps;
        let count = (first + (last - first) * along).round() as usize;
        let (slow, fast) = self.skill.speed;
        let heat = 1.0 + 0.25 * along;
        while self.lumps.len() < count {
            let at = vec2(
                self.random.range(0.0, WIDTH),
                self.random.range(0.0, HEIGHT),
            );
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let velocity = way * self.random.range(slow, fast) * heat;
            let to = apart(self.rocket.at, at);
            // The rocket may be moving, so there is room all round it.
            let (near, _) = nearest(to, velocity, ARRIVING + 1.5);
            if to.length() > CLEAR_OF && near > Size::Big.radius() + ROCKET + ROOM {
                let lump = self.lump(at, velocity, Size::Big);
                self.lumps.push(lump);
            }
        }
        self.wools.clear();
        self.cat = None;
        self.await_cat();
        self.enter(Phase::Arriving);
        self.events.push(Event::PatchBegan);
    }

    fn lump(&mut self, at: Vec2, velocity: Vec2, size: Size) -> Lump {
        self.next_id += 1;
        Lump {
            at: wrap(at),
            velocity,
            size,
            angle: self.random.range(0.0, std::f32::consts::TAU),
            spin: self.random.spread(0.8) * size.haste(),
            id: self.next_id,
        }
    }

    fn await_cat(&mut self) {
        let (soonest, latest) = self.skill.cat.unwrap_or_default();
        self.until_cat = self.random.range(soonest, latest);
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        self.reload = (self.reload - dt).max(0.0);

        for lump in &mut self.lumps {
            lump.drift(dt);
        }
        for crumb in &mut self.crumbs {
            crumb.at = wrap(crumb.at + crumb.velocity * dt);
            crumb.left -= dt;
        }
        for cracker in &mut self.crackers {
            cracker.at = wrap(cracker.at + cracker.velocity * dt);
            cracker.left -= dt;
        }
        for wool in &mut self.wools {
            wool.at = wrap(wool.at + wool.velocity * dt);
            wool.left -= dt;
        }
        self.crumbs.retain(|crumb| crumb.left > 0.0);
        self.crackers.retain(|cracker| cracker.left > 0.0);
        self.wools.retain(|wool| wool.left > 0.0);

        if self.is_flying() {
            self.fly(input, dt);
        }
        self.work_cat(dt);
        self.burst();

        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => {
                self.rocket.safe = self.rocket.safe.max(1.0);
                self.enter(Phase::Flying);
            }
            Phase::Flying => {
                // Breaking the last lump counts, even with a bump in the same step.
                if self.lumps.is_empty() {
                    self.clear();
                } else if self.is_hit() {
                    self.bump();
                }
            }
            Phase::Floating if self.phase_time > FLOATING => self.launch(),
            Phase::Cleared if self.phase_time > CLEARED => {
                self.patch += 1;
                self.begin_patch();
            }
            _ => {}
        }
    }

    fn fly(&mut self, input: &Input, dt: f32) {
        let turn = if input.turn.is_finite() {
            input.turn.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        self.rocket.safe = (self.rocket.safe - dt).max(0.0);
        self.rocket.fly(turn, input.thrust, &self.skill, dt);

        if input.fire && self.reload <= 0.0 && self.crackers.len() < self.skill.crackers {
            self.crackers.push(self.rocket.cracker());
            self.reload = self.skill.reload;
            self.events.push(Event::Fired);
        }

        let mut i = 0;
        while i < self.crumbs.len() {
            let at = self.crumbs[i].at;
            if apart(self.rocket.at, at).length() < SCOOP {
                self.crumbs.remove(i);
                let points = self.earn(CRUMB_WORTH);
                self.events.push(Event::Scooped { at, points });
            } else {
                i += 1;
            }
        }
    }

    fn work_cat(&mut self, dt: f32) {
        if self.phase != Phase::Flying && self.cat.is_none() {
            return;
        }
        let Some(cat) = &mut self.cat else {
            self.until_cat -= dt;
            if self.skill.cat.is_some() && self.until_cat <= 0.0 {
                self.cat = Some(Cat::enter(&mut self.random));
                self.events.push(Event::CatCame);
            }
            return;
        };
        cat.fly(dt);
        if cat.has_left() {
            self.cat = None;
            self.events.push(Event::CatLeft);
            self.await_cat();
        } else if cat.until_throw <= 0.0 {
            cat.until_throw = self.skill.throws;
            let inside = (0.0..WIDTH).contains(&cat.at.x);
            if inside && self.phase == Phase::Flying {
                let wool = cat.throw(&self.rocket, &self.skill, &mut self.random);
                self.wools.push(wool);
                self.events.push(Event::CatThrew {
                    at: wool.at,
                    velocity: wool.velocity,
                });
            }
        }
    }

    /// Lets every cracker break whatever it has reached.
    fn burst(&mut self) {
        let mut i = 0;
        while i < self.crackers.len() {
            let at = self.crackers[i].at;
            let near = |to: Vec2, radius: f32| apart(at, to).length() < radius + CRACKER;
            if let Some(k) = self
                .lumps
                .iter()
                .position(|lump| near(lump.at, lump.size.radius()))
            {
                let way = self.crackers[i].velocity;
                self.split(k, way);
            } else if let Some(k) = self.wools.iter().position(|wool| near(wool.at, WOOL)) {
                let wool = self.wools.remove(k);
                self.events.push(Event::WoolBurst { at: wool.at });
            } else if let Some(cat) = self.cat.filter(|cat| cat.at.distance(at) < CAT + CRACKER) {
                self.cat = None;
                let points = self.earn(CAT_WORTH);
                self.events.push(Event::CatHit { at: cat.at, points });
                self.await_cat();
            } else {
                i += 1;
                continue;
            }
            self.crackers.remove(i);
        }
    }

    /// The halves go off to either side of the way that the cracker came.
    fn split(&mut self, index: usize, way: Vec2) {
        let lump = self.lumps.remove(index);
        let points = self.earn(LUMP_WORTH);
        self.events.push(Event::Broken {
            at: lump.at,
            size: lump.size,
            points,
        });
        let Some(half) = lump.size.half() else {
            let crumbs = crumble(&lump, &mut self.random);
            self.crumbs.extend(crumbs);
            return;
        };
        let (slow, fast) = self.skill.speed;
        let along = way.try_normalize().unwrap_or(Vec2::Y);
        for side in [-1.0, 1.0] {
            let turn = Vec2::from_angle(side * self.random.range(0.5, 1.3)).rotate(along);
            let speed = self.random.range(slow, fast) * half.haste();
            let velocity = (turn * speed + lump.velocity * 0.4).clamp_length_max(fast * 2.0);
            let at = lump.at + along.perp() * side * half.radius() * 0.6;
            let half = self.lump(at, velocity, half);
            self.lumps.push(half);
        }
    }

    fn is_hit(&self) -> bool {
        let near = |to: Vec2, radius: f32| apart(self.rocket.at, to).length() < radius + ROCKET;
        // The corners of a lump are cut a little, in the player's favour.
        self.rocket.safe <= 0.0
            && (self
                .lumps
                .iter()
                .any(|lump| near(lump.at, lump.size.radius() * 0.92))
                || self.wools.iter().any(|wool| near(wool.at, WOOL))
                // The cat does not come round the edges, and may be out of sight beyond one.
                || self
                    .cat
                    .is_some_and(|cat| cat.at.distance(self.rocket.at) < CAT + ROCKET))
    }

    fn bump(&mut self) {
        self.rockets = self.rockets.saturating_sub(1);
        self.rocket.thrusting = false;
        self.events.push(Event::Bumped { at: self.rocket.at });
        if self.rockets == 0 {
            self.enter(Phase::Over);
            self.events.push(Event::Over);
        } else {
            self.enter(Phase::Floating);
        }
    }

    /// Sends out another rocket, where nothing will come for a while.
    fn launch(&mut self) {
        let mut best = (self.rocket.at, f32::MIN);
        for i in 0..160 {
            // The middle first, and then anywhere.
            let at = match i {
                0 => vec2(WIDTH, HEIGHT) / 2.0,
                _ => vec2(
                    self.random.range(80.0, WIDTH - 80.0),
                    self.random.range(80.0, HEIGHT - 80.0),
                ),
            };
            let room = self.room_at(at);
            if room > best.1 {
                best = (at, room);
            }
            if room > ROOM {
                break;
            }
        }
        self.wools.clear();
        self.rocket = Rocket::new(best.0, self.skill.safe);
        self.enter(Phase::Flying);
        self.events.push(Event::RocketReady { at: best.0 });
    }

    /// By how much everything would miss a rocket that kept still here for a while.
    fn room_at(&self, at: Vec2) -> f32 {
        let miss = |from: Vec2, velocity: Vec2, radius: f32| {
            nearest(apart(at, from), velocity, FORESIGHT).0 - radius - ROCKET
        };
        let lumps = self
            .lumps
            .iter()
            .map(|lump| miss(lump.at, lump.velocity, lump.size.radius()));
        let cat = self
            .cat
            .iter()
            .map(|cat| miss(cat.at, cat.velocity(), CAT + 40.0));
        lumps.chain(cat).fold(f32::INFINITY, f32::min)
    }

    fn clear(&mut self) {
        let points = self.earn(CLEARING * self.patch as u32);
        self.events.push(Event::PatchCleared { points });
        self.cat = None;
        self.wools.clear();
        if self.patch == PATCHES {
            self.enter(Phase::Won);
            self.events.push(Event::Won);
        } else {
            self.enter(Phase::Cleared);
        }
    }
}
