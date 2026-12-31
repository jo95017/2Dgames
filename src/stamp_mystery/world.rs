//! A whole game: eight letters, of which every third is swapped.

use super::album::Album;
use super::events::Event;
use super::facts::{self, Clue};
use super::page::{self, pick};
use super::skill::Skill;
use crate::shared::random::Random;

pub const LETTERS: usize = 8;

/// Ink pads at the start.
const PADS: u32 = 3;

/// Seconds that a new letter is shown before it can be answered.
const ARRIVING: f32 = 1.4;
/// Seconds before a page that waits for the player will go on.
const SETTLING: f32 = 0.6;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// Points by how many clues had to be shown, before the skill level multiplies them. A letter
/// begins with one clue, and a swapped one, which names the country, with none.
const EARNED: [u32; 7] = [100, 100, 80, 60, 45, 30, 20];
const FOUND: [u32; 4] = [100, 70, 45, 25];

/// The help there is in finding a country on the map.
const DIRECTIONS: [Clue; 3] = [Clue::Continent, Clue::Shape, Clue::Neighbours];

/// How often a country whose stamp is missing is chosen first, once there is an album.
const MISSING: f32 = 0.75;

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Input {
    /// Says that it is this country. In a swapped letter, points at it on the map.
    pub answer: Option<usize>,
    /// Asks for the next clue.
    pub more: bool,
    /// Goes on from a page that waits.
    pub next: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    /// The player reads the clues and answers.
    Reading,
    /// The country's own page, until "next".
    Solved,
    /// The last ink pad is spent. The game says which country it was, until "next".
    Missed,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    /// Ink pads left.
    pub pads: u32,
    /// Which letter, from 1.
    pub number: usize,
    /// The country to be found.
    pub secret: usize,
    /// The countries to choose from. Empty in a swapped letter, where any can be pointed at.
    pub page: Vec<usize>,
    /// All the clues of this letter, in their order. The first `shown` of them can be seen.
    pub clues: Vec<Clue>,
    pub shown: usize,
    /// Wrong answers to this letter.
    pub tried: Vec<usize>,
    pub album: Album,
    /// The countries of the letters so far, this one too.
    pub letters: Vec<usize>,

    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_letter(level, seed, 1)
    }

    /// A game that begins at a later letter, for tests and pictures.
    pub fn at_letter(level: u8, seed: u64, number: usize) -> Self {
        Self::with_album(level, seed, number, Album::default())
    }

    /// A game that adds to an album. Countries that are missing from it come more often.
    pub fn with_album(level: u8, seed: u64, number: usize, album: Album) -> Self {
        let number = number.clamp(1, LETTERS);
        let mut world = Self {
            skill: Skill::new(level),
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            pads: PADS,
            number,
            secret: 0,
            page: Vec::new(),
            clues: Vec::new(),
            shown: 0,
            tried: Vec::new(),
            album,
            letters: Vec::new(),
            random: Random::new(seed ^ (number as u64) << 32 ^ u64::from(level) << 40),
            events: Vec::new(),
        };
        world.open();
        world
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// Whether this letter names its country, to be found on the map.
    pub fn is_swapped(&self) -> bool {
        self.number.is_multiple_of(3)
    }

    /// The clues that can be seen.
    pub fn seen(&self) -> &[Clue] {
        &self.clues[..self.shown]
    }

    /// What a right answer would earn now.
    pub fn worth(&self) -> u32 {
        let table: &[u32] = if self.is_swapped() { &FOUND } else { &EARNED };
        table[self.shown.min(table.len() - 1)] * self.skill.points()
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        let next = input.next && self.phase_time > SETTLING;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Reading),
            Phase::Reading => {
                if let Some(country) = input.answer {
                    self.answer(country);
                } else if input.more && !self.show() {
                    self.events.push(Event::Refused);
                }
            }
            Phase::Solved if next && self.number == LETTERS => {
                self.enter(Phase::Won);
                self.events.push(Event::Won);
            }
            Phase::Solved if next => {
                self.number += 1;
                self.open();
            }
            Phase::Missed if next => {
                self.enter(Phase::Lost);
                self.events.push(Event::Lost);
            }
            _ => {}
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    /// Brings a new letter.
    fn open(&mut self) {
        self.secret = self.choose();
        self.letters.push(self.secret);
        self.tried.clear();
        if self.is_swapped() {
            self.page.clear();
            self.clues = DIRECTIONS.to_vec();
            self.shown = 0;
        } else {
            self.page = page::page(&self.skill, self.secret, &mut self.random);
            self.clues = page::clues(self.secret, &self.page);
            self.shown = 1;
        }
        self.enter(Phase::Arriving);
        self.events.push(Event::LetterArrived);
    }

    /// A country that this game has not had yet.
    fn choose(&mut self) -> usize {
        let all = facts::countries();
        let mut pool: Vec<usize> = (0..all.len())
            .filter(|&i| all[i].level <= self.skill.level && !self.letters.contains(&i))
            .collect();
        let missing: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|&i| !self.album.has(i))
            .collect();
        if !missing.is_empty() && self.random.unit() < MISSING {
            pool = missing;
        }
        pool[pick(pool.len(), &mut self.random)]
    }

    /// Shows the next clue. False if there is none.
    fn show(&mut self) -> bool {
        let Some(&clue) = self.clues.get(self.shown) else {
            return false;
        };
        self.shown += 1;
        self.events.push(Event::ClueShown { clue });
        true
    }

    fn answer(&mut self, country: usize) {
        let offered = if self.is_swapped() {
            country < facts::countries().len()
        } else {
            self.page.contains(&country)
        };
        if !offered || self.tried.contains(&country) {
            self.events.push(Event::Refused);
        } else if country == self.secret {
            let points = self.worth();
            self.score += points;
            let new = self.album.add(country);
            self.enter(Phase::Solved);
            self.events.push(Event::Solved { points, new });
        } else {
            self.tried.push(country);
            self.pads -= 1;
            self.events.push(Event::Wrong { country });
            self.show();
            if self.pads == 0 {
                self.enter(Phase::Missed);
                self.events.push(Event::Missed);
            }
        }
    }
}
