//! The rules of Picnic Chess. Nothing here draws, plays sound or reads the keyboard.
//!
//! The Romans are white, and sit at the bottom of the board. Squares are numbered from their
//! left corner, a1, along each row in turn.

pub mod autopilot;
mod board;
mod events;
mod lesson;
pub mod opponent;
mod skill;
mod world;

pub use crate::shared::keys::Way;
pub use board::{Board, Kind, Move, Piece, Side, Square, file, row};
pub use events::{Event, Why};
pub use lesson::{Goal, LESSONS, Stage};
pub use skill::{NAMES, Skill};
pub use world::{Ending, Input, MOVING, Mode, Phase, READY, SHOWN, World};
