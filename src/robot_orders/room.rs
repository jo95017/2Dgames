//! A room, and a robot that does what it is told in it.

use std::collections::{HashSet, VecDeque};

use super::order::{LONGEST, Lists, Order, spell_out};

/// A square: how far across, and how far down.
pub type Cell = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Way {
    Up,
    Right,
    Down,
    Left,
}

impl Way {
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn turned(self, quarters: usize) -> Self {
        Self::ALL[(self as usize + quarters) % 4]
    }

    pub fn from(self, (x, y): Cell) -> Cell {
        match self {
            Self::Up => (x, y - 1),
            Self::Right => (x + 1, y),
            Self::Down => (x, y + 1),
            Self::Left => (x - 1, y),
        }
    }
}

/// A door is shut until the robot has stood on its switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    pub at: Cell,
    pub switch: Cell,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub wide: i32,
    pub tall: i32,
    /// Row by row from the top. Everything else is wall.
    pub floor: Vec<bool>,
    pub start: Cell,
    pub facing: Way,
    pub charger: Cell,
    pub bolts: Vec<Cell>,
    pub doors: Vec<Door>,
}

/// Why the robot could go no further.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stumble {
    Wall,
    ShutDoor,
    /// The list came to its end too soon.
    NoMoreOrders,
    /// It has done more than it can do in a day.
    TiredOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Robot {
    pub at: Cell,
    pub way: Way,
}

/// A robot in the middle of its orders.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct State {
    pub robot: Robot,
    /// Those not yet collected.
    pub bolts: Vec<Cell>,
    /// Whether each door is open.
    pub open: Vec<bool>,
}

impl Room {
    pub fn index(&self, (x, y): Cell) -> Option<usize> {
        let inside = (0..self.wide).contains(&x) && (0..self.tall).contains(&y);
        inside.then_some((y * self.wide + x) as usize)
    }

    pub fn is_floor(&self, at: Cell) -> bool {
        self.index(at).is_some_and(|i| self.floor[i])
    }

    /// Turns every square that the robot could never reach into wall.
    pub fn wall_up(&mut self) {
        let mut reached = vec![false; self.floor.len()];
        let mut waiting = vec![self.start];
        while let Some(at) = waiting.pop() {
            let Some(i) = self.index(at) else { continue };
            if self.floor[i] && !reached[i] {
                reached[i] = true;
                waiting.extend(Way::ALL.map(|way| way.from(at)));
            }
        }
        self.floor = reached;
    }

    pub fn state(&self) -> State {
        State {
            robot: Robot {
                at: self.start,
                way: self.facing,
            },
            bolts: self.bolts.clone(),
            open: vec![false; self.doors.len()],
        }
    }

    /// Whether the lists bring the robot to its charger with every bolt.
    pub fn is_solved_by(&self, lists: &Lists) -> bool {
        let mut state = self.state();
        for (_, order) in spell_out(lists).into_iter().take(LONGEST) {
            if state.obey(self, order).is_err() {
                return false;
            }
            if state.is_done(self) {
                return true;
            }
        }
        false
    }

    /// The shortest list of `orders` that solves the room, without a Repeat or a Call.
    pub fn shortest(&self, orders: &[Order]) -> Option<Vec<Order>> {
        let mut seen = HashSet::from([self.state()]);
        // Each state, the one before it, and the order between them.
        let mut found = vec![(self.state(), 0, None)];
        let mut queue = VecDeque::from([0]);
        while let Some(from) = queue.pop_front() {
            for &order in orders {
                let mut state = found[from].0.clone();
                if state.obey(self, order).is_err() || !seen.insert(state.clone()) {
                    continue;
                }
                let done = state.is_done(self);
                found.push((state, from, Some(order)));
                if done {
                    let mut at = found.len() - 1;
                    let mut list = Vec::new();
                    while let Some(order) = found[at].2 {
                        list.push(order);
                        at = found[at].1;
                    }
                    list.reverse();
                    return Some(list);
                }
                queue.push_back(found.len() - 1);
            }
        }
        None
    }
}

impl State {
    pub fn is_done(&self, room: &Room) -> bool {
        self.robot.at == room.charger && self.bolts.is_empty()
    }

    /// Does one plain order, if nothing is in the way.
    pub fn obey(&mut self, room: &Room, order: Order) -> Result<(), Stumble> {
        let way = match order {
            Order::TurnLeft => {
                self.robot.way = self.robot.way.turned(3);
                return Ok(());
            }
            Order::TurnRight => {
                self.robot.way = self.robot.way.turned(1);
                return Ok(());
            }
            Order::Up => Way::Up,
            Order::Down => Way::Down,
            Order::Left => Way::Left,
            Order::Right => Way::Right,
            Order::Forward => self.robot.way,
            Order::Repeat(_) | Order::End | Order::Call => return Ok(()),
        };
        self.robot.way = way;
        let next = way.from(self.robot.at);
        if !room.is_floor(next) {
            return Err(Stumble::Wall);
        }
        let shut = |(door, &open): (&Door, &bool)| door.at == next && !open;
        if room.doors.iter().zip(&self.open).any(shut) {
            return Err(Stumble::ShutDoor);
        }
        self.robot.at = next;
        self.bolts.retain(|&bolt| bolt != next);
        for (door, open) in room.doors.iter().zip(&mut self.open) {
            *open |= door.switch == next;
        }
        Ok(())
    }
}
