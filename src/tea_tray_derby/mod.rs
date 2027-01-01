//! The rules of Tea Tray Derby. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units: `x` across the mountain from its left edge, and
//! `along` down it from the start.

pub mod autopilot;
mod course;
mod events;
mod skill;
mod sled;
mod world;

pub use course::{BANK, Course, Gate, Ice, Kind, RAMP, Ramp, Thing, WIDTH};
pub use events::Event;
pub use skill::{NAMES, Skill};
pub use sled::{FLIGHT, Sled, TRAY, TUMBLE};
pub use world::{ENDING, Input, Phase, READY, RIVALS, RUNS, Rival, SHOWN, World};
