//! What changes with the skill the player picks.

pub const NAMES: [&str; 5] = ["VISITOR", "HELPER", "GUARD", "CURATOR", "PROFESSOR"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    pub torches: u32,
    /// How fast armour walks in the first hall.
    pub armour: f32,
    /// Whether a long fall costs a torch.
    pub falls: bool,
    /// Whether lifts run. Without them there is a ladder in each shaft.
    pub lifts: bool,
    /// The least and the most seconds between the goose's visits, and how fast it flies.
    pub goose: Option<(f32, f32, f32)>,
    /// Seconds for each hall.
    pub clock: Option<f32>,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            torches: [7, 5, 5, 5, 5][i],
            armour: [30.0, 54.0, 64.0, 76.0, 88.0][i],
            falls: level >= 2,
            lifts: level >= 3,
            goose: [
                None,
                None,
                None,
                Some((13.0, 22.0, 170.0)),
                Some((10.0, 18.0, 200.0)),
            ][i],
            clock: (level == 5).then_some(150.0),
        }
    }

    /// Points grow with the skill, and stay whole: every worth is a multiple of five.
    pub fn points(&self, worth: u32) -> u32 {
        worth * (4 + u32::from(self.level)) / 5
    }
}
