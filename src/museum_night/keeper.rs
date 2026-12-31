//! The player, on their feet, on a ladder or in the air.

use macroquad::math::{Vec2, vec2};

use super::events::Event;
use super::halls::{Floor, Ladder, Layout, WIDTH};
use super::lift::{LIFT, Lift};
use super::world::Input;

/// Half of the player's width, and their height, for bumping into things.
pub const KEEPER: Vec2 = vec2(9.0, 46.0);

const WALK: f32 = 175.0;
const CLIMB: f32 = 130.0;
const PULL: f32 = 1500.0;
/// Enough to rise 100 units.
const SPRING: f32 = 548.0;
const FASTEST_FALL: f32 = 760.0;
const GRIP: f32 = 1700.0;
const AIR_GRIP: f32 = 1200.0;

/// Seconds after leaving an edge, and before landing, in which a jump still counts.
const LATE: f32 = 0.1;
const EARLY: f32 = 0.13;

/// How far over the edge of a floor one can stand, and how far up or down one steps.
const OVERHANG: f32 = 8.0;
const STEP_UP: f32 = 8.0;
/// How far from the middle of a ladder one can take hold of it.
const REACH: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Footing {
    Floor,
    Ladder,
    Air,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keeper {
    /// The middle of the feet.
    pub at: Vec2,
    pub velocity: Vec2,
    /// -1 for left, or 1 for right.
    pub facing: f32,
    pub footing: Footing,
    /// Seconds for which nothing can bump them.
    pub safe: f32,
    /// The height that a fall is measured from.
    stood: f32,
    late: f32,
    early: f32,
    pressed: bool,
}

/// Whether the feet at `x` are over something from `left` to `right`.
fn over(x: f32, left: f32, right: f32) -> bool {
    x > left - OVERHANG && x < right + OVERHANG
}

fn toward(from: f32, to: f32, most: f32) -> f32 {
    from + (to - from).clamp(-most, most)
}

impl Keeper {
    /// In the air, or just on whatever is there.
    pub fn new(at: Vec2) -> Self {
        Self {
            at,
            velocity: Vec2::ZERO,
            facing: 1.0,
            footing: Footing::Air,
            safe: 0.0,
            stood: at.y,
            late: 0.0,
            early: 0.0,
            pressed: false,
        }
    }

    pub fn is_standing(&self) -> bool {
        self.footing == Footing::Floor
    }

    pub fn is_climbing(&self) -> bool {
        self.footing == Footing::Ladder
    }

    /// The height of the last thing the feet were on.
    pub fn stood(&self) -> f32 {
        self.stood
    }

    /// Moves for a step, after the lifts have. Returns how far they fell, if they landed.
    pub(super) fn go(
        &mut self,
        input: &Input,
        layout: &Layout,
        lifts: &[Lift],
        dt: f32,
        events: &mut Vec<Event>,
    ) -> Option<f32> {
        self.safe = (self.safe - dt).max(0.0);
        self.early = (self.early - dt).max(0.0);
        self.late = (self.late - dt).max(0.0);
        if input.jump && !self.pressed {
            self.early = EARLY;
        }
        self.pressed = input.jump;
        if input.across != 0.0 {
            self.facing = input.across.signum();
        }

        if self.footing != Footing::Ladder && self.takes_hold(input.climb, &layout.ladders) {
            self.footing = Footing::Ladder;
            self.velocity = Vec2::ZERO;
        }
        let landed = match self.footing {
            Footing::Ladder => {
                self.climb(input, layout, dt);
                None
            }
            Footing::Floor => {
                self.walk(input, layout, lifts, dt);
                None
            }
            Footing::Air => self.fall(input, layout, lifts, dt),
        };
        let can = self.footing != Footing::Air || self.late > 0.0;
        if self.early > 0.0 && can {
            self.velocity.y = -SPRING;
            self.footing = Footing::Air;
            (self.early, self.late) = (0.0, 0.0);
            events.push(Event::Jumped { at: self.at });
        }
        landed
    }

    fn ladder<'a>(&self, ladders: &'a [Ladder]) -> Option<&'a Ladder> {
        ladders.iter().find(|ladder| {
            (self.at.x - ladder.x).abs() < REACH
                && (ladder.top - 1.0..=ladder.bottom + 1.0).contains(&self.at.y)
        })
    }

    fn takes_hold(&self, climb: f32, ladders: &[Ladder]) -> bool {
        // One end of a ladder may be another's beginning.
        ladders.iter().any(|ladder| {
            let y = self.at.y;
            (self.at.x - ladder.x).abs() < REACH
                && self.velocity.y >= 0.0
                && if climb > 0.0 {
                    y > ladder.top + 1.0 && y <= ladder.bottom + 1.0
                } else {
                    climb < 0.0 && y >= ladder.top - 1.0 && y < ladder.bottom - 1.0
                }
        })
    }

    fn climb(&mut self, input: &Input, layout: &Layout, dt: f32) {
        let Some(ladder) = self.ladder(&layout.ladders) else {
            self.footing = Footing::Air;
            return;
        };
        self.at.x = toward(self.at.x, ladder.x, WALK * dt);
        self.velocity = vec2(0.0, -input.climb * CLIMB);
        self.at.y = (self.at.y + self.velocity.y * dt).clamp(ladder.top, ladder.bottom);
        let at_end = (self.at.y == ladder.top && input.climb >= 0.0)
            || (self.at.y == ladder.bottom && input.climb <= 0.0);
        if at_end {
            self.footing = Footing::Floor;
            self.velocity = Vec2::ZERO;
        } else if input.climb == 0.0 && input.across != 0.0 {
            // Off at a floor on the way.
            let near = layout.floors.iter().find(|floor| {
                over(self.at.x, floor.left, floor.right) && (floor.y - self.at.y).abs() < 14.0
            });
            if let Some(floor) = near {
                self.at.y = floor.y;
                self.footing = Footing::Floor;
            }
        }
        self.stood = self.at.y;
    }

    fn slide(&mut self, across: f32, grip: f32, dt: f32) {
        self.velocity.x = toward(self.velocity.x, across * WALK, grip * dt);
        let x = self.at.x + self.velocity.x * dt;
        self.at.x = x.clamp(KEEPER.x, WIDTH - KEEPER.x);
        if self.at.x != x {
            self.velocity.x = 0.0;
        }
    }

    fn walk(&mut self, input: &Input, layout: &Layout, lifts: &[Lift], dt: f32) {
        // A lift carries whoever is on it.
        let level = |lift: &Lift, y: f32| (lift.was - y).abs() < 1.0 || (lift.at.y - y).abs() < 1.0;
        let carrying = lifts.iter().find(|lift| {
            over(self.at.x, lift.at.x - LIFT, lift.at.x + LIFT) && level(lift, self.at.y)
        });
        if let Some(lift) = carrying {
            self.at.y = lift.at.y;
        }
        self.slide(input.across, GRIP, dt);

        let (x, y) = (self.at.x, self.at.y);
        let near = |to: f32| (to - y).abs() <= STEP_UP;
        let boards = lifts
            .iter()
            .filter(|lift| over(x, lift.at.x - LIFT, lift.at.x + LIFT))
            .map(|lift| lift.at.y);
        let floors = layout
            .floors
            .iter()
            .filter(|floor| over(x, floor.left, floor.right))
            .map(|floor| floor.y);
        let under = boards
            .chain(floors)
            .filter(|&to| near(to))
            .min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()));
        match under {
            Some(to) => {
                self.at.y = to;
                self.velocity.y = 0.0;
            }
            None => {
                self.footing = Footing::Air;
                self.velocity.y = 0.0;
                self.late = LATE;
            }
        }
        self.stood = self.at.y;
    }

    fn fall(&mut self, input: &Input, layout: &Layout, lifts: &[Lift], dt: f32) -> Option<f32> {
        self.slide(input.across, AIR_GRIP, dt);
        self.velocity.y = (self.velocity.y + PULL * dt).min(FASTEST_FALL);
        let before = self.at.y;
        self.at.y += self.velocity.y * dt;
        if self.velocity.y < 0.0 {
            return None;
        }
        let x = self.at.x;
        let passed = |was: f32, now: f32| before <= was + 0.5 && self.at.y >= now;
        let floors = layout
            .floors
            .iter()
            .filter(|floor: &&Floor| over(x, floor.left, floor.right) && passed(floor.y, floor.y))
            .map(|floor| floor.y);
        let boards = lifts
            .iter()
            .filter(|lift| over(x, lift.at.x - LIFT, lift.at.x + LIFT))
            .filter(|lift| passed(lift.was, lift.at.y))
            .map(|lift| lift.at.y);
        let under = floors.chain(boards).min_by(f32::total_cmp)?;
        self.at.y = under;
        self.velocity.y = 0.0;
        self.footing = Footing::Floor;
        let drop = under - self.stood;
        self.stood = under;
        Some(drop)
    }
}
