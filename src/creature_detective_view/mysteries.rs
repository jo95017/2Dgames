//! What has been going on in town. Each case has one of these, on a note pinned over the desk.
//! They are about the crime and never about the animal: nothing here may read as a fact, or
//! give away who it was.

pub struct Mystery {
    pub question: &'static str,
    /// What the culprit has to say for itself, or what became of it all.
    pub excuse: &'static str,
}

const fn mystery(question: &'static str, excuse: &'static str) -> Mystery {
    Mystery { question, excuse }
}

/// More than the walls in the longest game, so that none comes twice: eight cases, and two
/// more tries.
pub const MYSTERIES: [Mystery; 12] = [
    mystery(
        "Who ate the last custard cream?",
        "\"It was already missing when I ate it.\"",
    ),
    mystery(
        "Who filled the filing cabinet with jelly?",
        "It was filed under J. Miss Wren cannot fault it.",
    ),
    mystery(
        "Who stole every E from the town sign?",
        "\"I am vry, vry sorry.\"",
    ),
    mystery(
        "Who drew a moustache on the mayor?",
        "The mayor likes it. He is growing one to match.",
    ),
    mystery(
        "Who put marmalade in the typewriter?",
        "The letters are sticky now, but the stamps stay on.",
    ),
    mystery(
        "Who set every clock to pudding time?",
        "It is still pudding time. Nobody has complained.",
    ),
    mystery(
        "Who put a whoopee cushion on the judge's chair?",
        "The judge has asked to borrow it.",
    ),
    mystery(
        "Who plays the tuba on the fire escape?",
        "\"I promise to practise.\" That was the problem.",
    ),
    mystery(
        "Who tied the whole town up in red string?",
        "It was going to be a scarf.",
    ),
    mystery(
        "Who hid all the left shoes?",
        "They were behind the right ones. Nobody looked.",
    ),
    mystery(
        "Who rang at midnight to ask the time?",
        "It was midnight. \"Thank you,\" said the culprit.",
    ),
    mystery(
        "Who swapped the town statue for a snowman?",
        "It was a warm night. The evidence has gone.",
    ),
];

/// The mystery for the wall that is the `walls`th of a game, counted from 0.
pub fn mystery_of(seed: u64, walls: usize) -> &'static Mystery {
    let first = (seed % MYSTERIES.len() as u64) as usize;
    &MYSTERIES[(first + walls) % MYSTERIES.len()]
}
