//! The rules of Word Rocket. Nothing here draws, plays sound or reads the keyboard.

mod autopilot;
pub mod events;
pub mod skill;
pub mod words;
pub mod world;

pub use events::Event;
pub use world::{LAUNCH_TIME, Mark, Phase, SCRUB_TIME, TRIPS, World};

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// A letter from `A` to `Z`, as a capital.
    pub guess: Option<u8>,
    /// Cuts short a launch, or the rain.
    pub hurry: bool,
}
