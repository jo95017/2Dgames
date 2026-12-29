//! The rules of Moon Guard. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units, 1280 across and 720 down.

mod autopilot;
mod events;
mod fire;
mod invaders;
mod mothership;
mod powers;
mod shields;
mod skill;
pub mod waves;
mod world;

pub use events::Event;
pub use fire::{Bomb, Shot};
pub use invaders::{Dive, Invader, Kind, Squad};
pub use mothership::{Mothership, PODS};
pub use powers::{Capsule, DOUBLE, Power, SLOW, Ship};
pub use shields::{CELL, COLUMNS, ROWS, SHIELDS, Shield};
pub use skill::Skill;
pub use waves::WAVES;
pub use world::{ARRIVAL, Cannon, Phase, World};

/// Height of the cannon's middle, and of the ground it stands on.
pub const CANNON_Y: f32 = 634.0;
pub const GROUND: f32 = 656.0;

/// An invader whose feet come this low has landed.
pub const LANDING: f32 = 612.0;

/// What the player is pressing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Input {
    /// From -1 for left to 1 for right.
    pub across: f32,
    pub fire: bool,
}
