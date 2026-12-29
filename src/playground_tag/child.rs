//! One child: where they are, and how they run from square to square.

use macroquad::math::Vec2;

use super::maze::{Cell, Dir, Maze};
use super::mind::Mind;

/// How another child behaves. The player has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// Very quick, and soon out of puff.
    Sprinter,
    /// Keeps far away, and stands behind things.
    Careful,
    /// Goes wherever a friend goes.
    Follower,
    /// Wanders, stops to look at things, and notices late.
    Dreamer,
}

#[derive(Debug, Clone)]
pub struct Child {
    pub nature: Option<Nature>,
    /// The square they are on, or have just left.
    pub cell: Cell,
    /// The way they are running. None while they stand still.
    pub heading: Option<Dir>,
    /// The way they last ran, which they still face.
    pub facing: Dir,
    /// How much of the way to the next square is done, from 0 to 1.
    pub progress: f32,
    /// Seconds for which they cannot be tagged.
    pub safe: f32,
    pub mind: Mind,
}

impl Child {
    pub fn new(nature: Option<Nature>, cell: Cell) -> Self {
        Self {
            nature,
            cell,
            heading: None,
            facing: Dir::Down,
            progress: 0.0,
            safe: 0.0,
            mind: Mind::default(),
        }
    }

    /// Stands them in the middle of a square.
    pub fn put(&mut self, cell: Cell) {
        self.cell = cell;
        self.heading = None;
        self.progress = 0.0;
        self.mind.goal = None;
    }

    /// Where they are, in squares. In a tunnel this can be past the side.
    pub fn at(&self) -> Vec2 {
        let step = self.heading.map_or(Vec2::ZERO, Dir::step);
        self.cell.centre() + step * self.progress
    }

    /// The square they will be on next.
    pub fn next(&self, maze: &Maze) -> Cell {
        self.heading
            .map_or(self.cell, |dir| maze.beside(self.cell, dir))
    }

    /// Doubles back between two squares.
    pub fn turn_round(&mut self, maze: &Maze) {
        if let Some(dir) = self.heading {
            self.cell = maze.beside(self.cell, dir);
            self.progress = 1.0 - self.progress;
            self.face(dir.opposite());
        }
    }

    fn face(&mut self, dir: Dir) {
        self.heading = Some(dir);
        self.facing = dir;
    }

    /// Runs `distance` squares. `choose` picks the way on from the middle of each square.
    pub fn run(
        &mut self,
        maze: &Maze,
        mut distance: f32,
        mut choose: impl FnMut(&mut Self) -> Option<Dir>,
    ) {
        // Nobody covers three squares in one step, so the loop is short.
        for _ in 0..4 {
            if self.heading.is_none() || self.progress >= 1.0 {
                self.cell = self.next(maze);
                self.progress = 0.0;
                match choose(self).filter(|&dir| maze.leads(self.cell, dir)) {
                    Some(dir) => self.face(dir),
                    None => {
                        self.heading = None;
                        return;
                    }
                }
            }
            let run = distance.min(1.0 - self.progress);
            self.progress += run;
            distance -= run;
            if distance <= 0.0 {
                return;
            }
            self.progress = 1.0;
        }
    }
}
