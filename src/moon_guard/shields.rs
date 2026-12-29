//! The base's shields: walls of small pieces that shots break away.

use macroquad::math::{Vec2, vec2};

use crate::shared::random::Random;
use crate::shared::stage::WIDTH;

pub const SHIELDS: usize = 4;
pub const COLUMNS: usize = 18;
pub const ROWS: usize = 11;

/// Width and height of one piece.
pub const CELL: f32 = 6.0;

/// Height of the shields' top edge.
const TOP: f32 = 524.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Shield {
    /// Top left corner.
    pub corner: Vec2,
    /// Pieces still standing, one bit for each column from the left.
    rows: [u32; ROWS],
}

impl Shield {
    pub fn new(number: usize) -> Self {
        let middle = WIDTH * (number as f32 + 0.5) / SHIELDS as f32;
        Self {
            corner: vec2(middle - CELL * COLUMNS as f32 / 2.0, TOP),
            rows: std::array::from_fn(whole_row),
        }
    }

    pub fn repair(&mut self) {
        self.rows = std::array::from_fn(whole_row);
    }

    pub fn middle(&self) -> f32 {
        self.corner.x + CELL * COLUMNS as f32 / 2.0
    }

    pub fn pieces(&self) -> u32 {
        self.rows.iter().map(|row| row.count_ones()).sum()
    }

    pub fn has(&self, column: usize, row: usize) -> bool {
        column < COLUMNS && row < ROWS && self.rows[row] & (1 << column) != 0
    }

    /// The piece at a place in the picture.
    fn cell(&self, at: Vec2) -> Option<(usize, usize)> {
        let off = (at - self.corner) / CELL;
        if off.x < 0.0 || off.y < 0.0 {
            return None;
        }
        let (column, row) = (off.x as usize, off.y as usize);
        self.has(column, row).then_some((column, row))
    }

    /// Whether a piece stands above a place on the ground.
    pub fn covers(&self, x: f32) -> bool {
        let column = (x - self.corner.x) / CELL;
        column >= 0.0 && (0..ROWS).any(|row| self.has(column as usize, row))
    }

    /// Follows a shot straight up or down. If it meets a piece, breaks away a ragged
    /// bite there, and returns the place.
    pub fn strike(
        &mut self,
        x: f32,
        from: f32,
        to: f32,
        bite: f32,
        random: &mut Random,
    ) -> Option<Vec2> {
        let steps = ((to - from).abs() / (CELL / 2.0)).ceil().max(1.0);
        let met = (0..=steps as u32)
            .map(|i| vec2(x, from + (to - from) * i as f32 / steps))
            .find(|&at| self.cell(at).is_some())?;

        let (column, row) = self.cell(met)?;
        self.break_where(|middle| (middle - met).length() < bite * random.range(0.55, 1.25));
        // However small the bite, the piece that was hit goes.
        self.rows[row] &= !(1 << column);
        Some(met)
    }

    /// Clears everything inside a box, as an invader does by walking through.
    pub fn trample(&mut self, middle: Vec2, half: Vec2) {
        self.break_where(|at| {
            let off = (at - middle).abs();
            off.x < half.x && off.y < half.y
        });
    }

    fn break_where(&mut self, mut broken: impl FnMut(Vec2) -> bool) {
        for (row, pieces) in self.rows.iter_mut().enumerate() {
            for column in 0..COLUMNS {
                let middle = self.corner + vec2(column as f32 + 0.5, row as f32 + 0.5) * CELL;
                if *pieces & (1 << column) != 0 && broken(middle) {
                    *pieces &= !(1 << column);
                }
            }
        }
    }
}

/// A row of a new shield: stepped shoulders above, and a wide notch below.
fn whole_row(row: usize) -> u32 {
    const SHOULDER: [usize; ROWS] = [4, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0];
    const NOTCH: [usize; ROWS] = [0, 0, 0, 0, 0, 0, 0, 0, 3, 4, 5];
    (0..COLUMNS)
        .filter(|&column| {
            let edge = column.min(COLUMNS - 1 - column);
            edge >= SHOULDER[row] && edge < COLUMNS / 2 - NOTCH[row]
        })
        .map(|column| 1 << column)
        .sum()
}
