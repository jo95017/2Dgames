//! The state of a game, and one step of it.

use macroquad::math::{Vec2, vec2};

use super::fire::{Bomb, Shot};
use super::invaders::{self, Dive, Invader, Kind, Squad};
use super::mothership::Mothership;
use super::powers::{Capsule, DOUBLE, Power, SLOW, Ship};
use super::shields::{SHIELDS, Shield};
use super::skill::Skill;
use super::waves::{self, WAVES};
use super::{CANNON_Y, Event, GROUND, Input, LANDING};
use crate::shared::random::Random;
use crate::shared::stage::WIDTH;

const CANNON_SPEED: f32 = 340.0;

/// How near the sides of the picture the cannon's middle may come.
const CANNON_MARGIN: f32 = 34.0;

/// Seconds each phase lasts before the next.
pub const ARRIVAL: f32 = 2.0;
const DOWN: f32 = 1.6;
const CLEARED: f32 = 2.0;
const WON: f32 = 5.0;
const OVER: f32 = 3.2;

/// The shortest time between two beats.
const QUICKEST: f32 = 0.13;

/// Height of the bonus ship's lane.
const SHIP_LANE: f32 = 72.0;

/// Seconds the mothership goes without an escort before it launches another.
const ALONE: f32 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The next wave is flying in.
    Arriving,
    Fighting,
    /// The cannon has just been hit. The invaders wait for the next.
    Down,
    Cleared,
    Won,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cannon {
    pub x: f32,
    /// Seconds for which nothing can hurt it.
    pub safe: f32,
}

impl Cannon {
    pub fn place(&self) -> Vec2 {
        vec2(self.x, CANNON_Y)
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds since the phase began.
    pub since: f32,
    /// From 1 to [`WAVES`].
    pub wave: usize,
    pub score: u32,

    pub cannon: Cannon,
    /// Cannons left, with the one in use.
    pub cannons: u32,
    pub reload: f32,
    pub shots: Vec<Shot>,
    /// Seconds of double shot and of slow march left.
    pub double: f32,
    pub slow: f32,

    pub squads: Vec<Squad>,
    pub invaders: Vec<Invader>,
    /// Invaders the wave began with, counting a splitter as its two halves.
    strength: u32,
    pub mothership: Option<Mothership>,
    pub bombs: Vec<Bomb>,
    pub shields: [Shield; SHIELDS],
    pub ship: Option<Ship>,
    pub capsule: Option<Capsule>,

    beat: u8,
    until_beat: f32,
    pub(super) until_bomb: f32,
    until_dive: f32,
    until_ship: f32,
    pub(super) next_id: u32,
    pub(super) random: Random,
    pub(super) events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_wave(level, seed, 1)
    }

    /// A game that starts at a later wave.
    pub fn at_wave(level: u8, seed: u64, wave: usize) -> Self {
        let skill = Skill::new(level);
        let mut world = Self {
            skill,
            phase: Phase::Arriving,
            since: 0.0,
            wave: wave.clamp(1, WAVES),
            score: 0,
            cannon: Cannon {
                x: WIDTH / 2.0,
                safe: 0.0,
            },
            cannons: skill.cannons,
            reload: 0.0,
            shots: Vec::new(),
            double: 0.0,
            slow: 0.0,
            squads: Vec::new(),
            invaders: Vec::new(),
            strength: 0,
            mothership: None,
            bombs: Vec::new(),
            shields: std::array::from_fn(Shield::new),
            ship: None,
            capsule: None,
            beat: 0,
            until_beat: 0.0,
            until_bomb: 0.0,
            until_dive: 0.0,
            until_ship: 0.0,
            next_id: 0,
            random: Random::new(seed),
            events: Vec::new(),
        };
        world.until_ship = world.random.range(9.0, 14.0);
        world.begin_wave();
        world
    }

