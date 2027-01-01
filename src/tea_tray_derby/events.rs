//! What happened in a step, for the pictures and the sound. `who` is one of the other
//! kittens, and None is the player.

use super::course::Kind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    RunStarted,
    /// The flag drops, and everyone may go.
    Go,
    Tumbled {
        who: Option<usize>,
        on: Kind,
    },
    /// Two trays touched. `hard` is from 0 to 1.
    Bumped {
        who: Option<usize>,
        with: usize,
        hard: f32,
    },
    /// The player went between two flags.
    ThroughGate {
        gate: usize,
        points: u32,
    },
    /// The player went past two flags, but not between them.
    MissedGate {
        gate: usize,
    },
    TookOff {
        who: Option<usize>,
    },
    Landed {
        who: Option<usize>,
    },
    /// The player ran off the course into deep snow.
    IntoDeepSnow,
    /// The player passed a kitten, or was passed.
    Overtook {
        who: usize,
    },
    OvertakenBy {
        who: usize,
    },
    /// Another kitten is home.
    Home {
        who: usize,
    },
    /// The player is home, with enough kittens beaten.
    Finished {
        place: usize,
        points: u32,
    },
    /// Too many kittens were home first. A tray is spent on another try.
    FellShort,
    Won,
    Lost,
}
