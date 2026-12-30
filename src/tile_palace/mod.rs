//! The rules of Tile Palace. Nothing here draws, plays sound or reads the keyboard.
//!
//! A wall is a square of tiles with one gap. Cells are counted from the top left.

pub mod autopilot;
mod board;
mod events;
mod skill;
mod solver;
mod world;

pub use crate::shared::keys::Way;
pub use board::{Board, Cell};
pub use events::Event;
pub use skill::{NAMES, Skill};
pub use world::{Input, Phase, WALLS, World};
