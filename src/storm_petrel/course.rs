//! The mission's route: its stages, its landscape and where the enemy waits.

use super::enemies::Kind;
use super::random::{Random, noise, smoothstep};
use super::skill::Skill;

/// Distance between landscape samples.
pub const SPACING: f32 = 20.0;

/// Ground height that stands for open sea.
const SEA_BED: f32 = -40.0;

/// Height that stands for open sky.
pub const OPEN_SKY: f32 = 5000.0;

/// Where the *Fulmar* waits at the end.
pub const FINISH: f32 = 96_000.0;

const LENGTH: f32 = FINISH + 12_000.0;

/// The passage through the Caldera, and the stretches of it with rock overhead.
const CANYON: (f32, f32) = (46_500.0, 60_000.0);
const ROOFS: [(f32, f32); 4] = [
    (47_600.0, 49_300.0),
    (50_400.0, 52_700.0),
    (53_900.0, 55_700.0),
    (56_900.0, 59_200.0),
];

const QUAYS: [(f32, f32); 3] = [
    (64_200.0, 66_600.0),
    (67_300.0, 71_800.0),
    (72_500.0, 74_600.0),
];
const QUAY_HEIGHT: f32 = 46.0;

/// The three fuel domes, the mission's main target.
pub const DOMES: [f32; 3] = [68_300.0, 69_500.0, 70_700.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Sea,
    Shelf,
    Caldera,
    Harbour,
    Storm,
}

impl Stage {
    pub const ALL: [Self; 5] = [
        Self::Sea,
        Self::Shelf,
        Self::Caldera,
        Self::Harbour,
        Self::Storm,
    ];

    /// Where the stage begins.
    pub fn start(self) -> f32 {
        match self {
            Self::Sea => 0.0,
            Self::Shelf => 20_000.0,
            Self::Caldera => 42_000.0,
            Self::Harbour => 62_000.0,
            Self::Storm => 76_000.0,
        }
    }

    pub fn at(x: f32) -> Self {
        Self::ALL
            .into_iter()
            .rev()
            .find(|stage| x >= stage.start())
            .unwrap_or(Self::Sea)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Sea => "OPEN SEA",
            Self::Shelf => "THE SHELF",
            Self::Caldera => "THE CALDERA",
            Self::Harbour => "TARN HARBOUR",
            Self::Storm => "STORM FRONT",
        }
    }
}

/// An enemy's starting place.
#[derive(Debug, Clone, Copy)]
pub struct Post {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
}

pub struct Course {
    ground: Vec<f32>,
    roof: Vec<f32>,
    pub posts: Vec<Post>,
}

impl Course {
    pub fn new(skill: &Skill, seed: u64) -> Self {
        let mut random = Random::new(seed ^ 0xc1de);
        let islands = islands(&mut random);
        let samples = (LENGTH / SPACING) as usize;

        let ground = (0..samples)
            .map(|i| ground_at(i as f32 * SPACING, skill, seed, &islands))
            .collect();
        let roof = (0..samples)
            .map(|i| roof_at(i as f32 * SPACING, skill, seed))
            .collect();

        let mut course = Self {
            ground,
            roof,
            posts: Vec::new(),
        };
        course.place_enemies(skill, &islands, &mut random);
        course
    }

    /// Height of the land or, over water, 0.
    pub fn surface(&self, x: f32) -> f32 {
        self.ground(x).max(0.0)
    }

    /// Height of the land, below 0 where the sea covers it.
    pub fn ground(&self, x: f32) -> f32 {
        sample(&self.ground, x)
    }

    /// Height of the rock overhead, [`OPEN_SKY`] or more where there is none.
    pub fn roof(&self, x: f32) -> f32 {
        sample(&self.roof, x)
    }

    pub fn is_water(&self, x: f32) -> bool {
        self.ground(x) <= 0.0
    }

    /// Steepness of the surface: 1 climbs one unit for each unit along.
    pub fn slope(&self, x: f32) -> f32 {
        (self.surface(x + SPACING / 2.0) - self.surface(x - SPACING / 2.0)) / SPACING
    }

    /// Highest surface between two places.
    pub fn highest(&self, from: f32, to: f32) -> f32 {
        steps(from, to).fold(0.0, |high, x| self.surface(x).max(high))
    }

    /// Lowest rock overhead between two places.
    pub fn lowest_roof(&self, from: f32, to: f32) -> f32 {
        steps(from, to).fold(OPEN_SKY, |low, x| self.roof(x).min(low))
    }

    pub fn in_canyon(x: f32) -> bool {
        (CANYON.0..CANYON.1).contains(&x)
    }

