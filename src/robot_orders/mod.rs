//! The rules of Robot Orders. Nothing here draws, plays sound or reads the keyboard.
//!
//! A room is a grid of squares, counted from the top left.

pub mod autopilot;
mod events;
mod maker;
mod order;
mod room;
mod skill;
mod world;

pub use events::Event;
pub use order::{LONGEST, Lists, Order, Place, end_of, spell_out};
pub use room::{Cell, Door, Robot, Room, State, Stumble, Way};
pub use skill::{NAMES, Skill};
pub use world::{Edit, Input, Phase, ROOMS, World};
