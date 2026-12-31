//! A square of tiles with one gap.

use super::world::Way;
use crate::shared::random::Random;

/// Across and down.
pub type Cell = (i32, i32);

pub const WAYS: [Way; 4] = [Way::Up, Way::Down, Way::Left, Way::Right];

/// Which way a tile goes, across and down.
pub fn step(way: Way) -> Cell {
    match way {
        Way::Up => (0, -1),
        Way::Down => (0, 1),
        Way::Left => (-1, 0),
        Way::Right => (1, 0),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    side: usize,
    /// Row by row. Tile 1 belongs first, and 0 is the gap, which belongs last.
    tiles: Vec<u8>,
}

impl Board {
    /// All in place.
    pub fn mended(side: usize) -> Self {
        let count = side * side;
        Self {
            side,
            tiles: (1..count).map(|tile| tile as u8).chain([0]).collect(),
        }
    }

    pub fn side(&self) -> usize {
        self.side
    }

    pub fn tiles(&self) -> &[u8] {
        &self.tiles
    }

    /// The tile here. 0 for the gap, and for anywhere off the wall.
    pub fn at(&self, cell: Cell) -> u8 {
        self.index(cell).map_or(0, |i| self.tiles[i])
    }

    pub fn gap(&self) -> Cell {
        let i = self.tiles.iter().position(|&tile| tile == 0).unwrap_or(0);
        self.cell(i)
    }

    pub fn is_mended(&self) -> bool {
        *self == Self::mended(self.side)
    }

    /// Where a tile belongs.
    pub fn home(&self, tile: u8) -> Cell {
        self.cell(match tile {
            0 => self.tiles.len() - 1,
            _ => usize::from(tile) - 1,
        })
    }

    fn cell(&self, i: usize) -> Cell {
        ((i % self.side) as i32, (i / self.side) as i32)
    }

    fn index(&self, (x, y): Cell) -> Option<usize> {
        let on = 0..self.side as i32;
        (on.contains(&x) && on.contains(&y)).then(|| x as usize + y as usize * self.side)
    }

    /// Slides the tile beside the gap this way. False if there is none.
    pub fn slide(&mut self, way: Way) -> bool {
        let gap = self.gap();
        let (dx, dy) = step(way);
        let (Some(to), Some(from)) = (self.index(gap), self.index((gap.0 - dx, gap.1 - dy))) else {
            return false;
        };
        self.tiles.swap(to, from);
        true
    }

    /// Which way, and how many tiles, would fill the gap from here. None if the cell is not in
    /// line with it.
    pub fn line(&self, cell: Cell) -> Option<(Way, u32)> {
        self.index(cell)?;
        let gap = self.gap();
        let (dx, dy) = (gap.0 - cell.0, gap.1 - cell.1);
        let way = match (dx.signum(), dy.signum()) {
            (1, 0) => Way::Right,
            (-1, 0) => Way::Left,
            (0, 1) => Way::Down,
            (0, -1) => Way::Up,
            _ => return None,
        };
        Some((way, (dx + dy).unsigned_abs()))
    }

    /// Slides tiles about, `moves` times, without going straight back.
    pub fn shuffle(&mut self, moves: u32, random: &mut Random) {
        let mut last = None;
        for _ in 0..moves {
            let before = self.gap();
            let mut way = WAYS[(random.unit() * 4.0) as usize % 4];
            while last == Some(step(way)) || !self.slide(way) {
                way = WAYS[(random.unit() * 4.0) as usize % 4];
            }
            let after = self.gap();
            // The way that would undo it.
            last = Some((after.0 - before.0, after.1 - before.1));
        }
    }

    /// How many squares the tiles are from their places, all told.
    pub fn astray(&self) -> u32 {
        (0..self.tiles.len())
            .filter(|&i| self.tiles[i] != 0)
            .map(|i| {
                let (at, home) = (self.cell(i), self.home(self.tiles[i]));
                at.0.abs_diff(home.0) + at.1.abs_diff(home.1)
            })
            .sum()
    }
}
