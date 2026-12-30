//! What happened in a step, for the pictures and the sound.

use super::board::Cell;
use super::world::Way;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    WallStarted,
    /// Tiles slid one square. They went `way`, and the gap is now where the last of them was.
    Slid {
        way: Way,
        count: u32,
        gap: Cell,
    },
    /// A tile that cannot move, or a way with no tile to go.
    Stuck,
    /// The tile here is a good one to move.
    Hinted {
        at: Cell,
    },
    /// The picture is whole.
    Mended {
        points: u32,
    },
    /// Too many moves, or too long. A trowel is spent on another shuffle.
    TrowelSpent,
    Won,
    Lost,
}
