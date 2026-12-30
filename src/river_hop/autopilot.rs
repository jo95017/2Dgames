//! Players made of code, for tests, captures and tuning. Each looks at the next row, judges by
//! eye when to hop, and now and then judges wrongly.

use super::farm::{BASKETS, COLUMN, HOME, MIDDLE, REACH, START, WIDE, basket_x};
use super::world::{HOP, Hop, Input, Kitten, Phase, World};
use crate::shared::random::hash;

#[derive(Debug, Clone, Copy)]
pub struct Player {
    seed: u64,
    /// Seconds between landing and the next hop.
    look: f32,
    /// How often it misjudges a moment, and by how many seconds at most.
    slips: f32,
    error: f32,
    /// Room it likes to have round it.
    margin: f32,
}

impl Player {
    /// Someone at home at a skill level: better players at the harder ones.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self {
            seed,
            look: [0.34, 0.3, 0.26, 0.22, 0.2][i],
            slips: [0.05, 0.04, 0.03, 0.022, 0.018][i],
            error: 0.7,
            margin: 12.0,
        }
    }

    /// A small child: slow to move, and often a little out.
    pub fn clumsy(seed: u64) -> Self {
        Self {
            seed,
            look: 0.8,
            slips: 0.09,
            error: 0.8,
            margin: 14.0,
        }
    }

    /// What this player does now. Call it once a step.
    pub fn decide(&self, world: &World) -> Input {
        if world.phase != Phase::Hopping || world.in_air() {
            return Input::default();
        }
        let hasty = self.in_danger(world, 0.25);
        if world.still < self.look && !hasty {
            return Input::default();
        }
        Input {
            hop: self.choose(world),
        }
    }

    /// How far out its sense of time is just now.
    fn slip(&self, world: &World) -> f32 {
        let chance = |k: i64| hash(self.seed, i64::from(world.hops) * 2 + k);
        if chance(0) < self.slips {
            (chance(1) * 2.0 - 1.0) * self.error
        } else {
            0.0
        }
    }

    fn in_danger(&self, world: &World, soon: f32) -> bool {
        let Kitten { row, x, .. } = world.kitten;
        let now = world.farm_time;
        let drift = world.lands().carries(row, x, 0.0, now).unwrap_or(0.0);
        (1..=4).any(|k| {
            let later = soon * k as f32 / 4.0;
            !world
                .lands()
                .holds(row, x + drift * later, 0.0, now + later)
        })
    }

    /// Whether a hop leads somewhere it can stay for a while.
    fn fair(&self, world: &World, hop: Hop, stay: f32) -> bool {
        let Some((row, x)) = hop.from(world.kitten.row, world.kitten.x) else {
            return false;
        };
        if !(COLUMN / 2.0..=WIDE - COLUMN / 2.0).contains(&x) || row >= HOME {
            return false;
        }
        let lands = world.lands();
        let landing = world.farm_time + HOP + self.slip(world);
        let drift = lands.carries(row, x, 0.0, landing).unwrap_or(0.0);
        (0..=6).all(|k| {
            let later = stay * k as f32 / 6.0;
            lands.holds(row, x + drift * later, self.margin, landing + later)
        })
    }

    fn choose(&self, world: &World) -> Option<Hop> {
        let Kitten { row, x, .. } = world.kitten;
        let stay = self.look + 0.3;
        if row + 1 == HOME {
            let open = |k: &usize| !world.home[*k];
            if (0..BASKETS)
                .filter(open)
                .any(|k| (basket_x(k) - x).abs() < REACH - self.margin / 2.0)
            {
                return Some(Hop::Up);
            }
            return self.look_for_a_basket(world, stay);
        }
        if self.fair(world, Hop::Up, stay) {
            return Some(Hop::Up);
        }
        if self.in_danger(world, 0.45) {
            return [Hop::Left, Hop::Right, Hop::Down]
                .into_iter()
                .find(|&hop| self.fair(world, hop, stay));
        }
        // Carried towards the edge: walk back along the log.
        let drift = world.lands().carries(row, x, 0.0, world.farm_time)?;
        let ahead = x + drift * 2.0;
        if row > MIDDLE && !(COLUMN..=WIDE - COLUMN).contains(&ahead) {
            let back = if drift > 0.0 { Hop::Left } else { Hop::Right };
            return [back, Hop::Down]
                .into_iter()
                .find(|&hop| self.fair(world, hop, stay));
        }
        None
    }

    /// On the last lane: rides to an empty basket, or walks back to one.
    fn look_for_a_basket(&self, world: &World, stay: f32) -> Option<Hop> {
        let Kitten { row, x, .. } = world.kitten;
        debug_assert!(row > START);
        let drift = world.lands().carries(row, x, 0.0, world.farm_time)?;
        let empty_ahead = (0..BASKETS)
            .filter(|&k| !world.home[k])
            .any(|k| (basket_x(k) - x) * drift.signum() > 0.0);
        if empty_ahead && !self.in_danger(world, 0.45) {
            return None;
        }
        let back = if drift > 0.0 { Hop::Left } else { Hop::Right };
        [back, Hop::Down]
            .into_iter()
            .find(|&hop| self.fair(world, hop, stay))
    }
}
