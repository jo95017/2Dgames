//! The five skill levels.

pub const NAMES: [&str; 5] = ["TWINKLE", "GLOW", "SPARKLE", "DAZZLE", "BLAZE"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Bulbs in the first village and in the last.
    pub bulbs: (usize, usize),
    /// Bulbs nailed in place.
    pub nailed: usize,
    /// Wires for each bulb.
    pub wires: f32,
    /// Crossings that a new tangle has, at least.
    pub crossings: usize,
    /// Moves that the hints would take to undo a new tangle, at least.
    pub needs: u32,
    /// Moves allowed for each loose bulb. None is as many as you like.
    pub patience: Option<f32>,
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
            bulbs: [(5, 6), (8, 10), (11, 13), (14, 16), (18, 22)][i],
            nailed: [0, 0, 2, 3, 4][i],
            wires: [1.4, 1.4, 1.45, 1.5, 1.5][i],
            crossings: [2, 6, 9, 14, 20][i],
            needs: [3, 5, 6, 8, 11][i],
            patience: [None, None, None, Some(2.5), Some(2.0)][i],
            hint_cost: [0, 15, 15, 15, 15][i],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
