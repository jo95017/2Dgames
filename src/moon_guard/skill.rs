//! What changes with the skill the player picks.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    pub level: u8,
    pub cannons: u32,
    /// The player's shots in flight at once.
    pub shots: usize,
    /// Seconds between them.
    pub reload: f32,

    /// The march's speed with every invader standing, and with one left.
    pub slow: f32,
    pub fast: f32,
    /// Seconds between beats with every invader standing.
    pub beat: f32,
    /// How far the invaders step down at an edge.
    pub drop: f32,
    /// How much lower each wave starts than the one before.
    pub lower: f32,

    /// Seconds between the invaders' shots, how many at once, and how fast.
    pub lull: f32,
    pub bombs: usize,
    pub bomb_speed: f32,
    /// The share of their shots let go above the cannon.
    pub aim: f32,
    /// Seconds between dives. Hawks stay in line without it.
    pub dives: Option<f32>,

    /// How far around itself a shot breaks a shield.
    pub bite: f32,
    /// Whether invaders on the ground end the game, or only cost a cannon.
    pub landing_ends: bool,
    /// Seconds a new cannon is protected.
    pub safe: f32,
    /// Hits that each of the mothership's pods, and its core, can take.
    pub pod: u32,
    pub core: u32,
    pub reinforcements: u32,
    pub ship_speed: f32,
}

impl Skill {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let at = usize::from(level - 1);
        Self {
            level,
            cannons: [5, 5, 4, 4, 3][at],
            shots: [5, 4, 3, 2, 2][at],
            reload: [0.2, 0.22, 0.22, 0.2, 0.18][at],
            slow: [13.0, 17.0, 23.0, 30.0, 38.0][at],
            fast: [85.0, 110.0, 140.0, 170.0, 200.0][at],
            beat: [0.9, 0.8, 0.7, 0.6, 0.52][at],
            drop: [16.0, 20.0, 23.0, 25.0, 26.0][at],
            lower: [0.0, 3.0, 5.0, 7.0, 8.0][at],
            lull: [2.2, 1.6, 1.1, 0.75, 0.5][at],
            bombs: [2, 3, 4, 6, 8][at],
            bomb_speed: [150.0, 190.0, 240.0, 295.0, 350.0][at],
            aim: [0.15, 0.25, 0.4, 0.55, 0.65][at],
            dives: [None, None, Some(7.0), Some(5.0), Some(3.6)][at],
            bite: [7.0, 9.0, 11.0, 13.0, 14.0][at],
            landing_ends: level > 1,
            safe: [3.5, 3.0, 2.5, 2.2, 2.0][at],
            pod: [4, 5, 6, 7, 8][at],
            core: [10, 12, 15, 18, 22][at],
            reinforcements: [1, 1, 2, 3, 4][at],
            ship_speed: [110.0, 135.0, 160.0, 190.0, 220.0][at],
        }
    }

    /// Points grow with the skill, and stay whole: every worth is a multiple of five.
    pub fn points(&self, worth: u32) -> u32 {
        worth * (4 + u32::from(self.level)) / 5
    }
}
