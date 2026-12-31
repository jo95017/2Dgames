//! A whole game: six walls to mend.

use super::board::{Board, Cell, step};
use super::events::Event;
use super::skill::Skill;
use super::solver;
pub use crate::shared::keys::Way;
use crate::shared::random::Random;

pub const WALLS: usize = 6;

/// Trowels at the start.
const TROWELS: u32 = 3;

/// Seconds that a new wall, a mended one and a spent trowel are shown.
const ARRIVING: f32 = 1.6;
const MENDED: f32 = 3.4;
const SPENT: f32 = 2.4;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// Points for a wall, before the skill level multiplies them: for mending it, for doing so in
/// the fewest moves, and the least that it can be worth.
const MENDING: f32 = 100.0;
const NEATNESS: f32 = 200.0;
const LEAST: u32 = 50;

/// Large tiles start at least this many squares from home, all told.
const ASTRAY: u32 = 20;

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Slides the tile beside the gap this way.
    pub slide: Option<Way>,
    /// Slides every tile from here to the gap.
    pub click: Option<Cell>,
    pub hint: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    Sliding,
    /// The picture is whole.
    Mended,
    /// A trowel is spent, and another shuffle is on its way.
    Spent,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    /// Seconds that the last sliding took.
    slid: f32,
    pub time: f32,
    pub score: u32,
    pub trowels: u32,
    /// Which wall, from 1.
    pub number: usize,
    pub board: Board,
    /// Tiles slid at this shuffle, one square each.
    pub moves: u32,
    /// A tile to click, shown until a tile moves.
    pub hint: Option<Cell>,
    /// Hints given at this wall.
    pub hints: u32,
    /// Moves that the hints would take from the start of this shuffle.
    pub needed: u32,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_wall(level, seed, 1)
    }

    /// A game that begins at a later wall, for tests and pictures.
    pub fn at_wall(level: u8, seed: u64, number: usize) -> Self {
        let skill = Skill::new(level);
        let number = number.clamp(1, WALLS);
        let mut random = Random::new(seed ^ (number as u64) << 32 ^ u64::from(level) << 40);
        let (board, needed) = shuffled(&skill, &mut random);
        Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            slid: 0.0,
            time: 0.0,
            score: 0,
            trowels: TROWELS,
            number,
            board,
            moves: 0,
            hint: None,
            hints: 0,
            needed,
            random,
            events: vec![Event::WallStarted],
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// Which of the six pictures is on this wall, from 0.
    pub fn picture(&self) -> usize {
        self.number - 1
    }

    /// Moves allowed at this shuffle. None is as many as you like.
    pub fn allowed(&self) -> Option<u32> {
        let patience = self.skill.patience?;
        Some((self.needed as f32 * patience) as u32)
    }

    pub fn moves_left(&self) -> Option<u32> {
        Some(self.allowed()?.saturating_sub(self.moves))
    }

    /// Seconds allowed at this shuffle. None is as long as you like.
    pub fn limit(&self) -> Option<f32> {
        Some(self.needed as f32 * self.skill.pace?)
    }

    pub fn time_left(&self) -> Option<f32> {
        let gone = match self.phase {
            Phase::Arriving => 0.0,
            Phase::Sliding => self.phase_time,
            // The clock stops where it was.
            _ => self.slid,
        };
        Some((self.limit()? - gone).max(0.0))
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Sliding),
            Phase::Sliding => self.work(input),
            Phase::Mended if self.phase_time > MENDED => {
                if self.number == WALLS {
                    self.enter(Phase::Won);
                    self.events.push(Event::Won);
                } else {
                    self.number += 1;
                    self.hints = 0;
                    self.shuffle();
                }
            }
            Phase::Spent if self.phase_time > SPENT => {
                if self.trowels == 0 {
                    self.enter(Phase::Lost);
                    self.events.push(Event::Lost);
                } else {
                    self.shuffle();
                }
            }
            _ => {}
        }
    }

    fn enter(&mut self, phase: Phase) {
        if self.phase == Phase::Sliding {
            self.slid = self.phase_time;
        }
        self.phase = phase;
        self.phase_time = 0.0;
    }

    /// Puts up a wall with its tiles out of place.
    fn shuffle(&mut self) {
        let before = self.board.clone();
        while self.board == before {
            (self.board, self.needed) = shuffled(&self.skill, &mut self.random);
        }
        self.moves = 0;
        self.hint = None;
        self.enter(Phase::Arriving);
        self.events.push(Event::WallStarted);
    }

    fn work(&mut self, input: &Input) {
        if let Some(cell) = input.click {
            match self.board.line(cell) {
                Some((way, count)) => self.slide(way, count),
                None => self.events.push(Event::Stuck),
            }
        } else if let Some(way) = input.slide {
            self.slide(way, 1);
        } else if input.hint {
            self.give_hint();
        }

        if self.board.is_mended() {
            self.mend();
        } else if self.moves_left() == Some(0) || self.time_left() == Some(0.0) {
            self.trowels -= 1;
            self.hint = None;
            self.enter(Phase::Spent);
            self.events.push(Event::TrowelSpent);
        }
    }

    fn slide(&mut self, way: Way, count: u32) {
        let slid = (0..count).take_while(|_| self.board.slide(way)).count() as u32;
        if slid == 0 {
            self.events.push(Event::Stuck);
            return;
        }
        self.moves += slid;
        self.hint = None;
        self.events.push(Event::Slid {
            way,
            count: slid,
            gap: self.board.gap(),
        });
    }

    /// Asking again before a tile has moved gives the same hint, and costs no more.
    fn give_hint(&mut self) {
        if self.hint.is_some() {
            return;
        }
        let Some(way) = solver::next(&self.board) else {
            return;
        };
        let (gap, (dx, dy)) = (self.board.gap(), step(way));
        let at = (gap.0 - dx, gap.1 - dy);
        self.hint = Some(at);
        self.hints += 1;
        self.events.push(Event::Hinted { at });
    }

    fn mend(&mut self) {
        let neat = (self.needed as f32 / self.moves.max(1) as f32).min(1.0);
        let whole = (MENDING + NEATNESS * neat) as u32;
        let kept = whole.saturating_sub(self.hints * self.skill.hint_cost);
        let points = kept.max(LEAST) * self.skill.points();
        self.score += points;
        self.enter(Phase::Mended);
        self.events.push(Event::Mended { points });
    }
}

/// Tiles shuffled to suit a skill, and how many moves the hints would take to mend them.
fn shuffled(skill: &Skill, random: &mut Random) -> (Board, u32) {
    let (fewest, most) = skill.needs;
    loop {
        let mut board = Board::mended(skill.side);
        board.shuffle(if skill.level == 1 { most } else { 200 }, random);
        let needed = solver::solve(&board).len() as u32;
        if (fewest..=most).contains(&needed) && (skill.side == 3 || board.astray() >= ASTRAY) {
            return (board, needed);
        }
    }
}
