//! One march: six rivers, a bridge of ten stones over each, and barbarians behind.

use super::events::Event;
use super::numerals::Numeral;
use super::skill::Skill;
use super::sums::Sum;
use crate::shared::random::Random;

pub const BRIDGES: usize = 6;
pub const STONES: usize = 10;
/// Numerals to read after each bridge.
pub const NUMERALS: usize = 3;

/// From Rome to the edge of the empire.
pub const RIVERS: [&str; BRIDGES] = ["TIBER", "PO", "RHONE", "RHINE", "THAMES", "TYNE"];

/// Seconds a new river takes to come into view, the legion to cross, and a raid to pass.
pub const ARRIVING: f32 = 2.8;
pub const CROSSING: f32 = 5.5;
pub const RAID: f32 = 4.0;
/// How long a right answer is shown to someone who missed it, and the least it is shown.
const SHOWING: f32 = 3.2;
const GLANCE: f32 = 0.8;
const READ: f32 = 1.2;
const ENDING: f32 = 2.4;

/// Sums between a missed one and its return.
const LATER: usize = 2;
const LONGEST: usize = 4;
/// Longest run that still raises the points.
const LONGEST_RUN: u32 = 5;

/// What the player does in a step.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    pub digit: Option<u8>,
    /// Rubs out the last digit.
    pub rub: bool,
    /// Sends the answer, or moves on from one that is being shown.
    pub enter: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A new river comes into view.
    Arriving,
    Asking,
    /// The right answer to a sum that was missed.
    Showing,
    /// The barbarians are here, and take the lunch.
    Raid,
    /// The bridge is built and the legion marches over it.
    Crossing,
    /// A numeral to read.
    Bonus,
    /// What the numeral was.
    Reading,
    Won,
    Lost,
}

/// A sum to be asked again, and how many others come first.
#[derive(Debug, Clone)]
struct Again {
    sum: Sum,
    after: usize,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    pub phase_time: f32,
    pub time: f32,
    /// From 1 to 6.
    pub bridge: usize,
    pub stones: usize,
    pub spares: u32,
    pub score: u32,
    /// Right answers since the last wrong one.
    pub run: u32,
    pub best_run: u32,
    pub right: u32,
    /// What was last sent, right or wrong.
    pub sent: String,
    /// Seconds since a key last did something.
    pub since_key: f32,

