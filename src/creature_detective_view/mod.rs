//! What Creature Detective looks like: a detective agency on a night with a very large moon.
//! A rumpled dog and a sharp wren question the portraits on their wall, and the portraits
//! look back.

mod badge;
mod cards;
mod desk;
mod detective;
mod game;
mod mysteries;
mod newspaper;
mod office;
mod page;
pub mod pictures;
mod screens;
mod sound;
pub mod title;
mod wall;

pub use badge::Badge;
pub use game::{CreatureDetective, Props, Spot};
pub use mysteries::{MYSTERIES, mystery_of};
