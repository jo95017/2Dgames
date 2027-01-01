//! The five skill levels.

pub const NAMES: [&str; 5] = ["NURSERY", "SNOWBALL", "AVALANCHE", "BLIZZARD", "SUMMIT"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// How fast a tray slides with no keys held, in units a second.
    pub speed: f32,
    /// How fast it can go sideways.
    pub turn: f32,
    /// From the middle of the course to its edge.
    pub half: f32,
    /// How far along the course from one thing in the way to the next.
    pub spacing: f32,
    /// Snow left clear on each side of the best line, besides the tray's own width.
    pub room: f32,
    /// Patches of ice in a run.
    pub ice: usize,
    /// How fast the slowest and the fastest of the others go, as a share of `speed`.
    pub rivals: (f32, f32),
    /// Kittens to beat.
    pub to_beat: usize,
    /// Whether the others wait for a player far behind.
    pub wait: bool,
    /// Whether the others get in the way.
    pub block: bool,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            speed: [200.0, 240.0, 290.0, 335.0, 375.0][i],
            turn: [260.0, 290.0, 330.0, 395.0, 450.0][i],
            half: [250.0, 220.0, 195.0, 175.0, 160.0][i],
            spacing: [300.0, 260.0, 235.0, 220.0, 210.0][i],
            room: [46.0, 36.0, 29.0, 25.0, 22.0][i],
            ice: [0, 0, 3, 4, 5][i],
            rivals: [
                (0.74, 0.98),
                (0.9, 1.1),
                (0.98, 1.17),
                (0.88, 1.13),
                (0.9, 1.15),
            ][i],
            to_beat: [0, 1, 2, 3, 3][i],
            wait: level <= 2,
            block: level >= 4,
        }
    }

    pub fn points(&self) -> u32 {
        u32::from(self.level)
    }
}
