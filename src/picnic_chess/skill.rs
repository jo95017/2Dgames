//! The five skill levels.

pub const NAMES: [&str; 5] = ["RECRUIT", "SOLDIER", "CENTURION", "LEGATE", "CAESAR"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Whether the squares that a piece can go to are shown.
    pub shows: bool,
    /// Whether there is a warning before a move that loses a piece.
    pub warns: bool,
    /// Moves that can be taken back. None is as many as you like.
    pub take_backs: Option<u32>,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        Self {
            level,
            shows: level <= 4,
            warns: level <= 2,
            take_backs: [None, None, Some(3), Some(0), Some(0)][usize::from(level - 1)],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
