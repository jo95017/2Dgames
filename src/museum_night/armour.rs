//! Suits of armour, which walk in their sleep.

use macroquad::math::{Vec2, vec2};

/// Half of its width, and its height, for bumping into.
pub const ARMOUR: Vec2 = vec2(12.0, 56.0);

/// Seconds that it stands and snores at each end.
const SNORE: f32 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct Armour {
    pub at: Vec2,
    /// It walks between these.
    pub left: f32,
    pub right: f32,
    pub speed: f32,
    /// -1 for left, or 1 for right.
    pub facing: f32,
    /// Seconds before it walks on.
    pub snoring: f32,
}

impl Armour {
    pub fn new(at: Vec2, left: f32, right: f32, speed: f32) -> Self {
        Self {
            at,
            left,
            right,
            speed,
            facing: 1.0,
            snoring: 0.0,
        }
    }

    pub(super) fn walk(&mut self, dt: f32) {
        if self.snoring > 0.0 {
            self.snoring -= dt;
            if self.snoring <= 0.0 {
                self.facing = -self.facing;
            }
            return;
        }
        let x = self.at.x + self.facing * self.speed * dt;
        self.at.x = x.clamp(self.left, self.right.max(self.left));
        if self.at.x != x {
            self.snoring = SNORE;
        }
    }
}
