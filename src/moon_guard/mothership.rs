//! The mothership: four pods to shoot off, and then the core they protect.

use macroquad::math::{Vec2, vec2};

use super::skill::Skill;
use crate::shared::stage::WIDTH;

/// How far each pod hangs from the middle.
pub const PODS: [f32; 4] = [-132.0, -72.0, 72.0, 132.0];

/// Half the width in which a shot meets a pod, or the core.
const POD: f32 = 28.0;
const CORE: f32 = 42.0;

const START: Vec2 = vec2(WIDTH / 2.0, 152.0);
const DROP: f32 = 12.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Mothership {
    pub at: Vec2,
    pub way: f32,
    /// Hits left in each pod.
    pub pods: [u32; 4],
    pub core: u32,
    /// Hits it could take when it came.
    whole: u32,
    pub reinforcements: u32,
    /// Seconds without an escort.
    pub alone: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Struck {
    Armour,
    Pod,
    PodLost,
    LastPodLost,
    Core,
    CoreLost,
}

impl Mothership {
    pub const HALF: Vec2 = vec2(168.0, 54.0);

    pub fn new(skill: &Skill) -> Self {
        Self {
            at: START,
            way: -1.0,
            pods: [skill.pod; 4],
            core: skill.core,
            whole: skill.pod * 4 + skill.core,
            reinforcements: skill.reinforcements,
            alone: 0.0,
        }
    }

    /// The share of its hits it still has.
    pub fn strength(&self) -> f32 {
        (self.pods.iter().sum::<u32>() + self.core) as f32 / self.whole as f32
    }

    pub fn is_bare(&self) -> bool {
        self.pods == [0; 4]
    }

    pub fn speed(&self, skill: &Skill) -> f32 {
        skill.slow * 2.6 + 55.0 * (1.0 - self.strength())
    }

    pub fn travel(&mut self, distance: f32) {
        self.at.x += self.way * distance;
        let reach = Self::HALF.x + 24.0;
        if (self.way < 0.0 && self.at.x < reach) || (self.way > 0.0 && self.at.x > WIDTH - reach) {
            self.way = -self.way;
            self.at.y += DROP;
        }
    }

    /// Answers a shot that has come up at `x`.
    pub fn strike(&mut self, x: f32) -> Struck {
        let off = x - self.at.x;
        if self.is_bare() {
            if off.abs() > CORE {
                return Struck::Armour;
            }
            self.core = self.core.saturating_sub(1);
            return if self.core == 0 {
                Struck::CoreLost
            } else {
                Struck::Core
            };
        }

        let hit = (0..PODS.len()).find(|&i| self.pods[i] > 0 && (off - PODS[i]).abs() < POD);
        let Some(pod) = hit else {
            return Struck::Armour;
        };
        self.pods[pod] -= 1;
        match self.pods[pod] {
            0 if self.is_bare() => Struck::LastPodLost,
            0 => Struck::PodLost,
            _ => Struck::Pod,
        }
    }

    /// The parts that a shot can hurt now, which are also those that fire.
    pub fn targets(&self) -> Vec<Vec2> {
        if self.is_bare() {
            return vec![self.at + vec2(0.0, Self::HALF.y)];
        }
        (0..PODS.len())
            .filter(|&i| self.pods[i] > 0)
            .map(|i| self.at + vec2(PODS[i], Self::HALF.y))
            .collect()
    }
}
