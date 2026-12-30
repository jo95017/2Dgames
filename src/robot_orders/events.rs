//! What happened in a step, for the pictures and the sound.

use super::order::{Order, Place};
use super::room::{Cell, Stumble, Way};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    RoomStarted,
    /// An order went into a list, or out of one.
    Written,
    Rubbed,
    /// An edit with nothing to do: a full list, or no list to follow.
    Refused,
    SetOff,
    /// The robot is doing an order, which leaves it here.
    Did {
        order: Order,
        /// Which list the order is in, and where.
        place: Place,
        at: Cell,
        way: Way,
    },
    /// The robot has run into something.
    Bumped,
    BoltTaken {
        at: Cell,
    },
    DoorOpened {
        at: Cell,
    },
    /// The robot could go no further.
    SatDown {
        why: Stumble,
    },
    /// Every try is used. A battery is spent on another room.
    BatterySpent,
    Charged {
        points: u32,
    },
    Won,
    Lost,
}
