//! The ground of one playground: what stands on it, and the shortest way between any two
//! places.

use std::collections::VecDeque;
use std::f32::consts::SQRT_2;

use macroquad::math::{Vec2, vec2};

/// Between two places that no way joins.
pub const FAR: f32 = f32::INFINITY;

/// Half the width of a child, in squares.
pub const GIRTH: f32 = 0.36;

/// One square of the playground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn centre(self) -> Vec2 {
        vec2(self.x as f32, self.y as f32)
    }

    /// The square that a place is on.
    pub fn under(at: Vec2) -> Self {
        Self::new(at.x.round() as i32, at.y.round() as i32)
    }
}

/// The way a child faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Left,
    Down,
    Right,
}

/// What stands on a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Path,
    Hedge,
    Frame,
    Bench,
    Sand,
    Pond,
    Tree,
}

/// Something bigger than a square, with its corner and size in squares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thing {
    pub block: Block,
    pub corner: Cell,
    pub size: Cell,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Yard {
    width: i32,
    height: i32,
    blocks: Vec<Block>,
    open: Vec<Cell>,
    /// Squares to run between every two squares.
    steps: Vec<f32>,
}

impl Yard {
    pub fn new(plan: &[&str]) -> Self {
        let height = plan.len() as i32;
        let width = plan.first().map_or(0, |row| row.len()) as i32;
        let blocks: Vec<Block> = plan
            .iter()
            .flat_map(|row| row.chars())
            .map(|mark| match mark {
                '.' => Block::Path,
                'F' => Block::Frame,
                'B' => Block::Bench,
                'S' => Block::Sand,
                'W' => Block::Pond,
                'T' => Block::Tree,
                _ => Block::Hedge,
            })
            .collect();

        let open = (0..height)
            .flat_map(|y| (0..width).map(move |x| Cell::new(x, y)))
            .filter(|c| blocks[(c.y * width + c.x) as usize] == Block::Path)
            .collect();
        let mut yard = Self {
            width,
            height,
            blocks,
            open,
            steps: Vec::new(),
        };
        yard.steps = yard.measure();
        yard
    }

    fn measure(&self) -> Vec<f32> {
        let count = self.blocks.len();
        let mut steps = vec![FAR; count * count];
        let mut queue = VecDeque::new();
        for &start in &self.open {
            let row = self.index(start) * count;
            steps[row + self.index(start)] = 0.0;
            queue.push_back(start);
            while let Some(cell) = queue.pop_front() {
                let so_far = steps[row + self.index(cell)];
                for (beside, step) in self.exits(cell) {
                    let known = &mut steps[row + self.index(beside)];
                    // A hair's difference is only rounding.
                    if so_far + step < *known - 0.001 {
                        *known = so_far + step;
                        queue.push_back(beside);
                    }
                }
            }
        }
        steps
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    /// The place of an open square in a list with room for every square.
    pub fn index(&self, cell: Cell) -> usize {
        (cell.y * self.width + cell.x) as usize
    }

    pub fn squares(&self) -> usize {
        self.blocks.len()
    }

    /// Everything beyond the edge is hedge.
    pub fn block(&self, cell: Cell) -> Block {
        let inside = (0..self.width).contains(&cell.x) && (0..self.height).contains(&cell.y);
        if inside {
            self.blocks[self.index(cell)]
        } else {
            Block::Hedge
        }
    }

    pub fn is_open(&self, cell: Cell) -> bool {
        self.block(cell) == Block::Path
    }

    pub fn open(&self) -> &[Cell] {
        &self.open
    }

    /// The open squares round one, and how far each is. Nobody squeezes slantwise past a
    /// corner.
    pub fn exits(&self, cell: Cell) -> impl Iterator<Item = (Cell, f32)> + '_ {
        let beside = move |x, y| Cell::new(cell.x + x, cell.y + y);
        (-1..=1)
            .flat_map(|y| (-1..=1).map(move |x| (x, y)))
            .filter(|&way| way != (0, 0))
            .filter(move |&(x, y)| {
                self.is_open(beside(x, y))
                    && self.is_open(beside(x, 0))
                    && self.is_open(beside(0, y))
            })
            .map(move |(x, y)| (beside(x, y), if x * y == 0 { 1.0 } else { SQRT_2 }))
    }

