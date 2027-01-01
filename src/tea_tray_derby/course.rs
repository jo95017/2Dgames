//! A mountain: where the course goes, and everything on it.
//!
//! A clear line is drawn down the course first, and whatever is put in the way keeps off it.
//! So there is always a way through, wherever the geese have walked to.

use super::skill::Skill;
use super::sled::{FLIGHT, TRAY};
use crate::shared::random::Random;

/// The mountain, from side to side.
pub const WIDTH: f32 = 1280.0;
/// Deep snow on each side of the course, up to the trees.
pub const BANK: f32 = 90.0;
/// From the middle of a ramp to its edge.
pub const RAMP: f32 = 56.0;

/// Seconds that a run lasts at a tray's own speed, in the first run and the last.
const SECONDS: (f32, f32) = (34.0, 46.0);
/// A straight start, and a straight end, with nothing in the way.
const START: f32 = 420.0;
const END: f32 = 300.0;

/// How steeply the course bends, and how much more steeply the line does within it.
const BEND: f32 = 0.44;
const WEAVE: f32 = 0.26;
/// How far the first great bend goes: further than the widest course is wide, so that nobody
/// gets down by going straight on.
const FIRST: f32 = 290.0;

/// How near the line is ever taken to the edge of the course.
const VERGE: f32 = 70.0;
const ICE: f32 = 340.0;
const ON_SNOW: f32 = 7.0;
const ON_ICE: f32 = 1.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Tree,
    Rock,
    Goose,
}

impl Kind {
    pub fn radius(self) -> f32 {
        match self {
            Kind::Tree => 26.0,
            Kind::Rock => 23.0,
            Kind::Goose => 19.0,
        }
    }
}

/// Something in the way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thing {
    pub kind: Kind,
    /// The middle of its walk, or where it stands.
    pub x: f32,
    pub along: f32,
    /// How far it walks each way. Only geese do.
    pub walk: f32,
    /// How far through its walk it begins, in turns.
    pub phase: f32,
}

impl Thing {
    /// Seconds for a goose to go there and back.
    const ROUND: f32 = 5.0;

    /// Where it is, `time` seconds into the run.
    pub fn at(&self, time: f32) -> f32 {
        self.x + self.walk * self.turns(time).sin()
    }

    /// Which way it walks: 1 is right, and -1 left.
    pub fn facing(&self, time: f32) -> f32 {
        self.turns(time).cos().signum()
    }

    fn turns(&self, time: f32) -> f32 {
        (time / Self::ROUND + self.phase) * std::f32::consts::TAU
    }

    /// The furthest left and right that its middle ever gets.
    pub fn reach(&self) -> (f32, f32) {
        (self.x - self.walk, self.x + self.walk)
    }
}

/// Two flags to go between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    pub along: f32,
    pub x: f32,
    /// From the middle to each flag.
    pub half: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ramp {
    pub along: f32,
    pub x: f32,
}

/// A stretch of ice, from one side of the course to the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ice {
    pub from: f32,
    pub to: f32,
}

/// A smooth curve through a few places.
#[derive(Debug, Clone, PartialEq)]
struct Curve(Vec<(f32, f32)>);

