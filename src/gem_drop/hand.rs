//! The player's hand: the cursor, the gem picked up, and the mouse's drag.

use super::board::{Board, Cell, Swap, Way};
use super::events::Event;

/// What the player did in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub arrow: Option<Way>,
    /// Space was pressed.
    pub pick: bool,
    /// The square the mouse was pressed on.
    pub press: Option<Cell>,
    /// The square under the mouse while its button is held.
    pub drag: Option<Cell>,
}

#[derive(Debug, Clone)]
pub struct Hand {
    pub cursor: Cell,
    pub picked: Option<Cell>,
    /// Whether the keyboard moved it last, so that its cursor should show.
    pub by_keys: bool,
    serial: u32,
    dragging: bool,
    /// Where the mouse went down. The gem may have fallen from there since.
    pressed: Cell,
    /// The gem pressed was already picked, so letting go puts it down.
    again: bool,
}

impl Default for Hand {
    fn default() -> Self {
        Self {
            cursor: Cell { col: 3, row: 3 },
            picked: None,
            by_keys: false,
            serial: 0,
            dragging: false,
            pressed: Cell { col: 3, row: 3 },
            again: false,
        }
    }
}

impl Hand {
    /// Answers the player. Returns the swap asked for.
    pub fn answer(
        &mut self,
        input: &Input,
        board: &Board,
        events: &mut Vec<Event>,
    ) -> Option<Swap> {
        self.follow(board);
        let swap = self
            .answer_mouse(input, board, events)
            .or_else(|| self.answer_keys(input, board, events));
        if swap.is_some() {
            self.put_down();
        }
        swap
    }

    /// Keeps hold of the picked gem as it falls.
    fn follow(&mut self, board: &Board) {
        if let Some(cell) = self.picked {
            let same = board.at(cell).is_some_and(|p| p.serial == self.serial);
            if !same {
                self.picked = board.find(self.serial);
            }
        }
    }

    pub fn put_down(&mut self) {
        self.picked = None;
        self.dragging = false;
    }

    /// Moves the cursor to the nearest open square, if it is not on one.
    pub fn leave_rock(&mut self, board: &Board) {
        let Cell { col, row } = self.cursor;
        let nearest = Cell::all()
            .filter(|&cell| board.is_open(cell))
            .min_by_key(|cell| cell.col.abs_diff(col) + cell.row.abs_diff(row));
        self.cursor = nearest.unwrap_or(self.cursor);
    }

    fn pick_up(&mut self, cell: Cell, board: &Board, events: &mut Vec<Event>) {
        if let Some(piece) = board.at(cell) {
            self.picked = Some(cell);
            self.serial = piece.serial;
            events.push(Event::Picked { cell });
        }
    }

    fn answer_mouse(
        &mut self,
        input: &Input,
        board: &Board,
        events: &mut Vec<Event>,
    ) -> Option<Swap> {
        if let Some(cell) = input.press.filter(|&cell| board.is_open(cell)) {
            self.by_keys = false;
            self.cursor = cell;
            if let Some(from) = self.picked.filter(|from| from.is_beside(cell)) {
                return Some(Swap { from, to: cell });
            }
            self.again = self.picked == Some(cell);
            self.dragging = true;
            self.pressed = cell;
            if !self.again {
                self.pick_up(cell, board, events);
            }
        }

        if !self.dragging {
            return None;
        }
        let (Some(from), Some(over)) = (self.picked, input.drag) else {
            self.dragging = false;
            if self.again && self.picked.take().is_some() {
                events.push(Event::PutDown);
            }
            return None;
        };
        if over == self.pressed {
            return None;
        }
        self.dragging = false;
        let to = from
            .next(self.pressed.towards(over))
            .filter(|&to| board.is_open(to))?;
        self.cursor = to;
        Some(Swap { from, to })
    }

    fn answer_keys(
        &mut self,
        input: &Input,
        board: &Board,
        events: &mut Vec<Event>,
    ) -> Option<Swap> {
        if input.pick {
            self.by_keys = true;
            if self.picked.take().is_some() {
                events.push(Event::PutDown);
            } else {
                self.pick_up(self.cursor, board, events);
            }
        }

        let way = input.arrow?;
        self.by_keys = true;
        if let Some(from) = self.picked {
            let to = from.next(way).filter(|&to| board.is_open(to))?;
            self.cursor = to;
            return Some(Swap { from, to });
        }

        // Rock is stepped over.
        let onward = std::iter::successors(self.cursor.next(way), |cell| cell.next(way))
            .find(|&cell| board.is_open(cell));
        if let Some(cell) = onward {
            self.cursor = cell;
            events.push(Event::HandMoved);
        }
        None
    }
}
