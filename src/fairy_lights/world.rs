//! A whole game: eight villages, each with one tangle.

use macroquad::math::{Vec2, vec2};

use super::advice;
use super::events::Event;
use super::skill::Skill;
use super::tangle::{Bulb, FIELD, Tangle, Wire};
pub use crate::shared::keys::Way;
use crate::shared::random::Random;

pub const VILLAGES: usize = 8;

/// Fuses at the start.
const FUSES: u32 = 3;

/// Seconds that a new tangle, a lit village and a spent fuse are shown.
pub const ARRIVING: f32 = 1.4;
pub const LIT: f32 = 4.0;
pub const SPENT: f32 = 2.4;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// How near the pointer must be to a bulb to pick it up.
pub const PICK: f32 = 34.0;
/// A bulb put down this near to where it came from has not been moved.
const SAME: f32 = 4.0;
/// How fast the keys carry a bulb, in units a second.
const CARRY: f32 = 380.0;

/// Points for a village, before the skill level multiplies them: the least, and what there is
/// for doing it in few moves.
const LEAST: f32 = 50.0;
const NEATNESS: f32 = 400.0;

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Chooses the next bulb this way.
    pub way: Option<Way>,
    /// Held: carries the bulb in the hand. -1 is left or down, 1 is right or up.
    pub across: f32,
    pub upward: f32,
    /// Picks up the chosen bulb, or puts it down.
    pub grab: bool,
    /// Where the mouse is on the field. It may be off it.
    pub pointer: Option<Vec2>,
    /// The mouse's button went down.
    pub press: bool,
    /// The mouse's button is down.
    pub button: bool,
    pub hint: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    Untangling,
    /// The village is alight.
    Lit,
    /// A fuse is spent, and another tangle is on its way.
    Spent,
    Won,
    Lost,
}

