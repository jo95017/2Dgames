//! What happened in a step, for the pictures and the sound.

use macroquad::math::Vec2;

use super::farm::Kind;
use super::world::Hop;

/// How a kitten came to grief.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mishap {
    Bump(Kind),
    Dog,
    Splash,
    Late,
}

/// A place is how far across, and which row up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    FarmStarted,
    Hopped {
        hop: Hop,
        /// Points for reaching a row for the first time.
        points: u32,
    },
    /// A hop with nowhere to go.
    Blocked,
    /// The kitten landed on something that floats.
    Boarded,
    Bumped {
        at: Vec2,
        by: Mishap,
    },
    Splashed {
        at: Vec2,
    },
    OutOfTime,
    Home {
        basket: usize,
        points: u32,
    },
    FarmDone {
        points: u32,
    },
    Won,
    Lost,
}
