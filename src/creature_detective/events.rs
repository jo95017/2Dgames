//! What happened in a step, for the pictures and the sound. Cards and questions go by number.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    CaseStarted,
    /// The game answered a question.
    Asked {
        question: usize,
        yes: bool,
    },
    /// A card was turned, by the game or by the player.
    Turned {
        card: usize,
        down: bool,
    },
    /// It is not this one.
    WrongGuess {
        card: usize,
    },
    /// Something that cannot be done, such as asking the same question again.
    Refused,
    Solved {
        points: u32,
    },
    /// No questions are left, and a magnifying glass is spent.
    Missed,

    /// In a swapped case, the game asks a question,
    Quizzed {
        question: usize,
    },
    /// names an animal,
    Named {
        card: usize,
    },
    /// gives up, and asks which it was,
    Stumped,
    /// and the case is over. `slips` answers did not agree with the facts.
    Told {
        points: u32,
        slips: usize,
    },

    Won,
    Lost,
}
