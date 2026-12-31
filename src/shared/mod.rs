//! Pieces every game in the set uses.

pub mod arcade;
pub mod audio;
pub mod blackbox;
pub mod carved;
pub mod face;
pub mod finish;
pub mod icon;
pub mod ink;
pub mod keys;
pub mod lettering;
pub mod model;
pub mod nest;
pub mod options;
pub mod poster;
pub mod random;
pub mod run;
pub mod scores;
pub mod screens;
pub mod skill;
pub mod stage;
pub mod stats;

use std::path::PathBuf;

/// Folder holding one game's assets: beside the executable when packaged,
/// otherwise in the source tree.
pub fn assets_dir(game: &str) -> PathBuf {
    let packaged = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets").join(game)))
        .filter(|dir| dir.is_dir());

    packaged.unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(game)
    })
}
