//! The rules of Clean Plate. Nothing here draws, plays sound or reads the keyboard.
//!
//! Everything is measured in the picture's own units, with y pointing down: food slides
//! down the table towards the plate, and bins fly up it.

mod autopilot;
mod cake;
mod course;
mod events;
mod food;
mod mouse;
mod plate;
mod skill;
mod waves;
mod world;

pub use cake::{Cake, TIER_HEIGHT};
pub use course::{COURSE_TIME, Course};
pub use events::Event;
pub use food::{Food, Kind};
pub use mouse::Mouse;
pub use plate::{PILE_MOST, Plate};
pub use skill::Skill;
pub use world::{Bin, Lunchbox, Phase, Puddle, World};

/// Left and right edges of the table.
pub const LANE: (f32, f32) = (250.0, 1030.0);

/// What the player is asking for.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// -1 is left, 1 is right.
    pub across: f32,
    /// -1 is down, 1 is up.
    pub upward: f32,
    /// The trigger is held down.
    pub fire: bool,
    /// The trigger was pressed since the last step.
    pub tap: bool,
}
