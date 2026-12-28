//! One game: the mission from the first launch to the last landing.

use macroquad::math::{Vec2, vec2};

use super::aircraft::{self, Aircraft, Damage, Flight};
use super::course::{Course, FINISH, Stage};
use super::enemies::{Enemy, Fire, Formation, Kind, Target};
use super::events::{Blast, Event, Loss};
use super::random::{Random, noise};
use super::skill::Skill;
use super::weapons::{self, Bomb, Missile, Pass, Rocket, Shell, Shot};
use super::{Input, autopilot};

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

/// Places that send a formation, and whether it comes from behind.
const PATROLS: [(f32, bool); 4] = [
    (9_800.0, false),
    (31_000.0, false),
    (61_800.0, false),
    (74_600.0, true),
];

/// How much nearer each standing mast brings the last patrol.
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
    pub rockets: Vec<Rocket>,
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
            aircraft: Aircraft::new(vec2(0.0, DECK_HEIGHT + aircraft::WHEELS)),
            airframes: LIVES,
            pilots: LIVES,
            ship: Ship {
                x: 60.0,
                vel: SHIP_SPEED,
                home: false,
            },
            enemies,
            shots: Vec::new(),
            rockets: Vec::new(),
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
            seed,
            was_sonic: false,
            was_low: false,
            held: Input::default(),
        }
    }

    /// Puts a flying aircraft at a place on the route, for tests and captures.
    pub fn start_at(&mut self, x: f32) {
        self.relaunch(x);
        self.patrols_sent = PATROLS.iter().filter(|(at, _)| *at < x).count();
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

    /// Whether enemy radar can see the aircraft.
    pub fn is_visible(&self) -> bool {
        self.height() > aircraft::RADAR_FLOOR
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

    /// Progress of the launcher nearest to firing, from 0 to 1.
    pub fn lock(&self) -> f32 {
        self.enemies.iter().fold(0.0, |most, e| e.lock.max(most))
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
        self.move_rockets(dt);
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
        let roof = self.course.lowest_roof(x - 100.0, x + 500.0);

        let mut fresh = Aircraft::new(vec2(x, (floor + 130.0).min((floor + roof) / 2.0)));
        fresh.flight = Flight::Flying;
        fresh.throttle = 0.5;
        fresh.vel.x = 0.5 * aircraft::TOP_SPEED;
        fresh.fuel = (25.0 + 90.0 * ahead).min(aircraft::FULL_FUEL);
        fresh.shielded = 3.0;

        self.aircraft = fresh;
        self.phase = Phase::Flying;
        self.shots.clear();
        self.missiles.clear();
        self.enemies.retain(|enemy| enemy.formation.is_none());
        self.was_low = false;
        self.stage = Stage::at(x);
    }

    // --- flying --------------------------------------------------------------

    fn fly(&mut self, input: &Input, dt: f32) {
        let near_deck = self.over_deck() && self.aircraft.pos.y < DECK_HEIGHT + 260.0;
        let drift = if near_deck { self.ship.vel } else { 0.0 };
        let gust = if self.stage == Stage::Storm {
            noise(self.seed + 9, self.time * 0.9) * 34.0
        } else {
            0.0
        };

        let had_fuel = self.aircraft.fuel > 0.0;
        self.aircraft.fly(input, drift, gust, dt);

        // The route ends just past the ship.
        let end = self.ship.x + 1_500.0;
        if self.ship.home && self.aircraft.pos.x > end {
            self.aircraft.pos.x = end;
        }
        self.aircraft.pos.x = self.aircraft.pos.x.max(-600.0);

        self.watch_instruments(had_fuel);
        self.eject(input, dt);
        self.fire(input, dt);
        self.check_ground();
        self.check_collisions();
        self.check_hull();

        let stage = Stage::at(self.aircraft.pos.x);
        if stage > self.stage {
            self.stage = stage;
            self.events.push(Event::StageEntered(stage));
            if stage == Stage::Storm {
                self.next_fighters = self.fighter_delay() * 0.6;
            }
        }
    }

    fn watch_instruments(&mut self, had_fuel: bool) {
        let sonic = self.aircraft.vel.x > aircraft::SONIC_SPEED;
        if sonic && !self.was_sonic {
            self.events.push(Event::SonicBoom);
        }
        // Falls back only once clearly slower, so the boom cannot stutter.
        if sonic || self.aircraft.vel.x < aircraft::SONIC_SPEED - 40.0 {
            self.was_sonic = sonic;
        }

        if self.aircraft.fuel < aircraft::LOW_FUEL && !self.was_low {
            self.was_low = true;
            self.events.push(Event::LowFuel);
        }
        if had_fuel && self.aircraft.fuel <= 0.0 {
            self.events.push(Event::Flameout);
        }
    }

    fn eject(&mut self, input: &Input, dt: f32) {
        if self.phase != Phase::Flying {
            return;
        }

        self.aircraft.eject_held = if input.eject {
            self.aircraft.eject_held + dt
        } else {
            0.0
        };
        if self.aircraft.eject_held < aircraft::EJECT_HOLD {
            return;
        }

        let at = self.aircraft.pos;
        self.parachute = Some(at + vec2(0.0, 60.0));
        self.events.push(Event::Ejected { at });
        self.lose_aircraft(Loss::Ejected);
    }

    fn lose_aircraft(&mut self, how: Loss) {
        if self.phase != Phase::Flying {
            return;
        }

        let at = self.aircraft.pos;
        self.events.push(Event::Explosion {
            at,
            size: Blast::Large,
        });
        self.airframes -= 1;
        if how == Loss::Crashed {
            self.pilots -= 1;
        }
        self.combo = 1;
        self.phase = Phase::Lost { how, left: 2.6 };
        self.events.push(Event::AircraftLost(how));
    }

    fn check_hull(&mut self) {
        if self.phase == Phase::Flying
            && self.aircraft.flight == Flight::Flying
            && self.aircraft.damage() == Damage::Wrecked
        {
            // A last upward kick leaves time to eject.
            self.aircraft.flight = Flight::Falling;
            self.aircraft.vel.y = self.aircraft.vel.y.max(0.0) + 190.0;
            self.events.push(Event::OutOfControl);
            self.events.push(Event::Explosion {
                at: self.aircraft.pos,
                size: Blast::Medium,
            });
        }
    }

    fn hurt(&mut self, amount: f32) {
        let damage = self.aircraft.hurt(amount, &self.skill);
        if damage > 0.0 {
            self.combo = 1;
            self.events.push(Event::PlayerHit { damage });
        }
    }

    fn check_ground(&mut self) {
        if self.phase != Phase::Flying {
            return;
        }

        let pos = self.aircraft.pos;
        let wheels = pos.y - aircraft::WHEELS;

        if self.over_deck() && wheels <= DECK_HEIGHT {
            self.touch_deck();
            return;
        }

        let roof = self.course.roof(pos.x);
        if pos.y + 14.0 > roof {
            self.scrape(vec2(pos.x, roof), -1.0);
            return;
        }

        let ground = self.course.surface(pos.x);
        if wheels <= ground {
            self.scrape(vec2(pos.x, ground), 1.0);
        }
    }

    /// Bounces off the ground (`side` 1) or the rock overhead (`side` -1).
    fn scrape(&mut self, at: Vec2, side: f32) {
        let water = side > 0.0 && self.course.is_water(at.x);
        let vel = self.aircraft.vel;
        let slope = if side > 0.0 {
            self.course.slope(at.x)
        } else {
            (self.course.roof(at.x + 10.0) - self.course.roof(at.x - 10.0)) / 20.0
        };
        let impact = (slope * vel.x - vel.y) * side;

        self.events.push(Event::Scraped { at, water });
        if self.aircraft.flight == Flight::Falling || impact > FATAL_IMPACT {
            self.lose_aircraft(Loss::Crashed);
            return;
        }

        self.hurt(12.0 + impact.max(0.0) * 0.07);
        self.aircraft.pos.y = if side > 0.0 {
            at.y + aircraft::WHEELS + 1.0
        } else {
            at.y - 15.0
        };
        let along = (slope * vel.x * side).max(0.0);
        self.aircraft.vel.y = side * (along + 120.0);
        if side > 0.0 {
            self.aircraft.bouncing = 0.4;
        }
        self.aircraft.vel.x *= 0.88;
    }

    fn touch_deck(&mut self) {
        let vel = self.aircraft.vel;
        let slide = (vel.x - self.ship.vel).abs();
        let sink = -vel.y;
        let from_above = self.aircraft.pos.y - aircraft::WHEELS > DECK_HEIGHT - 26.0;

        if self.aircraft.flight == Flight::Falling {
            self.lose_aircraft(Loss::Crashed);
            return;
        }

        self.aircraft.pos.y = DECK_HEIGHT + aircraft::WHEELS;
        if from_above && sink <= SOFT_SINK && slide <= SOFT_SLIDE {
            self.aircraft.vel = vec2(self.ship.vel, 0.0);
            self.aircraft.throttle = 0.0;
            self.aircraft.pitch = 0.0;
            self.aircraft.roll = 0.0;
            self.aircraft.flight = Flight::Parked;
            self.events.push(Event::Touchdown { gentle: true });
            if self.ship.home {
                self.finish(sink);
            } else {
                self.phase = Phase::Ready;
            }
            return;
        }

        self.events.push(Event::Touchdown { gentle: false });
        if sink > FATAL_IMPACT * 0.8 {
            self.lose_aircraft(Loss::Crashed);
            return;
        }
        self.hurt(14.0 + sink.max(0.0) * 0.06 + slide * 0.03);
        self.aircraft.pos.y += 2.0;
        self.aircraft.vel.y = 150.0;
        self.aircraft.bouncing = 0.6;
        self.aircraft.vel.x *= 0.92;
    }

    fn finish(&mut self, sink: f32) {
        let gentle = (500.0 * (1.0 - sink / SOFT_SINK)).max(0.0) as u32;
        let mut bonuses = vec![
            ("FUEL LEFT", self.aircraft.fuel as u32 * 25),
            ("AIRFRAME", self.aircraft.hull as u32 * 20),
            ("PILOTS HOME", self.pilots * PILOT_BONUS),
            ("SOFT LANDING", gentle),
        ];
        if self.tally.domes as usize == super::course::DOMES.len() {
            bonuses.push(("ALL THREE DOMES", DOMES_BONUS));
        }

        let earned: u32 = bonuses.iter().map(|(_, points)| points).sum();
        let skill = ((self.score + earned) as f32 * (self.skill.bonus() - 1.0)) as u32;
        if skill > 0 {
            bonuses.push(("SKILL", skill));
        }

        self.score += earned + skill;
        self.tally.bonuses = bonuses;
        self.phase = Phase::Landed;
        self.events.push(Event::MissionComplete);
    }

    // --- the player's weapons --------------------------------------------------

    fn fire(&mut self, input: &Input, dt: f32) {
        if self.phase != Phase::Flying || self.aircraft.flight != Flight::Flying {
            return;
        }

        let pos = self.aircraft.pos;
        let vel = self.aircraft.vel;
        let heading = self.aircraft.heading();

        let was_overheated = self.aircraft.overheated;
        if self.aircraft.work_cannon(input.cannon, dt) {
            let aim = Vec2::from_angle(self.random.spread(0.008)).rotate(heading);
            self.shots.push(Shot {
                shell: Shell::Round,
                pos: pos + heading * 46.0,
                vel: aim * 1150.0 + vec2(vel.x, 0.0) * 0.6,
                life: 0.75,
                pass: Pass::new(),
            });
            self.events.push(Event::Cannon);
        }
        if self.aircraft.overheated && !was_overheated {
            self.events.push(Event::Overheated);
        }

        if input.rocket && !self.held.rocket {
            if self.aircraft.rockets > 0 {
                self.aircraft.rockets -= 1;
                self.rockets.push(Rocket {
                    pos: pos + heading * 20.0 - vec2(0.0, 12.0),
                    vel: heading * (vel.length() + 160.0),
                    life: 1.6,
                });
                self.events.push(Event::RocketAway);
            } else {
                self.events.push(Event::Empty);
            }
        }

        if input.bomb && !self.held.bomb {
            if self.aircraft.bombs > 0 {
                self.aircraft.bombs -= 1;
                self.bombs.push(Bomb {
                    pos: pos - vec2(0.0, 14.0),
                    vel,
                });
                self.events.push(Event::BombAway);
            } else {
                self.events.push(Event::Empty);
            }
        }
    }

    fn move_shots(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);

        shots.retain_mut(|shot| {
            shot.pos += shot.vel * dt;
            shot.life -= dt;
            match shot.shell {
                Shell::Round => self.move_round(shot),
                Shell::Tracer => self.move_tracer(shot),
                Shell::Flak => self.move_flak(shot),
            }
        });
        self.shots = shots;
    }

    /// Whether a cannon round flies on.
    fn move_round(&mut self, shot: &Shot) -> bool {
        if shot.life <= 0.0 {
            return false;
        }
        if self.hits_landscape(shot.pos) {
            self.events.push(if self.course.is_water(shot.pos.x) {
                Event::Splash {
                    at: shot.pos,
                    big: false,
                }
            } else {
                Event::Dust { at: shot.pos }
            });
            return false;
        }
        if let Some(i) = self
            .missiles
            .iter()
            .position(|m| m.pos.distance(shot.pos) < 22.0)
        {
            let missile = self.missiles.swap_remove(i);
            self.award(missile.pos, 75, false);
            self.explode(missile.pos, Blast::Small);
            return false;
        }

        match self.enemies.iter().position(|e| e.touches(shot.pos, 5.0)) {
            Some(i) => {
                // The domes' armour shrugs off most of a round.
                let armour = if self.enemies[i].kind == Kind::Dome {
                    0.3
                } else {
                    1.0
                };
                self.strike(i, weapons::ROUND_POWER * armour, shot.pos);
                false
            }
            None => true,
        }
    }

    fn move_tracer(&mut self, shot: &mut Shot) -> bool {
        if shot.life <= 0.0 || self.hits_landscape(shot.pos) {
            return false;
        }
        if !self.can_be_hit() {
            return true;
        }
        if self.aircraft.touches(shot.pos, 6.0) {
            self.hurt(8.0);
            return false;
        }
        self.watch_pass(&mut shot.pass, shot.pos);
        true
    }

    fn move_flak(&mut self, shot: &mut Shot) -> bool {
        let close = self.can_be_hit() && self.aircraft.touches(shot.pos, 26.0);
        if shot.life > 0.0 && !close {
            return !self.hits_landscape(shot.pos);
        }

        self.events.push(Event::Flak { at: shot.pos });
        if self.can_be_hit() {
            if self.aircraft.touches(shot.pos, weapons::FLAK_REACH) {
                self.hurt(13.0);
            } else if self.aircraft.touches(shot.pos, weapons::FLAK_REACH + 40.0) {
                self.near_miss(shot.pos);
            }
        }
        false
    }

    fn move_rockets(&mut self, dt: f32) {
        let mut rockets = std::mem::take(&mut self.rockets);

        rockets.retain_mut(|rocket| {
            rocket.fly(dt);
            let struck = self.enemies.iter().any(|e| e.touches(rocket.pos, 10.0));
            if rocket.life > 0.0 && !struck && !self.hits_landscape(rocket.pos) {
                return true;
            }
            self.explode(rocket.pos, Blast::Medium);
            self.blast(rocket.pos, weapons::ROCKET_REACH, weapons::ROCKET_POWER);
            false
        });
        self.rockets = rockets;
    }

    fn move_bombs(&mut self, dt: f32) {
        let mut bombs = std::mem::take(&mut self.bombs);

        bombs.retain_mut(|bomb| {
            bomb.fall(dt);
            let struck = self.enemies.iter().any(|e| e.touches(bomb.pos, 6.0));
            if !struck && !self.hits_landscape(bomb.pos) {
                return true;
            }
            if !struck && self.course.is_water(bomb.pos.x) {
                self.events.push(Event::Splash {
                    at: bomb.pos,
                    big: true,
                });
            } else {
                self.explode(bomb.pos, Blast::Medium);
            }
            self.blast(bomb.pos, weapons::BOMB_REACH, weapons::BOMB_POWER);
            false
        });
        self.bombs = bombs;
    }

    fn move_missiles(&mut self, dt: f32) {
        let mut missiles = std::mem::take(&mut self.missiles);
        let target = (self.can_be_hit() && self.is_visible()).then_some(self.aircraft.pos);

        missiles.retain_mut(|missile| {
            missile.fly(target, self.skill.missile_turn, dt);

            if missile.life <= 0.0 || self.hits_landscape(missile.pos) {
                self.explode(missile.pos, Blast::Small);
                return false;
            }
            if !self.can_be_hit() {
                return true;
            }
            if self.aircraft.touches(missile.pos, 14.0) {
                self.explode(missile.pos, Blast::Medium);
                self.hurt(32.0);
                return false;
            }
            self.watch_pass(&mut missile.pass, missile.pos);
            true
        });
        self.missiles = missiles;
    }

    fn can_be_hit(&self) -> bool {
        self.phase == Phase::Flying
    }

    fn hits_landscape(&self, at: Vec2) -> bool {
        at.y <= self.course.surface(at.x) || at.y >= self.course.roof(at.x)
    }

    fn explode(&mut self, at: Vec2, size: Blast) {
        self.events.push(Event::Explosion { at, size });
    }

    /// Damages everything near a point, less the further away it is.
    fn blast(&mut self, at: Vec2, reach: f32, power: f32) {
        for i in (0..self.enemies.len()).rev() {
            let half = self.enemies[i].kind.half_size();
            let gap = ((at - self.enemies[i].pos).abs() - half)
                .max(Vec2::ZERO)
                .length();
            if gap < reach {
                self.strike(i, power * (1.0 - 0.6 * gap / reach), at);
            }
        }
    }

    fn strike(&mut self, i: usize, power: f32, at: Vec2) {
        self.enemies[i].toughness -= power;
        if self.enemies[i].toughness > 0.0 {
            self.events.push(Event::Struck { at });
            return;
        }

        let enemy = self.enemies.swap_remove(i);
        self.tally.kills += 1;
        match enemy.kind {
            Kind::Dome => self.tally.domes += 1,
            Kind::Mast => self.tally.masts += 1,
            _ => {}
        }

        let size = match enemy.kind {
            Kind::Dome | Kind::Corvette => Blast::Large,
            Kind::Drone => Blast::Small,
            _ => Blast::Medium,
        };
        self.explode(enemy.pos, size);
        self.award(enemy.pos, enemy.kind.points(), enemy.kind == Kind::Dome);
    }

    /// Scores a kill, multiplied by the run of kills it belongs to.
    fn award(&mut self, at: Vec2, points: u32, dome: bool) {
        let points = points * self.combo;
        self.score += points;
        self.events.push(Event::Kill {
            at,
            points,
            combo: self.combo,
            dome,
        });
        self.tally.best_combo = self.tally.best_combo.max(self.combo);
        self.combo = (self.combo + 1).min(TOP_COMBO);
        self.combo_left = COMBO_TIME;
    }

    fn watch_pass(&mut self, pass: &mut Pass, at: Vec2) {
        if pass.watch(at.distance(self.aircraft.pos)) {
            self.near_miss(at);
        }
    }

    /// Rewards nerve: points, and a little longer to keep the combo going.
    fn near_miss(&mut self, at: Vec2) {
        if self.aircraft.flight != Flight::Flying || self.aircraft.shielded > 0.0 {
            return;
        }
        let points = 25 * self.combo;
        self.score += points;
        self.tally.near_misses += 1;
        if self.combo_left > 0.0 {
            self.combo_left = COMBO_TIME;
        }
        self.events.push(Event::NearMiss { at, points });
    }

    // --- the enemy ---------------------------------------------------------------

    fn send_fighters(&mut self, dt: f32) {
        if self.phase != Phase::Flying {
            return;
        }

        let x = self.aircraft.pos.x;
        if let Some(&(at, behind)) = PATROLS.get(self.patrols_sent) {
            let early = if behind {
                MAST_WARNING * self.masts_standing() as f32
            } else {
                0.0
            };
            if x > at - early {
                self.patrols_sent += 1;
                self.formation(behind);
            }
        }

        if self.stage == Stage::Storm && x < FINISH - 5_500.0 {
            self.next_fighters -= dt;
            let flying = self
                .enemies
                .iter()
                .filter(|e| e.formation.is_some())
                .count();
            if self.next_fighters <= 0.0 && flying <= self.skill.formation {
                self.next_fighters = self.fighter_delay();
                self.formation(true);
            }
        }
    }

    /// Sends a wedge of fighters.
    fn formation(&mut self, behind: bool) {
        let lead = self.aircraft.pos + vec2(if behind { -760.0 } else { 1250.0 }, 40.0);

        for i in 0..self.skill.formation {
            let rank = i.div_ceil(2) as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let trail = if behind { -55.0 } else { 70.0 };
            let slot = vec2(rank * trail, rank * side * 58.0);

            let mut pos = lead + slot;
            pos.y = pos
                .y
                .max(self.course.highest(pos.x - 100.0, pos.x + 100.0) + 80.0);
            self.enemies.push(Enemy::fighter(
                pos,
                Formation { behind, slot },
                &mut self.random,
            ));
        }
        self.events.push(Event::Fighters { behind });
    }

    fn move_enemies(&mut self, dt: f32) {
        let target = Target {
            pos: self.aircraft.pos,
            vel: self.aircraft.vel,
            visible: self.is_visible(),
        };
        let fighting = self.can_be_hit() && self.aircraft.flight == Flight::Flying;
        let most_missiles = if self.skill.level < 3 { 1 } else { 2 };

        self.enemies.retain(|enemy| !enemy.has_left(target.pos));

        for enemy in &mut self.enemies {
            if !(-1000.0..1600.0).contains(&(enemy.pos.x - target.pos.x)) {
                enemy.lock = 0.0;
                continue;
            }

            let fire = enemy.act(&target, &self.course, &self.skill, &mut self.random, dt);
            let Some(fire) = fire.filter(|_| fighting) else {
                continue;
            };

            let (shell, from, vel, life) = match fire {
                Fire::Missile { from } => {
                    if self.missiles.len() < most_missiles {
                        self.missiles.push(Missile::new(from, target.pos));
                        self.events.push(Event::MissileAway { at: from });
                    }
                    continue;
                }
                Fire::Tracer { from, vel } => (Shell::Tracer, from, vel, 2.6),
                Fire::Flak { from, vel, fuse } => (Shell::Flak, from, vel, fuse),
            };
            self.shots.push(Shot {
                shell,
                pos: from,
                vel,
                life,
                pass: Pass::new(),
            });
            self.events.push(Event::EnemyShot { at: from });
        }
    }

    /// Flying into something hurts both sides.
    fn check_collisions(&mut self) {
        if self.phase != Phase::Flying || self.aircraft.shielded > 0.0 {
            return;
        }

        let pos = self.aircraft.pos;
        let struck = self.enemies.iter().position(|enemy| {
            let half = enemy.kind.half_size() * 0.85;
            let gap = (pos - enemy.pos).abs() - half;
            gap.x < 32.0 && gap.y < 9.0
        });
        if let Some(i) = struck {
            self.strike(i, 6.0, pos);
            self.hurt(24.0);
            self.aircraft.vel.y = self.aircraft.vel.y.max(120.0);
        }
    }
}
