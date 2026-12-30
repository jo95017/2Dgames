//! The five skill levels.

use super::order::Order;

pub const NAMES: [&str; 5] = ["LEARNER", "HELPER", "BUILDER", "ENGINEER", "INVENTOR"];

const ARROWS: &[Order] = &[Order::Up, Order::Down, Order::Left, Order::Right];
const TURNS: &[Order] = &[Order::Forward, Order::TurnLeft, Order::TurnRight];
const LOOPS: &[Order] = &[
    Order::Forward,
    Order::TurnLeft,
    Order::TurnRight,
    Order::Repeat(2),
];
const CALLS: &[Order] = &[
    Order::Forward,
    Order::TurnLeft,
    Order::TurnRight,
    Order::Repeat(2),
    Order::Call,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// The orders given. An End comes with each Repeat.
    pub orders: &'static [Order],
    /// Squares across and down.
    pub size: (i32, i32),
    /// Tries at each room. None is as many as you like.
    pub tries: Option<u32>,
    /// The length of the shortest list for the first room and the last, at the skills whose
    /// rooms are made from walls and not from a list.
    pub length: (usize, usize),
    /// Bolts in the first room and in the last.
    pub bolts: (usize, usize),
    /// Spaces beyond those that are needed.
    pub spare: usize,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            orders: [ARROWS, ARROWS, TURNS, LOOPS, CALLS][i],
            size: [(5, 4), (6, 5), (7, 5), (8, 6), (8, 6)][i],
            tries: [None, Some(6), Some(6), Some(6), Some(6)][i],
            length: [(2, 8), (4, 13), (4, 15), (0, 0), (0, 0)][i],
            bolts: [(0, 0), (1, 3), (1, 3), (1, 2), (1, 2)][i],
            spare: [4, 3, 3, 1, 1][i],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
