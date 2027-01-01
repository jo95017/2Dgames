//! The rules of Fairy Lights. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the field's own units, from its top left corner, with y down.

mod advice;
pub mod autopilot;
mod events;
mod skill;
mod tangle;
mod world;

pub use crate::shared::keys::Way;
pub use events::Event;
pub use skill::{NAMES, Skill};
pub use tangle::{BULB, Bulb, FIELD, Wire};
pub use world::{ARRIVING, Input, LIT, PICK, Phase, SPENT, VILLAGES, World};