    fn begin_wave(&mut self) {
        let low = self.skill.lower * (self.wave - 1) as f32;
        (self.squads, self.invaders) = waves::muster(self.wave, low, &mut self.next_id);
        self.strength = self.standing();
        self.mothership = (self.wave == WAVES).then(|| Mothership::new(&self.skill));
        for shield in &mut self.shields {
            shield.repair();
        }
        self.shots.clear();
        self.bombs.clear();
        self.until_beat = 0.0;
        self.until_bomb = 1.0;
        self.until_dive = self.skill.dives.unwrap_or(0.0) * 0.6;
        self.enter(Phase::Arriving);
        self.events.push(Event::WaveBegan);
    }

    pub(super) fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.since = 0.0;
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Where an invader is.
    pub fn place(&self, invader: &Invader) -> Vec2 {
        invader.place(&self.squads[invader.squad])
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        match self.phase {
            Phase::Won => self.since > WON,
            Phase::Over => self.since > OVER,
            _ => false,
        }
    }

    pub(super) fn earn(&mut self, worth: u32) -> u32 {
        let points = self.skill.points(worth);
        self.score += points;
        points
    }

    fn standing(&self) -> u32 {
        let halves = |i: &Invader| if i.kind == Kind::Splitter { 2 } else { 1 };
        self.invaders.iter().map(halves).sum()
    }

    /// The share of the wave that has fallen, from 0 to 1.
    pub fn fallen(&self) -> f32 {
        match &self.mothership {
            Some(mothership) => 1.0 - mothership.strength(),
            None => 1.0 - self.standing() as f32 / self.strength.max(1) as f32,
        }
    }

    /// How much fiercer this wave is than the first.
    pub(super) fn heat(&self) -> f32 {
        1.0 + 0.01 * f32::from(self.skill.level) * (self.wave - 1) as f32
    }

    /// How fast the invaders live, compared with usual.
    pub(super) fn haste(&self) -> f32 {
        if self.slow > 0.0 { 0.5 } else { 1.0 }
    }

    /// The march's speed now, in units a second.
    pub fn pace(&self) -> f32 {
        let Skill { slow, fast, .. } = self.skill;
        (slow + (fast - slow) * self.fallen().powf(2.2)) * self.heat() * self.haste()
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.since += dt;
        for left in [
            &mut self.reload,
            &mut self.double,
            &mut self.slow,
            &mut self.cannon.safe,
        ] {
            *left = (*left - dt).max(0.0);
        }

        let playing = !matches!(self.phase, Phase::Down | Phase::Won | Phase::Over);
        if playing {
            self.drive(input, dt);
        }
        self.fly_ship(dt);
        self.drop_capsule(dt, playing);

        match self.phase {
            Phase::Arriving if self.since > ARRIVAL => self.enter(Phase::Fighting),
            Phase::Fighting => self.fight(input, dt),
            Phase::Down => self.wait_for_cannon(dt),
            Phase::Cleared => {
                self.fly_shots(dt);
                if self.since > CLEARED {
                    self.wave += 1;
                    self.begin_wave();
                }
            }
            Phase::Arriving | Phase::Won | Phase::Over => {}
        }
    }

    fn drive(&mut self, input: &Input, dt: f32) {
        if input.across.is_finite() {
            let x = self.cannon.x + input.across.clamp(-1.0, 1.0) * CANNON_SPEED * dt;
            self.cannon.x = x.clamp(CANNON_MARGIN, WIDTH - CANNON_MARGIN);
        }
    }

    fn fight(&mut self, input: &Input, dt: f32) {
        if input.fire {
            self.fire();
        }
        self.fly_shots(dt);
        if self.phase != Phase::Fighting {
            return;
        }

        let hurried = dt * self.haste();
        self.march(hurried);
        self.dive(hurried);
        self.lead_mothership(hurried);
        self.call_ship(dt);
        self.answer_fire(hurried);
        self.drop_bombs(dt);
        if self.phase == Phase::Fighting {
            self.meet_the_ground();
        }
        self.see_if_cleared();
    }

    /// Lets what is in the air land, then brings the next cannon.
    fn wait_for_cannon(&mut self, dt: f32) {
        self.fly_shots(dt);
        if self.phase != Phase::Down {
            return;
        }
        self.drop_bombs(dt);
        if self.since > DOWN {
            self.bombs.clear();
            self.cannon.safe = self.skill.safe;
            self.enter(Phase::Fighting);
            self.events.push(Event::CannonReady);
        }
    }

