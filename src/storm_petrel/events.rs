//! Things that happened during a step, for the drawing and sound code to show.

use macroquad::math::Vec2;

use super::course::Stage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blast {
    Small,
    Medium,
    Large,
}

/// How an aircraft was lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    /// The pilot got out and flies again.
    Ejected,
    /// The pilot went down with it.
    Crashed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Cannon,
    Overheated,
    /// A trigger was pressed with nothing left to fire.
    Empty,
    RocketAway,
    BombAway,
    Explosion {
        at: Vec2,
        size: Blast,
    },
    Splash {
        at: Vec2,
        big: bool,
    },
    /// A shot struck an enemy without destroying it.
    Struck {
        at: Vec2,
    },
    Dust {
        at: Vec2,
    },
    Flak {
        at: Vec2,
    },
    EnemyShot {
        at: Vec2,
    },
    MissileAway {
        at: Vec2,
    },
    PlayerHit {
        damage: f32,
    },
    /// The aircraft touched the ground, the sea or rock overhead.
    Scraped {
        at: Vec2,
        water: bool,
    },
    NearMiss {
        at: Vec2,
        points: u32,
    },
    Kill {
        at: Vec2,
        points: u32,
        combo: u32,
        dome: bool,
    },
    StageEntered(Stage),
    /// Fighters have been sent, from behind when `behind` is true.
    Fighters {
        behind: bool,
    },
    SonicBoom,
    LowFuel,
    Flameout,
    /// The aircraft can no longer be flown. There is a moment to eject.
    OutOfControl,
    Lifted,
    Touchdown {
        gentle: bool,
    },
    Ejected {
        at: Vec2,
    },
    AircraftLost(Loss),
    /// A fresh aircraft has taken over.
    Relaunched,
    MissionComplete,
    GameOver,
}
