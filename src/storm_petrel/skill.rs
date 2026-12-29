//! The five skill levels.

pub const NAMES: [&str; 5] = ["CADET", "WINGMAN", "LEADER", "ACE", "TEMPEST"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Share of the possible enemy positions that are filled.
    pub presence: f32,
    /// Largest error in an enemy's aim, in radians.
    pub aim_error: f32,
    /// Multiplies the pause between an enemy's shots.
    pub reload: f32,
    /// Multiplies terrain height.
    pub terrain: f32,
    /// Multiplies the fuel burned.
    pub thirst: f32,
    /// Fighters in each formation.
    pub formation: usize,
    /// Multiplies damage taken.
    pub damage: f32,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let hard = f32::from(level - 1) / 4.0;

        Self {
            level,
            presence: 0.65 + 0.35 * hard,
            aim_error: 0.18 - 0.15 * hard,
            reload: 1.6 - 0.8 * hard,
            terrain: 0.75 + 0.4 * hard,
            thirst: if level == 1 { 0.65 } else { 1.0 },
            formation: [2, 2, 3, 4, 5][usize::from(level - 1)],
            // Past skill 3 the extra enemies and better aim are hard enough.
            damage: (0.5 + 0.5 * hard).min(0.75),
        }
    }

    /// Whether bombs and rounds run out, and the cannon overheats.
    pub fn limits_weapons(&self) -> bool {
        self.level > 2
    }

    pub fn name(&self) -> &'static str {
        NAMES[usize::from(self.level - 1)]
    }

    /// Multiplies the final score.
    pub fn bonus(&self) -> f32 {
        1.0 + 0.25 * f32::from(self.level - 1)
    }
}
