//! One farm: what moves along each row, and where it is at any moment.
//!
//! Everything moves by a rule of its own from the moment the farm opens, so where it will be
//! can be worked out as well as where it is.

use super::skill::{Range, Skill};
use crate::shared::random::Random;

/// How far one hop goes sideways.
pub const COLUMN: f32 = 64.0;
pub const WIDE: f32 = 1_280.0;

/// The rows, from the bottom of the picture up.
pub const START: usize = 0;
pub const MIDDLE: usize = 5;
pub const HOME: usize = 10;

pub const FARMS: usize = 5;
pub const FARM_NAMES: [&str; FARMS] = [
    "BUTTERCUP FARM",
    "ORCHARD FARM",
    "PUMPKIN FARM",
    "FROSTY FARM",
    "MOONLIGHT FARM",
];

/// How many kittens each farm has, and as many baskets for them.
pub const BASKETS: usize = 5;

/// The middle of a basket on the far bank.
pub fn basket_x(basket: usize) -> f32 {
    COLUMN * 2.0 + COLUMN * 4.0 * basket as f32
}

/// How near the middle of a basket a kitten must hop to get in.
pub const REACH: f32 = 44.0;

/// Half of a kitten, as far as a bump goes. Its ears and tail do not count.
const BODY: f32 = 17.0;
/// How far past the end of a log a kitten's paws still hold.
const PAWS: f32 = 9.0;
/// Half of the dog.
const DOG: f32 = 34.0;

/// Seconds of a turtle's round: up, going down, under, and coming up again.
const DIVE: [f32; 4] = [4.6, 1.1, 1.3, 0.5];

/// What moves along a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Tractor,
    Geese,
    Barrow,
    LongLog,
    ShortLog,
    LilyPads,
    Turtles,
}

impl Kind {
    pub fn floats(self) -> bool {
        !matches!(self, Self::Tractor | Self::Geese | Self::Barrow)
    }

    fn long(self, skill: &Skill) -> f32 {
        match self {
            Self::Tractor => 124.0,
            Self::Geese => 138.0,
            Self::Barrow => 84.0,
            Self::LongLog => skill.log,
            // In whole pads and turtles, 62 and 58 across.
            Self::LilyPads => 62.0 * (skill.log * 0.8 / 62.0).round(),
            Self::Turtles => 58.0 * (skill.log * 0.85 / 58.0).round(),
            Self::ShortLog => skill.log * 0.72,
        }
    }

