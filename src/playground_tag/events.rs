//! What goes into a step of the game, and what comes out of it.

use macroquad::math::Vec2;

use super::yard::Cell;

/// What the player presses.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// The way they want to run, of any length. Zero stands still.
    pub want: Vec2,
    pub dash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The playground's name is on show.
    Ready,
    Playing,
    /// The playtime is over, and how it went is on show.
    Rest(Outcome),
    Finished,
}

/// How a playtime ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    AllMarbles,
    /// The bell went while somebody else was it.
    Free,
    /// The bell went while the player was it.
    Caught,
    OutOfStars,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Marble {
        at: Cell,
    },
    TreatArrives {
        at: Cell,
    },
    TreatEaten {
        at: Cell,
    },
    Tagged {
        by: usize,
        who: usize,
    },
    /// Whoever is it calls one, two or three.
    Count {
        number: u8,
    },
    /// The count is over, and the chase is on.
    Chase,
    Dash,
    StarLost,
    StarWon,
    /// The player has been it for too long.
    TooLong,
    /// One of the last ten seconds.
    Tick,
    Bell {
        outcome: Outcome,
    },
    /// The next playground opens.
    Opens,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Treat {
    pub cell: Cell,
    pub left: f32,
}
