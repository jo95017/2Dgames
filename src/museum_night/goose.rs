//! The goose, which has been woken up and minds.

use macroquad::math::{Vec2, vec2};

use super::halls::WIDTH;

/// Half of its width, and its height, for bumping into.
pub const GOOSE: Vec2 = vec2(18.0, 30.0);

/// Seconds that it honks outside before it comes in.
pub const HONKING: f32 = 1.4;

const OUTSIDE: f32 = 40.0;

/// It flies straight across at the height the player's feet were when it honked.
#[derive(Debug, Clone, PartialEq)]
pub struct Goose {
    pub at: Vec2,
    /// -1 for left, or 1 for right.
    pub way: f32,
    pub speed: f32,
    /// Seconds left of honking.
    pub honking: f32,
}

impl Goose {
    /// One that is already on its way.
    pub fn charging(at: Vec2, way: f32, speed: f32) -> Self {
        Self {
            at,
            way,
            speed,
            honking: 0.0,
        }
    }

    /// One that comes from the side farther from the player.
    pub(super) fn honk(feet: Vec2, speed: f32) -> Self {
        let way = if feet.x > WIDTH / 2.0 { 1.0 } else { -1.0 };
        let x = if way > 0.0 { -OUTSIDE } else { WIDTH + OUTSIDE };
        Self {
            honking: HONKING,
            ..Self::charging(vec2(x, feet.y), way, speed)
        }
    }

    pub(super) fn fly(&mut self, dt: f32) {
        if self.honking > 0.0 {
            self.honking -= dt;
        } else {
            self.at.x += self.way * self.speed * dt;
        }
    }

    pub(super) fn has_left(&self) -> bool {
        self.at.x * self.way
            > if self.way > 0.0 {
                WIDTH + OUTSIDE
            } else {
                OUTSIDE
            }
    }
}
