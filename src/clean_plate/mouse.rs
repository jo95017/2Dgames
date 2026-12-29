//! A mouse who runs out, takes a vegetable and runs off with it.

use macroquad::math::{Vec2, vec2};

use super::LANE;
use super::food::{Food, Kind};

/// How fast it runs across: a steady part, and a share of how fast food slides, so that
/// it reaches its vegetable before the plate does at any skill.
const SPEED: f32 = 200.0;
const HURRY: f32 = 1.2;

/// Where it comes from and goes to, beyond the edge of the table.
const BEYOND: f32 = 40.0;

#[derive(Debug, Clone)]
pub struct Mouse {
    pub pos: Vec2,
    /// -1 runs left, 1 runs right.
    pub way: f32,
    /// The vegetable it is after.
    pub after: Option<u32>,
    pub carries: Option<Kind>,
    pub age: f32,
}

impl Mouse {
    /// Sets out from the nearer side of the table.
    pub fn after(food: &Food) -> Self {
        let from_left = food.pos.x < (LANE.0 + LANE.1) / 2.0;
        let x = if from_left {
            LANE.0 - BEYOND
        } else {
            LANE.1 + BEYOND
        };
        Self {
            pos: vec2(x, food.pos.y),
            way: if from_left { 1.0 } else { -1.0 },
            after: Some(food.serial),
            carries: None,
            age: 0.0,
        }
    }

    /// Whether it would set out after this one.
    pub fn fancies(food: &Food) -> bool {
        matches!(food.kind, Kind::Broccoli | Kind::Carrot) && (40.0..190.0).contains(&food.pos.y)
    }

    /// Runs on. Returns the serial number of what it has just reached.
    pub fn run(&mut self, foods: &[Food], fall: f32, dt: f32) -> Option<u32> {
        self.age += dt;
        self.pos.x += self.way * (SPEED + HURRY * fall) * dt;
        // It keeps level with what it is after, and digs its heels in once it has it.
        self.pos.y += if self.after.is_some() {
            fall
        } else {
            fall * 0.4
        } * dt;

        let after = self.after?;
        let Some(food) = foods.iter().find(|food| food.serial == after) else {
            self.flee();
            return None;
        };
        if (food.pos.x - self.pos.x) * self.way > 12.0 {
            return None;
        }
        self.carries = Some(food.kind);
        self.flee();
        Some(after)
    }

    /// Turns for the nearer side.
    pub fn flee(&mut self) {
        self.after = None;
        self.way = if self.pos.x < (LANE.0 + LANE.1) / 2.0 {
            -1.0
        } else {
            1.0
        };
    }

    pub fn is_gone(&self) -> bool {
        self.pos.x < LANE.0 - BEYOND - 5.0 || self.pos.x > LANE.1 + BEYOND + 5.0
    }
}
