//! What the children are called, and the small text file that remembers it.
//!
//! The file has a name on each line, the player's first. A line that makes no sense gives
//! that child their usual name, so a damaged file never costs more than names.

use std::fs;
use std::io::Read;
use std::path::Path;

use super::CHILDREN;

pub const LONGEST: usize = 8;

/// The player's name, then the sprinter's, the careful one's, the follower's and the
/// daydreamer's.
const USUAL: [&str; CHILDREN] = ["THOMAS", "ZARA", "SAM", "POPPY", "LEO"];

/// More than five names need. Anything beyond it is not read.
const LONGEST_FILE: u64 = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names([String; CHILDREN]);

impl Default for Names {
    fn default() -> Self {
        Self(USUAL.map(str::to_owned))
    }
}

impl Names {
    pub fn parse(bytes: &[u8]) -> Self {
        let mut names = Self::default();
        let text = String::from_utf8_lossy(bytes);
        for (name, line) in names.0.iter_mut().zip(text.lines()) {
            let line = line.trim();
            let sound =
                (1..=LONGEST).contains(&line.len()) && line.bytes().all(|b| b.is_ascii_uppercase());
            if sound {
                line.clone_into(name);
            }
        }
        names
    }

    pub fn to_text(&self) -> String {
        self.0.iter().map(|name| format!("{name}\n")).collect()
    }

    /// Reads the names. A missing or unreadable file gives the usual ones.
    pub fn load(file: &Path) -> Self {
        let mut bytes = Vec::new();
        if let Ok(file) = fs::File::open(file) {
            // A file that fails half way still gives the names before the fault.
            let _ = file.take(LONGEST_FILE).read_to_end(&mut bytes);
        }
        Self::parse(&bytes)
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        // Written aside and then renamed, so a power cut cannot leave half the names.
        let draft = file.with_extension("new");
        fs::write(&draft, self.to_text())?;
        fs::rename(&draft, file)
    }

    pub fn of(&self, who: usize) -> &str {
        self.0.get(who).map_or("", String::as_str)
    }

    pub fn clear(&mut self, who: usize) {
        if let Some(name) = self.0.get_mut(who) {
            name.clear();
        }
    }

    /// Adds a letter. Returns false when it is not one, or there is no room.
    pub fn push(&mut self, who: usize, letter: u8) -> bool {
        match self.0.get_mut(who) {
            Some(name) if name.len() < LONGEST && letter.is_ascii_uppercase() => {
                name.push(char::from(letter));
                true
            }
            _ => false,
        }
    }

    /// Takes the last letter off, and returns it.
    pub fn pop(&mut self, who: usize) -> Option<u8> {
        self.0.get_mut(who)?.pop().map(|letter| letter as u8)
    }

    /// Gives a child left without a name their usual one.
    pub fn fill_gaps(&mut self) {
        for (name, usual) in self.0.iter_mut().zip(USUAL) {
            if name.is_empty() {
                usual.clone_into(name);
            }
        }
    }
}
