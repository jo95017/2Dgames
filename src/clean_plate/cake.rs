//! The wedding cake at the end: beaten a tier at a time, from the bottom up.

use macroquad::math::{Vec2, vec2};

use super::LANE;
use super::skill::Skill;

pub const TIER_HEIGHT: f32 = 44.0;

/// Where the cake's foot stands once it has slid in.
const STAND: f32 = 258.0;

#[derive(Debug, Clone)]
pub struct Cake {
    /// The middle of its foot.
    pub pos: Vec2,
    pub age: f32,
    /// Bins each tier still takes, from the bottom up.
    pub tiers: Vec<u32>,
    /// Bins a whole tier takes.
    pub icing: u32,
    /// How far the tiers above still have to drop on to where one was.
    pub drop: f32,
    drop_vel: f32,
    /// Seconds since it was last hit.
    pub struck: f32,
    pace: f32,
}

impl Cake {
    pub fn new(skill: &Skill) -> Self {
        Self {
            pos: vec2((LANE.0 + LANE.1) / 2.0, -30.0),
            age: 0.0,
            tiers: vec![skill.icing; skill.tiers],
            icing: skill.icing,
            drop: 0.0,
            drop_vel: 0.0,
            struck: 10.0,
            pace: 0.45 + 0.08 * f32::from(skill.level),
        }
    }

    /// Half the width of a tier, counted from the top.
    pub fn half_width(from_top: usize) -> f32 {
        48.0 + 24.0 * from_top as f32
    }

    pub fn glide(&mut self, dt: f32) {
        self.age += dt;
        self.struck += dt;
        self.pos.y += (STAND - self.pos.y) * (dt * 1.4).min(1.0);
        let swing = (LANE.1 - LANE.0) / 2.0 - 190.0;
        self.pos.x = (LANE.0 + LANE.1) / 2.0 + swing * (self.age * self.pace).sin();

        self.drop_vel += 700.0 * dt;
        self.drop -= self.drop_vel * dt;
        if self.drop <= 0.0 {
            self.drop = 0.0;
            self.drop_vel = 0.0;
        }
    }

    pub fn is_hit_by(&self, bin: Vec2) -> bool {
        let Some(top) = self.tiers.len().checked_sub(1) else {
            return false;
        };
        let foot = self.pos.y - self.drop;
        (bin.x - self.pos.x).abs() < Self::half_width(top) + 8.0
            && (foot - TIER_HEIGHT..foot).contains(&bin.y)
    }

    /// Takes one bin. Returns whether a tier fell.
    pub fn hit(&mut self) -> bool {
        self.struck = 0.0;
        let Some(foot) = self.tiers.first_mut() else {
            return false;
        };
        *foot = foot.saturating_sub(1);
        if *foot > 0 {
            return false;
        }
        self.tiers.remove(0);
        self.drop = TIER_HEIGHT;
        self.drop_vel = -60.0;
        true
    }
}
