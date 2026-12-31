//! The stamps collected so far, kept in a small text file: one country's code on each line.
//! Lines that make no sense are skipped, so a damaged file costs stamps and never the game.

use std::fs;
use std::io::Read;
use std::path::Path;

use super::facts;

/// Far more than a full album needs, for one with rubbish in it. Anything beyond is not read.
const LONGEST_FILE: u64 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Album {
    stamps: Vec<bool>,
}

impl Default for Album {
    fn default() -> Self {
        Self {
            stamps: vec![false; facts::countries().len()],
        }
    }
}

impl Album {
    /// Reads an album. A missing or unreadable file gives an empty one.
    pub fn load(file: &Path) -> Self {
        let mut bytes = Vec::new();
        if let Ok(file) = fs::File::open(file) {
            // A file that fails half way still gives the stamps before the fault.
            let _ = file.take(LONGEST_FILE).read_to_end(&mut bytes);
        }
        let mut album = Self::default();
        for line in String::from_utf8_lossy(&bytes).lines() {
            if let Some(country) = facts::by_code(line.trim()) {
                album.add(country);
            }
        }
        album
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let codes = facts::countries().iter().zip(&self.stamps);
        let text: String = codes
            .filter(|&(_, &kept)| kept)
            .map(|(country, _)| format!("{}\n", country.code))
            .collect();
        // An album that is there but could not be read may still be mended, so it is kept.
        if fs::read(file).is_err() && file.exists() {
            fs::rename(file, file.with_extension("bad"))?;
        }
        // Written aside and then renamed, so a power cut cannot leave half an album.
        let draft = file.with_extension("new");
        fs::write(&draft, text)?;
        fs::rename(&draft, file)
    }

    /// Adds a stamp. True if it was not there before.
    pub fn add(&mut self, country: usize) -> bool {
        !std::mem::replace(&mut self.stamps[country], true)
    }

    pub fn has(&self, country: usize) -> bool {
        self.stamps[country]
    }

    pub fn count(&self) -> usize {
        self.stamps.iter().filter(|&&kept| kept).count()
    }

    pub fn is_full(&self) -> bool {
        self.stamps.iter().all(|&kept| kept)
    }
}
