//! The plate: how it glides, and the pile it carries.

use macroquad::math::{Vec2, vec2};

use super::LANE;
use super::food::Kind;
use super::skill::Skill;

/// The most vegetables a plate carries.
pub const PILE_MOST: usize = 24;

/// A pile smaller than this never topples.
const STEADY: usize = 6;

const TOP_SPEED: f32 = 440.0;
const CLIMB_SPEED: f32 = 280.0;

/// How quickly the plate answers the keys, on dry cloth and on a puddle.
const GRIP: f32 = 3_200.0;
const SLIP: f32 = 850.0;

/// The plate's middle stays inside these.
const SIDES: (f32, f32) = (LANE.0 + 64.0, LANE.1 - 64.0);
const DEPTH: (f32, f32) = (470.0, 636.0);

#[derive(Debug, Clone)]
pub struct Plate {
    pub pos: Vec2,
    pub vel: Vec2,
    pub pile: Vec<Kind>,
    /// How far the pile leans: 1 topples it to the right, -1 to the left.
    pub lean: f32,
    lean_vel: f32,
    /// Seconds for which nothing can crack it.
    pub shielded: f32,
    /// Seconds for which it still slides.
    pub slipping: f32,
}

impl Default for Plate {
    fn default() -> Self {
        Self {
            pos: vec2((LANE.0 + LANE.1) / 2.0, 570.0),
            vel: Vec2::ZERO,
            pile: Vec::new(),
            lean: 0.0,
            lean_vel: 0.0,
            shielded: 0.0,
            slipping: 0.0,
        }
    }
}

impl Plate {
    pub fn top_speed(&self) -> f32 {
        TOP_SPEED
    }

    /// How full the plate is, from 0 to 1.
    pub fn fullness(&self) -> f32 {
        self.pile.len() as f32 / PILE_MOST as f32
    }

    pub fn glide(&mut self, across: f32, upward: f32, dt: f32) {
        // A slip from the keyboard can never be a number outside this.
        let ask = |way: f32| {
            if way.is_finite() {
                way.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let wanted = vec2(ask(across) * TOP_SPEED, -ask(upward) * CLIMB_SPEED);
        let grip = if self.slipping > 0.0 { SLIP } else { GRIP };
        self.vel += (wanted - self.vel).clamp_length_max(grip * dt);
        self.pos += self.vel * dt;

        let kept = vec2(
            self.pos.x.clamp(SIDES.0, SIDES.1),
            self.pos.y.clamp(DEPTH.0, DEPTH.1),
        );
        if kept.x != self.pos.x {
            self.vel.x = 0.0;
        }
        if kept.y != self.pos.y {
            self.vel.y = 0.0;
        }
        self.pos = kept;
        self.shielded = (self.shielded - dt).max(0.0);
        self.slipping = (self.slipping - dt).max(0.0);
    }

    /// Rocks the pile after the plate's speed changed by `jolt`. Returns whether it fell.
    pub fn rock(&mut self, jolt: f32, skill: &Skill, dt: f32) -> bool {
        const SPRING: f32 = 26.0;
        const DAMPING: f32 = 2.0;
        self.lean_vel -= jolt / TOP_SPEED * skill.sway * self.fullness();
        self.lean_vel -= (SPRING * self.lean + DAMPING * self.lean_vel) * dt;
        self.lean += self.lean_vel * dt;

        if self.lean.abs() < 1.0 {
            return false;
        }
        self.lean = self.lean.signum() * 0.3;
        self.lean_vel = 0.0;
        self.pile.len() >= STEADY
    }

    pub fn add(&mut self, kind: Kind) {
        if self.pile.len() < PILE_MOST {
            self.pile.push(kind);
        }
    }

    /// Drops half of the pile. Returns how many fell.
    pub fn spill(&mut self) -> usize {
        let spilt = self.pile.len() / 2;
        self.pile.truncate(self.pile.len() - spilt);
        spilt
    }
}
