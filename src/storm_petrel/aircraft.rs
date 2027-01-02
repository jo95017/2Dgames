//! The Petrel: how it flies, burns fuel, heats its cannon and takes damage.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};

use super::Input;
use super::skill::Skill;

pub const TOP_SPEED: f32 = 620.0;

/// Above this speed a vapour cone forms.
pub const SONIC_SPEED: f32 = 585.0;

/// Below this speed the nozzles swing down and the engine carries the weight.
pub const HOVER_SPEED: f32 = 150.0;

/// Below this height over the surface, enemy radar cannot see the aircraft.
pub const RADAR_FLOOR: f32 = 135.0;

/// Height of the aircraft's centre above its wheels.
pub const WHEELS: f32 = 17.0;

/// Highest the aircraft can fly.
pub const CEILING: f32 = 800.0;

/// What it carries at the skills that limit weapons.
pub const FULL_ROUNDS: u32 = 400;
pub const FULL_BOMBS: u32 = 40;
pub const FULL_HULL: f32 = 100.0;
pub const FULL_FUEL: f32 = 100.0;

/// Fuel at which the warning starts.
pub const LOW_FUEL: f32 = 18.0;

const CANNON_INTERVAL: f32 = 0.085;
const HEAT_PER_SHOT: f32 = 3.6;
const COOLING: f32 = 24.0;
/// An overheated cannon stays silent until it has cooled to this.
const COOL_ENOUGH: f32 = 35.0;

/// Seconds the eject key must be held.
pub const EJECT_HOLD: f32 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flight {
    /// Standing on the deck.
    Parked,
    Flying,
    /// Shot down and falling, with a moment left to eject.
    Falling,
}

/// How badly the aircraft is hurt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Damage {
    None,
    /// Trails light smoke.
    Light,
    /// Loses top speed.
    Heavy,
    /// On fire: leaks fuel and answers slowly.
    Critical,
    Wrecked,
}

#[derive(Debug, Clone)]
pub struct Aircraft {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Speed asked for, from 0 to 1 of [`TOP_SPEED`].
    pub throttle: f32,
    /// Nose angle, in radians, upwards positive.
    pub pitch: f32,
    /// How far the wings are rolled towards the viewer, in radians.
    pub roll: f32,
    roll_rate: f32,
    pub flight: Flight,
    pub fuel: f32,
    pub hull: f32,
    pub heat: f32,
    pub overheated: bool,
    cannon_wait: f32,
    overheats: bool,
    /// Multiplies the fuel burned.
    pub thirst: f32,
    /// Rounds and bombs left, or `None` where they never run out.
    pub rounds: Option<u32>,
    pub bombs: Option<u32>,
    pub eject_held: f32,
    /// Seconds for which nothing can hurt it.
    pub shielded: f32,
    /// Seconds for which it bounces and will not dive.
    pub bouncing: f32,
}

impl Aircraft {
    pub fn new(pos: Vec2, skill: &Skill) -> Self {
        let limited = skill.limits_weapons();
        Self {
            pos,
            vel: Vec2::ZERO,
            throttle: 0.0,
            pitch: 0.0,
            roll: 0.0,
            roll_rate: 0.0,
            flight: Flight::Parked,
            fuel: FULL_FUEL,
            hull: FULL_HULL,
            heat: 0.0,
            overheated: false,
            cannon_wait: 0.0,
            overheats: limited,
            thirst: skill.thirst,
            rounds: limited.then_some(FULL_ROUNDS),
            bombs: limited.then_some(FULL_BOMBS),
            eject_held: 0.0,
            shielded: 0.0,
            bouncing: 0.0,
        }
    }

    pub fn damage(&self) -> Damage {
        match self.hull {
            hull if hull <= 0.0 => Damage::Wrecked,
            hull if hull <= 25.0 => Damage::Critical,
            hull if hull <= 50.0 => Damage::Heavy,
            hull if hull <= 75.0 => Damage::Light,
            _ => Damage::None,
        }
    }

    /// Fuel burned each second at a throttle setting. Hovering costs more than
    /// cruising, and full throttle costs far more than either.
    pub fn burn_rate(throttle: f32, speed: f32) -> f32 {
        let hover = (1.0 - speed / HOVER_SPEED).clamp(0.0, 1.0);
        0.12 + 0.16 * throttle + 0.62 * throttle.powi(4) + 0.28 * hover
    }

    /// Fuel that covering a distance would burn at the throttle set now.
    pub fn fuel_for(&self, distance: f32) -> f32 {
        // Slower than this it is hovering or landing, not going anywhere.
        let throttle = self.throttle.max(0.3);
        let speed = throttle * TOP_SPEED;
        Self::burn_rate(throttle, speed) * self.thirst * distance.max(0.0) / speed
    }

