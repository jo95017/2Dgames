//! What happened in a step, for the pictures and the sound.

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// `run` counts right letters since the last wrong one.
    Right {
        letter: u8,
        run: u32,
        points: u32,
    },
    Wrong {
        letter: u8,
    },
    /// A letter that was already used. It costs nothing.
    Again {
        letter: u8,
    },
    /// Wrong letters that faded away to help.
    Hint(Vec<u8>),
    Launched {
        points: u32,
    },
    /// The countdown ran out, and it rained.
    Scrubbed,
    NewWord,
    Won,
    Over,
}