    fn see_if_cleared(&mut self) {
        let empty = self.invaders.is_empty() && self.mothership.is_none();
        if self.phase == Phase::Fighting && empty {
            self.bombs.clear();
            let points = self.earn(50 * self.wave as u32);
            self.enter(Phase::Cleared);
            self.events.push(Event::WaveCleared { points });
        }
    }

    fn march(&mut self, dt: f32) {
        self.until_beat -= dt;
        if self.until_beat > 0.0 {
            return;
        }
        let beat = self.skill.beat;
        let gap = beat + (QUICKEST - beat) * self.fallen().powf(0.9);
        self.until_beat = gap;
        self.events.push(Event::March { beat: self.beat });
        self.beat = (self.beat + 1) % 4;

        // The gap is already stretched when they march slowly, so the step is not.
        let step = self.pace() / self.haste() * gap;
        invaders::march(&mut self.squads, &self.invaders, step, self.skill.drop);
    }

    fn dive(&mut self, dt: f32) {
        for i in 0..self.invaders.len() {
            if self.invaders[i].fly(dt) {
                let at = self.place(&self.invaders[i]);
                self.events.push(Event::Dived { at });
            }
        }

        let Some(gap) = self.skill.dives else { return };
        self.until_dive -= dt;
        if self.until_dive > 0.0 || self.invaders.iter().any(|i| i.dive.is_some()) {
            return;
        }
        let hawks: Vec<usize> = (0..self.invaders.len())
            .filter(|&i| self.invaders[i].kind == Kind::Hawk)
            .collect();
        let dive = Dive {
            age: 0.0,
            target: self.cannon.x.clamp(60.0, WIDTH - 60.0),
        };
        if hawks.is_empty() || !self.may_dive_at(dive.target, dive.low()) {
            return;
        }
        let chosen = hawks[(self.random.unit() * hawks.len() as f32) as usize];
        let at = self.place(&self.invaders[chosen]);
        self.invaders[chosen].dive = Some(dive);
        self.until_dive = gap * self.random.range(0.8, 1.2);
        self.events.push(Event::DiveWarned { at });
    }

    fn lead_mothership(&mut self, dt: f32) {
        let Some(mothership) = &mut self.mothership else {
            return;
        };
        let speed = mothership.speed(&self.skill);
        mothership.travel(speed * dt);

        if !self.invaders.is_empty() || mothership.reinforcements == 0 {
            mothership.alone = 0.0;
            return;
        }
        mothership.alone += dt;
        if mothership.alone < ALONE {
            return;
        }
        mothership.alone = 0.0;
        mothership.reinforcements -= 1;

        let middle = vec2(
            mothership.at.x.clamp(230.0, WIDTH - 230.0),
            mothership.at.y + 110.0,
        );
        self.squads = vec![Squad {
            at: Vec2::ZERO,
            way: mothership.way,
        }];
        let second = if self.skill.dives.is_some() {
            Kind::Hawk
        } else {
            Kind::Wasp
        };
        for i in 0..5 {
            self.next_id += 1;
            self.invaders.push(Invader {
                id: self.next_id,
                kind: if i % 2 == 0 { Kind::Drone } else { second },
                squad: 0,
                home: middle + vec2(76.0 * (i as f32 - 2.0), 0.0),
                shield: false,
                dive: None,
            });
        }
        self.events.push(Event::Reinforced);
    }

