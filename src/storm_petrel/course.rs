//! The mission's route: its stages, its landscape and where the enemy waits.

use super::enemies::Kind;
use super::skill::Skill;
use crate::shared::random::{Random, hash, noise, smoothstep};

/// Distance between landscape samples.
pub const SPACING: f32 = 20.0;

/// Ground height that stands for open sea.
const SEA_BED: f32 = -40.0;

/// Where the *Fulmar* waits at the end.
pub const FINISH: f32 = 96_000.0;

const LENGTH: f32 = FINISH + 12_000.0;

/// The Caldera's peaks, with steep valleys between them that are open to the sky.
const PEAKS: (f32, f32) = (44_800.0, 60_400.0);
const PEAK_SPACING: f32 = 1_300.0;
const PEAK_HALF_WIDTH: f32 = 570.0;
const VALLEY_HEIGHT: f32 = 45.0;

const QUAYS: [(f32, f32); 3] = [
    (64_200.0, 66_600.0),
    (67_300.0, 71_800.0),
    (72_500.0, 74_600.0),
];
const QUAY_HEIGHT: f32 = 46.0;

/// The three fuel domes, the mission's main target.
pub const DOMES: [f32; 3] = [68_300.0, 69_500.0, 70_700.0];

/// Longest stretch of the route with no target on it, and where it must have one.
const LONGEST_GAP: f32 = 1_250.0;
const BUSY: (f32, f32) = (3_000.0, FINISH - 5_500.0);

/// Where helicopters patrol.
const HELICOPTERS: [f32; 8] = [
    3_000.0, 7_600.0, 12_300.0, 18_100.0, 27_500.0, 44_300.0, 79_000.0, 86_500.0,
];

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
    pub posts: Vec<Post>,
}

impl Course {
    pub fn new(skill: &Skill, seed: u64) -> Self {
        let mut random = Random::new(seed ^ 0xc1de);
        let islands = islands(&mut random);
        let peaks = peaks(skill, seed);
        let samples = (LENGTH / SPACING) as usize;

        let ground = (0..samples)
            .map(|i| ground_at(i as f32 * SPACING, skill, seed, &islands, &peaks))
            .collect();

        let mut course = Self {
            ground,
            posts: Vec::new(),
        };
        course.place_enemies(skill, &islands, &peaks, &mut random);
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

    fn place_enemies(
        &mut self,
        skill: &Skill,
        islands: &[Island],
        peaks: &[Peak],
        random: &mut Random,
    ) {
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

        for x in HELICOPTERS {
            for i in 0..1 + usize::from(skill.level) / 2 {
                self.patrol(x + i as f32 * 280.0, random);
            }
        }

        // Launchers watch from some of the peaks. Guns wait in some of the valleys.
        for (i, peak) in peaks.iter().enumerate() {
            if i % 3 == 1 && filled(random) {
                self.post(Kind::Launcher, peak.x);
            }
        }
        for (i, pair) in peaks.windows(2).enumerate() {
            let valley = (pair[0].x + pair[1].x) / 2.0;
            if i % 3 == 0 && filled(random) {
                self.post(Kind::GunPit, valley);
            }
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
        self.fill_gaps(random);
    }

    /// Adds targets, most of them harmless, wherever the route would be empty for long.
    fn fill_gaps(&mut self, random: &mut Random) {
        let mut places: Vec<f32> = self.posts.iter().map(|post| post.x).collect();
        places.retain(|x| (BUSY.0..BUSY.1).contains(x));
        places.push(BUSY.1);
        places.sort_by(f32::total_cmp);

        let mut last = BUSY.0;
        for next in places {
            while next - last > LONGEST_GAP {
                last = self.fill(last, next, random);
            }
            last = next;
        }
    }

    /// Puts something between two places, on the flattest spot within reach. Returns
    /// where.
    fn fill(&mut self, from: f32, to: f32, random: &mut Random) -> f32 {
        let start = random.range(550.0, 850.0);
        let x = (0..8)
            .map(|i| from + start + i as f32 * 50.0)
            .filter(|x| x + 100.0 < to)
            .min_by(|a, b| self.unevenness(*a).total_cmp(&self.unevenness(*b)))
            .unwrap_or((from + to) / 2.0);

        let roll = random.unit();
        if roll < 0.04 {
            self.patrol(x, random);
        } else if self.is_water(x) {
            self.post(
                if roll < 0.12 {
                    Kind::Boat
                } else {
                    Kind::Freighter
                },
                x,
            );
        } else if roll < 0.08 {
            self.post(Kind::GunPit, x);
        } else if roll < 0.35 && self.unevenness(x) < 12.0 {
            self.post(Kind::Shed, x);
        } else {
            // A convoy, bunched closely enough for one bomb to catch two.
            for along in [-80.0, 0.0, 80.0] {
                if !self.is_water(x + along) {
                    self.post(Kind::Truck, x + along);
                }
            }
        }
        x
    }

    /// How much the surface rises and falls about a place. A coast counts as rough,
    /// so that ships stay afloat and buildings stay ashore.
    fn unevenness(&self, x: f32) -> f32 {
        let (left, right) = (x - 150.0, x + 150.0);
        let coast = self.is_water(left) != self.is_water(right);
        let lowest = steps(left, right).fold(f32::INFINITY, |low, x| self.surface(x).min(low));
        self.highest(left, right) - lowest + if coast { 1_000.0 } else { 0.0 }
    }

    /// A helicopter, level and clear of everything it could pass over.
    fn patrol(&mut self, x: f32, random: &mut Random) {
        self.posts.push(Post {
            kind: Kind::Helicopter,
            x,
            y: self.highest(x - 3_000.0, x) + random.range(110.0, 190.0),
        });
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

fn ground_at(x: f32, skill: &Skill, seed: u64, islands: &[Island], peaks: &[Peak]) -> f32 {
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
            let near = smoothstep(PEAKS.0 - 1_100.0, PEAKS.0 - 300.0, x)
                * (1.0 - smoothstep(PEAKS.1, PEAKS.1 + 900.0, x));
            let height = hills * skill.terrain * (1.0 - near)
                + near * VALLEY_HEIGHT
                + peaks
                    .iter()
                    .map(|peak| peak.height_at(x))
                    .fold(0.0, f32::max);
            SEA_BED + shore * (height - SEA_BED)
        }

        Stage::Harbour => QUAYS
            .iter()
            .find(|(from, to)| (from..to).contains(&&x))
            .map_or(SEA_BED, |_| QUAY_HEIGHT),
    }
}

struct Peak {
    x: f32,
    /// Height above the valleys beside it.
    height: f32,
}

impl Peak {
    /// Steep sides and a small flat top, wide enough for a launcher.
    fn height_at(&self, x: f32) -> f32 {
        let inward = 1.0 - (x - self.x).abs() / PEAK_HALF_WIDTH;
        self.height * (inward.max(0.0).powf(1.5) / 0.88).min(1.0)
    }
}

fn peaks(skill: &Skill, seed: u64) -> Vec<Peak> {
    let count = ((PEAKS.1 - PEAKS.0) / PEAK_SPACING) as i64;
    (0..count)
        .map(|i| Peak {
            x: PEAKS.0 + PEAK_SPACING * (i as f32 + 0.5) + 80.0 * (hash(seed + 2, i) - 0.5),
            height: (230.0 + 130.0 * hash(seed + 3, i)) * skill.terrain,
        })
        .collect()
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
