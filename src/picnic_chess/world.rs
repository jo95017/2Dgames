//! A whole game: against the barbarians, between two people, or a lesson.

use std::sync::{Arc, OnceLock};
use std::thread;

use super::board::{Board, Kind, Move, PROMOTIONS, Piece, Side, Square, file, row};
use super::events::{Event, Why};
use super::lesson::{Stage, Standing, stages};
use super::opponent;
use super::skill::Skill;
pub use crate::shared::keys::Way;
use crate::shared::random::Random;

/// Seconds before the first move, for a piece to move, and that an ending is shown.
pub const READY: f32 = 1.0;
pub const MOVING: f32 = 0.4;
pub const SHOWN: f32 = 4.5;
/// Seconds that the barbarians take to answer, however quickly they have thought of it.
const THINKING: f32 = 1.0;
/// Seconds that a finished stage of a lesson is shown, and one that must be tried again.
const STAGE: f32 = 1.8;

/// Points before the skill level multiplies them: for winning, for each pawn's worth of the
/// player's own pieces still there at the end of a win, and for a draw.
const WIN: u32 = 300;
const KEPT: u32 = 10;
const DRAW: u32 = 100;

/// Hundredths of a pawn. A move that loses this much more than it need is warned of.
const PIECE: i32 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Play,
    Two,
    Lesson(Kind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The side that won.
    Checkmate(Side),
    Stalemate,
    /// The same position for the third time.
    Repetition,
    /// Fifty moves each with no pawn moved and nothing taken.
    FiftyMoves,
    TooFewPieces,
    LessonDone,
}

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub click: Option<Square>,
    /// Moves the keys' square. Up is away from the Romans.
    pub way: Option<Way>,
    /// Picks up or puts down on the keys' square.
    pub confirm: bool,
    /// Puts back whatever is in the hand.
    pub cancel: bool,
    /// Takes back a move.
    pub back: bool,
    /// What a pawn at the far side becomes.
    pub promote: Option<Kind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Ready,
    /// Somebody at the keyboard may move.
    Turn,
    /// They are to say what a pawn becomes.
    Promoting,
    /// A piece is on its way.
    Moving,
    /// The barbarians are thinking.
    Thinking,
    /// A stage of a lesson is done, or must be tried again.
    Between,
    Over,
}

/// A position that can be gone back to.
#[derive(Debug, Clone)]
struct Before {
    board: Board,
    taken: usize,
    last: Option<Move>,
}

#[derive(Debug, Clone)]
pub struct World {
    pub mode: Mode,
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    pub board: Board,
    /// The square that the keys are on.
    pub cursor: Square,
    /// The piece in the hand.
    pub picked: Option<Square>,
    /// The last move that was made.
    pub last: Option<Move>,
    /// A move that was warned of, and the piece it would lose.
    pub warning: Option<(Move, Square)>,
    pub ending: Option<Ending>,
    /// Moves that can still be taken back. None is as many as you like.
    pub take_backs: Option<u32>,
    /// Which stage of a lesson, from 0.
    pub stage: usize,
    /// Everybody at the picnic, in the order that they went.
    taken: Vec<Piece>,
    past: Vec<Before>,
    /// A pawn's move to the far side, until the player says what it becomes.
    promoting: Option<Move>,
    /// How the stage stood after the last move.
    standing: Standing,
    /// Where the barbarians' answer will be, once they have one.
    answer: Arc<OnceLock<Move>>,
    random: Random,
    events: Vec<Event>,
}

impl World {
    /// A game against the barbarians.
    pub fn new(level: u8, seed: u64) -> Self {
        Self::from_board(level, seed, Board::start())
    }

    /// The same from any position, for tests and pictures.
    pub fn from_board(level: u8, seed: u64, board: Board) -> Self {
        Self::begin(Mode::Play, level, seed, board)
    }

    /// A game between two people.
    pub fn two() -> Self {
        Self::two_from_board(Board::start())
    }

    pub fn two_from_board(board: Board) -> Self {
        Self::begin(Mode::Two, 1, 0, board)
    }

