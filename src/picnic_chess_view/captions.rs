//! What is said, in capitals and never at length. Nothing here is needed to play.

use crate::picnic_chess::{Ending, Goal, Kind, Side, Why};

pub fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::Pawn => "PAWN",
        Kind::Knight => "KNIGHT",
        Kind::Bishop => "BISHOP",
        Kind::Rook => "ROOK",
        Kind::Queen => "QUEEN",
        Kind::King => "KING",
    }
}

/// How a piece moves, for its lesson.
pub fn manner(kind: Kind) -> &'static str {
    match kind {
        Kind::Pawn => "ONE STEP ON, OR TWO FROM HOME. IT TAKES ON THE SLANT.",
        Kind::Knight => "TWO ALONG AND ONE ACROSS. IT JUMPS OVER ANYBODY.",
        Kind::Bishop => "ON THE SLANT, AS FAR AS IT LIKES.",
        Kind::Rook => "STRAIGHT, AS FAR AS IT LIKES.",
        Kind::Queen => "STRAIGHT OR ON THE SLANT, AS FAR AS SHE LIKES.",
        Kind::King => "ONE STEP, ANY WAY. NEVER INTO DANGER.",
    }
}

pub fn goal(goal: Goal) -> &'static str {
    match goal {
        Goal::TakeAll => "SEND THEM ALL TO THE PICNIC.",
        Goal::Race => "GET A PAWN TO THE FLAGS FIRST.",
        Goal::Escape => "CHECK! YOUR KING IS IN DANGER. GET HIM OUT OF IT.",
        Goal::Mate => "CHECKMATE HIM IN ONE MOVE: IN DANGER, AND NO WAY OUT.",
    }
}

/// Why a piece has come back.
pub fn why(why: Why, kind: Kind) -> String {
    match why {
        Why::NotItsWay => format!("A {} DOESN'T MOVE LIKE THAT.", name(kind)),
        Why::InTheWay => "SOMEBODY IS IN THE WAY.".into(),
        Why::StillInCheck => "THE KING WOULD STILL BE IN CHECK.".into(),
        Why::IntoCheck => "THAT WOULD PUT OUR KING IN CHECK.".into(),
        Why::NoCastling => "THE KING CAN'T CASTLE JUST NOW.".into(),
    }
}

/// The warning before a move that loses something. A king is lost by checkmate.
pub fn warning(lost: Kind) -> String {
    match lost {
        Kind::King => "THAT LETS HIM GIVE CHECKMATE! MOVE THERE AGAIN IF YOU MEAN IT.".into(),
        _ => format!(
            "THAT LOSES YOUR {}! MOVE THERE AGAIN IF YOU MEAN IT.",
            name(lost)
        ),
    }
}

const OPENERS: [&str; 3] = [
    "YOU GO FIRST. I HAVE PIE.",
    "CHESS FIRST. THEN SECONDS.",
    "WHOEVER LOSES WASHES UP.",
];
/// The chief has taken somebody.
const WELCOMES: [&str; 6] = [
    "SIT DOWN! EAT UP!",
    "ONE MORE FOR PIE!",
    "MIND THE GOOSE. HE BITES.",
    "HAVE A CHAIR. HAVE TWO.",
    "YOU LOOKED HUNGRY.",
    "THERE ARE CLEAN FORKS. SOMEWHERE.",
];
/// The chief has lost somebody.
const GRUMBLES: [&str; 6] = [
    "HE ONLY CAME FOR THE PIE.",
    "SAVE ME A SAUSAGE!",
    "I MEANT YOU TO DO THAT.",
    "NOW THERE'S LESS PIE.",
    "HE DIDN'T EVEN WAVE.",
    "THAT WAS MY FAVOURITE HAT.",
];
const CHECKS: [&str; 3] = [
    "CHECK! YOUR KING IS IN DANGER.",
    "CHECK! MIND YOUR KING.",
    "CHECK! LOOK AFTER YOUR KING.",
];
const CHECKED: [&str; 3] = [
    "CHECK? I WAS EATING!",
    "CHECK? HIDE THE KING!",
    "CHECK? WHO DID THAT?",
];

fn one(lines: &[&'static str], turn: u32) -> &'static str {
    lines[turn as usize % lines.len()]
}

pub fn opener(turn: u32) -> &'static str {
    one(&OPENERS, turn)
}

/// What the chief says when one of this side's is taken.
pub fn taken(whose: Side, turn: u32) -> &'static str {
    match whose {
        Side::Romans => one(&WELCOMES, turn),
        Side::Barbarians => one(&GRUMBLES, turn),
    }
}

/// What the chief says when this side is in check.
pub fn check(whose: Side, turn: u32) -> &'static str {
    match whose {
        Side::Romans => one(&CHECKS, turn),
        Side::Barbarians => one(&CHECKED, turn),
    }
}

/// An ending's name, and what it means. `stuck` is whoever would have moved next.
pub fn ending(ending: Ending, stuck: Side, two: bool, lesson: Kind) -> (String, String) {
    let (their, they) = match (stuck, two) {
        (Side::Romans, false) => ("YOUR", "YOU HAVE"),
        (Side::Barbarians, false) => ("THE CHIEF'S", "THE CHIEF HAS"),
        (Side::Romans, true) => ("THE ROMAN", "THE ROMANS HAVE"),
        (Side::Barbarians, true) => ("THE BARBARIAN", "THE BARBARIANS HAVE"),
    };
    match ending {
        Ending::Checkmate(winner) => {
            let heading = match (winner, two) {
                (Side::Romans, false) => "CHECKMATE! YOU WIN",
                (Side::Barbarians, false) => "CHECKMATE! HE WINS",
                (Side::Romans, true) => "CHECKMATE! ROMANS WIN",
                (Side::Barbarians, true) => "CHECKMATE! BARBARIANS WIN",
            };
            (
                heading.into(),
                format!("{their} KING IS IN CHECK, AND NOTHING CAN SAVE HIM."),
            )
        }
        Ending::Stalemate => (
            "STALEMATE! A DRAW".into(),
            format!("{they} NO MOVE TO MAKE, BUT THE KING IS NOT IN CHECK. SO NOBODY WINS."),
        ),
        Ending::Repetition => (
            "THE SAME AGAIN! A DRAW".into(),
            "THE BOARD HAS LOOKED EXACTLY LIKE THIS THREE TIMES. SO NOBODY WINS.".into(),
        ),
        Ending::FiftyMoves => (
            "FIFTY QUIET MOVES! A DRAW".into(),
            "FIFTY MOVES EACH, WITH NOBODY TAKEN AND NO PAWN MOVED. SO NOBODY WINS.".into(),
        ),
        Ending::TooFewPieces => (
            "TOO FEW LEFT! A DRAW".into(),
            "NEITHER SIDE HAS ENOUGH PIECES TO GIVE CHECKMATE. SO NOBODY WINS.".into(),
        ),
        Ending::LessonDone => (
            "LESSON DONE!".into(),
            format!("NOW YOU KNOW THE {}.", name(lesson)),
        ),
    }
}
