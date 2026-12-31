//! Players made of code, for tests, captures and tuning. Each knows a good move, and sometimes
//! makes another. They cannot tell how hard a wall is to think out.

use super::board::WAYS;
use super::solver;
use super::world::{Input, Phase, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// Seconds from one move to the next.
    beat: f32,
    /// How often a move is a wrong one.
    slips: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            beat: [0.7, 0.6, 0.6, 0.6, 0.6][i],
            slips: [0.15, 0.2, 0.25, 0.25, 0.25][i],
        }
    }

    /// A small child: slow, and wrong two times in five.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            beat: 1.6,
            slips: 0.4,
        }
    }

    /// Someone who never gets anywhere.
    pub fn hopeless(seed: u64) -> Self {
        Self {
            seed,
            beat: 0.1,
            slips: 1.0,
        }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        const STEP: f32 = 1.0 / 60.0;
        let beats = |time: f32| (time / self.beat) as i64;
        let beat = beats(world.time);
        if world.phase != Phase::Sliding || beat == beats(world.time - STEP) {
            return Input::default();
        }
        let slide = if hash(self.seed, beat * 2) < self.slips {
            Some(WAYS[(hash(self.seed, beat * 2 + 1) * 4.0) as usize % 4])
        } else {
            solver::next(&world.board)
        };
        Input {
            slide,
            ..Input::default()
        }
    }
}