    pub fn lesson(kind: Kind, seed: u64) -> Self {
        Self::begin(Mode::Lesson(kind), 1, seed, stages(kind)[0].board())
    }

    fn begin(mode: Mode, level: u8, seed: u64, board: Board) -> Self {
        let skill = Skill::new(level);
        Self {
            mode,
            skill,
            phase: Phase::Ready,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            cursor: board.king(board.turn).unwrap_or(0),
            board,
            picked: None,
            last: None,
            warning: None,
            ending: None,
            take_backs: if mode == Mode::Play {
                skill.take_backs
            } else {
                None
            },
            stage: 0,
            taken: Vec::new(),
            past: Vec::new(),
            promoting: None,
            standing: Standing::Going,
            answer: Arc::default(),
            random: Random::new(seed ^ u64::from(level) << 40),
            events: vec![Event::Started],
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        self.phase == Phase::Over && self.phase_time > SHOWN
    }

    /// Whether the player won. Between two people somebody always does well.
    pub fn is_won(&self) -> bool {
        match self.ending {
            Some(Ending::Checkmate(side)) => self.mode == Mode::Two || side == Side::Romans,
            Some(Ending::LessonDone) => true,
            Some(_) => self.mode == Mode::Two,
            None => false,
        }
    }

    /// The stage of a lesson that is on the board.
    pub fn lesson_stage(&self) -> Option<&'static Stage> {
        match self.mode {
            Mode::Lesson(kind) => stages(kind).get(self.stage),
            _ => None,
        }
    }

    /// A side's pieces that have gone to the picnic.
    pub fn taken(&self, side: Side) -> Vec<Kind> {
        let theirs = self.taken.iter().filter(|piece| piece.side == side);
        theirs.map(|piece| piece.kind).collect()
    }

