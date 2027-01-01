//! The rules of Snail Trail. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in steps, from the top left corner of the paving, with y down. The snail's way is
//! in degrees, clockwise from straight up.

pub mod autopilot;
mod code;
mod events;
mod order;
mod picture;
mod pictures;
mod skill;
mod walk;
mod world;

pub use code::{Fault, Why, Word, counts, write};
pub use events::Event;
pub use order::{LONGEST, Order, end_of};
pub use picture::{FIELD, Picture};
pub use skill::{NAMES, Skill};
pub use walk::{Snail, Step};
pub use world::{ARRIVING, Edit, Input, PICTURES, Phase, RIGHT, SPENT, WRONG, World};
