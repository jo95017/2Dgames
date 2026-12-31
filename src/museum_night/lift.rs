//! Lifts, which stop at every floor.

use macroquad::math::{Vec2, vec2};

use super::halls::Shaft;

/// Half of a lift's width.
pub const LIFT: f32 = 40.0;

const SPEED: f32 = 90.0;
/// Seconds at each floor.
const STOP: f32 = 1.1;

#[derive(Debug, Clone, PartialEq)]
pub struct Lift {
    /// The middle of the board that one stands on.
    pub at: Vec2,
    pub rising: bool,
    /// Seconds before it goes on.
    pub waiting: f32,
    /// Where it was a step ago.
    pub(super) was: f32,
    /// The heights of its floors, from the top down, and the one it is at or making for.
    stops: &'static [f32],
    next: usize,
}

impl Lift {
    pub(super) fn new(shaft: &'static Shaft) -> Self {
        let next = shaft.stops.len() - 1;
        let y = shaft.stops[next];
        Self {
            at: vec2(shaft.x, y),
            rising: true,
            waiting: STOP,
            was: y,
            stops: &shaft.stops,
            next,
        }
    }

    /// The heights of its highest and lowest floors.
    pub fn reach(&self) -> (f32, f32) {
        (self.stops[0], self.stops[self.stops.len() - 1])
    }

    /// Returns whether it has just come to a floor.
    pub(super) fn run(&mut self, dt: f32) -> bool {
        self.was = self.at.y;
        if self.waiting > 0.0 {
            self.waiting -= dt;
            if self.waiting <= 0.0 {
                if self.next == 0 {
                    self.rising = false;
                } else if self.next == self.stops.len() - 1 {
                    self.rising = true;
                }
                self.next = if self.rising {
                    self.next - 1
                } else {
                    self.next + 1
                };
            }
            return false;
        }
        let to = self.stops[self.next];
        let go = SPEED * dt;
        self.at.y += (to - self.at.y).clamp(-go, go);
        if self.at.y == to {
            self.waiting = STOP;
            return true;
        }
        false
    }
}
