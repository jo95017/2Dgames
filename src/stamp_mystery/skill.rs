//! The five skill levels.

pub const NAMES: [&str; 5] = [
    "LETTER BOX",
    "POST ROUND",
    "SORTING OFFICE",
    "AIR MAIL",
    "POSTMASTER",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Countries to choose from on a page.
    pub choices: usize,
    /// How many of the others are neighbours, have a flag that looks alike, or are near.
    pub kin: f32,
    /// Clues that may be left out because they would fit another country on the page as well.
    pub missing: usize,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            choices: [4, 6, 9, 12, 16][i],
            kin: [0.0, 0.15, 0.35, 0.55, 0.75][i],
            missing: [0, 0, 1, 1, 2][i],
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
