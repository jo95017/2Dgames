//! What Museum Night looks and sounds like: a museum cut open like a doll's house, every room
//! with its own wallpaper, and a child in pyjamas who has stayed behind after a sleepover.

mod armour;
mod brush;
mod building;
mod dinosaurs;
mod effects;
mod exhibits;
mod game;
mod gauges;
mod goose;
mod halls;
mod kid;
mod page;
mod screens;
mod sound;

pub use game::{MuseumNight, Props};

/// Which of the three museums this is.
const MUSEUM: usize = 2;