    /// Where the piece in the hand can go, at the skills that show it.
    pub fn shown(&self) -> Vec<Square> {
        let Some(from) = self.picked else {
            return Vec::new();
        };
        if self.mode == Mode::Play && !self.skill.shows {
            return Vec::new();
        }
        let moves = self.board.legal_moves().into_iter();
        let mut squares: Vec<Square> = moves
            .filter(|next| next.from == from)
            .map(|next| next.to)
            .collect();
        // A promotion is four moves to one square.
        squares.dedup();
        squares
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Ready if self.phase_time > READY => self.next_turn(),
            Phase::Turn => self.answer(input),
            Phase::Promoting => {
                if input.cancel {
                    self.promoting = None;
                    self.enter(Phase::Turn);
                } else if let Some(kind) = input.promote.filter(|kind| PROMOTIONS.contains(kind))
                    && let Some(next) = self.promoting.take()
                {
                    self.enter(Phase::Turn);
                    self.attempt(Move {
                        promote: Some(kind),
                        ..next
                    });
                }
            }
            Phase::Moving if self.phase_time > MOVING => self.next_turn(),
            Phase::Thinking if self.phase_time > THINKING => {
                // It is there long before this, or on a very slow computer soon after.
                let next = *self.answer.wait();
                self.play(next);
            }
            Phase::Between if self.phase_time > STAGE => self.next_stage(),
            Phase::Over if input.back && self.phase_time < SHOWN => self.take_back(),
            _ => {}
        }
    }

    // --- at the keyboard -----------------------------------------------------------------

    fn answer(&mut self, input: &Input) {
        if input.back {
            self.take_back();
        } else if input.cancel {
            self.put_back();
        } else if let Some(at) = input.click.filter(|&at| at < 64) {
            self.cursor = at;
            self.touch(at);
        } else if input.confirm {
            self.touch(self.cursor);
        } else if let Some(way) = input.way {
            let (dx, dy) = match way {
                Way::Up => (0, 1),
                Way::Down => (0, -1),
                Way::Left => (-1, 0),
                Way::Right => (1, 0),
            };
            let along = (file(self.cursor) + dx).clamp(0, 7);
            let up = (row(self.cursor) + dy).clamp(0, 7);
            self.cursor = (up * 8 + along) as Square;
            self.events.push(Event::Pointed { at: self.cursor });
        }
    }

    fn put_back(&mut self) {
        if let Some(at) = self.picked.take() {
            self.events.push(Event::PutBack { at });
        }
    }

    fn touch(&mut self, at: Square) {
        let mine = self.board.at(at).is_some_and(|p| p.side == self.board.turn);
        match self.picked {
            Some(from) if from == at => self.put_back(),
            // Another of one's own is picked up instead.
            _ if mine => {
                self.picked = Some(at);
                self.events.push(Event::PickedUp { at });
            }
            Some(from) => self.try_to(from, at),
            None => self.events.push(Event::NotYours { at }),
        }
    }

    fn try_to(&mut self, from: Square, to: Square) {
        self.picked = None;
        let moves = self.board.legal_moves();
        let ways: Vec<Move> = moves
            .into_iter()
            .filter(|next| (next.from, next.to) == (from, to))
            .collect();
        match ways[..] {
            [] => {
                let next = Move {
                    from,
                    to,
                    promote: None,
                };
                let why = self.why_not(next);
                self.warning = None;
                self.events.push(Event::NotAllowed { next, why });
            }
            [next] => self.attempt(next),
            [next, ..] => {
                self.promoting = Some(next);
                self.enter(Phase::Promoting);
                self.events.push(Event::Choosing);
            }
        }
    }

    fn why_not(&self, next: Move) -> Why {
        let board = &self.board;
        let fits = |other: &Move| (other.from, other.to) == (next.from, next.to);
        if board.moves_by_pattern().iter().any(fits) {
            return if board.is_in_check(board.turn) {
                Why::StillInCheck
            } else {
                Why::IntoCheck
            };
        }
        let (dx, dy) = (
            file(next.to) - file(next.from),
            row(next.to) - row(next.from),
        );
        let straight = dx == 0 || dy == 0;
        let slanting = dx.abs() == dy.abs();
        let blocked = match board.at(next.from).map(|piece| piece.kind) {
            Some(Kind::King) if dy == 0 && dx.abs() == 2 => return Why::NoCastling,
            Some(Kind::Rook) => straight,
            Some(Kind::Bishop) => slanting,
            Some(Kind::Queen) => straight || slanting,
            Some(Kind::Pawn) if dx == 0 => {
                let onward = board.turn.onward();
                let first = board.turn.home() + onward;
                dy == onward || (dy == 2 * onward && row(next.from) == first)
            }
            _ => false,
        };
        if blocked {
            Why::InTheWay
        } else {
            Why::NotItsWay
        }
    }

    /// Plays a move, unless there ought to be a warning first.
    fn attempt(&mut self, next: Move) {
        let warned = self
            .warning
            .take()
            .is_some_and(|(before, _)| before == next);
        if self.mode == Mode::Play
            && self.skill.warns
            && !warned
            && let Some(at) = opponent::blunder(&self.board, next, PIECE)
        {
            self.warning = Some((next, at));
            self.events.push(Event::Warned { next, at });
            return;
        }
        self.play(next);
    }

    /// Goes back to the player's turn before this one.
    fn take_back(&mut self) {
        let mine = |before: &Before| self.mode == Mode::Two || before.board.turn == Side::Romans;
        let to = self.past.iter().rposition(mine);
        let (Some(to), true) = (to, self.take_backs != Some(0)) else {
            self.events.push(Event::CannotTakeBack);
            return;
        };
        let Before { board, taken, last } = self.past[to].clone();
        self.past.truncate(to);
        self.board = board;
        self.last = last;
        self.taken.truncate(taken);
        self.take_backs = self.take_backs.map(|left| left - 1);
        self.picked = None;
        self.warning = None;
        self.ending = None;
        self.score = 0;
        self.enter(Phase::Turn);
        self.events.push(Event::TookBack);
    }

    // --- moves ---------------------------------------------------------------------------

    fn play(&mut self, next: Move) {
        let Some(piece) = self.board.at(next.from) else {
            return;
        };
        self.past.push(Before {
            board: self.board.clone(),
            taken: self.taken.len(),
            last: self.last,
        });
        let side = piece.side;
        self.events.push(Event::Moved { side, piece, next });
        if let Some(at) = self.board.taken_by(next)
            && let Some(piece) = self.board.at(at)
        {
            self.taken.push(piece);
            self.events.push(Event::Taken { at, piece });
        }
        if let Some((from, to)) = self.board.castles(next) {
            self.events.push(Event::Castled { from, to });
        }
        if let Some(kind) = next.promote {
            self.events.push(Event::Promoted { at: next.to, kind });
        }

        self.board = self.board.after(next);
        self.last = Some(next);
        self.picked = None;
        self.warning = None;
        let side = self.board.turn;
        if self.board.is_in_check(side) {
            self.events.push(Event::Check { side });
        }
        if let Some(stage) = self.lesson_stage() {
            self.standing = stage.standing(&self.board, next);
            if self.standing == Standing::Going && !stage.is_battle() {
                self.board = self.board.clone().with_turn(Side::Romans);
            }
        }
        self.enter(Phase::Moving);
    }

    /// What comes after a move, or at the start.
    fn next_turn(&mut self) {
        match self.standing {
            Standing::Going => {}
            Standing::Done | Standing::Spoilt => {
                self.events.push(if self.standing == Standing::Done {
                    Event::StageDone
                } else {
                    Event::StageAgain
                });
                self.enter(Phase::Between);
                return;
            }
        }
        if let Some(ending) = self.find_ending() {
            self.finish(ending);
        } else if self.mode == Mode::Two || self.board.turn == Side::Romans {
            self.enter(Phase::Turn);
        } else {
            self.think();
            self.enter(Phase::Thinking);
        }
    }

    /// Sets the barbarians thinking, out of the way of the picture.
    fn think(&mut self) {
        let answer = Arc::new(OnceLock::new());
        self.answer = Arc::clone(&answer);
        let board = self.board.clone();
        let mut past: Vec<Board> = self
            .past
            .iter()
            .map(|before| before.board.clone())
            .collect();
        past.push(board.clone());
        let level = self.skill.level;
        let seed = u64::from(self.random.unit().to_bits());
        thread::spawn(move || {
            // Nobody else writes here, so it is always empty.
            let _ = answer.set(opponent::choose(&board, &past, level, seed));
        });
    }

    fn find_ending(&self) -> Option<Ending> {
        if matches!(self.mode, Mode::Lesson(_)) {
            return None;
        }
        let board = &self.board;
        if board.legal_moves().is_empty() {
            return Some(if board.is_in_check(board.turn) {
                Ending::Checkmate(board.turn.other())
            } else {
                Ending::Stalemate
            });
        }
        let before = |old: &&Before| old.board.is_same_position(board);
        if board.has_too_few() {
            Some(Ending::TooFewPieces)
        } else if self.past.iter().filter(before).count() >= 2 {
            Some(Ending::Repetition)
        } else if board.quiet >= 100 {
            Some(Ending::FiftyMoves)
        } else {
            None
        }
    }

    fn finish(&mut self, ending: Ending) {
        self.ending = Some(ending);
        if self.mode == Mode::Play {
            let pieces = self.board.pieces();
            let kept: u32 = pieces
                .filter(|(_, piece)| piece.side == Side::Romans)
                .map(|(_, piece)| piece.kind.worth())
                .sum();
            self.score = self.skill.points()
                * match ending {
                    Ending::Checkmate(Side::Romans) => WIN + KEPT * kept,
                    Ending::Checkmate(Side::Barbarians) => 0,
                    _ => DRAW,
                };
        }
        self.enter(Phase::Over);
        self.events.push(Event::Over { ending });
    }

    /// On to the next stage of a lesson, or back to the beginning of this one.
    fn next_stage(&mut self) {
        if self.standing == Standing::Done {
            self.stage += 1;
        }
        self.standing = Standing::Going;
        self.past.clear();
        self.taken.clear();
        self.last = None;
        match self.lesson_stage() {
            Some(stage) => {
                self.board = stage.board();
                self.enter(Phase::Ready);
                self.events.push(Event::Started);
            }
            None => self.finish(Ending::LessonDone),
        }
    }
}
