//! Players made of code, for tests, captures and tuning. What they know is chance, so they
//! cannot tell how hard the facts are.

use super::facts::{self, Clue};
use super::world::{Input, Phase, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// Seconds from one thing to the next.
    beat: f32,
    /// How often a clue tells it the country.
    knows: f32,
    /// How often it answers before it knows.
    hasty: f32,
    /// How often it is still wrong when it has seen everything.
    lost: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            beat: [3.0, 2.6, 2.2, 1.8, 1.4][i],
            knows: 0.4,
            hasty: 0.0,
            lost: 0.02,
        }
    }

    /// A small child, who knows a little and is sometimes hasty.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            beat: 4.0,
            knows: 0.2,
            hasty: 0.03,
            lost: 0.05,
        }
    }

    /// Someone who only ever guesses.
    pub fn hopeless(seed: u64) -> Self {
        Self {
            seed,
            beat: 0.6,
            knows: 0.0,
            hasty: 1.0,
            lost: 1.0,
        }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        const STEP: f32 = 1.0 / 60.0;
        let beats = |time: f32| (time / self.beat) as i64;
        let beat = beats(world.time);
        if beat == beats(world.time - STEP) {
            return Input::default();
        }
        if world.phase != Phase::Reading {
            return Input {
                next: true,
                ..Input::default()
            };
        }
        let chance = |salt: i64| hash(self.seed, beat * 8 + salt);
        // The same clue tells it the same each time it looks.
        let known = |i: usize| hash(self.seed, -((world.number * 16 + i) as i64)) < self.knows;
        let help = usize::from(world.is_swapped());
        let sure = (0..world.shown + help).any(known);
        let more = world.shown < world.clues.len();
        if sure || (!more && chance(1) >= self.lost) {
            answer(world.secret)
        } else if !more || chance(2) < self.hasty {
            answer(guess(world, chance(3)))
        } else {
            Input {
                more: true,
                ..Input::default()
            }
        }
    }
}

fn answer(country: usize) -> Input {
    Input {
        answer: Some(country),
        ..Input::default()
    }
}

/// Any country that is on offer. On the map, one on the right continent if it knows which.
fn guess(world: &World, chance: f32) -> usize {
    let continent = world.seen().contains(&Clue::Continent);
    let on_the_map =
        |country: &usize| !continent || facts::fits(Clue::Continent, world.secret, *country);
    let mut open: Vec<usize> = if world.is_swapped() {
        (0..facts::countries().len()).filter(on_the_map).collect()
    } else {
        world.page.clone()
    };
    open.retain(|country| !world.tried.contains(country));
    open.get((chance * open.len() as f32) as usize)
        .copied()
        .unwrap_or(world.secret)
}