/// A bulb in the hand.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Held {
    bulb: usize,
    from: Vec2,
    /// From the mouse to the bulb's middle. None if the keys hold it.
    grip: Option<Vec2>,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    pub fuses: u32,
    /// Which village, from 1.
    pub number: usize,
    pub bulbs: Vec<Bulb>,
    pub wires: Vec<Wire>,
    /// The bulb that the keys would pick up.
    pub chosen: usize,
    /// Bulbs moved at this tangle.
    pub moves: u32,
    /// A bulb and a good place for it, shown until a bulb moves.
    pub hint: Option<(usize, Vec2)>,
    /// Hints given at this village.
    pub hints: u32,
    /// For each wire, whether nothing crosses it.
    lit: Vec<bool>,
    held: Option<Held>,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_village(level, seed, 1)
    }

    /// A game that begins at a later village, for tests and pictures.
    pub fn at_village(level: u8, seed: u64, number: usize) -> Self {
        let number = number.clamp(1, VILLAGES);
        let mut world = Self {
            skill: Skill::new(level),
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            fuses: FUSES,
            number,
            bulbs: Vec::new(),
            wires: Vec::new(),
            chosen: 0,
            moves: 0,
            hint: None,
            hints: 0,
            lit: Vec::new(),
            held: None,
            random: Random::new(seed ^ (number as u64) << 32 ^ u64::from(level) << 40),
            events: Vec::new(),
        };
        world.tangle();
        world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// Whether nothing crosses this wire.
    pub fn is_lit(&self, wire: usize) -> bool {
        self.lit[wire]
    }

    /// The bulb in the hand.
    pub fn held(&self) -> Option<usize> {
        Some(self.held?.bulb)
    }

    /// Bulbs that can be moved.
    fn loose(&self) -> usize {
        self.bulbs.iter().filter(|bulb| !bulb.nailed).count()
    }

    /// Moves allowed at this tangle. None is as many as you like.
    pub fn allowed(&self) -> Option<u32> {
        Some((self.loose() as f32 * self.skill.patience?) as u32)
    }

    pub fn moves_left(&self) -> Option<u32> {
        Some(self.allowed()?.saturating_sub(self.moves))
    }

    /// A move that helps, whether or not it was asked for.
    pub fn advice(&self) -> Option<(usize, Vec2)> {
        advice::next(&self.as_tangle())
    }

    /// The loose bulb under a place on the field, if there is one.
    pub fn under(&self, place: Vec2) -> Option<usize> {
        let near = |&bulb: &usize| self.bulbs[bulb].at.distance(place) < PICK;
        (0..self.bulbs.len()).filter(near).min_by(|&one, &two| {
            let far = |bulb: usize| self.bulbs[bulb].at.distance(place);
            far(one).total_cmp(&far(two))
        })
    }

    /// Puts whatever is in the hand back where it came from, when the game is paused.
    pub fn let_go(&mut self) {
        if let Some(held) = self.held.take() {
            self.bulbs[held.bulb].at = held.from;
            self.events.push(Event::PutBack { bulb: held.bulb });
            self.light();
        }
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Untangling),
            Phase::Untangling => self.work(input, dt),
            Phase::Lit if self.phase_time > LIT => {
                if self.number == VILLAGES {
                    self.enter(Phase::Won);
                    self.events.push(Event::Won);
                } else {
                    self.number += 1;
                    self.hints = 0;
                    self.tangle();
                }
            }
            Phase::Spent if self.phase_time > SPENT => {
                if self.fuses == 0 {
                    self.enter(Phase::Lost);
                    self.events.push(Event::Lost);
                } else {
                    self.tangle();
                }
            }
            _ => {}
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    fn as_tangle(&self) -> Tangle {
        Tangle {
            bulbs: self.bulbs.clone(),
            wires: self.wires.clone(),
        }
    }

    /// Brings a tangle for this village.
    fn tangle(&mut self) {
        let (first, last) = self.skill.bulbs;
        let share = (self.number - 1) as f32 / (VILLAGES - 1) as f32;
        let count = first + ((last - first) as f32 * share).round() as usize;
        let tangle = Tangle::new(&self.skill, count, &mut self.random);
        self.bulbs = tangle.bulbs;
        self.wires = tangle.wires;
        self.chosen = self.bulbs.iter().position(|b| !b.nailed).unwrap_or(0);
        self.moves = 0;
        self.hint = None;
        self.held = None;
        self.lit = vec![false; self.wires.len()];
        self.light();
        self.enter(Phase::Arriving);
        self.events.push(Event::VillageStarted);
    }

    /// Works out which wires are lit.
    fn light(&mut self) {
        let mut lit = vec![true; self.wires.len()];
        for (one, two) in self.as_tangle().crossings() {
            lit[one] = false;
            lit[two] = false;
        }
        let count = |lit: &[bool]| lit.iter().filter(|&&on| on).count();
        let (now, before) = (count(&lit), count(&self.lit));
        self.lit = lit;
        if now != before {
            self.events.push(Event::Wires { lit: now, before });
        }
    }

    fn work(&mut self, input: &Input, dt: f32) {
        if input.press
            && let Some(pointer) = input.pointer
        {
            self.put_down();
            if self.phase == Phase::Untangling
                && let Some(bulb) = self.under(pointer)
            {
                self.pick_up(bulb, Some(self.bulbs[bulb].at - pointer));
            }
            return;
        }

        match self.held {
            Some(held) => self.carry(held, input, dt),
            None if input.grab => self.pick_up(self.chosen, None),
            None if input.hint => self.give_hint(),
            None => {
                if let Some(way) = input.way {
                    self.choose(way);
                }
            }
        }
    }

    fn pick_up(&mut self, bulb: usize, grip: Option<Vec2>) {
        if self.bulbs[bulb].nailed {
            self.events.push(Event::Nailed { bulb });
            return;
        }
        self.chosen = bulb;
        self.held = Some(Held {
            bulb,
            from: self.bulbs[bulb].at,
            grip,
        });
        self.events.push(Event::PickedUp { bulb });
    }

    fn carry(&mut self, held: Held, input: &Input, dt: f32) {
        let now = self.bulbs[held.bulb].at;
        let to = match held.grip {
            Some(grip) => input.pointer.map_or(now, |pointer| pointer + grip),
            None => now + vec2(input.across, -input.upward).normalize_or_zero() * CARRY * dt,
        };
        let to = to.clamp(Vec2::ZERO, FIELD);
        if to != now {
            self.bulbs[held.bulb].at = to;
            self.light();
        }

        let dropped = match held.grip {
            Some(_) => !input.button,
            None => input.grab,
        };
        if dropped {
            self.put_down();
        }
    }

    fn put_down(&mut self) {
        let Some(Held { bulb, from, .. }) = self.held else {
            return;
        };
        let place = self.as_tangle().nearest_free(bulb, self.bulbs[bulb].at);
        if place.distance(from) < SAME {
            self.let_go();
            return;
        }
        self.held = None;
        self.bulbs[bulb].at = place;
        self.light();
        self.moves += 1;
        self.hint = None;
        self.events.push(Event::PutDown { bulb });

        if self.lit.iter().all(|&on| on) {
            self.finish();
        } else if self.moves_left() == Some(0) {
            self.fuses -= 1;
            self.enter(Phase::Spent);
            self.events.push(Event::FuseSpent);
        }
    }

    /// Chooses the nearest loose bulb this way. One that is more to the side counts as further.
    /// If there is none, it goes round to the far side.
    fn choose(&mut self, way: Way) {
        let ahead = match way {
            Way::Up => vec2(0.0, -1.0),
            Way::Down => vec2(0.0, 1.0),
            Way::Left => vec2(-1.0, 0.0),
            Way::Right => vec2(1.0, 0.0),
        };
        let here = self.bulbs[self.chosen].at;
        let others = (0..self.bulbs.len())
            .filter(|&bulb| bulb != self.chosen && !self.bulbs[bulb].nailed)
            .map(|bulb| {
                let off = self.bulbs[bulb].at - here;
                (bulb, off.dot(ahead), off.perp_dot(ahead).abs())
            });
        let (onward, behind): (Vec<_>, Vec<_>) = others.partition(|&(_, along, _)| along > 0.0);
        let nearest = onward
            .into_iter()
            .min_by(|one, two| (one.1 + 2.0 * one.2).total_cmp(&(two.1 + 2.0 * two.2)));
        let farthest = behind
            .into_iter()
            .min_by(|one, two| one.1.total_cmp(&two.1));
        if let Some((bulb, ..)) = nearest.or(farthest) {
            self.chosen = bulb;
            self.events.push(Event::Chose { bulb });
        }
    }

    /// Asking again before a bulb has moved gives the same hint, and costs no more.
    fn give_hint(&mut self) {
        if self.hint.is_some() {
            return;
        }
        let Some((bulb, to)) = self.advice() else {
            return;
        };
        self.hint = Some((bulb, to));
        self.hints += 1;
        // So that Space picks up the bulb that the hint is about.
        self.chosen = bulb;
        self.events.push(Event::Hinted { bulb, to });
    }

    fn finish(&mut self) {
        let loose = self.loose() as f32;
        let neat = NEATNESS * loose / (loose + self.moves as f32);
        let spent = (self.hints * self.skill.hint_cost) as f32;
        let points = (LEAST + (neat - spent).max(0.0)) as u32 * self.skill.points();
        self.score += points;
        self.enter(Phase::Lit);
        self.events.push(Event::Lit { points });
    }
}
