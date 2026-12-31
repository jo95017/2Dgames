//! What happened in a step, for the pictures and the sound.

use super::facts::Clue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    LetterArrived,
    /// A clue turned up, because the player asked or was wrong.
    ClueShown {
        clue: Clue,
    },
    /// It is not this country, and an ink pad is spent.
    Wrong {
        country: usize,
    },
    /// Something that cannot be done, such as trying the same country again.
    Refused,
    /// `new` if its stamp was not in the album before.
    Solved {
        points: u32,
        new: bool,
    },
    /// The last ink pad is spent, and the letter stays unposted.
    Missed,
    Won,
    Lost,
}
