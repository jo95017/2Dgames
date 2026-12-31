//! What happened in a step, for sounds and pictures.

use macroquad::math::Vec2;

/// What costs a torch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bumper {
    Armour,
    Goose,
    Fall,
    /// The clock ran out.
    Clock,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    HallBegan,
    Jumped {
        at: Vec2,
    },
    /// The feet are down again, after falling this far.
    Landed {
        at: Vec2,
        drop: f32,
    },
    /// `which` counts from 0, in the order of [`super::PARTS`].
    Bone {
        which: usize,
        at: Vec2,
        points: u32,
    },
    Bumped {
        at: Vec2,
        by: Bumper,
    },
    /// The player is back at the door.
    Back {
        at: Vec2,
    },
    /// The goose honks at one side, where it will come in.
    GooseCame {
        at: Vec2,
    },
    GooseLeft,
    LiftStopped {
        at: Vec2,
    },
    /// Ten seconds are left.
    Hurry,
    HallCleared {
        points: u32,
    },
    Won,
    Over,
}
