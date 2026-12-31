//! The rules of Creature Detective. Nothing here draws, plays sound or reads the keyboard.
//!
//! Animals and questions go by their places in the tables of [`facts`], and cards by their
//! places on the wall.

pub mod autopilot;
mod case;
mod events;
pub mod facts;
mod skill;
mod world;

pub use events::Event;
pub use skill::{NAMES, Skill};
pub use world::{CASES, Card, Input, Phase, Reply, World};
