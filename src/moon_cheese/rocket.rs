//! The mouse's rocket, and the crackers it fires.

use macroquad::math::{Vec2, vec2};

use super::skill::Skill;
use super::sky::wrap;

/// How far from its middle the rocket can be hit.
pub const ROCKET: f32 = 15.0;
/// How near a crumb must be to be scooped up.
pub const SCOOP: f32 = 36.0;
pub const CRACKER: f32 = 5.0;

/// Radians a second, push, and the most speed, in units a second.
pub const TURNING: f32 = 4.2;
pub const PUSH: f32 = 300.0;
pub const FASTEST: f32 = 340.0;

/// How fast a cracker leaves, and how many seconds it lasts.
pub const CRACKER_SPEED: f32 = 520.0;
pub const CRACKER_LASTS: f32 = 0.85;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rocket {
    pub at: Vec2,
    pub velocity: Vec2,
    /// Clockwise from straight up, in radians.
    pub angle: f32,
    pub thrusting: bool,
    /// Seconds for which nothing can hurt it.
    pub safe: f32,
}

impl Rocket {
    /// Standing still, with its nose up.
    pub fn new(at: Vec2, safe: f32) -> Self {
        Self {
            at,
            velocity: Vec2::ZERO,
            angle: 0.0,
            thrusting: false,
            safe,
        }
    }

    /// Which way it points, one unit long.
    pub fn nose(&self) -> Vec2 {
        vec2(self.angle.sin(), -self.angle.cos())
    }

    pub fn fly(&mut self, turn: f32, thrust: bool, skill: &Skill, dt: f32) {
        self.angle = (self.angle + turn * TURNING * dt).rem_euclid(std::f32::consts::TAU);
        self.thrusting = thrust;
        if thrust {
            self.velocity += self.nose() * PUSH * dt;
        }
        self.velocity *= (-skill.drag * dt).exp();
        self.velocity = self.velocity.clamp_length_max(FASTEST);
        self.at = wrap(self.at + self.velocity * dt);
    }

    pub fn cracker(&self) -> Cracker {
        Cracker {
            at: wrap(self.at + self.nose() * 22.0),
            velocity: self.nose() * CRACKER_SPEED + self.velocity,
            left: CRACKER_LASTS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cracker {
    pub at: Vec2,
    pub velocity: Vec2,
    /// Seconds before it fizzles out.
    pub left: f32,
}
