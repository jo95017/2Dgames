//! Whatever is kept from one game to the next: the drawings, and the player's own album.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use super::book;
use super::charts::Charts;
use super::collection::Browse;
use super::stamps::Prints;
use crate::shared::ink::Print;
use crate::shared::scores;
use crate::stamp_mystery::Album;

/// The player's album, and where it is saved.
#[derive(Default)]
pub struct Kept {
    album: RefCell<Album>,
    /// None while testing, so that a test never saves.
    file: Option<PathBuf>,
}

impl Kept {
    fn load(file: Option<PathBuf>) -> Self {
        let album = file.as_deref().map(Album::load).unwrap_or_default();
        Self {
            album: RefCell::new(album),
            file,
        }
    }

    pub fn album(&self) -> Album {
        self.album.borrow().clone()
    }

    /// Adds a stamp and saves the album at once. If it cannot be saved, the game goes on.
    pub fn add(&self, country: usize) {
        if !self.album.borrow_mut().add(country) {
            return;
        }
        if let Some(file) = &self.file
            && let Err(error) = self.album.borrow().save(file)
        {
            eprintln!("the stamp album was not saved: {error}");
        }
    }
}

type Made<K> = RefCell<HashMap<K, Rc<Print>>>;

#[derive(Default)]
pub struct Props {
    pub prints: Prints,
    pub charts: Charts,
    pub kept: Rc<Kept>,
    pub browse: Browse,
    flags: Made<usize>,
    spreads: Made<(usize, bool)>,
}

impl Props {
    pub fn load(testing: bool, folder: &str) -> Self {
        let file = scores::data_folder(folder)
            .filter(|_| !testing)
            .map(|folder| folder.join("album.txt"));
        Self::kept_in(file)
    }

    /// With the album in this file, or in none.
    pub fn kept_in(file: Option<PathBuf>) -> Self {
        Self {
            kept: Rc::new(Kept::load(file)),
            ..Self::default()
        }
    }

    /// A country's flag on its own page.
    pub fn flag(&self, country: usize, draw: impl FnOnce() -> Print) -> Rc<Print> {
        made(&self.flags, country, draw)
    }

    /// The open book on the table, in the colours of a letter.
    pub fn spread(&self, number: usize, border: bool) -> Rc<Print> {
        made(&self.spreads, (number, border), || {
            book::spread(book::colours(number), border)
        })
    }
}

fn made<K: std::hash::Hash + Eq>(
    kept: &Made<K>,
    key: K,
    draw: impl FnOnce() -> Print,
) -> Rc<Print> {
    let mut kept = kept.borrow_mut();
    // More than one game needs, and few enough to forget.
    if kept.len() > 24 {
        kept.clear();
    }
    kept.entry(key).or_insert_with(|| Rc::new(draw())).clone()
}