impl Curve {
    fn at(&self, along: f32) -> f32 {
        let after = self.0.partition_point(|&(place, _)| place <= along);
        match (after.checked_sub(1).map(|k| self.0[k]), self.0.get(after)) {
            (Some((from, a)), Some(&(to, b))) => {
                let share = (along - from) / (to - from);
                a + (b - a) * (1.0 - (share * std::f32::consts::PI).cos()) / 2.0
            }
            (Some((_, last)), None) => last,
            (None, Some(&(_, first))) => first,
            (None, None) => 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub length: f32,
    half: f32,
    middle: Curve,
    /// From the middle to the clear line.
    weave: Curve,
    pub things: Vec<Thing>,
    pub gates: Vec<Gate>,
    pub ramps: Vec<Ramp>,
    pub ice: Vec<Ice>,
}

impl Course {
    /// `share` is how far through the game this run comes, from 0 to 1.
    pub fn new(skill: &Skill, share: f32, random: &mut Random) -> Self {
        let length = skill.speed * (SECONDS.0 + (SECONDS.1 - SECONDS.0) * share);
        let mut course = Self {
            length,
            half: skill.half,
            middle: middle(length, skill.half, random),
            weave: weave(length, skill.half - VERGE, random),
            things: Vec::new(),
            gates: Vec::new(),
            ramps: Vec::new(),
            ice: Vec::new(),
        };
        course.lay_ice(skill, random);
        course.furnish(skill, random);
        course
    }

    /// The middle of the course.
    pub fn middle(&self, along: f32) -> f32 {
        self.middle.at(along)
    }

    /// The left and right edges of the course. Deep snow is beyond them.
    pub fn edges(&self, along: f32) -> (f32, f32) {
        let middle = self.middle(along);
        (middle - self.half, middle + self.half)
    }

    /// A way down that touches nothing.
    pub fn line(&self, along: f32) -> f32 {
        self.middle(along) + self.weave.at(along)
    }

    pub fn is_icy(&self, along: f32) -> bool {
        let under = |ice: &Ice| (ice.from..ice.to).contains(&along);
        self.ice.iter().any(under)
    }

    /// How quickly a tray here answers the keys: how many times its turning speed it can
    /// gain in a second.
    pub fn grip(&self, along: f32) -> f32 {
        if self.is_icy(along) { ON_ICE } else { ON_SNOW }
    }

    fn lay_ice(&mut self, skill: &Skill, random: &mut Random) {
        let room = self.length - START - END;
        for k in 0..skill.ice {
            let share = (k as f32 + random.range(0.2, 0.6)) / skill.ice as f32;
            let from = START + room * share;
            self.ice.push(Ice {
                from,
                to: from + ICE,
            });
        }
    }

    /// Puts things in the way, one row after another. Every fifth row is flags instead, and
    /// every eleventh a ramp.
    fn furnish(&mut self, skill: &Skill, random: &mut Random) {
        let rows = ((self.length - START - END) / skill.spacing) as usize;
        // Whoever comes off a ramp flies at least this far.
        let hop = skill.speed * FLIGHT;
        let mut clear_until = 0.0;
        for row in 0..rows {
            let along = START + row as f32 * skill.spacing + random.spread(skill.spacing * 0.15);
            if row % 11 == 6 {
                self.ramps.push(Ramp {
                    along,
                    x: self.line(along),
                });
                clear_until = along + hop + 120.0;
            } else if row % 5 == 2 {
                let half = 46.0 + skill.room;
                let edge = self.half - half - 10.0;
                let aside = random.spread(60.0);
                let offset = (self.weave.at(along) + aside).clamp(-edge, edge);
                self.gates.push(Gate {
                    along,
                    x: self.middle(along) + offset,
                    half,
                });
            } else if along > clear_until && !self.is_icy(along) {
                // One on each side of the line, where there is room.
                for side in [-1.0, 1.0] {
                    self.things.extend(self.thing(skill, along, side, random));
                }
            }
        }
    }

    /// Something at one side of the line. None if it would be off the course.
    fn thing(&self, skill: &Skill, along: f32, side: f32, random: &mut Random) -> Option<Thing> {
        let chance = random.unit();
        let kind = match chance {
            _ if chance < 0.42 => Kind::Tree,
            _ if chance < 0.74 => Kind::Rock,
            _ => Kind::Goose,
        };
        let along = along + random.spread(skill.spacing * 0.2);
        let (left, right) = self.edges(along);
        // The line bends while a tray goes by, so the nearest it gets is what counts.
        let touching = kind.radius() + TRAY + skill.room;
        let nearest = (-10..=10)
            .map(|k| self.line(along + touching * k as f32 / 10.0) * side)
            .fold(f32::MIN, f32::max)
            * side;
        let inner = nearest + side * touching;
        let outer = if side < 0.0 { left } else { right };
        let room = (outer - inner) * side;
        if room < 0.0 {
            return None;
        }
        let walk = if kind == Kind::Goose {
            (room / 2.0).min(90.0)
        } else {
            0.0
        };
        // Nearer to the line more often than not, where it must be dodged.
        let share = random.unit() * random.unit();
        Some(Thing {
            kind,
            x: inner + side * (walk + (room - 2.0 * walk) * share),
            along,
            walk,
            phase: random.unit(),
        })
    }
}

/// Great bends from one side of the mountain to the other.
fn middle(length: f32, half: f32, random: &mut Random) -> Curve {
    let centre = WIDTH / 2.0;
    let most = centre - half - BANK;
    let mut side = if random.unit() < 0.5 { -1.0 } else { 1.0 };
    let (mut along, mut x) = (START * 0.4, centre);
    let mut places = vec![(along, x)];
    while along < length - END {
        let out = if places.len() == 1 {
            FIRST.min(most)
        } else {
            random.range(0.35, 1.0) * most
        };
        let next = centre + side * out;
        // A curve is steepest in its middle, by half of pi.
        along += ((next - x).abs() * std::f32::consts::FRAC_PI_2 / BEND).max(700.0);
        x = next;
        side = -side;
        places.push((along, x));
    }
    Curve(places)
}

/// The line's own way from side to side within the course.
fn weave(length: f32, most: f32, random: &mut Random) -> Curve {
    let (mut along, mut x) = (START, 0.0);
    let mut places = vec![(along, x)];
    while along < length - END {
        let next = random.spread(most);
        along += f32::abs(next - x) * std::f32::consts::FRAC_PI_2 / WEAVE + 160.0;
        x = next;
        places.push((along, x));
    }
    Curve(places)
}
