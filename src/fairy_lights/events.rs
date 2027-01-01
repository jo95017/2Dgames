//! What happened in a step, for the pictures and the sound.

use macroquad::math::Vec2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    VillageStarted,
    /// The keys chose another bulb.
    Chose {
        bulb: usize,
    },
    PickedUp {
        bulb: usize,
    },
    /// A bulb was put down somewhere new, which cost a move.
    PutDown {
        bulb: usize,
    },
    /// A bulb was put back where it came from, which cost nothing.
    PutBack {
        bulb: usize,
    },
    /// Somebody tried to pick up a bulb that is nailed in place.
    Nailed {
        bulb: usize,
    },
    /// The number of lit wires changed, perhaps while a bulb is still in the hand.
    Wires {
        lit: usize,
        before: usize,
    },
    Hinted {
        bulb: usize,
        to: Vec2,
    },
    /// No wires cross, and the village lights up.
    Lit {
        points: u32,
    },
    /// Too many moves. A fuse is spent on another tangle.
    FuseSpent,
    Won,
    Lost,
}
