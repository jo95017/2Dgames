//! The five skill levels.

pub const NAMES: [&str; 5] = ["FIRST TRY", "EASY", "STEADY", "QUICK", "EXPERT"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Half the width of the bat.
    pub bat: f32,
    /// Speed of the ball, in units a second.
    pub speed: f32,
    /// Share the ball speeds up by each time it meets the bat, and the most it reaches.
    pub rise: f32,
    pub quickest: f32,
    pub lives: u32,
    /// Lives never pass `lives`; this many come back with each new wall.
    pub mended: u32,
    /// Balls the net catches for each new ball.
    pub net: u32,
    /// Bricks between one gift and the next.
    pub gift_every: u32,
    /// Hits that a tough brick takes, and the heart of the vault.
    pub tough: u8,
    pub core: u8,
    /// How quickly the ball bends towards the last few bricks, in radians a second.
    pub bend: f32,
    /// Seconds without a hit before the bending starts, and before a spark helps.
    pub patience: f32,
    pub spark: f32,
    /// How many bricks count as the last few.
    pub few: usize,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);

        Self {
            level,
            bat: [116.0, 92.0, 74.0, 64.0, 55.0][i],
            speed: [330.0, 405.0, 470.0, 530.0, 580.0][i],
            rise: [0.0, 0.0, 0.004, 0.007, 0.010][i],
            quickest: [1.0, 1.0, 1.12, 1.2, 1.3][i],
            lives: [8, 6, 5, 4, 3][i],
            mended: [3, 2, 1, 1, 1][i],
            net: [4, 2, 1, 0, 0][i],
            gift_every: [5, 6, 7, 8, 9][i],
            tough: [2, 2, 2, 3, 3][i],
            core: [5, 6, 7, 8, 9][i],
            bend: [1.0, 0.8, 0.6, 0.5, 0.4][i],
            patience: [0.0, 2.0, 4.0, 5.0, 6.0][i],
            spark: [11.0, 12.0, 13.0, 14.0, 15.0][i],
            few: [8, 7, 6, 5, 5][i],
        }
    }

    /// Whether gifts that are only partly a help fall too.
    pub fn mixes_blessings(&self) -> bool {
        self.level > 3
    }

    /// Points for the first brick of a run.
    pub fn points(&self) -> u32 {
        8 + 2 * u32::from(self.level)
    }
}
