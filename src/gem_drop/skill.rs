//! What the five skill levels change.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    pub level: u8,
    /// Gems in a row that clear.
    pub need: usize,
    pub colours: usize,
    pub hearts: u32,
    /// Seconds without a move before a possible one is shown.
    pub hint_after: f32,
    /// Seconds to move within, to keep a run of quick moves going. None for no such run.
    pub tempo: Option<f32>,
    /// How many gems the goals ask for, as a share of the usual number.
    pub greed: f32,
    /// Layers added to the ice.
    pub thicker: i32,
    /// Points for one gem.
    pub worth: u32,
    /// Extra moves each time a level is tried again, as a share of the first number.
    pub kindness: f32,
}

impl Skill {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level) - 1;
        Self {
            level,
            need: [3, 3, 3, 4, 4][i],
            colours: [5, 5, 6, 4, 4][i],
            hearts: [5, 4, 3, 3, 3][i],
            hint_after: [4.0, 6.0, 9.0, 12.0, 18.0][i],
            tempo: [None, None, None, Some(7.0), Some(4.5)][i],
            greed: [1.0, 1.2, 0.9, 1.4, 1.5][i],
            thicker: [-1, 0, 0, 0, 1][i],
            worth: [10, 12, 15, 20, 25][i],
            kindness: [0.4, 0.3, 0.2, 0.1, 0.0][i],
        }
    }
}
