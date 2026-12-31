//! Players made of code, for tests, captures and tuning. They know every answer, so they
//! cannot tell how hard the facts are.

use super::case::sharpest;
use super::facts;
use super::world::{Input, Phase, Reply, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// Seconds from one thing to the next.
    beat: f32,
    /// How often a question is any old one, and not the sharpest.
    vague: f32,
    /// How often it guesses before it knows.
    hasty: f32,
    /// How often it tells the game something untrue.
    wrong: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            beat: [2.0, 1.6, 1.4, 0.7, 0.5][i],
            vague: [0.4, 0.3, 0.2, 0.15, 0.1][i],
            hasty: 0.0,
            wrong: 0.0,
        }
    }

    /// A small child, who asks what comes to mind, guesses early and is sometimes mistaken.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            beat: 3.0,
            vague: 1.0,
            hasty: 0.15,
            wrong: 0.1,
        }
    }

    /// Someone who only ever guesses.
    pub fn hopeless(seed: u64) -> Self {
        Self {
            seed,
            beat: 0.6,
            vague: 1.0,
            hasty: 1.0,
            wrong: 0.5,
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
        let chance = |salt: i64| hash(self.seed, beat * 8 + salt);
        let mine = (hash(self.seed, -(world.number as i64)) * world.wall.len() as f32) as usize;
        let animal = world.wall[mine].animal;
        let answer = |yes: bool| {
            Some(if yes != (chance(0) < self.wrong) {
                Reply::Yes
            } else {
                Reply::No
            })
        };

        let mut input = Input::default();
        match world.phase {
            Phase::Asking => return self.investigate(world, chance),
            Phase::Quizzing => {
                input.reply = world.quiz.and_then(|q| answer(facts::is(animal, q)));
            }
            Phase::Naming => input.reply = answer(world.named == Some(mine)),
            Phase::Showing => input.show = Some(mine),
            _ => input.next = true,
        }
        input
    }

    fn investigate(&self, world: &World, chance: impl Fn(i64) -> f32) -> Input {
        let any = |of: &[usize], salt: i64| {
            let i = (chance(salt) * of.len() as f32) as usize;
            of.get(i).copied()
        };
        let cards = |wanted: &dyn Fn(usize) -> bool| -> Vec<usize> {
            (0..world.wall.len())
                .filter(|&card| !world.wall[card].down && wanted(world.wall[card].animal))
                .collect()
        };
        let turn = cards(&|animal| !world.fits(animal)).first().copied();
        if turn.is_some() {
            return Input {
                turn,
                ..Input::default()
            };
        }

        let standing = cards(&|_| true);
        if standing.len() == 1 || world.questions_left == 0 || chance(1) < self.hasty {
            return Input {
                guess: any(&standing, 2),
                ..Input::default()
            };
        }
        let animals: Vec<usize> = standing.iter().map(|&c| world.wall[c].animal).collect();
        let useful: Vec<usize> = world
            .offered
            .iter()
            .copied()
            .filter(|&q| sharpest(&animals, &[q]).is_some())
            .collect();
        let ask = if chance(3) < self.vague {
            any(&useful, 4)
        } else {
            sharpest(&animals, &useful)
        };
        Input {
            ask,
            ..Input::default()
        }
    }
}
