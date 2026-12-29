//! The bonus ship, and the powers it leaves behind.

use macroquad::math::{Vec2, vec2};

use super::shields::{SHIELDS, Shield};
use super::world::World;
use super::{Event, GROUND};
use crate::shared::stage::WIDTH;

/// Height of the bonus ship's lane.
const SHIP_LANE: f32 = 72.0;

/// Bonus ships in a wave. Without an end to them, a parked cannon that shoots each one it
/// is under earns spare cannons as fast as it loses them, and scores for ever.
const SHIPS: u32 = 5;

/// Seconds a power waits on the ground.
const REST: f32 = 6.0;

/// Seconds that a double shot and a slow march last.
pub const DOUBLE: f32 = 12.0;
pub const SLOW: f32 = 9.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Power {
    /// Two shots side by side.
    Double,
    /// Whole shields.
    Repair,
    /// A slower march.
    Slow,
    /// One more cannon.
    Spare,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship {
    pub at: Vec2,
    pub way: f32,
    /// What it carries, for all to see.
    pub cargo: Power,
}

impl Ship {
    pub const HALF: Vec2 = vec2(42.0, 18.0);
}

/// A power on its way down, or waiting on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    pub power: Power,
    pub at: Vec2,
    /// Seconds it has lain on the ground.
    pub rest: f32,
}

impl Capsule {
    pub const HALF: f32 = 18.0;

    pub fn is_fading(&self) -> bool {
        self.rest > REST - 2.0
    }

    pub fn is_gone(&self) -> bool {
        self.rest > REST
    }
}

impl World {
    pub(super) fn call_ship(&mut self, dt: f32) {
        if self.ship.is_some() || self.capsule.is_some() || self.ships == SHIPS {
            return;
        }
        self.until_ship -= dt;
        if self.until_ship > 0.0 {
            return;
        }
        self.ships += 1;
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

    pub(super) fn fly_ship(&mut self, dt: f32) {
        let Some(ship) = &mut self.ship else { return };
        ship.at.x += ship.way * self.skill.ship_speed * dt;
        let off = (ship.at.x - WIDTH / 2.0) * ship.way;
        if off > WIDTH / 2.0 + Ship::HALF.x {
            self.ship = None;
        }
    }

    pub(super) fn drop_capsule(&mut self, dt: f32, playing: bool) {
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
