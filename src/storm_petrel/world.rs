//! One game: the mission from the first launch to the last landing.

mod combat;
mod flight;

use macroquad::math::{Vec2, vec2};

use super::aircraft::{self, Aircraft, Flight};
use super::course::{Course, FINISH, Stage};
use super::enemies::{Enemy, Kind};
use super::events::{Event, Loss};
use super::skill::Skill;
use super::weapons::{Bomb, Missile, Shot};
use super::{Input, autopilot};
use crate::shared::random::Random;

/// Aircraft, and pilots, at the start of a game.
pub const LIVES: u32 = 3;

/// The *Fulmar*'s deck.
pub const DECK_HEIGHT: f32 = 64.0;
pub const DECK_HALF: f32 = 290.0;
pub const SHIP_SPEED: f32 = 45.0;

/// The gentlest landing that still breaks something: how fast the aircraft may sink,
/// and how fast it may slide along the deck.
pub const SOFT_SINK: f32 = 95.0;
pub const SOFT_SLIDE: f32 = 75.0;

/// Speed into the ground at which the aircraft breaks up at once.
const FATAL_IMPACT: f32 = 360.0;

const COMBO_TIME: f32 = 4.5;
const TOP_COMBO: u32 = 8;

const PILOT_BONUS: u32 = 1500;
const DOMES_BONUS: u32 = 3000;

/// Places that send a formation.
const PATROLS: [f32; 8] = [
    6_200.0, 16_600.0, 24_000.0, 34_000.0, 47_000.0, 54_500.0, 62_300.0, 73_600.0,
];

/// How far ahead a peak still hides the aircraft behind it.
const MASKING: f32 = 600.0;

/// How much nearer each standing mast brings the patrols beyond the islands.
const MAST_WARNING: f32 = 500.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// On the deck, waiting to lift off.
    Ready,
    Flying,
    /// The aircraft is gone. The next one comes when the time runs out.
    Lost {
        how: Loss,
        left: f32,
    },
    Landed,
    Over,
}

/// The *Fulmar*.
#[derive(Debug, Clone, Copy)]
pub struct Ship {
    pub x: f32,
    pub vel: f32,
    /// True once she is waiting at the end of the route.
    pub home: bool,
}

/// What the player did, for the debrief.
#[derive(Debug, Clone, Default)]
pub struct Tally {
    pub kills: u32,
    pub domes: u32,
    pub masts: u32,
    pub near_misses: u32,
    pub best_combo: u32,
    /// Extra points added at the end, with their names.
    pub bonuses: Vec<(&'static str, u32)>,
}

/// What a bomb dropped now would do.
pub struct Sight {
    /// Where it would go off.
    pub at: Vec2,
    /// Places in [`World::enemies`] of everything it would damage.
    pub hits: Vec<usize>,
}

pub struct World {
    pub skill: Skill,
    pub course: Course,
    pub time: f32,
    pub phase: Phase,
    pub aircraft: Aircraft,
    /// Aircraft left, counting the one being flown.
    pub airframes: u32,
    pub pilots: u32,
    pub ship: Ship,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub bombs: Vec<Bomb>,
    pub missiles: Vec<Missile>,
    /// The pilot, under a parachute.
    pub parachute: Option<Vec2>,
    pub score: u32,
    pub combo: u32,
    pub combo_left: f32,
    pub stage: Stage,
    pub tally: Tally,
    pub masts_total: u32,
    /// Seconds until the next storm formation.
    pub next_fighters: f32,
    events: Vec<Event>,
    random: Random,
    patrols_sent: usize,
    launches: u32,
    seed: u64,
    was_sonic: bool,
    was_low: bool,
    held: Input,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        let skill = Skill::new(level);
        let course = Course::new(&skill, seed);
        let mut random = Random::new(seed);

        let enemies: Vec<Enemy> = course
            .posts
            .iter()
            .map(|post| Enemy::new(post.kind, vec2(post.x, post.y), &mut random))
            .collect();
        let masts_total = enemies.iter().filter(|e| e.kind == Kind::Mast).count() as u32;

        Self {
            skill,
            course,
            time: 0.0,
            phase: Phase::Ready,
            aircraft: Aircraft::new(vec2(0.0, DECK_HEIGHT + aircraft::WHEELS), &skill),
            airframes: LIVES,
            pilots: LIVES,
            ship: Ship {
                x: 60.0,
                vel: SHIP_SPEED,
                home: false,
            },
            enemies,
            shots: Vec::new(),
            bombs: Vec::new(),
            missiles: Vec::new(),
            parachute: None,
            score: 0,
            combo: 1,
            combo_left: 0.0,
            stage: Stage::Sea,
            tally: Tally::default(),
            masts_total,
            next_fighters: 0.0,
            events: Vec::new(),
            random,
            patrols_sent: 0,
            launches: 0,
            seed,
            was_sonic: false,
            was_low: false,
            held: Input::default(),
        }
    }

