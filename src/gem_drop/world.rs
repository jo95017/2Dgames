//! One game: every level from the first gem to the last.

use super::board::{Board, Cell, Colour, Kind, Line, Swap};
use super::events::Event;
use super::hand::{Hand, Input};
use super::levels::{Goal, LEVELS, Target};
use super::matches::Blast;
use super::skill::Skill;
use crate::shared::random::Random;

/// Seconds each thing takes.
pub const SWAP: f32 = 0.15;
pub const SLIDE_BACK: f32 = 0.3;
pub const CLEAR: f32 = 0.26;
pub const SHUFFLE: f32 = 0.9;
const LEVEL_WON: f32 = 2.6;
const OUT_OF_MOVES: f32 = 2.4;
const FAREWELL: f32 = 1.6;

/// The player may move on from the end of a level after this long.
const IMPATIENCE: f32 = 0.5;

/// Moves left over that become special gems, and how quickly they do.
const SPARES: usize = 8;
const SPARE_EVERY: f32 = 0.11;

/// Points for each move left over, and for a level, in gems.
const SPARE_WORTH: u32 = 10;
const LEVEL_WORTH: u32 = 50;
const MADE_WORTH: u32 = 5;

/// The most a run of quick moves multiplies points by.
const TOP_STREAK: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Waiting for a move.
    Ready,
    Swapping {
        swap: Swap,
        age: f32,
    },
    SlidingBack {
        swap: Swap,
        age: f32,
    },
    Clearing {
        age: f32,
    },
    Falling,
    Shuffling {
        age: f32,
    },
    /// The goals are met, and the moves left over become special gems.
    Sparing {
        age: f32,
    },
    LevelWon {
        age: f32,
    },
    OutOfMoves {
        age: f32,
    },
    /// The game is over.
    Over {
        age: f32,
    },
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    /// Counted from 0.
    pub level: usize,
    pub board: Board,
    pub goals: Vec<Goal>,
    pub moves: u32,
    pub hearts: u32,
    pub score: u32,
    pub phase: Phase,
    pub hand: Hand,
    /// Blows so far since the last move.
    pub chain: u32,
    /// How much of the time for a quick move is left, from 1 to 0.
    pub tempo: f32,
    /// What a run of quick moves multiplies points by.
    pub streak: u32,
    pub time: f32,
    /// Seconds spent waiting for a move.
    pub(super) idle: f32,
    pub(super) seed: u64,
    tries: u32,
    /// The score when the level was first begun, to which another try goes back.
    kept: u32,
    finale: bool,
    won: bool,
    hint: Option<Swap>,
    /// Two gems, by serial number, to swap as soon as the board is at rest.
    queued: Option<(u32, u32)>,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_level(level, seed, 0)
    }

    /// A game that starts part of the way through. `level` counts from 0.
    pub fn at_level(skill: u8, seed: u64, level: usize) -> Self {
        let skill = Skill::new(skill);
        let mut world = Self {
            skill,
            level: level.min(LEVELS.len() - 1),
            board: Board::bare(|_| true),
            goals: Vec::new(),
            moves: 0,
            hearts: skill.hearts,
            score: 0,
            phase: Phase::Falling,
            hand: Hand::default(),
            chain: 0,
            tempo: 0.0,
            streak: 1,
            time: 0.0,
            idle: 0.0,
            seed,
            tries: 0,
            kept: 0,
            finale: false,
            won: false,
            hint: None,
            queued: None,
            random: Random::new(seed),
            events: Vec::new(),
        };
        world.begin_level();
        world
    }

    /// A game whose first board is the one given.
    pub fn laid(skill: u8, seed: u64, level: usize, board: Board) -> Self {
        let mut world = Self::at_level(skill, seed, level);
        world.board = board;
        world
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Over { age } if age > FAREWELL)
    }

    pub fn is_won(&self) -> bool {
        self.won
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// A possible move, once the player has paused for long enough.
    pub fn hint(&self) -> Option<Swap> {
        self.hint
    }

    /// The swap waiting for the board to come to rest.
    pub fn queued(&self) -> Option<Swap> {
        let (from, to) = self.queued?;
        let swap = Swap {
            from: self.board.find(from)?,
            to: self.board.find(to)?,
        };
        swap.from.is_beside(swap.to).then_some(swap)
    }

    fn begin_level(&mut self) {
        let level = &LEVELS[self.level];
        (self.board, self.goals) = level.open(&self.skill, &mut self.random);
        self.board.hoist();
        self.moves = level.moves(&self.skill, self.tries);
        self.phase = Phase::Falling;
        self.finale = false;
        self.chain = 0;
        self.streak = 1;
        self.tempo = 0.0;
        self.queued = None;
        self.hint = None;
        self.hand.put_down();
        self.hand.leave_rock(&self.board);
        self.events.push(Event::LevelBegun { level: self.level });
    }

    // --- one step ----------------------------------------------------------------

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.listen(input);
        for cell in self.board.fall(dt) {
            self.events.push(Event::Landed { cell });
        }

        match self.phase {
            Phase::Ready => self.wait(dt),
            Phase::Swapping { swap, age } => {
                self.phase = Phase::Swapping {
                    swap,
                    age: age + dt,
                };
                if age + dt >= SWAP {
                    let (blast, made) = self.board.outcome(swap, self.skill.need);
                    self.clear(&blast, &made);
                }
            }
            Phase::SlidingBack { swap, age } => {
                self.phase = Phase::SlidingBack {
                    swap,
                    age: age + dt,
                };
                if age + dt >= SLIDE_BACK {
                    self.rest();
                }
            }
            Phase::Clearing { age } => {
                self.phase = Phase::Clearing { age: age + dt };
                if age + dt >= CLEAR {
                    self.board.sweep();
                    self.fall();
                }
            }
            Phase::Falling => {
                if !self.board.is_falling() {
                    self.settle();
                }
            }
            Phase::Shuffling { age } => {
                self.phase = Phase::Shuffling { age: age + dt };
                // The gems change places while they are drawn together in the middle.
                let half = SHUFFLE / 2.0;
                if age < half && age + dt >= half {
                    self.board.shuffle(self.skill.need, &mut self.random);
                    // A swap asked for before this was meant for the old places.
                    self.queued = None;
                }
                if age + dt >= SHUFFLE {
                    self.rest();
                }
            }
            Phase::Sparing { age } => self.spare(age, dt),
            Phase::LevelWon { age } => {
                let hurried = age > IMPATIENCE && (input.pick || input.press.is_some());
                self.phase = Phase::LevelWon { age: age + dt };
                if hurried || age + dt >= LEVEL_WON {
                    self.level += 1;
                    self.tries = 0;
                    self.kept = self.score;
                    self.begin_level();
                }
            }
            Phase::OutOfMoves { age } => {
                self.phase = Phase::OutOfMoves { age: age + dt };
                if age + dt >= OUT_OF_MOVES {
                    self.tries += 1;
                    self.score = self.kept;
                    self.begin_level();
                }
            }
            Phase::Over { age } => self.phase = Phase::Over { age: age + dt },
        }
    }

    /// Answers the player while the board is in play. A swap asked for while gems are still
    /// moving is kept until they rest.
    fn listen(&mut self, input: &Input) {
        let over = matches!(
            self.phase,
            Phase::Sparing { .. }
                | Phase::LevelWon { .. }
                | Phase::OutOfMoves { .. }
                | Phase::Over { .. }
        );
        if over || self.finale {
            return;
        }
        if *input != Input::default() {
            self.hint = None;
            self.idle = 0.0;
        }

        let Some(swap) = self.hand.answer(input, &self.board, &mut self.events) else {
            return;
        };
        if self.phase == Phase::Ready {
            self.begin_swap(swap);
        } else if let (Some(from), Some(to)) = (self.board.at(swap.from), self.board.at(swap.to)) {
            self.queued = Some((from.serial, to.serial));
        }
    }

    fn begin_swap(&mut self, swap: Swap) {
        self.queued = None;
        self.hint = None;
        self.idle = 0.0;
        if !self.board.allows(swap, self.skill.need) {
            self.hand.cursor = swap.from;
            self.phase = Phase::SlidingBack { swap, age: 0.0 };
            self.events.push(Event::SlidBack { swap });
            return;
        }

        self.board.exchange(swap);
        self.moves = self.moves.saturating_sub(1);
        self.chain = 0;
        if self.skill.tempo.is_some() {
            let quick = self.tempo > 0.0;
            self.streak = if quick { self.streak + 1 } else { 1 }.min(TOP_STREAK);
        }
        self.phase = Phase::Swapping { swap, age: 0.0 };
        self.events.push(Event::Swapped { swap });
    }

    fn wait(&mut self, dt: f32) {
        if let Some(swap) = self.queued() {
            self.begin_swap(swap);
            return;
        }
        self.queued = None;
        self.idle += dt;
        if let Some(tempo) = self.skill.tempo {
            self.tempo = (self.tempo - dt / tempo).max(0.0);
            if self.tempo == 0.0 {
                self.streak = 1;
            }
        }
        if self.hint.is_none() && self.idle >= self.skill.hint_after {
            self.hint = self.show_hint();
        }
    }

    // --- clearing and falling ----------------------------------------------------

    fn clear(&mut self, blast: &Blast, made: &[(Cell, Kind)]) {
        self.chain += 1;
        for &(cell, kind, colour) in &blast.fired {
            self.events.push(Event::Fired { cell, kind, colour });
        }
        for &cell in &blast.cells {
            let Some(piece) = self.board.at(cell) else {
                continue;
            };
            self.board.mark_going(cell);
            self.events.push(Event::Cleared {
                cell,
                kind: piece.kind,
                chain: self.chain,
            });
            if let Some(colour) = piece.kind.colour() {
                self.count(Target::Gems(colour));
            }
            self.crack(cell);
        }
        for &(cell, kind) in made {
            self.board.set(cell, kind);
            self.events.push(Event::Made { cell, kind });
        }

        let gems = blast.cells.len() as u32;
        let each = self.skill.worth * self.chain * self.streak;
        let points = each * gems;
        self.score += points + self.skill.worth * MADE_WORTH * made.len() as u32;
        self.events.push(Event::Wave {
            chain: self.chain,
            gems,
            points,
        });
        self.phase = Phase::Clearing { age: 0.0 };
    }

    fn crack(&mut self, cell: Cell) {
        let ice = self.board.ice(cell);
        if ice == 0 {
            return;
        }
        self.board.set_ice(cell, ice - 1);
        self.events.push(Event::IceBroken {
            cell,
            left: ice - 1,
        });
        if ice == 1 {
            self.count(Target::Ice);
        }
    }

    /// Counts one towards a goal.
    fn count(&mut self, target: Target) {
        let goal = self.goals.iter_mut().find(|goal| goal.target == target);
        if let Some(goal) = goal.filter(|goal| goal.left > 0) {
            goal.left -= 1;
            if goal.left == 0 {
                self.events.push(Event::GoalMet { target });
            }
        }
    }

    fn fall(&mut self) {
        self.board
            .refill(self.skill.need, self.skill.colours, &mut self.random);
        self.phase = Phase::Falling;
    }

    /// Everything has landed: decides what happens next.
    fn settle(&mut self) {
        let home = self.board.keys_home();
        if !home.is_empty() {
            for cell in home {
                self.board.remove(cell);
                self.events.push(Event::KeyWon { cell });
                self.count(Target::Keys);
            }
            self.fall();
            return;
        }

        let (blast, made) = self.board.harvest(self.skill.need, &[]);
        if !blast.cells.is_empty() {
            self.clear(&blast, &made);
        } else if self.finale {
            self.win_level();
        } else if self.goals.iter().all(|goal| goal.left == 0) {
            self.finale = true;
            self.hand.put_down();
            self.phase = Phase::Sparing { age: 0.0 };
        } else if self.moves == 0 {
            self.run_out();
        } else {
            // The first move of a level has none before it to be quick after.
            self.tempo = if self.chain > 0 { 1.0 } else { 0.0 };
            self.rest();
        }
    }

    /// Hands the board back to the player, shuffling it first if nothing can be done.
    fn rest(&mut self) {
        self.idle = 0.0;
        if self.board.moves(self.skill.need).is_empty() {
            self.events.push(Event::Shuffled);
            self.phase = Phase::Shuffling { age: 0.0 };
        } else {
            self.phase = Phase::Ready;
        }
    }

    // --- the ends of levels ------------------------------------------------------

    /// Turns moves left over into special gems, one at a time, then sets them all off.
    fn spare(&mut self, age: f32, dt: f32) {
        self.phase = Phase::Sparing { age: age + dt };
        if (age / SPARE_EVERY) as u32 == ((age + dt) / SPARE_EVERY) as u32 {
            return;
        }

        let special = |cell: &Cell| {
            let piece = self.board.at(*cell);
            piece.is_some_and(|piece| piece.kind.is_special())
        };
        let plain: Vec<(Cell, Colour)> = Cell::all()
            .filter_map(|cell| match self.board.at(cell)?.kind {
                Kind::Gem(colour) => Some((cell, colour)),
                _ => None,
            })
            .collect();
        let lit: Vec<Cell> = Cell::all().filter(special).collect();

        if self.moves == 0 || lit.len() >= SPARES || plain.is_empty() {
            self.score += self.moves * self.skill.worth * SPARE_WORTH;
            self.moves = 0;
            if lit.is_empty() {
                self.win_level();
            } else {
                let blast = self.board.blast(&lit, None);
                self.clear(&blast, &[]);
            }
            return;
        }

        let pick = (self.random.unit() * plain.len() as f32) as usize;
        let (cell, colour) = plain[pick.min(plain.len() - 1)];
        let kind = match self.moves % 3 {
            0 => Kind::Burst(colour),
            1 => Kind::Beam(colour, Line::Across),
            _ => Kind::Beam(colour, Line::Down),
        };
        self.board.set(cell, kind);
        self.moves -= 1;
        self.score += self.skill.worth * SPARE_WORTH;
        self.events.push(Event::Spared { cell });
    }

    fn win_level(&mut self) {
        self.score += LEVEL_WORTH * self.skill.worth;
        self.events.push(Event::LevelWon { level: self.level });
        if self.level + 1 == LEVELS.len() {
            self.won = true;
            self.events.push(Event::GameWon);
            self.phase = Phase::Over { age: 0.0 };
        } else {
            self.phase = Phase::LevelWon { age: 0.0 };
        }
    }

    fn run_out(&mut self) {
        self.hand.put_down();
        self.queued = None;
        self.events.push(Event::OutOfMoves);
        if self.hearts > 0 {
            self.hearts -= 1;
            self.events.push(Event::HeartLost { left: self.hearts });
        }
        if self.hearts == 0 {
            self.events.push(Event::GameOver);
            self.phase = Phase::Over { age: 0.0 };
        } else {
            self.phase = Phase::OutOfMoves { age: 0.0 };
        }
    }
}
