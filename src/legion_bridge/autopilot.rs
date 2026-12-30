//! Players made of code, for tests, captures and tuning. They think for a while, and get
//! some answers wrong by design.

use super::world::{Input, Phase, World};
use crate::shared::random::hash;

/// Seconds between one key and the next.
const KEY: f32 = 0.35;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// The usual time to think, in seconds.
    think: f32,
    /// The share of answers that are wrong.
    wrong: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            think: [5.0, 5.0, 6.0, 6.0, 8.0][i],
            wrong: [0.08, 0.08, 0.09, 0.1, 0.1][i],
        }
    }

    /// A small child, who counts slowly and is often one out.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            think: 10.0,
            wrong: 0.28,
        }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        let answer = match (world.phase, world.numeral()) {
            (Phase::Asking, _) => world.sum().answer,
            (Phase::Bonus, Some(numeral)) => numeral.value,
            _ => return Input::default(),
        };
        // The moment a sum was asked tells it from every other.
        let asked = ((world.time - world.phase_time) * 60.0).round() as i64;
        let think = self.think * (0.5 + hash(self.seed, asked * 2));
        if world.phase_time < think || world.since_key < KEY {
            return Input::default();
        }
        let answer = if hash(self.seed, asked * 2 + 1) < self.wrong {
            answer + 1
        } else {
            answer
        };
        let text = answer.to_string();
        match text.as_bytes().get(world.typed().len()) {
            Some(byte) => Input {
                digit: Some(byte - b'0'),
                ..Input::default()
            },
            None => Input {
                enter: true,
                ..Input::default()
            },
        }
    }
}