    /// Puts a flying aircraft at a place on the route, for tests and captures.
    pub fn start_at(&mut self, x: f32) {
        self.relaunch(x);
        self.patrols_sent = PATROLS.iter().filter(|at| **at < x).count();
        self.events.clear();
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn masts_standing(&self) -> u32 {
        self.masts_total - self.tally.masts
    }

    /// Seconds between storm formations. Every mast left standing shortens it.
    pub fn fighter_delay(&self) -> f32 {
        (15.0 - 2.2 * self.masts_standing() as f32).max(5.0)
    }

    /// Whether enemy radar can see the aircraft. Flying low hides it, and so does a
    /// peak just ahead that stands taller than it flies.
    pub fn is_visible(&self) -> bool {
        let pos = self.aircraft.pos;
        self.height() > aircraft::RADAR_FLOOR
            && self.course.highest(pos.x + 60.0, pos.x + MASKING) < pos.y
    }

    /// Height of the wheels over whatever is below.
    pub fn height(&self) -> f32 {
        let pos = self.aircraft.pos;
        let below = if self.over_deck() {
            DECK_HEIGHT
        } else {
            self.course.surface(pos.x)
        };
        (pos.y - aircraft::WHEELS - below).max(0.0)
    }

    /// Whether a missile is still on its way towards the aircraft.
    pub fn missile_coming(&self) -> bool {
        self.missiles.iter().any(|missile| {
            let gap = missile.pos - self.aircraft.pos;
            gap.dot(missile.vel() - self.aircraft.vel) < 0.0
        })
    }

    /// Progress of the radar nearest to firing, from 0 to 1.
    pub fn lock(&self) -> f32 {
        self.enemies.iter().fold(0.0, |most, e| e.lock.max(most))
    }

    /// Fuel that getting home would burn at the throttle set now.
    pub fn fuel_home(&self) -> f32 {
        self.aircraft.fuel_for(FINISH - self.aircraft.pos.x)
    }

    pub fn progress(&self) -> f32 {
        (self.aircraft.pos.x / FINISH).clamp(0.0, 1.0)
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Landed | Phase::Over)
    }

    pub fn over_deck(&self) -> bool {
        (self.aircraft.pos.x - self.ship.x).abs() < DECK_HALF
    }

    /// Lets the autopilot choose the next input.
    pub fn autopilot(&self) -> Input {
        autopilot::fly(self)
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.move_ship(dt);

        match self.phase {
            Phase::Ready => self.wait_on_deck(input, dt),
            Phase::Flying => self.fly(input, dt),
            Phase::Lost { how, left } => self.wait_for_aircraft(how, left - dt),
            Phase::Landed => {
                self.aircraft.pos.x += self.ship.vel * dt;
                self.aircraft.vel = vec2(self.ship.vel, 0.0);
            }
            Phase::Over => {}
        }

        if let Some(pilot) = &mut self.parachute {
            pilot.y = (pilot.y - 42.0 * dt).max(self.course.surface(pilot.x));
            pilot.x += 12.0 * dt;
        }

        self.combo_left = (self.combo_left - dt).max(0.0);
        if self.combo_left == 0.0 {
            self.combo = 1;
        }

        self.send_fighters(dt);
        self.move_enemies(dt);
        self.move_shots(dt);
        self.move_bombs(dt);
        self.move_missiles(dt);
        self.held = *input;
    }

    fn move_ship(&mut self, dt: f32) {
        let x = self.aircraft.pos.x;
        if !self.ship.home && x > self.ship.x + 4_000.0 {
            self.ship = Ship {
                x: FINISH,
                vel: 0.0,
                home: true,
            };
        }
        if self.ship.home && x > FINISH - 3_000.0 {
            self.ship.vel = SHIP_SPEED;
        }
        self.ship.x += self.ship.vel * dt;
    }

    fn wait_on_deck(&mut self, input: &Input, dt: f32) {
        self.aircraft.pos.x += self.ship.vel * dt;
        self.aircraft.vel = vec2(self.ship.vel, 0.0);

        if input.climb > 0.0 {
            self.aircraft.flight = Flight::Flying;
            self.aircraft.vel.y = 30.0;
            self.phase = Phase::Flying;
            self.events.push(Event::Lifted);
        }
    }

    fn wait_for_aircraft(&mut self, how: Loss, left: f32) {
        if left > 0.0 {
            self.phase = Phase::Lost { how, left };
            return;
        }

        self.parachute = None;
        if self.airframes == 0 {
            self.phase = Phase::Over;
            self.events.push(Event::GameOver);
            return;
        }

        // A saved pilot takes over close by; a new one starts the stage again.
        let x = self.aircraft.pos.x;
        let from = match how {
            Loss::Ejected => x - 300.0,
            Loss::Crashed => Stage::at(x).start(),
        };
        self.relaunch(from.clamp(400.0, FINISH - 2_500.0));
        self.events.push(Event::Relaunched);
    }

    /// Brings in a fresh aircraft, already flying, with fuel for the rest of the trip.
    fn relaunch(&mut self, x: f32) {
        let ahead = (FINISH - x) / FINISH;
        let floor = self.course.highest(x - 100.0, x + 500.0);

        let mut fresh = Aircraft::new(vec2(x, floor + 130.0), &self.skill);
        fresh.flight = Flight::Flying;
        fresh.throttle = 0.5;
        fresh.vel.x = 0.5 * aircraft::TOP_SPEED;
        fresh.fuel = (25.0 + 90.0 * ahead).min(aircraft::FULL_FUEL);
        fresh.shielded = 3.0;

        self.aircraft = fresh;
        self.phase = Phase::Flying;
        self.shots.clear();
        self.missiles.clear();
        self.enemies.retain(|enemy| enemy.kind != Kind::Fighter);
        self.was_low = false;
        self.stage = Stage::at(x);
    }
}