    fn place_enemies(&mut self, skill: &Skill, islands: &[Island], random: &mut Random) {
        let filled = |random: &mut Random| random.unit() < skill.presence;

        let mut x = 4_200.0;
        while x < 19_000.0 {
            if filled(random) {
                self.post(Kind::Boat, x);
            }
            x += random.range(950.0, 1500.0);
        }
        self.post(Kind::Corvette, 15_200.0);

        // One mast stands on the middle of every other island, whatever the skill.
        for (i, island) in islands.iter().enumerate() {
            let middle = (island.from + island.to) / 2.0;
            if i % 2 == 0 {
                self.post(Kind::Mast, middle);
            }
            for side in [-0.27, 0.27] {
                if filled(random) {
                    let kind = if i > 3 && side > 0.0 {
                        Kind::Launcher
                    } else {
                        Kind::GunPit
                    };
                    self.post(kind, middle + side * (island.to - island.from));
                }
            }
        }

        for x in [43_600.0, 45_300.0] {
            if filled(random) {
                self.post(Kind::Launcher, x);
            }
        }

        let mut x = CANYON.0 + 900.0;
        while x < CANYON.1 - 400.0 {
            if filled(random) {
                let floor = self.surface(x);
                let height = skill.canyon_gap * random.range(0.35, 0.7);
                self.posts.push(Post {
                    kind: Kind::Drone,
                    x,
                    y: floor + height,
                });
            }
            x += random.range(650.0, 1050.0);
        }

        for (from, to) in QUAYS {
            self.post(Kind::Crane, from + 180.0);
            self.post(Kind::Crane, to - 180.0);
        }
        for x in DOMES {
            self.post(Kind::Dome, x);
        }
        for x in [64_900.0, 65_600.0, 67_900.0, 71_200.0, 73_200.0] {
            self.post(Kind::Shed, x);
        }
        for x in [65_250.0, 68_900.0, 70_100.0, 73_700.0] {
            if filled(random) {
                self.post(Kind::GunPit, x);
            }
        }
        for x in [66_000.0, 71_500.0] {
            self.post(Kind::Launcher, x);
        }
        for x in [63_600.0, 66_950.0, 72_150.0, 75_300.0] {
            if filled(random) {
                self.post(Kind::Boat, x);
            }
        }
    }

    /// Stands an enemy on the ground or the sea.
    fn post(&mut self, kind: Kind, x: f32) {
        let y = self.surface(x) + kind.half_size().y;
        self.posts.push(Post { kind, x, y });
    }
}

struct Island {
    from: f32,
    to: f32,
    height: f32,
}

fn islands(random: &mut Random) -> Vec<Island> {
    let mut islands = Vec::new();
    let mut from = Stage::Shelf.start() + 600.0;

    while from < Stage::Caldera.start() - 2_600.0 {
        let to = from + random.range(1500.0, 2300.0);
        islands.push(Island {
            from,
            to,
            height: random.range(60.0, 130.0),
        });
        from = to + random.range(350.0, 750.0);
    }
    islands
}

fn ground_at(x: f32, skill: &Skill, seed: u64, islands: &[Island]) -> f32 {
    match Stage::at(x) {
        Stage::Sea | Stage::Storm => SEA_BED,

        Stage::Shelf => islands
            .iter()
            .find(|island| (island.from..island.to).contains(&x))
            .map_or(SEA_BED, |island| {
                let edge = (x - island.from).min(island.to - x);
                let rise = smoothstep(0.0, 260.0, edge);
                let rough = noise(seed, x / 260.0) * 16.0 + noise(seed, x / 90.0) * 5.0;
                SEA_BED + rise * (island.height * skill.terrain - SEA_BED + rough)
            }),

        Stage::Caldera => {
            let shore = smoothstep(Stage::Caldera.start(), Stage::Caldera.start() + 900.0, x)
                * (1.0 - smoothstep(60_300.0, 61_900.0, x));
            let hills = 150.0 + noise(seed, x / 900.0) * 70.0 + noise(seed + 1, x / 310.0) * 22.0;
            let floor = canyon_centre(x, skill, seed) - canyon_half_gap(x, skill, seed);
            let inside = smoothstep(CANYON.0 - 900.0, CANYON.0, x)
                * (1.0 - smoothstep(CANYON.1 - 200.0, CANYON.1 + 900.0, x));
            let height = hills * skill.terrain * (1.0 - inside) + floor * inside;
            SEA_BED + shore * (height - SEA_BED)
        }

        Stage::Harbour => QUAYS
            .iter()
            .find(|(from, to)| (from..to).contains(&&x))
            .map_or(SEA_BED, |_| QUAY_HEIGHT),
    }
}

fn roof_at(x: f32, skill: &Skill, seed: u64) -> f32 {
    ROOFS
        .iter()
        .find(|(from, to)| (from..to).contains(&&x))
        .map_or(OPEN_SKY, |(from, to)| {
            // The rock curls up at both ends, so an entrance reads as an arch.
            let edge = (x - from).min(to - x);
            let mouth = (1.0 - edge / 320.0).max(0.0);
            canyon_centre(x, skill, seed) + canyon_half_gap(x, skill, seed) + 620.0 * mouth * mouth
        })
}

/// Height of the middle of the passage. Its steepest slope can be followed at full
/// speed, but only just.
fn canyon_centre(x: f32, skill: &Skill, seed: u64) -> f32 {
    330.0 * skill.terrain.min(1.0)
        + 40.0
        + noise(seed + 2, x / 1500.0) * 120.0 * skill.terrain
        + noise(seed + 3, x / 420.0) * 10.0
}

fn canyon_half_gap(x: f32, skill: &Skill, seed: u64) -> f32 {
    skill.canyon_gap / 2.0 + noise(seed + 4, x / 700.0) * 14.0
}

/// Reads evenly spaced samples, with straight lines between them.
fn sample(samples: &[f32], x: f32) -> f32 {
    let place = (x / SPACING).clamp(0.0, (samples.len() - 2) as f32);
    let i = place as usize;
    let t = place - i as f32;
    samples[i] + (samples[i + 1] - samples[i]) * t
}

fn steps(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let count = ((to - from).max(0.0) / SPACING) as usize;
    (0..=count).map(move |i| from + i as f32 * SPACING)
}
