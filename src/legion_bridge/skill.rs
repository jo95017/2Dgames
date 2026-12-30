//! The five skill levels.

pub const NAMES: [&str; 5] = ["RECRUIT", "SOLDIER", "CENTURION", "TRIBUNE", "GENERAL"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Wrong answers that bring the barbarians all the way.
    pub steps: f32,
    /// Seconds in which they come all the way by themselves. None at the skills with no clock.
    pub march: Option<f32>,
    /// Spare lunches.
    pub spares: u32,
    /// The numerals of the bonus run from and to these.
    pub numerals: (u32, u32),
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            steps: [7.0, 6.0, 5.0, 5.0, 4.0][i],
            march: [None, None, Some(200.0), Some(150.0), Some(170.0)][i],
            spares: [4, 3, 2, 2, 2][i],
            numerals: [(1, 10), (1, 20), (4, 100), (20, 1_000), (100, 3_000)][i],
        }
    }

    /// The points everything is counted in.
    pub fn points(&self) -> u32 {
        5 * (u32::from(self.level) + 1)
    }
}
