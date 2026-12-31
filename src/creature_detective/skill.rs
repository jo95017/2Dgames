//! The five skill levels.

pub const NAMES: [&str; 5] = ["SPOTTER", "TRACKER", "SLEUTH", "INSPECTOR", "PROFESSOR"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Animals on the wall.
    pub animals: usize,
    /// Questions to choose from.
    pub offered: usize,
    /// Questions allowed beyond those that the best detective would need. None allows them all.
    pub spare: Option<u32>,
    /// Whether animals that no longer fit turn over by themselves.
    pub turns_over: bool,
    /// Whether animals go by the names of their species.
    pub species: bool,
    /// How many of the animals come with a close relative.
    pub kin: f32,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            animals: [12, 16, 24, 32, 40][i],
            offered: [8, 10, 12, 15, 18][i],
            spare: [None, Some(4), Some(3), Some(2), Some(1)][i],
            turns_over: level < 4,
            species: level >= 3,
            kin: [0.0, 0.0, 0.2, 0.4, 0.7][i],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
