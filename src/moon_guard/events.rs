//! What has just happened, for the pictures and sounds to follow.

use macroquad::math::Vec2;

use super::{Kind, Power};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// The invaders took a step. Beats count 0, 1, 2, 3 and round again.
    March {
        beat: u8,
    },
    Fired,
    /// An invader let go of a shot.
    Bombed {
        at: Vec2,
    },
    Destroyed {
        kind: Kind,
        at: Vec2,
        points: u32,
    },
    /// A warden's own shield broke.
    Bared {
        at: Vec2,
    },
    /// A piece of one of the base's shields was shot away.
    Crumbled {
        at: Vec2,
    },
    /// An invader's shot hit the ground.
    Grounded {
        at: Vec2,
    },
    /// A shot of each side met in the air.
    Met {
        at: Vec2,
    },
    DiveWarned {
        at: Vec2,
    },
    Dived {
        at: Vec2,
    },
    ShipCame,
    ShipDestroyed {
        at: Vec2,
        points: u32,
    },
    Collected {
        power: Power,
        at: Vec2,
    },
    CannonLost {
        at: Vec2,
    },
    CannonReady,
    /// The invaders reached the ground and were thrown back up.
    ThrownBack,
    /// A shot glanced off the mothership.
    Glanced {
        at: Vec2,
    },
    PodHit {
        at: Vec2,
    },
    PodLost {
        at: Vec2,
        points: u32,
    },
    /// The last pod went, and the mothership's core is bare.
    CoreBared,
    CoreHit {
        at: Vec2,
    },
    Reinforced,
    MothershipLost {
        at: Vec2,
        points: u32,
    },
    WaveBegan,
    WaveCleared {
        points: u32,
    },
    Won,
    Over,
}
