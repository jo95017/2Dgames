//! A whole game: eight runs down eight mountains, against four other kittens.

use super::autopilot::{Driver, Traits};
use super::course::{Course, RAMP, WIDTH};
use super::events::Event;
use super::skill::Skill;
use super::sled::{Sled, TRAY};
use crate::shared::random::Random;

pub const RUNS: usize = 8;
/// Kittens besides the player.
pub const RIVALS: usize = 4;

/// Trays at the start.
const TRAYS: u32 = 3;

/// Seconds before the off, and that the end of a run and of a game are shown.
pub const READY: f32 = 3.0;
pub const SHOWN: f32 = 4.0;
pub const ENDING: f32 = 2.0;

/// Points before the skill level multiplies them: for each place, and for a pair of flags.
const PLACES: [u32; RIVALS + 1] = [500, 350, 240, 150, 80];
const FLAGS: u32 = 10;

/// From one tray to the next on the starting line.
const ABREAST: f32 = 84.0;
/// The others slow to this share of their speed when the player is this far behind.
const FAR_BEHIND: f32 = 500.0;
const WAITING: f32 = 0.6;
/// How fast a bump pushes trays apart.
const SHOVE: f32 = 90.0;

/// What the player holds down. -1 is left or down, 1 is right or up.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub across: f32,
    pub upward: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// On the starting line.
    Ready,
    Racing,
    /// The player is home, and did well enough.
    Home,
    /// A tray is spent, and the same run is tried again.
    Short,
    Won,
    Lost,
}

