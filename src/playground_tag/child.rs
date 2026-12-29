//! One child: where they are, and how they run.

use macroquad::math::Vec2;

use super::mind::Mind;
use super::yard::{Cell, Dir, Yard};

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
    /// Where they are, in squares.
    pub at: Vec2,
    /// The way they are running, one long. None while they stand still.
    pub heading: Option<Vec2>,
    /// The way they last ran, which they still face.
    pub facing: Dir,
    /// Seconds for which they cannot be tagged.
    pub safe: f32,
    pub mind: Mind,
}

impl Child {
    pub fn new(nature: Option<Nature>, cell: Cell) -> Self {
        Self {
            nature,
            at: cell.centre(),
            heading: None,
            facing: Dir::Down,
            safe: 0.0,
            mind: Mind::default(),
        }
    }

    /// The square they are on.
    pub fn cell(&self) -> Cell {
        Cell::under(self.at)
    }

    /// Stands them in the middle of a square.
    pub fn put(&mut self, cell: Cell) {
        self.at = cell.centre();
        self.heading = None;
        self.mind.goal = None;
    }

    /// Runs `distance` squares, sliding along whatever is in the way.
    pub fn run(&mut self, yard: &Yard, way: Option<Vec2>, distance: f32) {
        self.heading = way;
        let Some(way) = way else {
            return;
        };
        self.at = yard.settle(self.at + way * distance);

        // Sideways on is the better view, so a slanting run is drawn that way.
        self.facing = if way.y.abs() > way.x.abs() * 1.3 {
            if way.y < 0.0 { Dir::Up } else { Dir::Down }
        } else if way.x < 0.0 {
            Dir::Left
        } else {
            Dir::Right
        };
    }
}
