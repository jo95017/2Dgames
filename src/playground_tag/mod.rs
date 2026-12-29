//! The rules of Playground Tag. Nothing here draws, plays sound or reads the keyboard.
//!
//! Five children run about a playground. One of them is "it", which passes on by touch. The
//! player gathers marbles while somebody else is it, and chases while they are.

pub mod autopilot;
pub mod child;
pub mod events;
pub mod mind;
pub mod names;
pub mod playgrounds;
pub mod skill;
pub mod world;
pub mod yard;

pub use child::{Child, Nature};
pub use world::{Event, Input, Phase, World};

/// How many children play, counting the player.
pub const CHILDREN: usize = 5;

/// The player's place among the children.
pub const PLAYER: usize = 0;
