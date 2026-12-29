//! Players made of code, for tests, captures and tuning. Each foresees where the ball
//! will come down, with an error by design, and moves no quicker than a hand does.

use macroquad::math::{Vec2, vec2};

use super::ball::{BALL, aimed};
use super::world::{Input, Phase, World};
use super::{BAT_Y, LEFT, RIGHT};
use crate::shared::random::hash;

/// Seconds a player looks at a waiting ball before launching it.
const LOOK: f32 = 0.7;

/// Where on the bat a player means to meet the ball.
#[derive(Debug, Clone, Copy)]
enum Aim {
    /// Wherever sends it to a brick.
    Bricks,
    Anywhere,
    Middle,
}

#[derive(Debug, Clone)]
pub struct Player {
    seed: u64,
    /// Usual error in where the bat goes, in units.
    error: f32,
    /// Seconds to see that the ball has turned.
    delay: f32,
    /// Quickest the hand moves, in units a second.
    hand: f32,
    /// Share of returns that begin with a rush to the wrong place.
    muddle: f32,
    aim: Aim,
    /// Whether it plays with the arrow keys.
    keys: bool,
    seen: Vec2,
    since: f32,
}

impl Player {
    /// Someone at home at a skill level: better players at the harder ones.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            error: [34.0, 28.0, 22.0, 18.0, 15.0][i],
            delay: [0.4, 0.34, 0.3, 0.26, 0.22][i],
            hand: [700.0, 900.0, 1_100.0, 1_300.0, 1_500.0][i],
            muddle: 0.0,
            aim: Aim::Bricks,
            keys: false,
            seen: Vec2::ZERO,
            since: f32::INFINITY,
        }
    }

    /// A small child: slow to see, slow to move, often wrong, and content to get under it.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            error: 62.0,
            delay: 0.6,
            hand: 420.0,
            muddle: 0.15,
            aim: Aim::Middle,
            ..Self::steady(1, seed)
        }
    }

    /// Always gets the ball back, to nowhere in particular.
    pub fn aimless(seed: u64) -> Self {
        Self {
            error: 0.0,
            delay: 0.0,
            hand: 6_000.0,
            aim: Aim::Anywhere,
            ..Self::steady(1, seed)
        }
    }

    /// The same player at the arrow keys.
    pub fn with_keys(self) -> Self {
        Self { keys: true, ..self }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        const DT: f32 = 1.0 / 60.0;
        let first = world.balls.iter().map(|ball| ball.vel).next();
        let vel = first.unwrap_or_default();
        self.since += DT;
        if vel.x * self.seen.x < 0.0 || vel.y * self.seen.y < 0.0 {
            self.since = 0.0;
        }
        self.seen = vel;

        let waits = world.balls.iter().any(|ball| ball.resting.is_some());
        let launch = waits && world.phase_time > LOOK && world.returns % 7 != 6
            || waits && world.phase_time > LOOK * 2.0;
        if self.since < self.delay {
            return Input {
                launch,
                ..Input::default()
            };
        }

        let goal = self.goal(world).unwrap_or(world.bat.x);
        let off = goal - world.bat.x;
        if self.keys {
            // A key is held until the bat will glide to the right place.
            let steer = if off.abs() > 8.0 + world.bat.vel.powi(2) / 36_000.0 {
                off.signum()
            } else {
                0.0
            };
            return Input {
                steer,
                pointer: None,
                launch,
            };
        }
        let most = self.hand * DT;
        Input {
            steer: 0.0,
            pointer: Some(world.bat.x + off.clamp(-most, most)),
            launch,
        }
    }

    fn goal(&self, world: &World) -> Option<f32> {
        if world.phase != Phase::Play && world.phase != Phase::Serve {
            return None;
        }

        let mut soonest: Option<(f32, f32)> = None;
        for ball in world.balls.iter().filter(|ball| ball.vel.y > 0.0) {
            let time = (BAT_Y - BALL - ball.at.y) / ball.vel.y;
            if time > 0.0 && soonest.is_none_or(|(other, _)| time < other) {
                soonest = Some((time, folded(ball.at.x + ball.vel.x * time)));
            }
        }

        // There is time to fetch a gift when no ball is about to land.
        let fetch = world
            .gifts
            .iter()
            .filter(|gift| gift.at.y < BAT_Y)
            .min_by(|a, b| b.at.y.total_cmp(&a.at.y));
        let ball_time = soonest.map_or(1.5, |(time, _)| time);
        if let Some(gift) = fetch
            && ball_time > 0.9
        {
            return Some(gift.at.x);
        }

        let Some((_, land)) = soonest else {
            // Every ball is going up: wait below one.
            return world.balls.first().map(|ball| ball.at.x);
        };
        let turn = i64::from(world.returns);
        let chance = |k: i64| hash(self.seed, turn * 8 + k);
        let error = (chance(0) + chance(1) + chance(2) - 1.5) * 2.0 * self.error;
        let lost = if chance(3) < self.muddle { 260.0 } else { 0.0 };
        let lost = if chance(4) < 0.5 { -lost } else { lost };
        Some(land - self.offset(world, land) + error + lost)
    }

    /// How far from its middle the bat should meet a ball that lands at `land`.
    fn offset(&self, world: &World, land: f32) -> f32 {
        let turn = i64::from(world.returns);
        let half = world.bat.half + BALL;
        match self.aim {
            Aim::Bricks => {}
            Aim::Anywhere => return (hash(self.seed, turn * 8 + 5) * 1.6 - 0.8) * half,
            Aim::Middle => return 0.0,
        }
        let open: Vec<Vec2> = world
            .bricks
            .iter()
            .filter(|brick| brick.is_open())
            .map(|brick| brick.at)
            .collect();
        let pick = (hash(self.seed, turn * 8 + 6) * open.len() as f32) as usize;
        let target = open.get(pick).copied().unwrap_or(vec2(land, 0.0));
        // Keys stop the bat less exactly, so a player with keys keeps nearer the middle.
        let bold = if self.keys { 0.4 } else { 0.7 };
        aimed(target - vec2(land, BAT_Y)).clamp(-bold, bold) * half
    }
}

/// Where a path comes down once the sides of the court have folded it back.
fn folded(x: f32) -> f32 {
    let width = RIGHT - LEFT - 2.0 * BALL;
    let along = (x - LEFT - BALL).rem_euclid(2.0 * width);
    LEFT + BALL
        + if along > width {
            2.0 * width - along
        } else {
            along
        }
}
