//! What happened in a step, for the pictures and the sound.

use macroquad::math::Vec2;

use super::lump::Size;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    PatchBegan,
    Fired,
    /// A cracker broke a lump.
    Broken {
        at: Vec2,
        size: Size,
        points: u32,
    },
    Scooped {
        at: Vec2,
        points: u32,
    },
    /// The rocket is lost, and the mouse floats down.
    Bumped {
        at: Vec2,
    },
    /// Another rocket is ready to fly.
    RocketReady {
        at: Vec2,
    },
    CatCame,
    CatThrew {
        at: Vec2,
        velocity: Vec2,
    },
    /// A cracker burst a ball of wool.
    WoolBurst {
        at: Vec2,
    },
    /// A cracker sent the cat home.
    CatHit {
        at: Vec2,
        points: u32,
    },
    /// The cat has gone of its own accord.
    CatLeft,
    /// No cheese is left.
    PatchCleared {
        points: u32,
    },
    Won,
    Over,
}
