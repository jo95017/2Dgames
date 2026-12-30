//! What happened in a step, for the pictures and the sound.

use macroquad::math::Vec2;

use super::flight::Pumpkin;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    CastleStarted,
    /// The angle or the power changed by hand.
    Turned,
    Fired {
        at: Vec2,
        pumpkin: Pumpkin,
    },
    /// A splitting pumpkin came apart.
    Split {
        at: Vec2,
    },
    Bounced {
        at: Vec2,
    },
    /// A box was knocked out of the castle.
    BoxHit {
        at: Vec2,
        column: usize,
    },
    WallHit {
        at: Vec2,
    },
    /// A pumpkin burst.
    Splat {
        at: Vec2,
    },
    /// A pumpkin flew out of the picture.
    Gone,
    CastleDown {
        at: Vec2,
        points: u32,
    },
    /// The pumpkins ran out, and another cart brings more.
    CartSpent,
    Won,
    Lost,
}
