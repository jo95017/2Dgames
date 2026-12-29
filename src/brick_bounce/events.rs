//! What happened in a step, for the pictures and the sound.

use macroquad::math::Vec2;

use super::bricks::{Kind, Shape};
use super::gifts::GiftKind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    WallStarted,
    Launched {
        at: Vec2,
    },
    /// A ball met the side or the top of the court.
    EdgeHit {
        at: Vec2,
    },
    /// `off` is how far from the bat's middle, from -1 to 1.
    BatHit {
        at: Vec2,
        off: f32,
    },
    /// A magnet bat caught a ball.
    Stuck {
        at: Vec2,
    },
    /// A brick cracked, but stood.
    BrickHit {
        at: Vec2,
        id: usize,
        kind: Kind,
        run: u32,
    },
    /// An unbreakable brick, or one still locked, turned the ball away.
    Clang {
        at: Vec2,
        id: usize,
    },
    BrickBroken {
        at: Vec2,
        shape: Shape,
        kind: Kind,
        colour: u8,
        /// Bricks hit since a ball last touched the bat, with this one.
        run: u32,
        points: u32,
    },
    /// A bursting brick went off.
    Burst {
        at: Vec2,
    },
    /// Help came for the last few bricks: a spark from above.
    Zapped {
        at: Vec2,
    },
    GiftDropped {
        at: Vec2,
    },
    GiftTaken {
        at: Vec2,
        kind: GiftKind,
    },
    NetCaught {
        at: Vec2,
    },
    /// One ball fell. Others may still be in play.
    BallLost {
        at: Vec2,
    },
    LifeLost,
    LifeWon,
    /// A ring of the vault came free.
    Unlocked {
        ring: u8,
    },
    WallCleared,
    Won,
    Lost,
}
