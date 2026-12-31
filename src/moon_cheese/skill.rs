//! What changes with the skill the player picks.

pub const NAMES: [&str; 5] = ["NIBBLER", "TASTER", "GRATER", "CHEESER", "BIG CHEESE"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    pub rockets: u32,
    /// How quickly the rocket slows by itself. None at all is true drifting.
    pub drag: f32,
    /// Big lumps in the first patch and in the last.
    pub lumps: (f32, f32),
    /// The slowest and the fastest a big lump goes in the first patch.
    pub speed: (f32, f32),
    /// Crackers in flight at once, and seconds between them.
    pub crackers: usize,
    pub reload: f32,
    /// Seconds between the cat's visits. None is no cat.
    pub cat: Option<(f32, f32)>,
    /// Seconds between its throws, how fast the wool goes, and how far off it may aim, in
    /// radians to either side.
    pub throws: f32,
    pub wool: f32,
    pub stray: f32,
    /// Seconds a new rocket is protected.
    pub safe: f32,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            rockets: [6, 4, 4, 4, 4][i],
            drag: [1.4, 0.7, 0.25, 0.0, 0.0][i],
            lumps: [(2.0, 4.0), (3.0, 6.0), (3.0, 7.0), (4.0, 8.0), (4.0, 9.0)][i],
            speed: [
                (22.0, 36.0),
                (38.0, 58.0),
                (48.0, 76.0),
                (54.0, 88.0),
                (62.0, 100.0),
            ][i],
            crackers: [6, 4, 4, 4, 4][i],
            reload: [0.2, 0.28, 0.26, 0.25, 0.24][i],
            cat: [
                None,
                Some((15.0, 25.0)),
                Some((15.0, 25.0)),
                Some((13.0, 22.0)),
                Some((10.0, 19.0)),
            ][i],
            throws: [9.0, 2.6, 2.2, 1.8, 1.5][i],
            wool: [120.0, 130.0, 160.0, 190.0, 220.0][i],
            stray: [3.1, 0.5, 0.4, 0.3, 0.15][i],
            safe: [3.5, 3.0, 2.6, 2.3, 2.0][i],
        }
    }

    /// Points grow with the skill, and stay whole: every worth is a multiple of five.
    pub fn points(&self, worth: u32) -> u32 {
        worth * (4 + u32::from(self.level)) / 5
    }
}
