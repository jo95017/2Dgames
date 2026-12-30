//! The eight landscapes between the cannon and the castles.

use crate::shared::random::{Random, noise, smoothstep};

pub const CASTLES: usize = 8;

pub const LAND_NAMES: [&str; CASTLES] = [
    "DAISY MEADOW",
    "ROLLING HILLS",
    "DUCK POND",
    "THE BIG HILL",
    "CLIFF TOP",
    "RED CANYON",
    "SNOWY PEAKS",
    "OGRE ISLAND",
];

/// Space between two heights of the ground.
const GRAIN: f32 = 8.0;
/// Heights are kept from here to beyond the right-hand edge.
const LEFT: f32 = -80.0;
const COUNT: usize = 181;

/// The level ground at each end.
const CANNON_END: f32 = 200.0;

/// A rise, or a dip if it is less than nothing: its place, height and half its width.
type Bump = (f32, f32, f32);

struct Plan {
    /// Ground at the cannon and at the castle.
    ends: (f32, f32),
    bumps: &'static [Bump],
    rough: f32,
}

const PLANS: [Plan; CASTLES] = [
    Plan {
        ends: (566.0, 566.0),
        bumps: &[(470.0, 16.0, 120.0)],
        rough: 5.0,
    },
    Plan {
        ends: (572.0, 540.0),
        bumps: &[(380.0, 84.0, 80.0), (600.0, 120.0, 90.0)],
        rough: 6.0,
    },
    Plan {
        ends: (530.0, 530.0),
        bumps: &[(500.0, -84.0, 150.0)],
        rough: 5.0,
    },
    Plan {
        ends: (580.0, 570.0),
        bumps: &[(500.0, 270.0, 120.0)],
        rough: 9.0,
    },
    Plan {
        ends: (584.0, 370.0),
        bumps: &[(420.0, 30.0, 90.0)],
        rough: 6.0,
    },
    Plan {
        ends: (380.0, 560.0),
        bumps: &[(450.0, -90.0, 110.0)],
        rough: 9.0,
    },
    Plan {
        ends: (566.0, 480.0),
        bumps: &[(360.0, 170.0, 56.0), (560.0, 270.0, 70.0)],
        rough: 18.0,
    },
    Plan {
        ends: (470.0, 440.0),
        bumps: &[(470.0, -170.0, 150.0)],
        rough: 7.0,
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Land {
    heights: Vec<f32>,
}

impl Land {
    /// The land of one castle, whose level ground starts at `site`.
    pub fn new(castle: usize, site: f32, random: &mut Random) -> Self {
        let plan = &PLANS[castle.clamp(1, CASTLES) - 1];
        let seed = (random.unit() * 1e6) as u64;
        let bumps: Vec<Bump> = plan
            .bumps
            .iter()
            .map(|&(x, tall, wide)| {
                (
                    x + random.spread(30.0),
                    tall * random.range(0.86, 1.1),
                    wide * random.range(0.9, 1.1),
                )
            })
            .collect();

        let heights = (0..COUNT)
            .map(|k| {
                let x = LEFT + k as f32 * GRAIN;
                // Level at both ends, and wild between.
                let wild = smoothstep(CANNON_END - 40.0, CANNON_END + 90.0, x)
                    * (1.0 - smoothstep(site - 130.0, site - 10.0, x));
                let across = smoothstep(site - 260.0, site - 14.0, x);
                let level = plan.ends.0 + (plan.ends.1 - plan.ends.0) * across;
                let bumps: f32 = bumps
                    .iter()
                    .map(|&(at, tall, wide)| tall * (-((x - at) / wide).powi(2)).exp())
                    .sum();
                level - (bumps + plan.rough * noise(seed, x / 46.0)) * wild
            })
            .collect();
        Self { heights }
    }

    /// The height of the ground at `x`, as a place down the picture.
    pub fn at(&self, x: f32) -> f32 {
        let along = ((x - LEFT) / GRAIN).clamp(0.0, (COUNT - 1) as f32);
        let k = (along as usize).min(COUNT - 2);
        let t = along - k as f32;
        self.heights[k] * (1.0 - t) + self.heights[k + 1] * t
    }

    /// Where the kept heights start, how far apart they are, and the heights.
    pub fn skyline(&self) -> (f32, f32, &[f32]) {
        (LEFT, GRAIN, &self.heights)
    }
}
