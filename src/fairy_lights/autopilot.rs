//! Players made of code, for tests, captures and tuning. Each drags bulbs with the mouse. Each
//! knows a good move, and sometimes makes another. They cannot tell how hard a tangle is to
//! think out.

use macroquad::math::{Vec2, vec2};

use super::tangle::FIELD;
use super::world::{Input, Phase, World};
use crate::shared::random::Random;

#[derive(Debug, Clone)]
pub struct Player {
    random: Random,
    /// Seconds spent thinking before a move.
    think: f32,
    /// How fast the mouse goes, in units a second.
    pace: f32,
    /// How often a move is a wrong one.
    slips: f32,
    rested: f32,
    pointer: Vec2,
    /// The bulb being moved, where it is going, and whether the button is down.
    errand: Option<(usize, Vec2, bool)>,
}

impl Player {
    fn new(seed: u64, think: f32, pace: f32, slips: f32) -> Self {
        Self {
            random: Random::new(seed ^ 0xfa17),
            think,
            pace,
            slips,
            rested: 0.0,
            pointer: FIELD / 2.0,
            errand: None,
        }
    }

    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self::new(seed, 0.5, 900.0, [0.2, 0.2, 0.25, 0.25, 0.2][i])
    }

    /// A small child: slow, and wrong two times in five.
    pub fn clumsy(seed: u64) -> Self {
        Self::new(seed, 1.6, 300.0, 0.4)
    }

    /// Someone who never gets anywhere.
    pub fn hopeless(seed: u64) -> Self {
        Self::new(seed, 0.1, 2_000.0, 1.0)
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        const STEP: f32 = 1.0 / 60.0;
        if world.phase != Phase::Untangling {
            self.errand = None;
            self.rested = 0.0;
            return Input::default();
        }
        let Some((bulb, to, down)) = self.errand else {
            self.rested += STEP;
            if self.rested > self.think {
                self.rested = 0.0;
                self.errand = self.choose(world).map(|(bulb, to)| (bulb, to, false));
            }
            return self.input(false, false);
        };

        let goal = if down { to } else { world.bulbs[bulb].at };
        self.pointer = self.pointer.move_towards(goal, self.pace * STEP);
        if self.pointer != goal {
            return self.input(false, down);
        }
        if down {
            self.errand = None;
            return self.input(false, false);
        }
        self.errand = Some((bulb, to, true));
        self.input(true, true)
    }

    fn input(&self, press: bool, button: bool) -> Input {
        Input {
            pointer: Some(self.pointer),
            press,
            button,
            ..Input::default()
        }
    }

    fn choose(&mut self, world: &World) -> Option<(usize, Vec2)> {
        if self.random.unit() >= self.slips {
            return world.advice();
        }
        let loose: Vec<usize> = (0..world.bulbs.len())
            .filter(|&bulb| !world.bulbs[bulb].nailed)
            .collect();
        let bulb = loose[(self.random.unit() * loose.len() as f32) as usize];
        let to = vec2(
            self.random.range(0.0, FIELD.x),
            self.random.range(0.0, FIELD.y),
        );
        Some((bulb, to))
    }
}
