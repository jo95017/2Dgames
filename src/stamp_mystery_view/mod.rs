//! What The Stamp Mystery looks like: an old stamp album, open on the postmaster's table. Clues
//! are laid in it as they turn up, the map unfolds out of it, and the postmaster, a robin, lives
//! on its pages.

mod book;
mod charts;
mod collection;
mod country;
pub mod flag;
mod game;
mod kit;
mod pictures;
mod plane;
mod play;
mod props;
mod robin;
mod scenery;
mod screens;
mod sound;
mod stamps;
mod title;
mod words;

pub use charts::{MAP, beside, chart_at, in_picture};
pub use collection::{leaves, on_leaf, place};
pub use country::{NEXT, Page, Why};
pub use game::{Spot, StampMystery};
pub use props::Props;
pub use words::take_fitted;
