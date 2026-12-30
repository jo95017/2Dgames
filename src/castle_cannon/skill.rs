//! The five skill levels.

pub const NAMES: [&str; 5] = ["FIRST TRY", "EASY", "STEADY", "SHARP", "EXPERT"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// How near the middle of the flag counts as a hit.
    pub flag: f32,
    /// Pumpkins for each castle.
    pub pumpkins: usize,
    /// Spare carts of pumpkins.
    pub carts: u32,
    /// The strongest wind, and the weakest.
    pub wind: (i32, i32),
    /// Seconds of the flight shown before firing.
    pub preview: f32,
    /// Castles behind a stone wall, and castles whose flag rides up and down.
    walls: &'static [usize],
    moving: &'static [usize],
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);

        Self {
            level,
            flag: [46.0, 38.0, 31.0, 25.0, 20.0][i],
            pumpkins: [8, 7, 6, 5, 4][i],
            carts: [4, 3, 2, 2, 2][i],
            wind: [(0, 0), (2, 0), (3, 0), (4, 1), (5, 2)][i],
            preview: [0.95, 0.5, 0.3, 0.0, 0.0][i],
            walls: [&[][..], &[], &[2, 5, 7], &[2, 3, 5, 7], &[1, 2, 3, 5, 6, 8]][i],
            moving: [&[][..], &[], &[], &[3, 6, 8], &[2, 4, 5, 7, 8]][i],
        }
    }

    pub fn has_wall(&self, castle: usize) -> bool {
        self.walls.contains(&castle)
    }

    pub fn has_moving_flag(&self, castle: usize) -> bool {
        self.moving.contains(&castle)
    }

    /// Points for a castle, for each pumpkin not needed and once more.
    pub fn points(&self) -> u32 {
        50 * (u32::from(self.level) + 1)
    }
}
