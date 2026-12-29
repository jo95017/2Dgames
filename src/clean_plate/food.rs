//! What slides down the table.

use macroquad::math::{Vec2, vec2};

use super::LANE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Broccoli,
    Carrot,
    /// Bursts into three peas.
    PeaPod,
    Pea,
    Chocolate,
    IceCream,
    /// Rolls from side to side.
    Doughnut,
    /// Wobbles, and takes two bins.
    Jelly,
}

impl Kind {
    pub const ALL: [Self; 8] = [
        Self::Broccoli,
        Self::Carrot,
        Self::PeaPod,
        Self::Pea,
        Self::Chocolate,
        Self::IceCream,
        Self::Doughnut,
        Self::Jelly,
    ];

    /// Treats crack the plate. Everything else is caught.
    pub fn is_treat(self) -> bool {
        matches!(
            self,
            Self::Chocolate | Self::IceCream | Self::Doughnut | Self::Jelly
        )
    }

    /// What it is worth binned or caught, before the run multiplies it.
    pub fn worth(self) -> u32 {
        match self {
            Self::Pea => 5,
            Self::Broccoli | Self::Carrot => 10,
            Self::PeaPod => 15,
            Self::Chocolate | Self::IceCream => 20,
            Self::Doughnut => 30,
            Self::Jelly => 40,
        }
    }
}

/// How far a pod slides before it bursts.
const POD_SLIDE: f32 = 230.0;

/// How fast a doughnut rolls sideways, as a share of how fast it slides.
const ROLL: f32 = 0.75;

#[derive(Debug, Clone)]
pub struct Food {
    /// Tells it from every other in the game.
    pub serial: u32,
    pub kind: Kind,
    pub pos: Vec2,
    pub age: f32,
    /// Where across the table it is heading.
    pub goal: f32,
    /// The ends of a doughnut's roll.
    pub roll: (f32, f32),
    /// Which way a doughnut rolls: -1 or 1.
    pub way: f32,
    /// Bins it still takes.
    pub bins: u32,
    /// Ice cream that has already left its puddle.
    pub melted: bool,
    /// How far down the table a pod bursts.
    pub bursts_at: f32,
}

impl Food {
    pub fn new(serial: u32, kind: Kind, pos: Vec2, goal: f32) -> Self {
        Self {
            serial,
            kind,
            pos,
            age: 0.0,
            goal,
            roll: (LANE.0 + 40.0, LANE.1 - 40.0),
            way: if serial.is_multiple_of(2) { 1.0 } else { -1.0 },
            bins: if kind == Kind::Jelly { 2 } else { 1 },
            melted: false,
            bursts_at: pos.y + POD_SLIDE,
        }
    }

    /// Slides at `fall` units a second.
    pub fn slide(&mut self, fall: f32, dt: f32) {
        self.age += dt;
        self.pos.y += fall * dt;

        if self.kind == Kind::Doughnut {
            self.goal += self.way * fall * ROLL * dt;
            if self.goal <= self.roll.0 {
                self.way = 1.0;
            } else if self.goal >= self.roll.1 {
                self.way = -1.0;
            }
            self.goal = self.goal.clamp(self.roll.0, self.roll.1);
        }
        let sway = if self.kind == Kind::Jelly {
            (self.age * 4.0).sin() * 12.0
        } else {
            0.0
        };
        // Whatever the cake throws, or a pod lets go, swings out to its place.
        self.pos.x += (self.goal + sway - self.pos.x) * (dt * 6.0).min(1.0);
    }

    /// About where it will be in `time` seconds.
    pub fn soon(&self, fall: f32, time: f32) -> Vec2 {
        let mut x = self.goal;
        if self.kind == Kind::Doughnut {
            x += self.way * fall * ROLL * time;
            let (low, high) = self.roll;
            if x < low {
                x = 2.0 * low - x;
            } else if x > high {
                x = 2.0 * high - x;
            }
        }
        vec2(x, self.pos.y + fall * time)
    }
}
