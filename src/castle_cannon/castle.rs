//! The ogre's cardboard castles: columns of boxes, one of them with a flag on top.

use macroquad::math::{Vec2, vec2};

use crate::shared::random::Random;

pub const BOX_WIDE: f32 = 46.0;
pub const BOX_TALL: f32 = 38.0;
/// From the top of a column to the middle of its flag.
pub const POLE: f32 = 56.0;

/// How far a riding flag goes each side of its middle, and the seconds it takes.
const RIDE: f32 = 42.0;
const RIDE_TIME: f32 = 2.8;

/// How fast boxes with nothing under them come down.
const DROP: f32 = 260.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    /// Its left-hand side.
    pub x: f32,
    pub boxes: usize,
    /// How far its upper boxes still have to fall, and how many boxes lie below them.
    pub hang: f32,
    pub below: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Castle {
    /// The ground it stands on.
    pub base: f32,
    pub columns: Vec<Column>,
    /// The column with the flag.
    pub keep: usize,
    pub rides: bool,
}

impl Castle {
    /// How many columns a castle has.
    pub fn size(number: usize) -> usize {
        [3, 4, 4, 4, 4, 5, 5, 6][number.clamp(1, 8) - 1]
    }

    pub fn new(number: usize, x: f32, base: f32, rides: bool, random: &mut Random) -> Self {
        let count = Self::size(number);
        let keep = (random.unit() * count as f32) as usize;
        let tallest = if number > 5 { 4.99 } else { 3.99 };
        let columns = (0..count)
            .map(|k| Column {
                x: x + k as f32 * BOX_WIDE,
                boxes: if k == keep {
                    random.range(2.0, tallest) as usize
                } else {
                    random.range(1.0, tallest) as usize
                },
                hang: 0.0,
                below: 0,
            })
            .collect();
        Self {
            base,
            columns,
            keep,
            rides,
        }
    }

    pub fn step(&mut self, dt: f32) {
        for column in &mut self.columns {
            column.hang = (column.hang - DROP * dt).max(0.0);
        }
    }

    pub fn top(&self, column: &Column) -> f32 {
        self.base - column.boxes as f32 * BOX_TALL - column.hang
    }

    /// The middle of the flag at a moment. `None` gives the middle of its ride.
    pub fn flag(&self, time: Option<f32>) -> Vec2 {
        let keep = &self.columns[self.keep];
        let mut at = vec2(keep.x + BOX_WIDE / 2.0, self.top(keep) - POLE);
        if self.rides {
            at.y -= RIDE;
            if let Some(time) = time {
                at.y += RIDE * (time * std::f32::consts::TAU / RIDE_TIME).sin();
            }
        }
        at
    }

    /// Takes a box out of a column. The boxes above it come down.
    pub fn knock(&mut self, column: usize, row: usize) {
        let column = &mut self.columns[column];
        if column.boxes == 0 {
            return;
        }
        column.boxes -= 1;
        column.below = row.min(column.boxes);
        column.hang += BOX_TALL;
    }
}

/// A stone wall on the way. Nothing breaks it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    /// Its middle.
    pub x: f32,
    pub half: f32,
    pub top: f32,
}
