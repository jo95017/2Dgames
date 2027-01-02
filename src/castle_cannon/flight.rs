//! How pumpkins fly, and what they meet.

use macroquad::math::{Vec2, vec2};

use super::castle::{BOX_TALL, BOX_WIDE, Castle, Wall};
use super::land::Land;

/// Half a pumpkin's width.
pub const PUMPKIN: f32 = 12.0;

pub const GRAVITY: f32 = 360.0;
/// Speed for each point of power, and sideways pull for each point of wind.
pub const PUSH: f32 = 7.2;
pub const DRAFT: f32 = 9.0;

pub const STEP: f32 = 1.0 / 60.0;

/// Bounces before a bouncing pumpkin bursts, and the speed it keeps after each.
pub const BOUNCES: u32 = 4;
const SPRING: f32 = 0.66;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pumpkin {
    Plain,
    Bouncing,
    /// Becomes three at the top of its flight.
    Splitting,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ball {
    pub at: Vec2,
    pub vel: Vec2,
    pub kind: Pumpkin,
    pub bounces: u32,
    pub age: f32,
    /// Where it has been, a few steps apart.
    pub path: Vec<Vec2>,
}

impl Ball {
    pub fn new(at: Vec2, vel: Vec2, kind: Pumpkin) -> Self {
        Self {
            at,
            vel,
            kind,
            bounces: 0,
            age: 0.0,
            path: vec![at],
        }
    }

    pub fn advance(&mut self, wind: i32) {
        let pull = vec2(wind as f32 * DRAFT, GRAVITY);
        self.at += self.vel * STEP + pull * (STEP * STEP / 2.0);
        self.vel += pull * STEP;
        self.age += STEP;
    }

    /// Turns away from whatever it met.
    pub fn bounce(&mut self, normal: Vec2) {
        let into = self.vel.dot(normal).min(0.0);
        self.vel = (self.vel - normal * into * 2.0) * SPRING;
        self.at += normal * 2.0;
        self.bounces += 1;
    }

    pub fn is_out(&self) -> bool {
        !(-60.0..=1_340.0).contains(&self.at.x) || self.at.y > 780.0
    }
}

/// What a pumpkin may meet.
pub struct Scene<'a> {
    pub land: &'a Land,
    pub castle: &'a Castle,
    pub wall: Option<&'a Wall>,
    pub flag: Vec2,
    /// How near the flag counts.
    pub reach: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Meets {
    Flag,
    Box {
        column: usize,
        row: usize,
        normal: Vec2,
    },
    Wall {
        normal: Vec2,
    },
    Ground {
        normal: Vec2,
    },
}

impl Meets {
    /// The way out of it. None for the flag.
    pub fn normal(self) -> Option<Vec2> {
        match self {
            Self::Flag => None,
            Self::Box { normal, .. } | Self::Wall { normal } | Self::Ground { normal } => {
                Some(normal)
            }
        }
    }
}

impl Scene<'_> {
    pub fn meets(&self, at: Vec2) -> Option<Meets> {
        if at.distance(self.flag) < self.reach + PUMPKIN {
            return Some(Meets::Flag);
        }

        let castle = self.castle;
        let left = castle.columns.first().map_or(f32::INFINITY, |c| c.x);
        if at.x > left - PUMPKIN {
            for (index, column) in castle.columns.iter().enumerate() {
                if column.boxes == 0 {
                    continue;
                }
                let top = castle.top(column);
                let low = vec2(column.x, top);
                let high = vec2(column.x + BOX_WIDE, castle.base);
                if let Some(normal) = touches(at, low, high) {
                    let up = (castle.base - at.y) / BOX_TALL;
                    let row = (up.max(0.0) as usize).min(column.boxes - 1);
                    return Some(Meets::Box {
                        column: index,
                        row,
                        normal,
                    });
                }
            }
        }

        if let Some(wall) = self.wall {
            let low = vec2(wall.x - wall.half, wall.top);
            let high = vec2(wall.x + wall.half, 900.0);
            if let Some(normal) = touches(at, low, high) {
                return Some(Meets::Wall { normal });
            }
        }

        if at.y + PUMPKIN > self.land.at(at.x) {
            let slope = self.land.at(at.x + 10.0) - self.land.at(at.x - 10.0);
            let normal = vec2(slope, -20.0).normalize();
            return Some(Meets::Ground { normal });
        }
        None
    }

    /// Whether a plain pumpkin would meet the flag before anything else.
    pub fn is_hit_by(&self, at: Vec2, vel: Vec2, wind: i32) -> bool {
        let mut ball = Ball::new(at, vel, Pumpkin::Plain);
        while !ball.is_out() {
            ball.advance(wind);
            if let Some(met) = self.meets(ball.at) {
                return met == Meets::Flag;
            }
        }
        false
    }
}

/// The way out of a box that a pumpkin at `at` touches.
fn touches(at: Vec2, low: Vec2, high: Vec2) -> Option<Vec2> {
    let off = at - at.clamp(low, high);
    if off.length_squared() >= PUMPKIN * PUMPKIN {
        return None;
    }
    if off != Vec2::ZERO {
        return Some(off.normalize());
    }
    // Its middle is already inside: out by the nearest of the left, the right and the top.
    let ways = [
        (at.x - low.x, vec2(-1.0, 0.0)),
        (high.x - at.x, vec2(1.0, 0.0)),
        (at.y - low.y, vec2(0.0, -1.0)),
    ];
    ways.into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, way)| way)
}
