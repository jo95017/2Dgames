//! The five skill levels.

pub const NAMES: [&str; 5] = ["APPRENTICE", "TILER", "MASON", "ARTIST", "MASTER"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Tiles across and down.
    pub side: usize,
    /// Whether the tiles are numbered.
    pub numbers: bool,
    /// The fewest and the most moves that a new shuffle may need.
    pub needs: (u32, u32),
    /// Moves allowed, for each move that is needed. None is as many as you like.
    pub patience: Option<f32>,
    /// Seconds allowed, for each move that is needed. None is as long as you like.
    pub pace: Option<f32>,
    /// Points lost for each hint.
    pub hint_cost: u32,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            side: [3, 3, 4, 4, 4][i],
            numbers: level <= 3,
            needs: [(6, 12), (16, 31), (50, 200), (50, 200), (50, 200)][i],
            patience: [None, None, Some(6.0), Some(5.0), Some(5.0)][i],
            pace: [None, None, None, None, Some(5.0)][i],
            hint_cost: [0, 10, 10, 10, 10][i],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
