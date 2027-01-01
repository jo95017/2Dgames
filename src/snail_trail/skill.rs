//! The five skill levels.

pub const NAMES: [&str; 5] = ["SLOW", "STEADY", "SMOOTH", "SWIRLY", "SPIRAL"];

/// The most steps in one Forward, and the most times round a Repeat.
pub const LONG: u8 = 9;
pub const TIMES: u8 = 36;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// The turns on the dial, in degrees. At skill 5 any other can be typed as well.
    pub turns: &'static [u16],
    /// Whether a turn may be any whole number of degrees.
    pub any_turn: bool,
    /// How many Repeats may be one inside another. 0 is no Repeat at all.
    pub nesting: usize,
    /// Tries at each picture. None is as many as you like.
    pub tries: Option<u32>,
    /// Spaces in the list beyond those that are needed.
    pub spare: usize,
    /// Whether the snail draws each order as it is written.
    pub at_once: bool,
}

const QUARTERS: &[u16] = &[90];
const EIGHTHS: &[u16] = &[45, 90, 135];
const TWELFTHS: &[u16] = &[30, 45, 60, 90, 120, 135, 150];
const ALL: &[u16] = &[
    15, 30, 36, 45, 60, 72, 90, 105, 120, 135, 144, 150, 160, 165, 180,
];

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            turns: [QUARTERS, EIGHTHS, TWELFTHS, TWELFTHS, ALL][i],
            any_turn: level == 5,
            nesting: [0, 0, 0, 1, 2][i],
            tries: [None, Some(6), Some(6), Some(6), Some(6)][i],
            spare: [4, 3, 3, 1, 1][i],
            at_once: level == 1,
        }
    }

    pub fn allows_turn(&self, angle: u16) -> bool {
        self.turns.contains(&angle) || (self.any_turn && (1..360).contains(&angle))
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