/// Another kitten.
#[derive(Debug, Clone)]
pub struct Rival {
    pub sled: Sled,
    /// Its place, once it is home.
    pub place: Option<usize>,
    driver: Driver,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    /// Seconds since the off.
    pub run_time: f32,
    pub score: u32,
    pub trays: u32,
    /// Which run, from 1.
    pub number: usize,
    pub course: Course,
    pub player: Sled,
    /// The player's place, once home.
    pub place: Option<usize>,
    pub rivals: Vec<Rival>,
    /// For each pair of flags, whether the player went between them. None if not yet reached.
    pub passed: Vec<Option<bool>>,
    /// Points from flags on this try, which are lost if the run must be done again.
    flags: u32,
    seed: u64,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_run(level, seed, 1)
    }

    /// A game that begins at a later run, for tests and pictures.
    pub fn at_run(level: u8, seed: u64, number: usize) -> Self {
        let skill = Skill::new(level);
        let number = number.clamp(1, RUNS);
        let seed = seed ^ u64::from(level) << 40;
        let mut world = Self {
            skill,
            phase: Phase::Ready,
            phase_time: 0.0,
            time: 0.0,
            run_time: 0.0,
            score: 0,
            trays: TRAYS,
            number,
            course: mountain(&skill, seed, number),
            player: Sled::new(WIDTH / 2.0, 0.0, 1.0),
            place: None,
            rivals: Vec::new(),
            passed: Vec::new(),
            flags: 0,
            seed,
            random: Random::new(seed ^ (number as u64) << 24 ^ 0x7ea),
            events: Vec::new(),
        };
        world.line_up();
        world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// The player's place now, from 1.
    pub fn standing(&self) -> usize {
        let ahead = |rival: &&Rival| match (rival.place, self.place) {
            (Some(theirs), Some(mine)) => theirs < mine,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => rival.sled.along > self.player.along,
        };
        1 + self.rivals.iter().filter(ahead).count()
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Ready if self.phase_time > READY => {
                self.enter(Phase::Racing);
                self.events.push(Event::Go);
            }
            Phase::Ready => {}
            Phase::Racing => self.race(input, dt),
            Phase::Home | Phase::Short => {
                // The others, and the player's own tray, slide to a stop beyond the line.
                self.slide(&Input::default(), dt);
                if self.phase_time > SHOWN {
                    self.go_on();
                }
            }
            Phase::Won | Phase::Lost => {}
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    fn go_on(&mut self) {
        if self.phase == Phase::Home {
            if self.number == RUNS {
                self.enter(Phase::Won);
                self.events.push(Event::Won);
                return;
            }
            self.number += 1;
            self.course = mountain(&self.skill, self.seed, self.number);
        } else if self.trays == 0 {
            self.enter(Phase::Lost);
            self.events.push(Event::Lost);
            return;
        }
        self.line_up();
    }

    /// Puts everyone on the starting line, with the player in the middle.
    fn line_up(&mut self) {
        let middle = WIDTH / 2.0;
        self.player = Sled::new(middle, 0.0, 1.0);
        self.place = None;
        self.passed = vec![None; self.course.gates.len()];
        self.flags = 0;
        self.run_time = 0.0;
        let (slow, fast) = self.skill.rivals;
        self.rivals = [-2.0, -1.0, 1.0, 2.0]
            .iter()
            .enumerate()
            .map(|(k, lane)| {
                // Each kitten is always about as fast as it was, so the player gets to know it.
                let share = k as f32 / (RIVALS - 1) as f32;
                let pace = slow + (fast - slow) * share + self.random.spread(0.015);
                let traits = Traits::rival(k, &self.skill);
                Rival {
                    sled: Sled::new(middle + lane * ABREAST, 0.0, pace),
                    place: None,
                    driver: Driver::new(traits, self.random.unit().to_bits().into()),
                }
            })
            .collect();
        self.enter(Phase::Ready);
        self.events.push(Event::RunStarted);
    }

    fn race(&mut self, input: &Input, dt: f32) {
        let before = self.ahead();
        self.slide(input, dt);
        let after = self.ahead();
        for who in 0..RIVALS {
            match (before[who], after[who]) {
                (true, false) => self.events.push(Event::Overtook { who }),
                (false, true) => self.events.push(Event::OvertakenBy { who }),
                _ => {}
            }
        }

        let home = self.rivals.iter().filter(|r| r.place.is_some()).count();
        if RIVALS - home < self.skill.to_beat {
            self.trays -= 1;
            self.score -= self.flags;
            self.enter(Phase::Short);
            self.events.push(Event::FellShort);
        } else if self.player.along >= self.course.length {
            let place = home + 1;
            self.place = Some(place);
            let points = PLACES[place - 1] * self.skill.points();
            self.score += points;
            self.enter(Phase::Home);
            self.events.push(Event::Finished { place, points });
        }
    }

    /// Which of the others are ahead of the player.
    fn ahead(&self) -> [bool; RIVALS] {
        std::array::from_fn(|k| self.rivals[k].sled.along > self.player.along)
    }

    fn slide(&mut self, input: &Input, dt: f32) {
        self.run_time += dt;
        let last = self.player.along;
        self.slide_one(None, input, dt);
        if self.phase == Phase::Racing {
            self.pass_gates(last);
        }
        for who in 0..RIVALS {
            let input = self.drive(who);
            self.slide_one(Some(who), &input, dt);
            self.welcome(who);
        }
        self.bump();
    }

    /// What one of the others holds down.
    fn drive(&mut self, who: usize) -> Input {
        let player = self.player.clone();
        let rival = &mut self.rivals[who];
        if rival.place.is_some() {
            return Input::default();
        }
        let blocked = self.skill.block.then_some(&player);
        rival.driver.decide(
            &rival.sled,
            &self.skill,
            &self.course,
            blocked,
            self.run_time,
        )
    }

    fn slide_one(&mut self, who: Option<usize>, input: &Input, dt: f32) {
        let waits = self.skill.wait && self.phase == Phase::Racing;
        let player_along = self.player.along;
        let sled = match who {
            None => &mut self.player,
            Some(k) => &mut self.rivals[k].sled,
        };
        let last = sled.along;

        // Beyond the line there is only soft snow to stop in.
        if sled.along >= self.course.length {
            sled.speed = (sled.speed - self.skill.speed * dt).max(0.0);
            sled.along += sled.speed * dt;
            return;
        }

        let waiting = waits && who.is_some() && sled.along - player_along > FAR_BEHIND;
        let own = sled.pace;
        if waiting {
            sled.pace *= WAITING;
        }
        let slid = sled.slide(input, &self.skill, &self.course, dt);
        sled.pace = own;
        if slid.landed {
            self.events.push(Event::Landed { who });
        }
        if slid.into_deep_snow && who.is_none() {
            self.events.push(Event::IntoDeepSnow);
        }

        let (now, x) = (sled.along, sled.x);
        let crossed = |along: f32| last < along && now >= along;
        let on_ramp = |ramp: &super::course::Ramp| crossed(ramp.along) && (x - ramp.x).abs() < RAMP;
        if !sled.is_flying() && !sled.is_tumbling() && self.course.ramps.iter().any(on_ramp) {
            sled.take_off();
            self.events.push(Event::TookOff { who });
        }
        if sled.can_be_hit() {
            let time = self.run_time;
            let hit = self.course.things.iter().find(|thing| {
                let (dx, dy) = (thing.at(time) - x, thing.along - now);
                dx.hypot(dy) < thing.kind.radius() + TRAY
            });
            if let Some(thing) = hit {
                sled.tumble();
                let on = thing.kind;
                self.events.push(Event::Tumbled { who, on });
            }
        }
    }

    fn pass_gates(&mut self, last: f32) {
        let (now, x) = (self.player.along, self.player.x);
        for (gate, flags) in self.course.gates.iter().enumerate() {
            if self.passed[gate].is_some() || last >= flags.along || now < flags.along {
                continue;
            }
            let between = (x - flags.x).abs() < flags.half;
            self.passed[gate] = Some(between);
            if between {
                let points = FLAGS * self.skill.points();
                self.score += points;
                self.flags += points;
                self.player.boost();
                self.events.push(Event::ThroughGate { gate, points });
            } else {
                self.events.push(Event::MissedGate { gate });
            }
        }
    }

    /// Gives a place to one of the others that has crossed the line. Those that cross after
    /// the player come after them.
    fn welcome(&mut self, who: usize) {
        if self.rivals[who].place.is_none() && self.rivals[who].sled.along >= self.course.length {
            let home = self.rivals.iter().filter(|r| r.place.is_some()).count();
            self.rivals[who].place = Some(home + 1 + usize::from(self.place.is_some()));
            self.events.push(Event::Home { who });
        }
    }

    /// Pushes trays apart that touch. Those in the air or in a heap are left alone.
    fn bump(&mut self) {
        for one in 0..=RIVALS {
            for two in 0..one {
                let (a, b) = (self.sled(one).clone(), self.sled(two).clone());
                let busy = |sled: &Sled| sled.is_flying() || sled.is_tumbling();
                let (dx, dy) = (b.x - a.x, b.along - a.along);
                let apart = dx.hypot(dy);
                if apart >= 2.0 * TRAY || busy(&a) || busy(&b) {
                    continue;
                }
                // Side by side as a rule, so that nobody is stopped from behind.
                let side = if dx == 0.0 { 1.0 } else { dx.signum() };
                let wide = (4.0 * TRAY * TRAY - dy * dy).max(0.0).sqrt();
                let push = (wide - dx.abs()) / 2.0;
                let hard = ((a.sideways - b.sideways) * side / SHOVE).clamp(0.0, 1.0);
                for (who, way) in [(one, -side), (two, side)] {
                    self.sled_mut(who).nudge(way * push, way * SHOVE);
                }
                // The player is the last in this order, so `two` is always one of the others.
                self.events.push(Event::Bumped {
                    who: (one < RIVALS).then_some(one),
                    with: two,
                    hard,
                });
            }
        }
    }

    /// The others by number, and then the player.
    fn sled(&self, who: usize) -> &Sled {
        self.rivals
            .get(who)
            .map_or(&self.player, |rival| &rival.sled)
    }

    fn sled_mut(&mut self, who: usize) -> &mut Sled {
        match self.rivals.get_mut(who) {
            Some(rival) => &mut rival.sled,
            None => &mut self.player,
        }
    }
}

/// The same run is always the same mountain, so that another try is a fair one.
fn mountain(skill: &Skill, seed: u64, number: usize) -> Course {
    let share = (number - 1) as f32 / (RUNS - 1) as f32;
    let mut random = Random::new(seed ^ (number as u64) << 32);
    Course::new(skill, share, &mut random)
}
