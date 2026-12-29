//! The high-score table, kept in a small text file.
//!
//! Each line is `score skill name`. Lines that make no sense are skipped, so a damaged
//! file costs entries and never the game.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const PLACES: usize = 8;
pub const NAME_LENGTH: usize = 3;

/// More than a full table needs. Anything beyond it is not read.
const LONGEST_FILE: u64 = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub skill: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    /// Best first.
    pub entries: Vec<Entry>,
}

impl Table {
    /// Reads a table. A missing or unreadable file gives an empty one.
    pub fn load(file: &Path) -> Self {
        let mut bytes = Vec::new();
        if let Ok(file) = fs::File::open(file) {
            // A file that fails half way still gives the entries before the fault.
            let _ = file.take(LONGEST_FILE).read_to_end(&mut bytes);
        }

        let mut table = Self::default();
        for entry in String::from_utf8_lossy(&bytes).lines().filter_map(parse) {
            table.insert(entry);
        }
        table
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }

        let text: String = self
            .entries
            .iter()
            .map(|entry| format!("{} {} {}\n", entry.score, entry.skill, entry.name))
            .collect();

        // Written aside and then renamed, so a power cut cannot leave half a table.
        let draft = file.with_extension("new");
        fs::write(&draft, text)?;
        fs::rename(&draft, file)
    }

    /// Whether a score earns a place.
    pub fn admits(&self, score: u32) -> bool {
        score > 0 && (self.entries.len() < PLACES || self.entries.iter().any(|e| e.score < score))
    }

    /// Adds an entry below any equal score. Returns its place, counting from 0.
    pub fn insert(&mut self, entry: Entry) -> Option<usize> {
        if !self.admits(entry.score) {
            return None;
        }

        let place = self.entries.partition_point(|e| e.score >= entry.score);
        self.entries.insert(place, entry);
        self.entries.truncate(PLACES);
        Some(place)
    }

    pub fn best(&self) -> u32 {
        self.entries.first().map_or(0, |entry| entry.score)
    }
}

fn parse(line: &str) -> Option<Entry> {
    let mut words = line.split_whitespace();
    let score = words.next()?.parse().ok()?;
    let skill = words.next()?.parse().ok().filter(|s| (1..=5).contains(s))?;
    let name = words.next()?;

    let valid = name.len() == NAME_LENGTH && name.bytes().all(|b| b.is_ascii_uppercase());
    (valid && words.next().is_none()).then(|| Entry {
        name: name.to_owned(),
        score,
        skill,
    })
}

/// A game's high-score file, if the system names a data folder.
pub fn file(game: &str) -> Option<PathBuf> {
    Some(data_folder(game)?.join("scores.txt"))
}

/// Where a game keeps what it remembers about its player.
pub fn data_folder(game: &str) -> Option<PathBuf> {
    let folder = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };

    let data = if cfg!(target_os = "macos") {
        folder("HOME")?.join("Library/Application Support")
    } else {
        folder("XDG_DATA_HOME").or_else(|| Some(folder("HOME")?.join(".local/share")))?
    };
    Some(data.join(game))
}
