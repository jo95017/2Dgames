//! Everything in flight that hurts.

use macroquad::math::{Vec2, vec2};

use super::aircraft::Aircraft;
use super::course::Course;

pub const GRAVITY: f32 = 460.0;

/// Damage a weapon does to an enemy it strikes.
pub const ROUND_POWER: f32 = 1.0;
pub const BOMB_POWER: f32 = 15.0;

pub const BOMB_REACH: f32 = 95.0;
pub const FLAK_REACH: f32 = 58.0;

pub const MISSILE_SPEED: f32 = 520.0;

/// Passing closer than this without a hit is a near miss.
pub const NEAR: f32 = 62.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shell {
    /// The Petrel's cannon.
    Round,
    Tracer,
    Flak,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub shell: Shell,
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub pass: Pass,
}

/// Notices a dangerous thing that comes close and then moves away.
#[derive(Debug, Clone, Copy)]
pub struct Pass {
    closest: f32,
    noticed: bool,
}

impl Pass {
    pub fn new() -> Self {
        Self {
            closest: f32::INFINITY,
            noticed: false,
        }
    }

    /// Returns true once, when the thing has gone by without touching.
    pub fn watch(&mut self, distance: f32) -> bool {
        if distance < self.closest {
            self.closest = distance;
            return false;
        }

        let near = !self.noticed && self.closest < NEAR && distance > self.closest + 12.0;
        self.noticed |= near;
        near
    }
}

impl Default for Pass {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Bomb {
    pub pos: Vec2,
    pub vel: Vec2,
}

impl Bomb {
    pub fn dropped_from(craft: &Aircraft) -> Self {
        Self {
            pos: craft.pos - vec2(0.0, 14.0),
            vel: craft.vel,
        }
    }

    pub fn fall(&mut self, dt: f32) {
        self.vel.y -= GRAVITY * dt;
        self.pos += self.vel * dt;
    }
}

/// Where a bomb let go here would land.
pub fn bomb_target(pos: Vec2, vel: Vec2, course: &Course) -> Vec2 {
    let mut bomb = Bomb { pos, vel };
    for _ in 0..240 {
        bomb.fall(1.0 / 60.0);
        if bomb.pos.y <= course.surface(bomb.pos.x) {
            break;
        }
    }
    vec2(bomb.pos.x, course.surface(bomb.pos.x))
}

/// Flies straight from where it was launched.
#[derive(Debug, Clone)]
pub struct Missile {
    /// Tells it apart from every other missile in the game.
    pub serial: u32,
    pub pos: Vec2,
    pub angle: f32,
    pub life: f32,
    pub pass: Pass,
}

impl Missile {
    pub fn new(serial: u32, pos: Vec2, angle: f32) -> Self {
        Self {
            serial,
            pos,
            angle,
            life: 3.0,
            pass: Pass::new(),
        }
    }

    pub fn vel(&self) -> Vec2 {
        Vec2::from_angle(self.angle) * MISSILE_SPEED
    }
}
