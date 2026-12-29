//! What changes with the skill the player picks.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    pub level: u8,
    /// Wrong letters that end a try.
    pub countdown: u32,
    /// Launches that may be put off without ending the game.
    pub chances: u32,
    pub first_letter_given: bool,
    /// Wrong letters in a row that bring a hint.
    pub hint_after: Option<u32>,
}

impl Skill {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let at = usize::from(level - 1);
        Self {
            level,
            countdown: [10, 9, 8, 6, 5][at],
            chances: [4, 3, 3, 3, 2][at],
            first_letter_given: level <= 2,
            hint_after: [Some(2), Some(2), Some(3), None, None][at],
        }
    }

    /// The points everything is counted in.
    pub fn points(&self) -> u32 {
        5 * (u32::from(self.level) + 1)
    }
}
