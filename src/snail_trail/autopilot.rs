//! Players made of code, for tests, captures and tuning. Each knows a programme that works,
//! and sometimes writes another first. They cannot tell how hard a picture is to think out.

use super::code;
use super::order::Order;
use super::world::{Edit, Input, Phase, World};
use crate::shared::random::Random;

#[derive(Debug, Clone)]
pub struct Player {
    random: Random,
    /// Seconds from one press to the next.
    beat: f32,
    /// How often a programme has a mistake in it.
    slips: f32,
    rested: f32,
    /// What this player means to write, and for which try at which picture.
    plan: String,
    planned: Option<(usize, u32, u32)>,
}

impl Player {
    fn new(seed: u64, beat: f32, slips: f32) -> Self {
        Self {
            random: Random::new(seed ^ 0x54a1),
            beat,
            slips,
            rested: 0.0,
            plan: String::new(),
            planned: None,
        }
    }

    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self::new(seed, 0.35, [0.2, 0.3, 0.4, 0.4, 0.45][i])
    }

    /// A small child: slow, and wrong more often than right.
    pub fn clumsy(seed: u64) -> Self {
        Self::new(seed, 1.2, 0.6)
    }

    /// Someone who never gets anywhere.
    pub fn hopeless(seed: u64) -> Self {
        Self::new(seed, 0.1, 1.0)
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        self.rested += 1.0 / 60.0;
        if world.phase != Phase::Writing || self.rested < self.beat {
            return Input::default();
        }
        self.rested = 0.0;
        let now = (world.number, world.lettuces, world.failures);
        if self.planned != Some(now) {
            self.planned = Some(now);
            let mut plan = world.answer().to_vec();
            if self.random.unit() < self.slips {
                self.spoil(&mut plan);
            }
            self.plan = code::write(&plan);
        }
        Input {
            edit: Some(self.next(world)),
        }
    }

    /// Gets one of the lengths wrong.
    fn spoil(&mut self, plan: &mut [Order]) {
        let forwards: Vec<usize> = (0..plan.len())
            .filter(|&at| matches!(plan[at], Order::Forward(_)))
            .collect();
        let at = forwards[(self.random.unit() * forwards.len() as f32) as usize];
        if let Order::Forward(long) = &mut plan[at] {
            *long = if *long > 4 { *long - 1 } else { *long + 1 };
        }
    }

    /// The next press that brings the programme nearer to the plan. What is wrong is rubbed out
    /// where it stands, and the rest is left alone.
    fn next(&self, world: &World) -> Edit {
        let (code, plan) = (world.code.as_bytes(), self.plan.as_bytes());
        if code == plan {
            return Edit::Go;
        }
        let same = code.iter().zip(plan).take_while(|(a, b)| a == b).count();
        let (code, plan) = (&code[same..], &plan[same..]);
        let after = code.iter().rev().zip(plan.iter().rev());
        let after = after.take_while(|(a, b)| a == b).count();
        let wrong = code.len() - after;
        if world.cursor != same + wrong {
            Edit::Pick(same + wrong)
        } else if wrong > 0 {
            Edit::Rub
        } else {
            Edit::Type(char::from(plan[0]))
        }
    }
}
