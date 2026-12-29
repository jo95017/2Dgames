//! One ball, and the laws of its bounces.

use macroquad::math::Vec2;

use super::bricks::Brick;
use crate::shared::random::Random;

/// Radius of a ball.
pub const BALL: f32 = 10.0;

/// The least share of a ball's speed that goes up or down, so that no path is near flat.
const STEEP: f32 = 0.3;

/// How far from straight up the very end of the bat sends a ball, in radians, and how far
/// the very middle does: a ball sent dead straight could go up and down for ever.
const LEAN: f32 = 1.02;
const LEAST: f32 = 0.06;

/// Seconds without meeting a brick or the bat before a bounce is bent, and before the
/// ball is drawn down.
const RESTLESS: f32 = 2.0;
const HEAVY: f32 = 4.0;

/// Seconds after which it slips through whatever cannot break, which may be all that
/// holds it up.
const SLIPPERY: f32 = 7.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Ball {
    pub at: Vec2,
    pub vel: Vec2,
    /// Where on the bat it sits, from the middle, until it is launched.
    pub resting: Option<f32>,
    /// Seconds since it met the bat or a brick that can break.
    pub quiet: f32,
}

impl Ball {
    pub fn resting(off: f32) -> Self {
        Self {
            at: Vec2::ZERO,
            vel: Vec2::ZERO,
            resting: Some(off),
            quiet: 0.0,
        }
    }

    /// Turns the ball away from a surface that faces `normal` and moves at `moving`.
    pub fn bounce(&mut self, normal: Vec2, moving: Vec2, speed: f32, random: &mut Random) {
        let closing = (self.vel - moving).dot(normal);
        if closing < 0.0 {
            self.vel -= normal * closing * 2.0;
        }
        if self.quiet > RESTLESS {
            let bend = random.spread(0.06 * self.quiet);
            self.vel = Vec2::from_angle(bend).rotate(self.vel);
        }
        self.settle(speed);
    }

    /// Gives the ball its proper speed, and a path steep enough.
    pub fn settle(&mut self, speed: f32) {
        let mut way = self.vel.normalize_or(Vec2::Y);
        if way.y.abs() < STEEP {
            way.y = if way.y < 0.0 { -STEEP } else { STEEP };
            way.x = (1.0 - STEEP * STEEP).sqrt() * way.x.signum();
        }
        self.vel = way * speed;
    }

    /// A ball that has met nothing for a while grows heavy, and comes back to the bat.
    pub fn tire(&mut self, dt: f32) {
        self.quiet += dt;
        if self.quiet > HEAVY {
            let most = (self.quiet - HEAVY) * dt;
            let turn = self.vel.angle_between(Vec2::Y).clamp(-most, most);
            self.vel = Vec2::from_angle(turn).rotate(self.vel);
            // It tips over the top at once, since no path may be near flat.
            if self.vel.y.abs() < self.vel.length() * STEEP {
                self.vel.y = self.vel.y.abs();
            }
        }
    }

    pub fn slips_through(&self, brick: &Brick) -> bool {
        self.quiet > SLIPPERY && !brick.is_open()
    }

    /// Bends the path towards a place, but only onwards: it never turns back.
    pub fn lean_to(&mut self, target: Vec2, most: f32) {
        let way = target - self.at;
        if way.y * self.vel.y > 0.0 {
            let turn = self.vel.angle_between(way).clamp(-most, most);
            self.vel = Vec2::from_angle(turn).rotate(self.vel);
        }
    }
}

/// The way the bat sends a ball, from where they meet: `off` runs from -1 to 1. A ball
/// from the very middle keeps to the side it was going.
pub fn sent(off: f32, across: f32) -> Vec2 {
    let mut lean = off.clamp(-1.0, 1.0) * LEAN;
    if lean.abs() < LEAST {
        let side = if off.abs() > 0.02 { off } else { across };
        lean = LEAST.copysign(side);
    }
    Vec2::new(lean.sin(), -lean.cos())
}

/// Where the bat should meet a ball to send it towards `way`: the reverse of [`sent`].
pub fn aimed(way: Vec2) -> f32 {
    (way.x.atan2(-way.y) / LEAN).clamp(-1.0, 1.0)
}
