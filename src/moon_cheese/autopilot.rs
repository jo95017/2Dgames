//! Players made of code, for tests, captures and tuning. They look at the sky a few times a
//! second, aim a little off, and act on what they last saw.

use macroquad::math::Vec2;

use super::cat::{CAT, WOOL};
use super::rocket::{CRACKER_LASTS, CRACKER_SPEED, ROCKET, TURNING};
use super::sky::{apart, nearest};
use super::world::{Input, World};
use crate::shared::random::Random;

/// What a player has made up their mind to do.
#[derive(Debug, Clone, Copy)]
struct Plan {
    /// Which way to point, in radians clockwise from up.
    heading: f32,
    thrust: bool,
    fire: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    /// Seconds between looks, and how far off the aim may be, in radians.
    beat: f32,
    wobble: f32,
    /// Seconds ahead that a bump is seen coming.
    foresight: f32,
    until_look: f32,
    plan: Plan,
    random: Random,
}

/// Something that would hurt.
struct Danger {
    to: Vec2,
    velocity: Vec2,
    radius: f32,
}

impl Player {
    /// Someone at home at a skill level.
    pub fn steady(level: u8, seed: u64) -> Self {
        let i = usize::from(level.clamp(1, 5) - 1);
        Self::new(
            seed,
            [0.2, 0.17, 0.14, 0.11, 0.09][i],
            [0.12, 0.1, 0.08, 0.06, 0.05][i],
            [1.2, 1.3, 1.4, 1.5, 1.6][i],
        )
    }

    /// A small child: slow to see trouble, and a poor shot.
    pub fn clumsy(seed: u64) -> Self {
        Self::new(seed, 0.4, 0.3, 0.9)
    }

    fn new(seed: u64, beat: f32, wobble: f32, foresight: f32) -> Self {
        Self {
            beat,
            wobble,
            foresight,
            until_look: 0.0,
            plan: Plan {
                heading: 0.0,
                thrust: false,
                fire: false,
            },
            random: Random::new(seed ^ 0xc4ee5e),
        }
    }

    /// What this player presses now. Call it once a step.
    pub fn decide(&mut self, world: &World) -> Input {
        const STEP: f32 = 1.0 / 60.0;
        self.until_look -= STEP;
        if self.until_look <= 0.0 {
            self.until_look = self.beat;
            self.plan = self.look(world);
        }
        if !world.is_flying() {
            return Input::default();
        }
        let off = turn_to(world.rocket.angle, self.plan.heading);
        Input {
            turn: if off.abs() < TURNING * STEP {
                0.0
            } else {
                off.signum()
            },
            thrust: self.plan.thrust && off.abs() < 0.5,
            fire: self.plan.fire && off.abs() < 0.2,
        }
    }

    fn look(&mut self, world: &World) -> Plan {
        let rocket = &world.rocket;
        let wobble = self.random.spread(self.wobble);
        let dangers = dangers(world);

        // The soonest thing that would hit, if the rocket goes on as it is.
        let threat = dangers
            .iter()
            .filter_map(|danger| {
                let closing = danger.velocity - rocket.velocity;
                let (near, when) = nearest(danger.to, closing, self.foresight);
                (near < danger.radius + ROCKET + 12.0).then_some((danger, closing, when))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((danger, closing, when)) = threat {
            let aim = lead(danger.to, closing);
            let off = turn_to(rocket.angle, aim).abs();
            // A big lump leaves halves, so there must be time to break it far off.
            if off / TURNING < when * 0.6 && danger.radius < 40.0 || when > 0.9 {
                return Plan {
                    heading: aim + wobble,
                    thrust: false,
                    fire: true,
                };
            }
            let aside = closing.perp().try_normalize().unwrap_or(Vec2::X);
            let side = if aside.dot(danger.to) > 0.0 {
                -aside
            } else {
                aside
            };
            return Plan {
                heading: bearing(side - danger.to.normalize_or_zero() * 0.5) + wobble,
                thrust: true,
                fire: true,
            };
        }

        // Too fast to steer.
        if rocket.velocity.length() > 130.0 {
            return Plan {
                heading: bearing(-rocket.velocity),
                thrust: true,
                fire: false,
            };
        }

        let is_open = |to: Vec2| {
            dangers.iter().all(|danger| {
                let velocity = danger.velocity - to.normalize_or_zero() * 110.0;
                nearest(danger.to, velocity, 1.5).0 > danger.radius + ROCKET + 25.0
            })
        };
        let crumb = world
            .crumbs
            .iter()
            .map(|crumb| (apart(rocket.at, crumb.at), crumb.left))
            .filter(|&(to, left)| to.length() < left * 90.0 && is_open(to))
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        if let Some((to, _)) = crumb {
            // Pushes off what is taking it past the crumb.
            let wanted = to.normalize_or_zero() * 100.0 - rocket.velocity;
            return Plan {
                heading: bearing(wanted) + wobble,
                thrust: wanted.length() > 25.0,
                fire: false,
            };
        }

        let prey = dangers
            .iter()
            .min_by(|a, b| a.to.length().total_cmp(&b.to.length()));
        let Some(prey) = prey else {
            return Plan {
                heading: rocket.angle,
                thrust: false,
                fire: false,
            };
        };
        let reach = CRACKER_SPEED * CRACKER_LASTS;
        let far = prey.to.length() - prey.radius;
        Plan {
            heading: lead(prey.to, prey.velocity - rocket.velocity) + wobble,
            thrust: far > reach * 0.7 && rocket.velocity.length() < 90.0,
            fire: far < reach * 0.9,
        }
    }
}

fn dangers(world: &World) -> Vec<Danger> {
    let from = world.rocket.at;
    let danger = |at: Vec2, velocity: Vec2, radius: f32| Danger {
        to: apart(from, at),
        velocity,
        radius,
    };
    let lumps = world
        .lumps
        .iter()
        .map(|lump| danger(lump.at, lump.velocity, lump.size.radius()));
    let wools = world
        .wools
        .iter()
        .map(|wool| danger(wool.at, wool.velocity, WOOL));
    let cat = world.cat.iter().map(|cat| Danger {
        to: cat.at - from,
        velocity: cat.velocity(),
        radius: CAT,
    });
    lumps.chain(wools).chain(cat).collect()
}

/// The way to point to hit something, given how it moves as seen from the rocket.
fn lead(to: Vec2, closing: Vec2) -> f32 {
    let mut when = to.length() / CRACKER_SPEED;
    for _ in 0..3 {
        when = (to + closing * when).length() / CRACKER_SPEED;
    }
    bearing(to + closing * when)
}

/// Radians clockwise from up.
fn bearing(way: Vec2) -> f32 {
    way.x.atan2(-way.y)
}

/// The shorter way round from one heading to another.
fn turn_to(from: f32, to: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let off = (to - from).rem_euclid(turn);
    if off > turn / 2.0 { off - turn } else { off }
}
