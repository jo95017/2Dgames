//! A whole game: eight cases, of which every third is swapped.

use super::case::{Case, sharpest};
use super::events::Event;
use super::facts;
use super::skill::Skill;
use crate::shared::random::Random;

pub const CASES: usize = 8;

/// Magnifying glasses at the start.
const GLASSES: u32 = 3;

/// Seconds that a new wall is shown before it can be used.
const ARRIVING: f32 = 1.4;
/// Seconds before a page that waits for the player will go on.
const SETTLING: f32 = 0.6;
/// Seconds that the game thinks before its next question.
const THINKING: f32 = 0.9;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// Points, before the skill level multiplies them: for solving a case, for each question left
/// over, and for a swapped case answered truly. Each wrong guess halves those of its case.
const SOLVING: u32 = 50;
const LEFT_OVER: u32 = 20;
const TRUTH: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    Yes,
    No,
    NotSure,
}

/// What the player does in one step. Cards go by their place on the wall.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Asks a question.
    pub ask: Option<usize>,
    /// Says that this is the secret animal.
    pub guess: Option<usize>,
    /// Turns a card over or back, at the skills where the player does that.
    pub turn: Option<usize>,
    /// Goes on from a page that waits.
    pub next: bool,

    /// In a swapped case, answers the game,
    pub reply: Option<Reply>,
    /// and shows it which animal it was.
    pub show: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    /// The player asks and guesses.
    Asking,
    /// The secret animal is found, and its card is shown until "next".
    Solved,
    /// It got away. The game says which it was, until "next".
    Missed,

    /// In a swapped case, the player thinks of an animal, then says "next".
    Choosing,
    /// The game asks `quiz`. For a moment there is none, while it thinks.
    Quizzing,
    /// The game says that it is `named`.
    Naming,
    /// The game has no animal left, and asks which it was.
    Showing,
    /// The animal's card, and any answers that did not agree with the facts, until "next".
    Told,

    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    pub animal: usize,
    /// Turned over, because it does not fit.
    pub down: bool,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    pub glasses: u32,
    /// Which case, from 1.
    pub number: usize,
    pub wall: Vec<Card>,
    /// The questions to choose from.
    pub offered: Vec<usize>,
    /// Questions answered so far, and whether with yes. In a swapped case the player's answers.
    pub asked: Vec<(usize, bool)>,
    pub questions_left: u32,
    /// Wrong guesses in this case.
    pub wrong: u32,
    /// The card to be found. In a swapped case, the one that the player had in mind, once
    /// the game knows it.
    pub secret: usize,

    pub quiz: Option<usize>,
    pub named: Option<usize>,
    /// Questions to which the player said "not sure".
    pub unsure: Vec<usize>,
    /// Answers of the player's that do not agree with the facts: the question, and what was said.
    pub slips: Vec<(usize, bool)>,
    /// Cards that the game named and the player said no to.
    pub denied: Vec<usize>,

    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_case(level, seed, 1)
    }

    /// A game that begins at a later case, for tests and pictures.
    pub fn at_case(level: u8, seed: u64, number: usize) -> Self {
        let number = number.clamp(1, CASES);
        let mut world = Self {
            skill: Skill::new(level),
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            glasses: GLASSES,
            number,
            wall: Vec::new(),
            offered: Vec::new(),
            asked: Vec::new(),
            questions_left: 0,
            wrong: 0,
            secret: 0,
            quiz: None,
            named: None,
            unsure: Vec::new(),
            slips: Vec::new(),
            denied: Vec::new(),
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

    /// Whether the player has the secret in this case, and the game asks.
    pub fn is_swapped(&self) -> bool {
        self.number.is_multiple_of(3)
    }

    /// What an animal is called at this skill.
    pub fn name(&self, animal: usize) -> &'static str {
        let animal = &facts::animals()[animal];
        if self.skill.species {
            animal.species
        } else {
            animal.everyday
        }
    }

    /// Whether an animal agrees with every answer so far.
    pub fn fits(&self, animal: usize) -> bool {
        self.asked
            .iter()
            .all(|&(question, yes)| facts::is(animal, question) == yes)
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        let next = input.next && self.phase_time > SETTLING;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(if self.is_swapped() {
                Phase::Choosing
            } else {
                Phase::Asking
            }),
            Phase::Asking => self.investigate(input),
            Phase::Solved | Phase::Told if next => {
                if self.number == CASES {
                    self.enter(Phase::Won);
                    self.events.push(Event::Won);
                } else {
                    self.number += 1;
                    self.open();
                }
            }
            Phase::Missed if next => {
                if self.glasses == 0 {
                    self.enter(Phase::Lost);
                    self.events.push(Event::Lost);
                } else {
                    self.open();
                }
            }
            Phase::Choosing if next => self.enter(Phase::Quizzing),
            Phase::Quizzing => match self.quiz {
                Some(question) => self.hear(question, input.reply),
                None if self.phase_time > THINKING => self.think(),
                None => {}
            },
            Phase::Naming => self.confirm(input.reply),
            Phase::Showing => {
                if let Some(card) = input.show.filter(|&card| card < self.wall.len()) {
                    self.tell(card);
                }
            }
            _ => {}
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    /// Puts up a new wall.
    fn open(&mut self) {
        let case = Case::new(&self.skill, &mut self.random);
        self.secret = (self.random.unit() * case.animals.len() as f32) as usize;
        self.questions_left = match self.skill.spare {
            Some(spare) => (case.enough + spare).min(case.offered.len() as u32),
            None => case.offered.len() as u32,
        };
        self.wall = case
            .animals
            .iter()
            .map(|&animal| Card {
                animal,
                down: false,
            })
            .collect();
        self.offered = case.offered;
        self.wrong = 0;
        self.asked.clear();
        self.unsure.clear();
        self.slips.clear();
        self.denied.clear();
        self.quiz = None;
        self.named = None;
        self.enter(Phase::Arriving);
        self.events.push(Event::CaseStarted);
    }

    fn investigate(&mut self, input: &Input) {
        if let Some(card) = input.guess {
            self.guess(card);
        } else if let Some(question) = input.ask {
            self.ask(question);
        } else if let Some(card) = input.turn {
            if self.skill.turns_over || card >= self.wall.len() {
                self.events.push(Event::Refused);
            } else {
                self.turn(card, !self.wall[card].down);
            }
        }
    }

    fn turn(&mut self, card: usize, down: bool) {
        if self.wall[card].down != down {
            self.wall[card].down = down;
            self.events.push(Event::Turned { card, down });
        }
    }

    /// Turns over the animals that no longer fit.
    fn sort_out(&mut self) {
        for card in 0..self.wall.len() {
            if !self.fits(self.wall[card].animal) {
                self.turn(card, true);
            }
        }
    }

    fn ask(&mut self, question: usize) {
        let known = self.asked.iter().any(|&(asked, _)| asked == question);
        if known || self.questions_left == 0 || !self.offered.contains(&question) {
            self.events.push(Event::Refused);
            return;
        }
        let yes = facts::is(self.wall[self.secret].animal, question);
        self.questions_left -= 1;
        self.asked.push((question, yes));
        self.events.push(Event::Asked { question, yes });
        if self.skill.turns_over {
            self.sort_out();
        }
    }

    /// The last question leaves one guess.
    fn guess(&mut self, card: usize) {
        if card >= self.wall.len() || self.wall[card].down {
            self.events.push(Event::Refused);
        } else if card == self.secret {
            let whole = SOLVING + LEFT_OVER * self.questions_left;
            let points = (whole >> self.wrong.min(31)).max(1) * self.skill.points();
            self.score += points;
            self.enter(Phase::Solved);
            self.events.push(Event::Solved { points });
        } else {
            self.wrong += 1;
            self.events.push(Event::WrongGuess { card });
            self.turn(card, true);
            if self.questions_left == 0 {
                self.glasses -= 1;
                self.enter(Phase::Missed);
                self.events.push(Event::Missed);
            } else {
                self.questions_left -= 1;
            }
        }
    }

    /// Animals not turned over, by their places on the wall.
    fn standing(&self) -> Vec<usize> {
        (0..self.wall.len())
            .filter(|&card| !self.wall[card].down)
            .collect()
    }

    /// The game's turn: a question if one would help, or else a name.
    fn think(&mut self) {
        let standing = self.standing();
        let Some(&first) = standing.first() else {
            self.enter(Phase::Showing);
            self.events.push(Event::Stumped);
            return;
        };
        let animals: Vec<usize> = standing.iter().map(|&c| self.wall[c].animal).collect();
        let fresh: Vec<usize> = self
            .offered
            .iter()
            .copied()
            .filter(|q| !self.unsure.contains(q))
            .collect();
        if let Some(question) = sharpest(&animals, &fresh) {
            self.quiz = Some(question);
            self.events.push(Event::Quizzed { question });
        } else {
            self.named = Some(first);
            self.enter(Phase::Naming);
            self.events.push(Event::Named { card: first });
        }
    }

    fn hear(&mut self, question: usize, reply: Option<Reply>) {
        match reply {
            None => return,
            Some(Reply::NotSure) => self.unsure.push(question),
            Some(reply) => {
                self.asked.push((question, reply == Reply::Yes));
                self.sort_out();
            }
        }
        self.quiz = None;
        self.enter(Phase::Quizzing);
    }

    fn confirm(&mut self, reply: Option<Reply>) {
        let Some(card) = self.named else {
            return;
        };
        match reply {
            Some(Reply::Yes) => self.tell(card),
            Some(Reply::No) => {
                self.named = None;
                self.denied.push(card);
                self.turn(card, true);
                self.enter(Phase::Quizzing);
            }
            _ => {}
        }
    }

    /// The game knows which animal the player had in mind.
    fn tell(&mut self, card: usize) {
        self.secret = card;
        let animal = self.wall[card].animal;
        let untrue = |&(question, yes): &(usize, bool)| facts::is(animal, question) != yes;
        self.slips = self.asked.iter().copied().filter(untrue).collect();
        let found = self.named == Some(card);
        let points = if found {
            TRUTH * self.skill.points()
        } else {
            0
        };
        self.score += points;
        self.enter(Phase::Told);
        self.events.push(Event::Told {
            points,
            slips: self.slips.len(),
        });
    }
}