    /// 1 with the nozzles pointing down, 0 with them pointing back.
    pub fn hover(&self) -> f32 {
        (1.0 - self.vel.x / HOVER_SPEED).clamp(0.0, 1.0)
    }

    /// Moves the aircraft for one step. `drift` is the speed at which it hangs still:
    /// the ship's speed when it is over the deck. `gust` is a push from the wind.
    pub fn fly(&mut self, input: &Input, drift: f32, gust: f32, dt: f32) {
        self.shielded = (self.shielded - dt).max(0.0);
        self.bouncing = (self.bouncing - dt).max(0.0);

        let climb = if self.bouncing > 0.0 {
            input.climb.max(0.2)
        } else {
            input.climb
        };

        if self.flight == Flight::Falling {
            self.vel.y -= 260.0 * dt;
            self.vel.x *= 1.0 - 0.25 * dt;
            self.pos += self.vel * dt;
            let nose = self.vel.y.atan2(self.vel.x.max(80.0));
            self.pitch += (nose - self.pitch) * 2.0 * dt;
            // Over and over, kept within half a turn either way for the picture's sake.
            self.roll = (self.roll + 5.0 * dt + PI).rem_euclid(TAU) - PI;
            return;
        }

        let damage = self.damage();
        let limit = if damage >= Damage::Heavy { 0.8 } else { 1.0 };
        self.throttle = (self.throttle + input.throttle * 0.6 * dt).clamp(0.0, limit);

        let leak = if damage >= Damage::Critical {
            0.15
        } else {
            0.0
        };
        let burn = Self::burn_rate(self.throttle, self.vel.x) * self.thirst + leak;
        self.fuel = (self.fuel - burn * dt).max(0.0);
        let powered = self.fuel > 0.0;

        // Diving gains speed and climbing loses it.
        let speed = if powered {
            drift + self.throttle * (TOP_SPEED - drift)
        } else {
            190.0
        };
        let eagerness = if speed > self.vel.x { 1.15 } else { 1.5 };
        self.vel.x += (speed - self.vel.x) * eagerness * dt - self.vel.y * 0.22 * dt;

        let agility = 130.0 + 190.0 * (self.vel.x / 330.0).clamp(0.0, 1.0);
        let wanted = if powered {
            climb * agility + gust
        } else {
            climb.min(0.0) * agility - 70.0
        };
        let response = if damage >= Damage::Critical { 3.4 } else { 5.6 };
        self.vel.y += (wanted - self.vel.y) * response * dt;

        self.pos += self.vel * dt;
        if self.pos.y > CEILING {
            self.pos.y = CEILING;
            self.vel.y = self.vel.y.min(0.0);
        }

        let nose = self.vel.y.atan2(self.vel.x.max(260.0)) * 0.85;
        self.pitch += (nose - self.pitch) * 9.0 * dt;

        // A lightly damped spring, so the wings rock back after a hard turn.
        let bank = climb * 0.75 * (1.0 - self.hover());
        self.roll_rate += ((bank - self.roll) * 70.0 - self.roll_rate * 9.0) * dt;
        self.roll += self.roll_rate * dt;
    }

    /// Runs the cannon for one step. Returns true when a round leaves it.
    pub fn work_cannon(&mut self, trigger: bool, dt: f32) -> bool {
        self.cannon_wait = (self.cannon_wait - dt).max(0.0);

        let firing = trigger && !self.overheated && self.rounds != Some(0);
        if !firing {
            self.heat = (self.heat - COOLING * dt).max(0.0);
            if self.heat <= COOL_ENOUGH {
                self.overheated = false;
            }
        }

        if !firing || self.cannon_wait > 0.0 {
            return false;
        }

        self.cannon_wait = CANNON_INTERVAL;
        self.rounds = self.rounds.map(|rounds| rounds - 1);
        if self.overheats {
            self.heat = (self.heat + HEAT_PER_SHOT).min(100.0);
            self.overheated = self.heat >= 100.0;
        }
        true
    }

    /// Takes damage unless shielded. Returns the amount taken.
    pub fn hurt(&mut self, amount: f32, skill: &Skill) -> f32 {
        if self.shielded > 0.0 || self.flight == Flight::Falling {
            return 0.0;
        }

        let amount = amount * skill.damage;
        self.hull = (self.hull - amount).max(0.0);
        self.shielded = 0.5;
        amount
    }

    /// Direction the nose points.
    pub fn heading(&self) -> Vec2 {
        Vec2::from_angle(self.pitch)
    }

    /// Whether something round touches the aircraft, which is long and thin.
    pub fn touches(&self, at: Vec2, radius: f32) -> bool {
        let gap = Vec2::from_angle(-self.pitch).rotate(at - self.pos);
        let nearest = vec2(gap.x.clamp(-38.0, 38.0), gap.y.clamp(-8.0, 8.0));
        gap.distance(nearest) < radius
    }
}