    /// Sees whether the invaders have reached the shields, the cannon or the ground.
    fn meet_the_ground(&mut self) {
        let mut landed = self
            .mothership
            .as_ref()
            .is_some_and(|m| m.at.y + Mothership::HALF.y > LANDING);
        let mut rammed = None;
        for i in 0..self.invaders.len() {
            let invader = self.invaders[i];
            let (at, half) = (self.place(&invader), invader.kind.half());
            if at.y + half.y > self.shields[0].corner.y {
                for shield in &mut self.shields {
                    shield.trample(at, half);
                }
            }
            if invader.is_flying() {
                let clear = self.cannon.safe > 0.0;
                if !clear && self.cannon.touches(at, half - vec2(8.0, 4.0)) {
                    rammed = Some(i);
                }
            } else {
                landed |= at.y + half.y > LANDING;
            }
        }

        if let Some(i) = rammed {
            let gone = self.invaders.swap_remove(i);
            self.events.push(Event::Destroyed {
                kind: gone.kind,
                at: self.place(&gone),
                points: 0,
            });
            self.lose_cannon();
        }
        if !landed || self.phase == Phase::Over {
            return;
        }
        if self.skill.landing_ends {
            self.enter(Phase::Over);
            self.events.push(Event::Over);
            return;
        }
        for squad in &mut self.squads {
            squad.at.y = 0.0;
        }
        if let Some(mothership) = &mut self.mothership {
            mothership.at.y = Mothership::new(&self.skill).at.y;
        }
        self.events.push(Event::ThrownBack);
        if self.phase == Phase::Fighting {
            self.lose_cannon();
        }
    }

    pub(super) fn lose_cannon(&mut self) {
        let at = self.cannon.place();
        self.events.push(Event::CannonLost { at });
        self.cannons = self.cannons.saturating_sub(1);
        self.double = 0.0;
        if self.cannons == 0 {
            self.enter(Phase::Over);
            self.events.push(Event::Over);
        } else {
            self.enter(Phase::Down);
        }
    }

    fn call_ship(&mut self, dt: f32) {
        if self.ship.is_some() || self.capsule.is_some() {
            return;
        }
        self.until_ship -= dt;
        if self.until_ship > 0.0 {
            return;
        }
        self.until_ship = self.random.range(14.0, 20.0);
        let way = if self.random.unit() < 0.5 { -1.0 } else { 1.0 };
        self.ship = Some(Ship {
            at: vec2(WIDTH / 2.0 - way * (WIDTH / 2.0 + Ship::HALF.x), SHIP_LANE),
            way,
            cargo: self.choose_cargo(),
        });
        self.events.push(Event::ShipCame);
    }

    /// Something that would help now.
    fn choose_cargo(&mut self) -> Power {
        let whole = Shield::new(0).pieces() * SHIELDS as u32;
        let left: u32 = self.shields.iter().map(Shield::pieces).sum();
        let mut useful = vec![Power::Double, Power::Slow];
        if left * 5 < whole * 4 {
            useful.push(Power::Repair);
        }
        if self.cannons < self.skill.cannons {
            useful.push(Power::Spare);
        }
        useful[(self.random.unit() * useful.len() as f32) as usize]
    }

    fn fly_ship(&mut self, dt: f32) {
        let Some(ship) = &mut self.ship else { return };
        ship.at.x += ship.way * self.skill.ship_speed * dt;
        let off = (ship.at.x - WIDTH / 2.0) * ship.way;
        if off > WIDTH / 2.0 + Ship::HALF.x {
            self.ship = None;
        }
    }

    fn drop_capsule(&mut self, dt: f32, playing: bool) {
        let Some(capsule) = &mut self.capsule else {
            return;
        };
        let floor = GROUND - Capsule::HALF;
        if capsule.at.y < floor {
            capsule.at.y = (capsule.at.y + 170.0 * dt).min(floor);
        } else {
            capsule.rest += dt;
        }
        let capsule = *capsule;
        let half = Vec2::splat(Capsule::HALF);
        if playing && self.cannon.touches(capsule.at, half) {
            self.capsule = None;
            self.collect(capsule);
        } else if capsule.is_gone() {
            self.capsule = None;
        }
    }

    fn collect(&mut self, capsule: Capsule) {
        match capsule.power {
            Power::Double => self.double = DOUBLE,
            Power::Slow => self.slow = SLOW,
            Power::Spare => self.cannons += 1,
            Power::Repair => {
                for shield in &mut self.shields {
                    shield.repair();
                }
            }
        }
        self.events.push(Event::Collected {
            power: capsule.power,
            at: capsule.at,
        });
    }
}
