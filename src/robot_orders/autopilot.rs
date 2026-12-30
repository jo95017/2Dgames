//! Players made of code, for tests, captures and tuning. Each knows what to write, and
//! sometimes writes it wrong. They cannot tell how hard a room is to think out.

use super::order::{Lists, Order};
use super::world::{Edit, Input, Phase, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// Seconds from one key to the next.
    beat: f32,
    /// How often a list has a mistake in it.
    slips: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            beat: 0.3,
            slips: [0.15, 0.25, 0.3, 0.4, 0.45][i],
        }
    }

    /// A small child: slow, and wrong more often than not.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            beat: 0.9,
            slips: 0.65,
        }
    }

    /// Someone who never gets it right.
    pub fn hopeless(seed: u64) -> Self {
        Self {
            seed,
            beat: 0.2,
            slips: 1.0,
        }
    }

    /// What this player means to write, with whatever is wrong in it.
    fn aim(&self, world: &World) -> Lists {
        let mut lists = world.answer().clone();
        let round = (world.number * 64 + world.batteries as usize * 16) as i64;
        let chance = |k: i64| hash(self.seed, (round + i64::from(world.failures)) * 4 + k);
        if chance(0) >= self.slips {
            return lists;
        }
        let list = &mut lists[0];
        let plain: Vec<usize> = (0..list.len())
            .filter(|&i| !matches!(list[i], Order::Repeat(_) | Order::End | Order::Call))
            .collect();
        let share = |k: i64, count: usize| (chance(k) * count as f32) as usize;
        match plain.get(share(1, plain.len())) {
            Some(&at) => {
                let others: Vec<Order> = world
                    .orders()
                    .iter()
                    .copied()
                    .filter(|&order| order != list[at] && !matches!(order, Order::Repeat(_)))
                    .collect();
                list[at] = others[share(2, others.len())];
            }
            // Nothing but calls and repeats: one is forgotten.
            None => {
                list.pop();
            }
        }
        lists
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        const STEP: f32 = 1.0 / 60.0;
        let beats = |time: f32| (time / self.beat) as u32;
        if world.phase != Phase::Writing || beats(world.time) == beats(world.time - STEP) {
            return Input::default();
        }
        Input {
            edit: Some(self.next_edit(world)),
        }
    }

    fn next_edit(&self, world: &World) -> Edit {
        let aim = self.aim(world);
        for (which, wanted) in aim.iter().enumerate() {
            let list = &world.lists[which];
            if list == wanted {
                continue;
            }
            if world.cursor != (which, list.len()) {
                return Edit::Pick(which, list.len());
            }
            return if wanted.starts_with(list) {
                Edit::Add(wanted[list.len()])
            } else {
                Edit::Rub
            };
        }
        Edit::Go
    }
}
