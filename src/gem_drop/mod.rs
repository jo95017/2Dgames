//! The rules of Gem Drop. Nothing here draws, plays sound or reads the keyboard.
//!
//! The player swaps neighbouring gems to line up enough of a kind. They clear, the gems
//! above fall, and new ones drop in, until the level's goals are met.

mod autopilot;
pub mod board;
pub mod events;
pub mod hand;
pub mod levels;
mod matches;
pub mod skill;
pub mod world;

pub use events::Event;
pub use hand::Input;
pub use world::{Phase, World};
