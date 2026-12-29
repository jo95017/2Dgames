//! The skill level chosen on a title screen, remembered for the next time.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub struct Choice {
    level: u8,
    /// Where it is kept. None while testing, so that a test never saves.
    file: Option<PathBuf>,
}

impl Choice {
    /// Starts at the level asked for, or else the one last chosen, or else the easiest.
    pub fn open(asked: Option<u8>, folder: Option<&Path>) -> Self {
        let file = folder.map(|folder| folder.join("skill.txt"));
        let level = asked
            .or_else(|| file.as_deref().and_then(read))
            .unwrap_or(1);
        Self { level, file }
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn choose(&mut self, level: u8) {
        if level == self.level {
            return;
        }
        self.level = level;
        if let Some(file) = &self.file
            && let Err(error) = write(file, level)
        {
            eprintln!("cannot save the skill level: {error}");
        }
    }
}

/// None for a file that is missing or makes no sense.
fn read(file: &Path) -> Option<u8> {
    let mut text = String::new();
    let file = fs::File::open(file).ok()?;
    file.take(8).read_to_string(&mut text).ok()?;
    text.trim()
        .parse()
        .ok()
        .filter(|level| (1..=5).contains(level))
}

fn write(file: &Path, level: u8) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, format!("{level}\n"))
}
