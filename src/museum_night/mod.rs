//! The rules of Museum Night. Nothing here draws, plays sound or reads the keyboard.
//!
//! Places are in the picture's own units, with y down. Whoever walks is placed by the middle
//! of their feet.

mod armour;
pub mod autopilot;
mod dinosaurs;
mod events;
mod goose;
mod halls;
mod keeper;
mod lift;
mod plans;
mod skill;
mod world;

pub use armour::{ARMOUR, Armour};
pub use dinosaurs::{DINOSAURS, Dinosaur, PARTS, Part, dinosaurs};
pub use events::{Bumper, Event};
pub use goose::{GOOSE, Goose, HONKING};
pub use halls::{CELL, Floor, HALLS, HEIGHT, Ladder, Layout, MUSEUMS, WIDTH, hall_names};
pub use keeper::{Footing, KEEPER, Keeper};
pub use lift::{LIFT, Lift};
pub use skill::{NAMES, Skill};
pub use world::{ARRIVING, Bone, Input, LYING, Phase, World};
