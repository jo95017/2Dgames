//! Kittens made of code: the four others, and players for tests, captures and tuning.

use super::course::Course;
use super::skill::Skill;
use super::sled::Sled;
use super::world::{Input, Phase, World};
use crate::shared::random::{Random, noise};

/// How one of them drives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Traits {
    /// Seconds between one look ahead and the next.
    react: f32,
    /// How far it strays from the clear line, in units.
    stray: f32,
    /// Whether it holds Up when the way is straight.
    hurry: bool,
    /// How far it will leave the line to get in somebody's way.
    block: f32,
}

impl Traits {
    /// The others: the later ones are faster, and the first strays most.
    pub fn rival(k: usize, skill: &Skill) -> Self {
        Self {
            react: 0.1,
            stray: skill.room * [2.2, 1.8, 1.5, 1.5][k.min(3)],
            hurry: false,
            block: if skill.block { skill.room } else { 0.0 },
        }
    }
}

#[derive(Debug, Clone)]
pub struct Driver {
    traits: Traits,
    seed: u64,
    looked: f32,
    held: Input,
}

impl Driver {
    pub fn new(traits: Traits, seed: u64) -> Self {
        Self {
            traits,
            seed,
            looked: f32::MIN,
            held: Input::default(),
        }
    }

    /// What to hold down, `time` seconds into the run. `block` is somebody to get in the way
    /// of, if they come up from behind.
    pub fn decide(
        &mut self,
        sled: &Sled,
        skill: &Skill,
        course: &Course,
        block: Option<&Sled>,
        time: f32,
    ) -> Input {
        if time >= self.looked && time - self.looked < self.traits.react {
            return self.held;
        }
        self.looked = time;

        // Where the tray will be when this has any effect, and how fast the line goes sideways
        // there.
        let lead = 0.1 + self.traits.react / 2.0;
        let ahead = sled.along + sled.speed * lead;
        let line = course.line(ahead);
        let drift = (course.line(ahead + 20.0) - line) / 20.0 * sled.speed;

        let mut goal = line + noise(self.seed, time * 0.7) * self.traits.stray;
        if let Some(other) = block
            && (20.0..190.0).contains(&(sled.along - other.along))
        {
            goal = line + (other.x - line).clamp(-self.traits.block, self.traits.block);
        }

        // A part of a key held stands for tapping it. Ice answers slowly, so there the tray is
        // brought round more gently.
        let eager = if course.is_icy(ahead) { 1.2 } else { 3.2 };
        let off = goal - (sled.x + sled.sideways * lead);
        let wanted = drift + off * eager;
        let bend = (course.line(ahead + 120.0) - line).abs();
        self.held = Input {
            across: (wanted / skill.turn).clamp(-1.0, 1.0),
            upward: f32::from(u8::from(
                self.traits.hurry
                    && !sled.is_boosted()
                    && off.abs() < 24.0
                    && bend < 34.0
                    && !course.is_icy(ahead),
            )),
        };
        self.held
    }
}

/// Someone who plays the game through the keys.
#[derive(Debug, Clone)]
pub struct Player {
    driver: Driver,
    /// Seconds at the start of a run before this player gets going.
    dawdle: f32,
}

impl Player {
    fn new(seed: u64, traits: Traits, dawdle: f32) -> Self {
        let seed = Random::new(seed ^ 0xca7).unit().to_bits().into();
        Self {
            driver: Driver::new(traits, seed),
            dawdle,
        }
    }

    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let skill = Skill::new(level);
        let traits = Traits {
            react: 0.2,
            stray: skill.room * 1.8,
            hurry: true,
            block: 0.0,
        };
        Self::new(seed, traits, 0.3)
    }

    /// A small child: slow to react, all over the place, and never in a hurry.
    pub fn clumsy(seed: u64) -> Self {
        let traits = Traits {
            react: 0.55,
            stray: 130.0,
            hurry: false,
            block: 0.0,
        };
        Self::new(seed, traits, 2.0)
    }

    /// What this player holds down now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        if world.phase != Phase::Racing || world.run_time < self.dawdle {
            return Input::default();
        }
        self.driver.decide(
            &world.player,
            &world.skill,
            &world.course,
            None,
            world.run_time,
        )
    }
}
