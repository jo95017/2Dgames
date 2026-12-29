//! The invaders, the squads they march in, and a hawk's dive.

use macroquad::math::{Vec2, vec2};

use super::CANNON_Y;
use crate::shared::random::smoothstep;
use crate::shared::stage::WIDTH;

/// How near the sides of the picture an invader's edge may come.
pub const MARGIN: f32 = 22.0;

/// Seconds a hawk shakes before it dives, and that the dive lasts.
const WARNING: f32 = 0.8;
const DIVE: f32 = 3.2;

/// The part of a dive, from start to end, in which the hawk is down by the cannon.
const LOW: (f32, f32) = (0.36, 0.6);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Drone,
    Wasp,
    Eye,
    Splitter,
    /// Half of a splitter.
    Shard,
    Warden,
    Hawk,
}

impl Kind {
    pub fn points(self) -> u32 {
        match self {
            Kind::Drone | Kind::Shard => 10,
            Kind::Wasp | Kind::Splitter => 20,
            Kind::Eye | Kind::Warden => 30,
            Kind::Hawk => 40,
        }
    }

    /// Half its width and height.
    pub fn half(self) -> Vec2 {
        match self {
            Kind::Shard => vec2(14.0, 16.0),
            _ => vec2(28.0, 20.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dive {
    pub age: f32,
    /// How far across the picture it comes down.
    pub target: f32,
}

impl Dive {
    pub fn warning(&self) -> bool {
        self.age < WARNING
    }

    /// The seconds until it is down by the cannon, and until it has left again.
    pub fn low(&self) -> (f32, f32) {
        let when = |part: f32| WARNING + DIVE * part - self.age;
        (when(LOW.0), when(LOW.1))
    }

    /// Where it is, on its way from its place in line and back.
    fn place(&self, home: Vec2) -> Vec2 {
        let t = ((self.age - WARNING) / DIVE).max(0.0);
        let down = smoothstep(0.0, 0.48, t) - smoothstep(0.48, 1.0, t);
        // It is over its target before it is low, and comes straight down.
        let across = smoothstep(0.0, LOW.0 * 0.9, t) - smoothstep(LOW.1, 1.0, t);
        vec2(
            home.x + (self.target - home.x) * across,
            home.y + (CANNON_Y - 6.0 - home.y) * down,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Invader {
    pub id: u32,
    pub kind: Kind,
    pub squad: usize,
    /// Its place in the squad.
    pub home: Vec2,
    /// A warden's own shield.
    pub shield: bool,
    pub dive: Option<Dive>,
}

impl Invader {
    /// Moves a dive on. Returns true as the warning ends and the dive begins.
    pub fn fly(&mut self, dt: f32) -> bool {
        let Some(dive) = &mut self.dive else {
            return false;
        };
        let warned = dive.warning();
        dive.age += dt;
        let begins = warned && !dive.warning();
        if dive.age > WARNING + DIVE {
            self.dive = None;
        }
        begins
    }

    pub fn place(&self, squad: &Squad) -> Vec2 {
        let home = squad.at + self.home;
        self.dive.map_or(home, |dive| dive.place(home))
    }

    pub fn is_flying(&self) -> bool {
        self.dive.is_some_and(|dive| !dive.warning())
    }
}

/// Invaders that march together.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Squad {
    /// How far it has come from where it began.
    pub at: Vec2,
    /// -1 for left, 1 for right.
    pub way: f32,
}

/// Takes one step with every squad. When the lowest squad reaches an edge they all
/// step down; the others only turn, so that rows never march into one another.
pub fn march(squads: &mut [Squad], invaders: &[Invader], step: f32, drop: f32) {
    let lowest = invaders
        .iter()
        .map(|i| (i.squad, squads[i.squad].at.y + i.home.y))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(squad, _)| squad);

    let mut down = false;
    for (index, squad) in squads.iter_mut().enumerate() {
        let blocked = invaders.iter().filter(|i| i.squad == index).any(|i| {
            let x = squad.at.x + i.home.x + step * squad.way;
            let reach = i.kind.half().x + MARGIN;
            (squad.way < 0.0 && x < reach) || (squad.way > 0.0 && x > WIDTH - reach)
        });
        if blocked {
            squad.way = -squad.way;
            down |= lowest == Some(index);
        } else {
            squad.at.x += step * squad.way;
        }
    }
    if down {
        for squad in squads {
            squad.at.y += drop;
        }
    }
}
