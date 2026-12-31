//! The rules of Moon Cheese. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units, with y down. The sky has no edges: whatever leaves
//! one side comes back at the other.

pub mod autopilot;
mod cat;
mod events;
mod lump;
mod rocket;
mod skill;
mod sky;
mod world;

pub use cat::{CAT, Cat, WOOL, Wool};
pub use events::Event;
pub use lump::{Crumb, Lump, Size};
pub use rocket::{CRACKER, Cracker, ROCKET, Rocket};
pub use skill::{NAMES, Skill};
pub use sky::{HEIGHT, WIDTH, apart, wrap};
pub use world::{ARRIVING, FLOATING, Input, PATCHES, Phase, World};
