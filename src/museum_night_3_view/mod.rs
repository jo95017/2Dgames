//! What Museum Night looks and sounds like: a carnival poster at midnight. The player is an
//! exhibit too, a small skeleton with a lantern, and everything else in the museum is awake
//! and watching.

mod bonny;
mod carve;
mod dinosaurs;
mod effects;
mod exhibits;
mod figure;
mod game;
mod gauges;
mod hall;
mod page;
mod paint;
mod pickups;
mod rooms;
mod screens;
mod skeleton;
mod sleepers;
mod sound;
mod watchers;

/// Which of the three museums this is.
pub const MUSEUM: usize = 3;

pub use game::{MuseumNight, Props};
