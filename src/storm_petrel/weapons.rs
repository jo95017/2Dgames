//! Everything in flight that hurts.

use macroquad::math::{Vec2, vec2};

use super::course::Course;

pub const GRAVITY: f32 = 460.0;

/// Damage a weapon does to an enemy it strikes.
pub const ROUND_POWER: f32 = 1.0;
pub const ROCKET_POWER: f32 = 9.0;
pub const BOMB_POWER: f32 = 15.0;

pub const ROCKET_REACH: f32 = 60.0;
/// How close a rocket must pass to a fighter to go off.
pub const ROCKET_FUSE: f32 = 36.0;
pub const BOMB_REACH: f32 = 95.0;
pub const FLAK_REACH: f32 = 58.0;

const MISSILE_SPEED: f32 = 560.0;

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
pub struct Rocket {
    /// Tells it apart from every other rocket and missile in the game.
    pub serial: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
}

impl Rocket {
    pub fn fly(&mut self, dt: f32) {
        let push = self.vel.normalize_or(Vec2::X) * 900.0;
        self.vel = (self.vel + push * dt).clamp_length_max(1250.0);
        self.pos += self.vel * dt;
        self.life -= dt;
    }
}

#[derive(Debug, Clone)]
pub struct Bomb {
    pub pos: Vec2,
    pub vel: Vec2,
}

impl Bomb {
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

#[derive(Debug, Clone)]
pub struct Missile {
    pub serial: u32,
    pub pos: Vec2,
    pub angle: f32,
    pub speed: f32,
    pub life: f32,
    pub pass: Pass,
}

impl Missile {
    pub fn new(serial: u32, pos: Vec2, target: Vec2) -> Self {
        // It leaves steeply, which gives the player time to see it.
        let side = (target.x - pos.x).signum();
        Self {
            serial,
            pos,
            angle: vec2(side * 0.75, 1.0).to_angle(),
            speed: 190.0,
            life: 5.0,
            pass: Pass::new(),
        }
    }

    /// A missile let go by something already moving.
    pub fn from_air(serial: u32, pos: Vec2, vel: Vec2) -> Self {
        Self {
            angle: vel.to_angle(),
            speed: vel.length().max(260.0),
            ..Self::new(serial, pos, pos)
        }
    }

    pub fn vel(&self) -> Vec2 {
        Vec2::from_angle(self.angle) * self.speed
    }

    /// Turns towards `target` if there is one to see, then moves.
    pub fn fly(&mut self, target: Option<Vec2>, turn: f32, dt: f32) {
        if let Some(target) = target {
            let gap = target - self.pos;
            let error = Vec2::from_angle(self.angle).angle_between(gap);
            if error.is_finite() {
                self.angle += error.clamp(-turn * dt, turn * dt);
            }
        }
        self.speed += (MISSILE_SPEED - self.speed) * 1.3 * dt;
        self.pos += self.vel() * dt;
        self.life -= dt;
    }
}
