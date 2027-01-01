//! Players made of code, for tests, captures and tuning. Each knows a list that works, and
//! sometimes writes another first. They cannot tell how hard a picture is to think out.

use super::order::Order;
use super::world::{Edit, Input, Phase, World};
use crate::shared::random::Random;

#[derive(Debug, Clone)]
pub struct Player {
    random: Random,
    /// Seconds from one press to the next.
    beat: f32,
    /// How often a list has a mistake in it.
    slips: f32,
    rested: f32,
    /// What this player means to write, and for which try at which picture.
    plan: Vec<Order>,
    planned: Option<(usize, u32, u32)>,
}

impl Player {
    fn new(seed: u64, beat: f32, slips: f32) -> Self {
        Self {
            random: Random::new(seed ^ 0x54a1),
            beat,
            slips,
            rested: 0.0,
            plan: Vec::new(),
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
            self.plan = world.answer().to_vec();
            if self.random.unit() < self.slips {
                self.spoil();
            }
        }
        Input {
            edit: Some(self.next(world)),
        }
    }

    /// Gets one of the lengths wrong.
    fn spoil(&mut self) {
        let forwards: Vec<usize> = (0..self.plan.len())
            .filter(|&at| matches!(self.plan[at], Order::Forward(_)))
            .collect();
        let at = forwards[(self.random.unit() * forwards.len() as f32) as usize];
        if let Order::Forward(long) = &mut self.plan[at] {
            *long = if *long > 4 { *long - 1 } else { *long + 1 };
        }
    }

    /// The next press that brings the list nearer to the plan.
    fn next(&self, world: &World) -> Edit {
        let (list, plan) = (&world.list, &self.plan);
        let same = list.iter().zip(plan).take_while(|(a, b)| a == b).count();
        if same == plan.len() && list.len() == same {
            return Edit::Go;
        }
        let (has, wants) = (list.get(same), plan.get(same));
        let in_place = |at: usize, edit: Edit| {
            if world.cursor == at {
                edit
            } else {
                Edit::Pick(at)
            }
        };
        match (has, wants) {
            // The right order with the wrong number.
            (Some(Order::Forward(_)), Some(&Order::Forward(long))) => {
                in_place(same + 1, Edit::Length(long))
            }
            (Some(Order::Left(_)), Some(&Order::Left(angle)))
            | (Some(Order::Right(_)), Some(&Order::Right(angle))) => {
                in_place(same + 1, Edit::Angle(angle))
            }
            (Some(Order::Repeat(_)), Some(&Order::Repeat(times))) => {
                in_place(same + 1, Edit::Times(times))
            }
            // Only a Repeat's own End may be in the way, and it goes on ahead.
            (Some(Order::End) | None, Some(&wanted)) => in_place(
                same,
                match wanted {
                    Order::Forward(_) => Edit::Forward,
                    Order::Left(_) => Edit::Left,
                    Order::Right(_) => Edit::Right,
                    Order::Repeat(times) => Edit::Loop(times),
                    Order::End => Edit::Clear,
                },
            ),
            _ => in_place(same + 1, Edit::Rub),
        }
    }
}
