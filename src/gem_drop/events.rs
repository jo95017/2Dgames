//! What happened in a step, for the pictures and the sound.

use super::board::{Cell, Colour, Kind, Swap};
use super::levels::Target;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    LevelBegun {
        level: usize,
    },
    HandMoved,
    Picked {
        cell: Cell,
    },
    PutDown,
    Swapped {
        swap: Swap,
    },
    SlidBack {
        swap: Swap,
    },
    /// One blow of a chain. The first is 1.
    Wave {
        chain: u32,
        gems: u32,
        points: u32,
    },
    Cleared {
        cell: Cell,
        kind: Kind,
        chain: u32,
    },
    /// A special gem went off. A prism names the colour it clears.
    Fired {
        cell: Cell,
        kind: Kind,
        colour: Option<Colour>,
    },
    Made {
        cell: Cell,
        kind: Kind,
    },
    IceBroken {
        cell: Cell,
        left: u8,
    },
    KeyWon {
        cell: Cell,
    },
    GoalMet {
        target: Target,
    },
    Landed {
        cell: Cell,
    },
    Shuffled,
    /// A move left over became a special gem.
    Spared {
        cell: Cell,
    },
    LevelWon {
        level: usize,
    },
    OutOfMoves,
    HeartLost {
        left: u32,
    },
    GameWon,
    GameOver,
}
