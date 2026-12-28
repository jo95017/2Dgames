//! Pieces every game in the set uses.

pub mod audio;
pub mod options;
pub mod stage;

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
