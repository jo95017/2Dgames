//! A journey of several words. Each word found is a launch to the next world.

use super::skill::Skill;
use super::words::{self, Clue, Word};
use super::{Event, Input, autopilot};
use crate::shared::random::Random;

/// Launches in a journey: seven worlds, and then home.
pub const TRIPS: usize = 8;

/// Seconds a launch lasts, and the rain after a countdown runs out.
pub const LAUNCH_TIME: f32 = 8.5;
pub const SCRUB_TIME: f32 = 6.5;

/// Seconds before either may be cut short, so that a late tap does not skip them.
const UNSKIPPABLE: f32 = 1.5;

/// Longest run that still raises the points for a letter.
const LONGEST_RUN: u32 = 5;

/// Wrong letters a hint takes away.
const FADED: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Guessing,
    Launching,
    /// The countdown ran out. It rains, and the word is shown.
    Scrubbed,
    /// Home again.
    Won,
    /// No spare launch was left.
    Over,
}

/// What is known about a letter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    Fresh,
    Right,
    Wrong,
    /// Shown to be wrong by a hint.
    Faded,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tally {
    pub letters: u32,
    /// Launches with no wrong letter.
    pub perfect: u32,
    pub best_run: u32,
}

pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds since the phase began, and since the last letter.
    pub since: f32,
    pub since_guess: f32,
    /// What is left of the countdown.
    pub left: u32,
    /// Launches that may still be put off.
    pub chances: u32,
    /// Launches made: how far the crew has come.
    pub launches: usize,
    pub score: u32,
    /// Right letters since the last wrong one.
    pub run: u32,
    pub tally: Tally,

    word: Word,
    marks: [Mark; 26],
    wrong_in_a_row: u32,
    /// Whether the launch being put off had no spare behind it.
    was_last: bool,
    /// The words still to come, the next one last.
    deck: Vec<Word>,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        let skill = Skill::new(level);
        let mut random = Random::new(seed);
        let mut deck: Vec<Word> = words::of(skill.level).collect();
        shuffle(&mut deck, &mut random);

        let mut world = Self {
            skill,
            phase: Phase::Guessing,
            since: 0.0,
            since_guess: 0.0,
            left: 0,
            chances: skill.chances,
            launches: 0,
            score: 0,
            run: 0,
            tally: Tally::default(),
            word: deck[0],
            marks: [Mark::Fresh; 26],
            wrong_in_a_row: 0,
            was_last: false,
            deck,
            random,
            events: Vec::new(),
        };
        world.next_word();
        world
    }

    fn next_word(&mut self) {
        // A game is far shorter than the deck, which a test checks.
        if let Some(word) = self.deck.pop() {
            self.word = word;
        }
        self.marks = [Mark::Fresh; 26];
        self.left = self.skill.countdown;
        self.wrong_in_a_row = 0;
        if self.skill.first_letter_given {
            self.marks[slot(self.word.text.as_bytes()[0])] = Mark::Right;
        }
        self.enter(Phase::Guessing);
        self.events.push(Event::NewWord);
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.since = 0.0;
        self.since_guess = 0.0;
    }

    pub fn word(&self) -> &'static str {
        self.word.text
    }

    pub fn clue(&self) -> Clue {
        self.word.clue
    }

    pub fn mark(&self, letter: u8) -> Mark {
        if letter.is_ascii_uppercase() {
            self.marks[slot(letter)]
        } else {
            Mark::Fresh
        }
    }

    pub fn found(&self, place: usize) -> bool {
        let letter = self.word.text.as_bytes().get(place);
        letter.is_some_and(|&letter| self.mark(letter) == Mark::Right)
    }

    /// Whether the letter at a place can be read: it was found, or the try is over.
    pub fn shows(&self, place: usize) -> bool {
        self.found(place) || matches!(self.phase, Phase::Scrubbed | Phase::Over)
    }

    /// How much of the rocket stands, from 0 to 1.
    pub fn built(&self) -> f32 {
        let (mut found, mut distinct) = (0, 0);
        for letter in b'A'..=b'Z' {
            if self.word.text.contains(char::from(letter)) {
                distinct += 1;
                found += u32::from(self.mark(letter) == Mark::Right);
            }
        }
        found as f32 / distinct.max(1) as f32
    }

    /// Whether nothing has flown or been put off yet.
    pub fn is_first(&self) -> bool {
        self.launches == 0 && self.chances == self.skill.chances
    }

    /// Whether this is the last try, now put off, with no spare launch behind it.
    pub fn is_last(&self) -> bool {
        self.was_last
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Over)
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn autopilot(&self) -> Input {
        autopilot::play(self)
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.since += dt;
        self.since_guess += dt;
        let hurry = input.hurry && self.since > UNSKIPPABLE;

        match self.phase {
            Phase::Guessing => {
                if let Some(letter) = input.guess.filter(u8::is_ascii_uppercase) {
                    self.guess(letter);
                }
            }
            Phase::Launching if hurry || self.since >= LAUNCH_TIME => {
                self.launches += 1;
                if self.launches == TRIPS {
                    self.score += self.skill.points() * 20 * self.chances;
                    self.finish(Phase::Won, Event::Won);
                } else {
                    self.next_word();
                }
            }
            Phase::Scrubbed if hurry || self.since >= SCRUB_TIME => {
                if self.was_last {
                    self.finish(Phase::Over, Event::Over);
                } else {
                    self.next_word();
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, phase: Phase, event: Event) {
        self.enter(phase);
        self.events.push(event);
    }

    fn guess(&mut self, letter: u8) {
        self.since_guess = 0.0;
        if self.mark(letter) != Mark::Fresh {
            self.events.push(Event::Again { letter });
        } else if self.word.text.contains(char::from(letter)) {
            self.right(letter);
        } else {
            self.wrong(letter);
        }
    }

    fn right(&mut self, letter: u8) {
        self.marks[slot(letter)] = Mark::Right;
        self.wrong_in_a_row = 0;
        self.run += 1;
        self.tally.letters += 1;
        self.tally.best_run = self.tally.best_run.max(self.run);

        let run = self.run;
        let points = self.skill.points() * run.min(LONGEST_RUN);
        self.score += points;
        self.events.push(Event::Right {
            letter,
            run,
            points,
        });
        if self.built() >= 1.0 {
            self.launch();
        }
    }

    fn launch(&mut self) {
        let points = self.skill.points() * (10 + 3 * self.left);
        self.score += points;
        self.tally.perfect += u32::from(self.left == self.skill.countdown);
        self.enter(Phase::Launching);
        self.events.push(Event::Launched { points });
    }

    fn wrong(&mut self, letter: u8) {
        self.marks[slot(letter)] = Mark::Wrong;
        self.run = 0;
        self.wrong_in_a_row += 1;
        self.left -= 1;
        self.events.push(Event::Wrong { letter });

        if self.left == 0 {
            self.was_last = self.chances == 0;
            self.chances = self.chances.saturating_sub(1);
            self.enter(Phase::Scrubbed);
            self.events.push(Event::Scrubbed);
        } else if self.skill.hint_after == Some(self.wrong_in_a_row) {
            self.wrong_in_a_row = 0;
            self.hint();
        }
    }

    /// Takes a few wrong letters away.
    fn hint(&mut self) {
        let mut wrong: Vec<u8> = (b'A'..=b'Z')
            .filter(|&l| self.mark(l) == Mark::Fresh && !self.word.text.contains(char::from(l)))
            .collect();
        shuffle(&mut wrong, &mut self.random);
        wrong.truncate(FADED);
        for &letter in &wrong {
            self.marks[slot(letter)] = Mark::Faded;
        }
        self.events.push(Event::Hint(wrong));
    }
}

/// A capital's place among the marks.
fn slot(letter: u8) -> usize {
    usize::from(letter - b'A')
}

fn shuffle<T>(items: &mut [T], random: &mut Random) {
    for last in (1..items.len()).rev() {
        let other = (random.unit() * (last + 1) as f32) as usize;
        items.swap(last, other.min(last));
    }
}
