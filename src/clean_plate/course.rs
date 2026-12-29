//! The five courses of the dinner, and what each one serves.

use super::food::Kind;

/// Seconds each course lasts.
pub const COURSE_TIME: f32 = 58.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Course {
    Breakfast,
    Lunch,
    Picnic,
    Party,
    Banquet,
}

impl Course {
    pub const ALL: [Self; 5] = [
        Self::Breakfast,
        Self::Lunch,
        Self::Picnic,
        Self::Party,
        Self::Banquet,
    ];

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    /// The food this course brings to the table for the first time. The banquet brings a
    /// mouse instead.
    pub fn newcomer(self) -> Option<Kind> {
        match self {
            Self::Lunch => Some(Kind::PeaPod),
            Self::Picnic => Some(Kind::Doughnut),
            Self::Party => Some(Kind::Jelly),
            Self::Breakfast | Self::Banquet => None,
        }
    }

    /// Each course slides a little faster than the last.
    pub fn haste(self) -> f32 {
        1.0 + 0.04 * self as u8 as f32
    }
}
