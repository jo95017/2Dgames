//! What happened in a step, for the pictures and the sound.

use super::board::{Kind, Move, Piece, Side, Square};
use super::world::Ending;

/// Why a move is not allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// That piece does not move like that.
    NotItsWay,
    /// It does, but something stands between.
    InTheWay,
    /// The king is in check, and would still be.
    StillInCheck,
    /// The king would be in check.
    IntoCheck,
    /// The king may not castle now.
    NoCastling,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Started,
    /// The keys went to another square.
    Pointed {
        at: Square,
    },
    PickedUp {
        at: Square,
    },
    PutBack {
        at: Square,
    },
    /// There is nothing of the player's here.
    NotYours {
        at: Square,
    },
    NotAllowed {
        next: Move,
        why: Why,
    },
    /// The move would lose the piece on `at`. Making it again plays it.
    Warned {
        next: Move,
        at: Square,
    },
    Moved {
        side: Side,
        piece: Piece,
        next: Move,
    },
    /// Somebody is off to the picnic.
    Taken {
        at: Square,
        piece: Piece,
    },
    Castled {
        from: Square,
        to: Square,
    },
    /// A pawn is at the far side, and the player says what it becomes.
    Choosing,
    Promoted {
        at: Square,
        kind: Kind,
    },
    Check {
        side: Side,
    },
    TookBack,
    /// There are no more moves to take back.
    CannotTakeBack,
    /// A stage of a lesson is done, or must be tried again.
    StageDone,
    StageAgain,
    Over {
        ending: Ending,
    },
}
