//! What changes from one skill to the next.

use macroquad::math::{Vec2, vec2};

#[derive(Debug, Clone, Copy)]
pub struct Skill {
    pub level: u8,
    pub plates: u32,
    /// How fast food slides, in units a second, during breakfast.
    pub fall: f32,
    /// Seconds between rows of food.
    pub gap: f32,
    /// The most treats in one row.
    pub treats: usize,
    /// How likely each spare place in a row is to hold a treat.
    pub crowd: f32,
    /// How near a vegetable must pass to be caught, across and along.
    pub reach: Vec2,
    /// How near a treat must pass to crack the plate.
    pub hurt: Vec2,
    /// How far to one side of a treat a bin still swallows it.
    pub aim: f32,
    /// Seconds from one bin to the next.
    pub reload: f32,
    /// Whether holding the trigger keeps firing.
    pub repeats: bool,
    /// How hard a sudden move rocks a full pile. Zero never rocks it.
    pub sway: f32,
    pub melts: bool,
    /// Seconds a new plate is safe.
    pub shield: f32,
    pub tiers: usize,
    /// Bins each tier of the cake takes.
    pub icing: u32,
}

impl Skill {
    pub fn new(level: u8) -> Self {
        let level = level.clamp(1, 5);
        let pick = |values: [f32; 5]| values[usize::from(level) - 1];
        Self {
            level,
            plates: pick([5., 4., 3., 3., 3.]) as u32,
            fall: pick([120., 155., 200., 245., 295.]),
            gap: pick([1.7, 1.4, 1.15, 0.95, 0.8]),
            treats: pick([2., 2., 3., 4., 5.]) as usize,
            crowd: pick([0.1, 0.2, 0.35, 0.5, 0.65]),
            reach: vec2(
                pick([100., 92., 84., 78., 74.]),
                pick([70., 66., 62., 60., 58.]),
            ),
            hurt: vec2(
                pick([56., 62., 68., 72., 74.]),
                pick([44., 48., 54., 58., 60.]),
            ),
            aim: pick([44., 40., 36., 34., 32.]),
            reload: pick([0.34, 0.32, 0.24, 0.22, 0.2]),
            repeats: level <= 2,
            sway: pick([0., 0., 3.8, 4.1, 4.4]),
            melts: level >= 3,
            shield: pick([3.0, 2.6, 2.2, 2.0, 1.8]),
            tiers: pick([3., 3., 4., 4., 5.]) as usize,
            icing: pick([11., 11., 11., 11., 10.]) as u32,
        }
    }
}