    /// How far it is to run from one open square to another.
    pub fn steps(&self, from: Cell, to: Cell) -> f32 {
        self.steps[self.index(from) * self.squares() + self.index(to)]
    }

    /// The next square on a shortest way. None on arrival.
    pub fn toward(&self, from: Cell, to: Cell) -> Option<Cell> {
        if from == to {
            return None;
        }
        let left = |&(cell, step): &(Cell, f32)| step + self.steps(cell, to);
        self.exits(from)
            .min_by(|a, b| left(a).total_cmp(&left(b)))
            .map(|(cell, _)| cell)
    }

    pub fn farthest_from(&self, cell: Cell) -> Option<Cell> {
        let far = |&other: &Cell| self.steps(cell, other);
        self.open
            .iter()
            .copied()
            .max_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Moves a child out of whatever they have run into, so that they slide along it.
    pub fn settle(&self, mut at: Vec2) -> Vec2 {
        let home = Cell::under(at);
        // Twice, for a corner between two things.
        for _ in 0..2 {
            for (x, y) in (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y))) {
                let cell = Cell::new(home.x + x, home.y + y);
                if self.is_open(cell) {
                    continue;
                }
                let gap = at - nearest_in(cell, at);
                let far = gap.length();
                if far > 0.0 && far < GIRTH {
                    at += gap / far * (GIRTH - far);
                }
            }
        }
        at
    }

    fn fits(&self, at: Vec2) -> bool {
        let home = Cell::under(at);
        (-1..=1)
            .flat_map(|y| (-1..=1).map(move |x| Cell::new(home.x + x, home.y + y)))
            .filter(|&cell| !self.is_open(cell))
            // A little less, because somebody sliding along a hedge just touches it.
            .all(|cell| at.distance(nearest_in(cell, at)) > GIRTH - 0.02)
    }

    /// Whether a child can run straight from one place to another.
    pub fn is_clear(&self, from: Vec2, to: Vec2) -> bool {
        let count = (from.distance(to) / 0.2).ceil().max(1.0);
        (1..=count as u32).all(|i| self.fits(from.lerp(to, i as f32 / count)))
    }

    /// Which way to run from one place to reach another. None on arrival.
    pub fn steer(&self, from: Vec2, to: Vec2) -> Option<Vec2> {
        if from.distance(to) < 0.08 {
            return None;
        }
        if self.is_clear(from, to) {
            return (to - from).try_normalize();
        }
        let goal = Cell::under(to);
        let mut next = self.toward(Cell::under(from), goal)?;
        // Straight on to the farthest corner that can be seen.
        while let Some(beyond) = self.toward(next, goal) {
            if !self.is_clear(from, beyond.centre()) {
                break;
            }
            next = beyond;
        }
        (next.centre() - from).try_normalize()
    }

    /// Everything that is not hedge or path, each as one rectangle.
    pub fn things(&self) -> Vec<Thing> {
        let mut things = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let block = self.block(Cell::new(x, y));
                let same = |x, y| self.block(Cell::new(x, y)) == block;
                let starts = !same(x - 1, y) && !same(x, y - 1);
                if matches!(block, Block::Path | Block::Hedge) || !starts {
                    continue;
                }
                let size = Cell::new(
                    (x..self.width).take_while(|&x| same(x, y)).count() as i32,
                    (y..self.height).take_while(|&y| same(x, y)).count() as i32,
                );
                things.push(Thing {
                    block,
                    corner: Cell::new(x, y),
                    size,
                });
            }
        }
        things
    }
}

/// The point of a square nearest to a place.
fn nearest_in(cell: Cell, at: Vec2) -> Vec2 {
    let half = Vec2::splat(0.5);
    at.clamp(cell.centre() - half, cell.centre() + half)
}
