//! A small seeded generator, and noise for landscapes.

/// SplitMix64: the same seed always gives the same mission.
#[derive(Debug, Clone)]
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }

    /// From 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// From -`size` to `size`.
    pub fn spread(&mut self, size: f32) -> f32 {
        self.range(-size, size)
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A fixed random number from 0 to 1 for a whole-numbered place.
pub fn hash(seed: u64, cell: i64) -> f32 {
    let mixed =
        mix(mix(seed.wrapping_add(0x51)) ^ (cell as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
    (mixed >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth noise from -1 to 1, with one bump per unit of `x`.
pub fn noise(seed: u64, x: f32) -> f32 {
    let cell = x.floor();
    let t = x - cell;
    let t = t * t * (3.0 - 2.0 * t);
    let (a, b) = (hash(seed, cell as i64), hash(seed, cell as i64 + 1));
    (a + (b - a) * t) * 2.0 - 1.0
}

/// 0 below `low`, 1 above `high`, and a smooth curve between.
pub fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