    fn haste(self) -> f32 {
        match self {
            Self::Geese => 0.72,
            Self::Barrow => 1.2,
            Self::LongLog => 1.1,
            Self::LilyPads => 0.75,
            _ => 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub kind: Kind,
    /// Units a second, to the right if above 0.
    pub speed: f32,
    /// The length of each thing on it.
    pub long: f32,
    /// After this far everything on the lane comes round again.
    round: f32,
    /// Where the left end of each was at the start, and where it is in its dive, if it does.
    things: Vec<(f32, Option<f32>)>,
}

impl Lane {
    fn new(kind: Kind, way: f32, haste: f32, skill: &Skill, random: &mut Random) -> Self {
        let (speeds, gaps): (Range, Range) = if kind.floats() {
            (skill.current, skill.water)
        } else {
            (skill.traffic, skill.gap)
        };
        let long = kind.long(skill);
        let speed = random.range(speeds.0, speeds.1) * haste * kind.haste() * way;

        // Enough to fill the picture, with one always out of sight to come round.
        let mut things = Vec::new();
        let mut at = 0.0;
        while at < WIDE + long || things.len() < 2 {
            things.push((at, None));
            at += long + random.range(gaps.0, gaps.1);
        }
        if kind == Kind::Turtles && skill.divers {
            // Every other raft dives, so there is always one to wait for.
            let whole: f32 = DIVE.iter().sum();
            for thing in things.iter_mut().step_by(2) {
                thing.1 = Some(random.range(0.0, whole));
            }
        }
        let start = random.range(0.0, at);
        for thing in &mut things {
            thing.0 += start;
        }
        Self {
            kind,
            speed,
            long,
            round: at,
            things,
        }
    }

    /// The left end of everything on the lane, and how far under each is, from 0 to 1.
    pub fn things(&self, time: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.things.iter().map(move |&(start, dive)| {
            let left = (start + self.speed * time).rem_euclid(self.round) - self.long;
            (left, dive.map_or(0.0, |from| depth(from + time)))
        })
    }

    pub fn dives(&self) -> bool {
        self.things.iter().any(|(_, dive)| dive.is_some())
    }

    /// Whether anything is over a place, or within `margin` of it.
    fn covers(&self, x: f32, margin: f32, time: f32) -> bool {
        self.things(time)
            .any(|(left, under)| under < 1.0 && x > left - margin && x < left + self.long + margin)
    }
}

/// How far under a turtle is at a moment of its round. It carries a kitten until it is right
/// under, and again only when it is right up.
fn depth(time: f32) -> f32 {
    let [up, down, under, back] = DIVE;
    let t = time.rem_euclid(up + down + under + back);
    if t < up {
        0.0
    } else if t < up + down {
        (t - up) / down * 0.99
    } else {
        1.0
    }
}

#[derive(Debug, Clone)]
pub struct Farm {
    /// The lanes of rows 1 to 4 and 6 to 9.
    lanes: Vec<Lane>,
    dog: Option<f32>,
}

impl Farm {
    /// Farm `number` of a game, from 1. Later ones are faster.
    pub fn new(number: usize, skill: &Skill, random: &mut Random) -> Self {
        let haste = 0.92 + 0.05 * number as f32;
        let mut way = if random.unit() < 0.5 { 1.0 } else { -1.0 };
        let turn = (random.unit() * 3.0) as usize;
        let tracks = [Kind::Tractor, Kind::Geese, Kind::Barrow];
        let first = tracks[(turn + 1) % 3];
        let road = [tracks[turn % 3], first, tracks[(turn + 2) % 3], first];
        let rivers = [
            [Kind::LongLog, Kind::LilyPads, Kind::ShortLog, Kind::Turtles],
            [Kind::Turtles, Kind::LongLog, Kind::LilyPads, Kind::ShortLog],
            [Kind::LilyPads, Kind::ShortLog, Kind::Turtles, Kind::LongLog],
        ];
        let river = rivers[(random.unit() * 3.0) as usize];
        let lanes = road
            .into_iter()
            .chain(river)
            .map(|kind| {
                way = -way;
                Lane::new(kind, way, haste, skill, random)
            })
            .collect();
        // The dog comes out from the second farm on.
        let dog = skill.dog.filter(|_| number > 1);
        Self { lanes, dog }
    }

    pub fn lane(&self, row: usize) -> Option<&Lane> {
        match row {
            1..MIDDLE => self.lanes.get(row - 1),
            _ if row > MIDDLE && row < HOME => self.lanes.get(row - 2),
            _ => None,
        }
    }

    /// Where the dog is on the middle grass, and which way it faces. It trots to and fro.
    pub fn dog(&self, time: f32) -> Option<(f32, f32)> {
        self.dog.map(|speed| {
            let (low, high) = (DOG, WIDE - DOG);
            let along = (time * speed).rem_euclid(2.0 * (high - low));
            if along < high - low {
                (low + along, 1.0)
            } else {
                (high + (high - low) - along, -1.0)
            }
        })
    }

    pub fn has_dog(&self) -> bool {
        self.dog.is_some()
    }

    pub fn has_divers(&self) -> bool {
        self.lanes.iter().any(Lane::dives)
    }

    /// Whether a kitten would be bumped at a place on a track or on the grass. `margin` makes
    /// the kitten fatter.
    pub fn bumps(&self, row: usize, x: f32, margin: f32, time: f32) -> bool {
        if row == MIDDLE {
            self.dog(time)
                .is_some_and(|(at, _)| (at - x).abs() < DOG + BODY + margin)
        } else if row < MIDDLE {
            self.lane(row)
                .is_some_and(|lane| lane.covers(x, BODY + margin, time))
        } else {
            false
        }
    }

    /// How fast whatever a kitten stands on carries it, or None where there is only water.
    /// `margin` asks for that much more to stand on.
    pub fn carries(&self, row: usize, x: f32, margin: f32, time: f32) -> Option<f32> {
        let lane = self.lane(row).filter(|_| row > MIDDLE)?;
        lane.covers(x, PAWS - margin, time).then_some(lane.speed)
    }

    /// Whether a place in a row will do at a moment, with something to spare.
    pub fn holds(&self, row: usize, x: f32, margin: f32, time: f32) -> bool {
        if row > MIDDLE && row < HOME {
            (margin..=WIDE - margin).contains(&x) && self.carries(row, x, margin, time).is_some()
        } else {
            !self.bumps(row, x, margin, time)
        }
    }
}
