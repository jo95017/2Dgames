//! What Tile Palace looks and sounds like: chunky glazed tiles in a gold frame, a very small
//! Queen with a very large wig, the mole who mends her palace, and six pictures that come to
//! life when they are whole.

mod cast;
mod effects;
pub(crate) mod face;
mod game;
mod gauges;
mod mole;
pub(crate) mod palette;
mod pictures;
mod queen;
mod room;
mod screens;
mod sound;
mod wall;

pub use game::{Props, TilePalace};
