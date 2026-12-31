//! Lumps of cheese, and the crumbs they come to.

use macroquad::math::{Vec2, vec2};

use super::sky::wrap;
use crate::shared::random::Random;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Big,
    Middling,
    Small,
}

impl Size {
    pub fn radius(self) -> f32 {
        match self {
            Self::Big => 60.0,
            Self::Middling => 36.0,
            Self::Small => 20.0,
        }
    }

    /// What a lump of this size splits into two of.
    pub fn half(self) -> Option<Self> {
        match self {
            Self::Big => Some(Self::Middling),
            Self::Middling => Some(Self::Small),
            Self::Small => None,
        }
    }

    /// How fast it goes, compared with a big one.
    pub fn haste(self) -> f32 {
        match self {
            Self::Big => 1.0,
            Self::Middling => 1.3,
            Self::Small => 1.6,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lump {
    pub at: Vec2,
    pub velocity: Vec2,
    pub size: Size,
    /// Radians it has turned, and turns each second.
    pub angle: f32,
    pub spin: f32,
    /// Tells it from the others, and chooses its shape.
    pub id: u32,
}

impl Lump {
    pub fn drift(&mut self, dt: f32) {
        self.at = wrap(self.at + self.velocity * dt);
        self.angle += self.spin * dt;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crumb {
    pub at: Vec2,
    pub velocity: Vec2,
    /// Seconds before it is gone.
    pub left: f32,
}

/// Points for breaking a lump of any size. Most of the points are in the crumbs, which have to
/// be flown to, so that sitting still and shooting pays badly.
pub const LUMP_WORTH: u32 = 5;

/// Crumbs from one small lump, how long they last, and what each is worth.
pub const CRUMBS: usize = 3;
pub const CRUMB_LASTS: f32 = 7.0;
pub const CRUMB_WORTH: u32 = 25;

/// What a small lump comes to.
pub fn crumble(lump: &Lump, random: &mut Random) -> [Crumb; CRUMBS] {
    let turn = random.range(0.0, std::f32::consts::TAU);
    std::array::from_fn(|i| {
        let way = Vec2::from_angle(turn + i as f32 / CRUMBS as f32 * std::f32::consts::TAU);
        Crumb {
            at: wrap(lump.at + way * 8.0),
            velocity: lump.velocity * 0.25 + way * vec2(14.0, 14.0),
            left: CRUMB_LASTS,
        }
    })
}
