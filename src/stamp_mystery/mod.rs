//! The rules of The Stamp Mystery. Nothing here draws, plays sound or reads the keyboard.
//!
//! A country goes by its place in the table of [`facts`].

mod album;
pub mod autopilot;
mod events;
pub mod facts;
mod file;
pub mod flags;
pub mod map;
mod page;
mod skill;
mod world;

pub use album::Album;
pub use events::Event;
pub use skill::{NAMES, Skill};
pub use world::{Input, LETTERS, Phase, World};
