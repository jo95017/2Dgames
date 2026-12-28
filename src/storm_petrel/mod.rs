//! The rules of Storm Petrel. Nothing here draws, plays sound or reads the keyboard:
//! [`world::World::step`] takes an [`Input`] and a fixed time step, and reports what
//! happened as [`Event`]s.
//!
//! Distances are in canvas units, with x to the right and y up from sea level. Speeds
//! are in units per second.

pub mod aircraft;
pub mod autopilot;
pub mod course;
pub mod enemies;
pub mod events;
pub mod random;
pub mod scores;
pub mod skill;
pub mod weapons;
pub mod world;

pub use events::{Blast, Event, Loss};
pub use skill::Skill;
pub use world::{Phase, World};

/// What the player, or the autopilot, is asking for during one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Throttle: -1 slows down, 1 speeds up.
    pub throttle: f32,
    /// -1 dives, 1 climbs.
    pub climb: f32,
    pub cannon: bool,
    pub rocket: bool,
    pub bomb: bool,
    pub eject: bool,
}