    /// Points from the stones of this bridge, lost if it has to be built again.
    laid: u32,
    /// Steps the barbarians are away.
    gap: f32,
    typed: String,
    sum: Sum,
    again: Vec<Again>,
    /// Sums already asked at this bridge.
    asked: Vec<String>,
    numeral: Option<Numeral>,
    read: usize,
    numerals: Vec<u32>,
    was_last: bool,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_bridge(level, seed, 1)
    }

    /// Starts at a bridge from 1 to 6, for tests and captures.
    pub fn at_bridge(level: u8, seed: u64, bridge: usize) -> Self {
        let skill = Skill::new(level);
        let mut random = Random::new(seed.wrapping_mul(31).wrapping_add(bridge as u64));
        let sum = Sum::draw(skill.level, &mut random);
        Self {
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            bridge: bridge.clamp(1, BRIDGES),
            stones: 0,
            spares: skill.spares,
            score: 0,
            run: 0,
            best_run: 0,
            right: 0,
            sent: String::new(),
            since_key: 0.0,
            laid: 0,
            gap: skill.steps,
            typed: String::new(),
            asked: vec![sum.text.clone()],
            sum,
            again: Vec::new(),
            numeral: None,
            read: 0,
            numerals: Vec::new(),
            was_last: false,
            random,
            events: vec![Event::BridgeStarted],
            skill,
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Steps the barbarians still have to come. Each wrong answer is one.
    pub fn gap(&self) -> f32 {
        self.gap
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

    pub fn sum(&self) -> &Sum {
        &self.sum
    }

    /// The numeral being read, in the bonus.
    pub fn numeral(&self) -> Option<&Numeral> {
        self.numeral.as_ref()
    }

    /// Numerals of this bonus already answered.
    pub fn numerals_read(&self) -> usize {
        self.read
    }

    /// Whether the raid now on has ended the game.
    pub fn is_last(&self) -> bool {
        self.was_last
    }

    /// Whether the last answer sent was right.
    pub fn was_right(&self) -> bool {
        let answer = match &self.numeral {
            Some(numeral) => numeral.value,
            None => self.sum.answer,
        };
        self.sent.parse() == Ok(answer)
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
        self.since_key = 0.0;
        self.typed.clear();
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        self.since_key += dt;
        let hurry = input.enter && self.phase_time > GLANCE;

        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Asking),
            Phase::Asking => {
                self.edit(input);
                if input.enter && !self.typed.is_empty() {
                    self.answer();
                } else if let Some(march) = self.skill.march {
                    self.gap -= self.skill.steps / march * dt;
                    if self.gap <= 0.0 {
                        self.raid();
                    }
                }
            }
            Phase::Showing if hurry || self.phase_time > SHOWING => {
                if self.gap <= 0.0 {
                    self.raid();
                } else {
                    self.next_sum();
                    self.enter(Phase::Asking);
                }
            }
            Phase::Raid if self.phase_time > RAID => {
                if self.was_last {
                    self.events.push(Event::Lost);
                    self.enter(Phase::Lost);
                } else {
                    self.start_bridge();
                    self.enter(Phase::Asking);
                }
            }
            Phase::Crossing if self.phase_time > CROSSING => {
                self.read = 0;
                self.next_numeral();
                self.events.push(Event::BonusStarted);
            }
            Phase::Bonus => {
                self.edit(input);
                if input.enter && !self.typed.is_empty() {
                    self.read_numeral();
                }
            }
            Phase::Reading => {
                let long = if self.was_right() { READ } else { SHOWING };
                if hurry || self.phase_time > long {
                    self.after_reading();
                }
            }
            _ => {}
        }
    }

    fn edit(&mut self, input: &Input) {
        if let Some(digit) = input.digit.filter(|digit| *digit < 10)
            && self.typed.len() < LONGEST
        {
            self.typed.push(char::from(b'0' + digit));
            self.since_key = 0.0;
            self.events.push(Event::Typed);
        }
        if input.rub && self.typed.pop().is_some() {
            self.since_key = 0.0;
            self.events.push(Event::Rubbed);
        }
    }

    fn answer(&mut self) {
        self.sent = std::mem::take(&mut self.typed);
        if !self.was_right() {
            self.run = 0;
            self.gap = (self.gap - 1.0).max(0.0);
            self.again.push(Again {
                sum: self.sum.clone(),
                after: LATER,
            });
            self.events.push(Event::Missed);
            self.enter(Phase::Showing);
            return;
        }

        self.right += 1;
        self.run += 1;
        self.best_run = self.best_run.max(self.run);
        let points = self.skill.points() * self.run.min(LONGEST_RUN);
        self.score += points;
        self.laid += points;
        self.events.push(Event::StoneLaid {
            stone: self.stones,
            run: self.run,
            points,
        });
        self.stones += 1;
        if self.stones == STONES {
            // The further off the barbarians, the better.
            let points = self.skill.points() * (10 + (self.gap * 4.0) as u32);
            self.score += points;
            self.events.push(Event::BridgeBuilt { points });
            self.enter(Phase::Crossing);
        } else {
            self.next_sum();
            self.enter(Phase::Asking);
        }
    }

    /// A missed sum if one is due, and otherwise a new one.
    fn next_sum(&mut self) {
        // The last stones are kept for whatever still has to come back.
        let pressing = self.stones + self.again.len() >= STONES;
        if let Some(due) = self
            .again
            .iter()
            .position(|again| pressing || again.after == 0)
        {
            self.sum = self.again.remove(due).sum;
            return;
        }
        for again in &mut self.again {
            again.after -= 1;
        }

        /// Far more than it takes to find one that has not been asked.
        const TRIES: u32 = 500;
        for _ in 0..TRIES {
            self.sum = Sum::draw(self.skill.level, &mut self.random);
            if !self.asked.contains(&self.sum.text) {
                break;
            }
        }
        self.asked.push(self.sum.text.clone());
    }

    fn raid(&mut self) {
        self.was_last = self.spares == 0;
        // Its stones pay only once, however often the bridge is begun. The last raid ends the
        // game, so nothing is built twice.
        if !self.was_last {
            self.score -= self.laid;
        }
        self.spares = self.spares.saturating_sub(1);
        self.run = 0;
        self.events.push(Event::Raided);
        self.enter(Phase::Raid);
    }

    /// Clears the river, for a new bridge or another try at this one.
    fn start_bridge(&mut self) {
        self.stones = 0;
        self.laid = 0;
        self.gap = self.skill.steps;
        self.again.clear();
        self.asked.clear();
        self.numeral = None;
        self.next_sum();
        self.events.push(Event::BridgeStarted);
    }

    fn next_numeral(&mut self) {
        loop {
            let numeral = Numeral::draw(self.skill.numerals, &mut self.random);
            // Even skill 1 has more numerals than one game's last few.
            let recent = self.numerals.iter().rev().take(5);
            if !recent.into_iter().any(|&value| value == numeral.value) {
                self.numerals.push(numeral.value);
                self.numeral = Some(numeral);
                break;
            }
        }
        self.enter(Phase::Bonus);
    }

    fn read_numeral(&mut self) {
        self.sent = std::mem::take(&mut self.typed);
        self.read += 1;
        if self.was_right() {
            let points = self.skill.points() * 4;
            self.score += points;
            self.events.push(Event::NumeralRead { points });
        } else {
            self.events.push(Event::NumeralMissed);
        }
        self.enter(Phase::Reading);
    }

    fn after_reading(&mut self) {
        if self.read < NUMERALS {
            self.next_numeral();
        } else if self.bridge < BRIDGES {
            self.bridge += 1;
            self.start_bridge();
            self.enter(Phase::Arriving);
        } else {
            self.numeral = None;
            self.score += self.skill.points() * 20 * self.spares;
            self.events.push(Event::Won);
            self.enter(Phase::Won);
        }
    }
}
