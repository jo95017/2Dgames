//! The rules of River Hop. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places across are in the picture's own units, 1280 wide. Up the picture they are rows: the
//! grass where a kitten starts, four farm tracks, a patch of grass, four lanes of river, and
//! the far bank with its baskets.

pub mod autopilot;
mod events;
mod farm;
mod route;
mod skill;
mod world;

pub use events::{Event, Mishap};
pub use farm::{
    BASKETS, COLUMN, FARM_NAMES, FARMS, Farm, HOME, Kind, Lane, MIDDLE, START, basket_x,
};
pub use skill::{NAMES, Skill};
pub use world::{HOP, Hop, Input, Kitten, LIVES, Phase, World};
