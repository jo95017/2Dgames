//! Players made of code, for tests, captures and tuning. Each plays with the mouse.

use std::collections::{HashMap, VecDeque};

use super::board::{Board, Kind, Move, Side, Square};
use super::lesson::Goal;
use super::opponent;
use super::world::{Input, Phase, World};
use crate::shared::random::Random;

#[derive(Debug, Clone)]
pub struct Player {
    random: Random,
    /// Seconds from one click to the next.
    beat: f32,
    /// How well this player plays, from 1 to 5. 0 is any move at all.
    strength: u8,
    rested: f32,
    /// The move being made, until the board changes.
    plan: Option<(Board, Move)>,
}

impl Player {
    fn new(seed: u64, beat: f32, strength: u8) -> Self {
        Self {
            random: Random::new(seed ^ 0xc4e55),
            beat,
            strength,
            rested: 0.0,
            plan: None,
        }
    }

    /// Someone who plays better than the barbarians at a skill level, as far as that goes.
    pub fn steady(level: u8, seed: u64) -> Self {
        Self::new(seed, 0.4, (level + 2).min(5))
    }

    /// Someone who moves anything anywhere.
    pub fn hopeless(seed: u64) -> Self {
        Self::new(seed, 0.1, 0)
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        self.rested += 1.0 / 60.0;
        if !matches!(world.phase, Phase::Turn | Phase::Promoting) || self.rested < self.beat {
            return Input::default();
        }
        self.rested = 0.0;
        let next = match &self.plan {
            Some((board, next)) if *board == world.board => *next,
            _ => {
                let next = self.choose(world);
                self.plan = Some((world.board.clone(), next));
                next
            }
        };
        if world.phase == Phase::Promoting {
            return Input {
                promote: next.promote.or(Some(Kind::Queen)),
                ..Input::default()
            };
        }
        let at = if world.picked == Some(next.from) {
            next.to
        } else {
            next.from
        };
        Input {
            click: Some(at),
            ..Input::default()
        }
    }

    fn choose(&mut self, world: &World) -> Move {
        let board = &world.board;
        let moves = board.legal_moves();
        if let Some(stage) = world.lesson_stage() {
            return match stage.goal {
                Goal::TakeAll => toward_a_barbarian(board).unwrap_or(moves[0]),
                Goal::Race => self.race(board, &moves),
                Goal::Mate => moves
                    .iter()
                    .copied()
                    .find(|&next| {
                        let after = board.after(next);
                        after.is_in_check(after.turn) && after.legal_moves().is_empty()
                    })
                    .unwrap_or(moves[0]),
                Goal::Escape => moves[0],
            };
        }
        let seed = u64::from(self.random.unit().to_bits());
        if self.strength == 0 {
            return moves[(self.random.unit() * moves.len() as f32) as usize];
        }
        opponent::choose(board, std::slice::from_ref(board), self.strength, seed)
    }

    /// Takes what it can, and otherwise pushes the pawn that is nearest to the far side.
    fn race(&mut self, board: &Board, moves: &[Move]) -> Move {
        let eager = |next: &Move| {
            let taken = board.taken_by(*next).is_some();
            let risky = board.after(*next).is_attacked(next.to, Side::Barbarians);
            let far = i32::from(next.to / 8);
            far + 4 * i32::from(taken) - 5 * i32::from(risky)
                + 20 * i32::from(next.promote.is_some())
        };
        let best = moves.iter().map(eager).max().unwrap_or(0);
        let good: Vec<Move> = moves.iter().copied().filter(|m| eager(m) == best).collect();
        good[(self.random.unit() * good.len() as f32) as usize]
    }
}

/// The first move of the shortest way to take something that stands still.
fn toward_a_barbarian(board: &Board) -> Option<Move> {
    let mut first: HashMap<Square, Move> = HashMap::new();
    let mut queue = VecDeque::from([(board.clone(), None)]);
    while let Some((now, begun)) = queue.pop_front() {
        for next in now.legal_moves() {
            let step = begun.unwrap_or(next);
            if now.taken_by(next).is_some() {
                return Some(step);
            }
            if first.insert(next.to, step).is_none() {
                queue.push_back((now.after(next).with_turn(Side::Romans), Some(step)));
            }
        }
    }
    None
}
