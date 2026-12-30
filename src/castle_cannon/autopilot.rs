//! Players made of code, for tests, captures and tuning. Each knows a good shot, misses it
//! by design, and misses by less each time, as someone does who watches the last path.

use super::world::{Aim, Input, Phase, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// The usual first error, in degrees and in points of power.
    error: (f32, f32),
    /// The share of the error left after each shot, and the least it falls to.
    learns: f32,
    least: f32,
    /// Seconds spent looking before a shot.
    look: f32,
    /// Whether it waits for a riding flag.
    times: bool,
}

impl Player {
    /// Someone at home at a skill level: better players at the harder ones.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            error: (14.0, [26.0, 25.0, 24.0, 22.0, 20.0][i]),
            learns: [0.82, 0.8, 0.77, 0.74, 0.7][i],
            least: [0.3, 0.26, 0.22, 0.19, 0.16][i],
            look: 1.6,
            times: true,
        }
    }

    /// A small child: a long way out at first, and slow to put it right.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            error: (22.0, 34.0),
            learns: 0.9,
            least: 0.4,
            look: 2.0,
            times: false,
        }
    }

    /// Where this player points for its next shot.
    fn target(&self, world: &World) -> Aim {
        let good = world.answer().unwrap_or(Aim {
            angle: 45.0,
            power: 75.0,
        });
        let left = self.learns.powi(world.fired as i32).max(self.least);
        let turn = (world.castle as i64) * 1_000 + i64::from(world.fired) * 4;
        let miss = |k: i64| (hash(self.seed, turn + k) * 2.0 - 1.0) * left;
        Aim {
            angle: (good.angle + miss(0) * self.error.0)
                .round()
                .clamp(5.0, 85.0),
            power: (good.power + miss(1) * self.error.1)
                .round()
                .clamp(20.0, 100.0),
        }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        if world.phase != Phase::Aiming {
            return Input::default();
        }
        let target = self.target(world);
        // Holds a key while far away, and taps it when near.
        let tap = ((world.phase_time * 60.0).round() as u32).is_multiple_of(5);
        let press = |off: f32| {
            if off == 0.0 || (off.abs() < 8.0 && !tap) {
                0.0
            } else {
                off.signum()
            }
        };
        let raise = press(target.angle - world.aim.angle);
        let push = press(target.power - world.aim.power);

        let ready = world.aim == target && world.phase_time > self.look;
        let waits = self.times && world.flag_moves() && world.phase_time < self.look + 4.0;
        Input {
            raise,
            push,
            aim: None,
            fire: ready && (!waits || world.would_hit()),
        }
    }
}
