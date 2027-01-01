//! Six lessons, one for each piece. Each is a few small boards with something to do on them.

use super::board::{Board, Kind, Move, Side};

/// A lesson for each, in the order that they are best learned.
pub const LESSONS: [Kind; 6] = [
    Kind::Pawn,
    Kind::Rook,
    Kind::Bishop,
    Kind::Queen,
    Kind::Knight,
    Kind::King,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Take every barbarian. They stand still.
    TakeAll,
    /// Get a pawn to the far side before the barbarians do.
    Race,
    /// Get the king out of check, in one move.
    Escape,
    /// Give checkmate in one move.
    Mate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub goal: Goal,
    fen: &'static str,
}

const fn stage(goal: Goal, fen: &'static str) -> Stage {
    Stage { goal, fen }
}

const PAWN: &[Stage] = &[stage(Goal::Race, "8/pppppppp/8/8/8/8/PPPPPPPP/8 w - - 0 1")];
const ROOK: &[Stage] = &[
    stage(Goal::TakeAll, "8/8/3p4/8/8/8/8/3R4 w - - 0 1"),
    stage(Goal::TakeAll, "8/1p4p1/8/3p4/8/6p1/1p6/R7 w - - 0 1"),
];
const BISHOP: &[Stage] = &[
    stage(Goal::TakeAll, "8/8/7p/8/8/8/8/2B5 w - - 0 1"),
    stage(Goal::TakeAll, "8/8/3p3p/8/1p6/4p1p1/8/2B5 w - - 0 1"),
];
const QUEEN: &[Stage] = &[
    stage(Goal::TakeAll, "8/8/3p4/7p/8/8/8/3Q4 w - - 0 1"),
    stage(Goal::TakeAll, "8/7p/p7/3p2p1/8/1p5p/8/3Q4 w - - 0 1"),
];
const KNIGHT: &[Stage] = &[
    stage(Goal::TakeAll, "8/8/8/8/3p4/2p5/8/1N6 w - - 0 1"),
    stage(Goal::TakeAll, "8/8/5p2/3p4/4p3/2p3p1/8/1N6 w - - 0 1"),
];
const KING: &[Stage] = &[
    stage(Goal::Escape, "4k3/8/8/8/4r3/8/8/4K3 w - - 0 1"),
    stage(Goal::Mate, "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1"),
    stage(Goal::Mate, "7k/8/5K2/8/8/8/6Q1/8 w - - 0 1"),
];

pub fn stages(kind: Kind) -> &'static [Stage] {
    match kind {
        Kind::Pawn => PAWN,
        Kind::Rook => ROOK,
        Kind::Bishop => BISHOP,
        Kind::Queen => QUEEN,
        Kind::Knight => KNIGHT,
        Kind::King => KING,
    }
}

/// How a stage stands after a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Going,
    Done,
    /// It cannot be done from here.
    Spoilt,
}

impl Stage {
    pub fn board(&self) -> Board {
        Board::from_fen(self.fen).expect("the lessons are written properly")
    }

    /// Whether the barbarians move too.
    pub fn is_battle(&self) -> bool {
        self.goal == Goal::Race
    }

    /// How things stand after `last`, which one side has just played.
    pub fn standing(&self, board: &Board, last: Move) -> Standing {
        let any = |side: Side| board.pieces().any(|(_, piece)| piece.side == side);
        match self.goal {
            Goal::TakeAll if !any(Side::Barbarians) => Standing::Done,
            Goal::TakeAll => {
                let still = board.clone().with_turn(Side::Romans);
                if still.legal_moves().is_empty() {
                    Standing::Spoilt
                } else {
                    Standing::Going
                }
            }
            // A pawn that got there has become something else.
            Goal::Race if last.promote.is_some() => match board.turn {
                Side::Barbarians => Standing::Done,
                Side::Romans => Standing::Spoilt,
            },
            Goal::Race if !any(Side::Barbarians) => Standing::Done,
            Goal::Race if board.legal_moves().is_empty() => Standing::Spoilt,
            Goal::Race => Standing::Going,
            // Only moves that do it are allowed.
            Goal::Escape => Standing::Done,
            Goal::Mate => {
                if board.is_in_check(board.turn) && board.legal_moves().is_empty() {
                    Standing::Done
                } else {
                    Standing::Spoilt
                }
            }
        }
    }
}
