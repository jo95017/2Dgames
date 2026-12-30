//! The rules of Legion Bridge. Nothing here draws, plays sound or reads the keyboard.

pub mod autopilot;
mod events;
mod numerals;
mod skill;
mod sums;
mod world;

pub use events::Event;
pub use numerals::Numeral;
pub use skill::{NAMES, Skill};
pub use sums::{Count, Sum};
pub use world::{ARRIVING, BRIDGES, CROSSING, Input, NUMERALS, Phase, RAID, RIVERS, STONES, World};
