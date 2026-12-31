//! A cat in a flying saucer, who throws balls of wool.

use macroquad::math::{Vec2, vec2};

use super::rocket::Rocket;
use super::skill::Skill;
use super::sky::{HEIGHT, WIDTH, apart};
use crate::shared::random::Random;

/// How far from its middle each can be hit.
pub const CAT: f32 = 28.0;
pub const WOOL: f32 = 10.0;

pub const CAT_WORTH: u32 = 100;
const SPEED: f32 = 105.0;
/// How far beyond the side of the picture it comes from and goes to.
const OUTSIDE: f32 = 60.0;
const WOOL_LASTS: f32 = 3.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cat {
    pub at: Vec2,
    /// 1 when it is crossing to the right, and -1 to the left.
    pub way: f32,
    /// Seconds since it came, and before it throws.
    pub age: f32,
    pub until_throw: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wool {
    pub at: Vec2,
    pub velocity: Vec2,
    pub left: f32,
}

impl Cat {
    /// One at a place, crossing the way of `heading`.
    pub fn new(at: Vec2, heading: Vec2) -> Self {
        Self {
            at,
            way: if heading.x < 0.0 { -1.0 } else { 1.0 },
            age: 0.0,
            until_throw: 1.4,
        }
    }

    /// One that is about to come in at a side.
    pub fn enter(random: &mut Random) -> Self {
        let way = if random.unit() < 0.5 { -1.0 } else { 1.0 };
        let x = WIDTH / 2.0 - way * (WIDTH / 2.0 + OUTSIDE);
        Self::new(vec2(x, random.range(110.0, HEIGHT - 110.0)), vec2(way, 0.0))
    }

    pub fn velocity(&self) -> Vec2 {
        vec2(self.way * SPEED, (self.age * 1.7).cos() * 46.0)
    }

    pub fn fly(&mut self, dt: f32) {
        self.at += self.velocity() * dt;
        self.age += dt;
        self.until_throw -= dt;
    }

    /// Whether it has crossed the picture. It does not come back at the other side.
    pub fn has_left(&self) -> bool {
        let ahead = (self.at.x - WIDTH / 2.0) * self.way;
        ahead > WIDTH / 2.0 + OUTSIDE
    }

    pub fn throw(&self, rocket: &Rocket, skill: &Skill, random: &mut Random) -> Wool {
        let straight = apart(self.at, rocket.at).to_angle();
        let way = Vec2::from_angle(straight + random.spread(skill.stray));
        Wool {
            at: self.at + way * (CAT + WOOL),
            velocity: way * skill.wool,
            left: WOOL_LASTS,
        }
    }
}
