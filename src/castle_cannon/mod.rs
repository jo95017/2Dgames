//! The rules of Castle Cannon. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units: 1280 across and 720 down, with y pointing down.

pub mod autopilot;
mod castle;
mod events;
mod flight;
mod land;
mod skill;
mod world;

pub use castle::{BOX_TALL, BOX_WIDE, Castle, Column, POLE, Wall};
pub use events::Event;
pub use flight::{Ball, PUMPKIN, Pumpkin};
pub use land::{CASTLES, LAND_NAMES, Land};
pub use skill::{NAMES, Skill};
pub use world::{Aim, CANNON_X, Input, Phase, World};
