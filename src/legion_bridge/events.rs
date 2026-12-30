//! What happened in a step, for the pictures and the sound.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    BridgeStarted,
    /// A digit was typed, or rubbed out.
    Typed,
    Rubbed,
    /// A right answer laid stone number `stone`, from 0.
    StoneLaid {
        stone: usize,
        run: u32,
        points: u32,
    },
    Missed,
    BridgeBuilt {
        points: u32,
    },
    BonusStarted,
    NumeralRead {
        points: u32,
    },
    NumeralMissed,
    /// The barbarians reached the legion and took its lunch.
    Raided,
    Won,
    Lost,
}
