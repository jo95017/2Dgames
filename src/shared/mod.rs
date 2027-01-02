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
pub mod title;

use std::path::{Path, PathBuf};

/// Folder holding one game's assets: in its package, or in the source tree if it has none.
pub fn assets_dir(game: &str) -> PathBuf {
    packaged()
        .map(|folder| folder.join("assets").join(game))
        .filter(|folder| folder.is_dir())
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(game)
        })
}

/// Folder holding the files that came with the program.
pub fn packaged() -> Option<PathBuf> {
    // The Mac gives the name that the program was started by, which may be a link to it.
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    package_of(&program)
}

/// Beside the program, except in a Mac app, which keeps everything but programs in Resources.
fn package_of(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    Some(if folder.ends_with("Contents/MacOS") {
        folder.with_file_name("Resources")
    } else {
        folder.to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raspberry_pi_package_keeps_its_files_beside_the_program() {
        let folder = package_of(Path::new("/opt/clean-plate/clean-plate"));
        assert_eq!(folder, Some(PathBuf::from("/opt/clean-plate")));
    }

    #[test]
    fn a_mac_app_keeps_its_files_in_resources() {
        let folder = package_of(Path::new(
            "/Apps/Clean Plate.app/Contents/MacOS/clean-plate",
        ));
        assert_eq!(
            folder,
            Some(PathBuf::from("/Apps/Clean Plate.app/Contents/Resources"))
        );
    }
}
