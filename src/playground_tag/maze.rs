//! The paths of one playground, and the shortest way between any two places on them.

use std::collections::VecDeque;

use macroquad::math::{Vec2, vec2};

/// Farther than any two places can be.
pub const FAR: u8 = u8::MAX;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Left,
    Down,
    Right,
}

impl Dir {
    pub const ALL: [Self; 4] = [Self::Up, Self::Left, Self::Down, Self::Right];

    pub fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Left => Self::Right,
            Self::Down => Self::Up,
            Self::Right => Self::Left,
        }
    }

    /// One square this way, with y pointing down the screen.
    pub fn step(self) -> Vec2 {
        match self {
            Self::Up => vec2(0.0, -1.0),
            Self::Left => vec2(-1.0, 0.0),
            Self::Down => vec2(0.0, 1.0),
            Self::Right => vec2(1.0, 0.0),
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maze {
    width: i32,
    height: i32,
    blocks: Vec<Block>,
    open: Vec<Cell>,
    /// Steps between every two squares.
    steps: Vec<u8>,
}

impl Maze {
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
        let mut maze = Self {
            width,
            height,
            blocks,
            open,
            steps: Vec::new(),
        };
        maze.steps = maze.measure();
        maze
    }

    fn measure(&self) -> Vec<u8> {
        let count = self.blocks.len();
        let mut steps = vec![FAR; count * count];
        let mut queue = VecDeque::new();
        for &start in &self.open {
            let row = self.index(start) * count;
            steps[row + self.index(start)] = 0;
            queue.push_back(start);
            while let Some(cell) = queue.pop_front() {
                let next = steps[row + self.index(cell)].saturating_add(1);
                for (_, beside) in self.exits(cell) {
                    let known = &mut steps[row + self.index(beside)];
                    if *known == FAR {
                        *known = next;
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

    fn index(&self, cell: Cell) -> usize {
        (cell.y * self.width + cell.x) as usize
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

    /// The square one step away. Off one side is on at the other.
    pub fn beside(&self, cell: Cell, dir: Dir) -> Cell {
        let step = dir.step();
        Cell::new(
            (cell.x + step.x as i32).rem_euclid(self.width),
            cell.y + step.y as i32,
        )
    }

    pub fn leads(&self, cell: Cell, dir: Dir) -> bool {
        self.is_open(self.beside(cell, dir))
    }

    pub fn exits(&self, cell: Cell) -> impl Iterator<Item = (Dir, Cell)> + '_ {
        Dir::ALL
            .into_iter()
            .map(move |dir| (dir, self.beside(cell, dir)))
            .filter(|&(_, beside)| self.is_open(beside))
    }

    /// Whether a square is in a tunnel, where everyone crawls.
    pub fn is_tunnel(&self, cell: Cell) -> bool {
        cell.x == 0 || cell.x == self.width - 1
    }

    /// Steps along the paths from one open square to another.
    pub fn steps(&self, from: Cell, to: Cell) -> u8 {
        self.steps[self.index(from) * self.blocks.len() + self.index(to)]
    }

    /// The first step of a shortest way. None on arrival.
    pub fn toward(&self, from: Cell, to: Cell) -> Option<Dir> {
        self.exits(from)
            .filter(|&(_, beside)| self.steps(beside, to) < self.steps(from, to))
            .map(|(dir, _)| dir)
            .next()
    }

    pub fn farthest_from(&self, cell: Cell) -> Option<Cell> {
        self.open
            .iter()
            .copied()
            .max_by_key(|&other| self.steps(cell, other))
    }

    /// How far apart two places are as the crow flies, through a tunnel if that is shorter.
    pub fn gap(&self, a: Vec2, b: Vec2) -> f32 {
        let across = (a.x - b.x).abs();
        let across = across.min(self.width as f32 - across);
        vec2(across, a.y - b.y).length()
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
