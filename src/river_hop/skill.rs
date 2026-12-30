//! The five skill levels.

pub const NAMES: [&str; 5] = ["KITTEN", "MOUSER", "TOMCAT", "PROWLER", "TIGER"];

/// The least and the most of something that is drawn at random.
pub type Range = (f32, f32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skill {
    /// 1 (easiest) to 5.
    pub level: u8,
    /// Units a second along the tracks and on the river.
    pub traffic: Range,
    pub current: Range,
    /// The space between two things on a track, and on the river.
    pub gap: Range,
    pub water: Range,
    /// The length of a long log. Others are in proportion.
    pub log: f32,
    /// Seconds to get one kitten home. None at the skills with no clock.
    pub clock: Option<f32>,
    /// Whether turtles dive, and how fast the dog trots, if there is one.
    pub divers: bool,
    pub dog: Option<f32>,
}

impl Skill {
    /// `level` outside 1 to 5 is moved to the nearest end.
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let i = usize::from(level - 1);
        Self {
            level,
            traffic: [
                (34.0, 58.0),
                (48.0, 84.0),
                (64.0, 112.0),
                (80.0, 140.0),
                (96.0, 172.0),
            ][i],
            current: [
                (28.0, 44.0),
                (36.0, 58.0),
                (46.0, 74.0),
                (54.0, 86.0),
                (60.0, 98.0),
            ][i],
            gap: [
                (330.0, 430.0),
                (280.0, 370.0),
                (240.0, 320.0),
                (215.0, 290.0),
                (195.0, 270.0),
            ][i],
            water: [
                (90.0, 130.0),
                (110.0, 160.0),
                (130.0, 190.0),
                (135.0, 195.0),
                (135.0, 200.0),
            ][i],
            log: [330.0, 290.0, 250.0, 236.0, 225.0][i],
            clock: [None, None, Some(50.0), Some(46.0), Some(42.0)][i],
            divers: level >= 3,
            dog: [None, None, None, Some(110.0), Some(150.0)][i],
        }
    }

    /// The points everything is counted in.
    pub fn points(&self) -> u32 {
        u32::from(self.level) + 1
    }
}
