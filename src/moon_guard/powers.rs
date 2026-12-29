//! The bonus ship, and the powers it leaves behind.

use macroquad::math::{Vec2, vec2};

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
