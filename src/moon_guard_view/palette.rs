//! The colours: a sky and a set of invaders' lights for each wave.

use macroquad::prelude::Color;

use crate::moon_guard::{Kind, WAVES};
use crate::shared::ink::{hex, mix};

pub const WHITE: Color = hex(0xffffff);
pub const NIGHT: Color = hex(0x0d1030);
pub const PALE: Color = hex(0xe6f1ff);
pub const CYAN: Color = hex(0x5ff0ff);
pub const BLUE: Color = hex(0x2f7fd8);
pub const GOLD: Color = hex(0xffd24a);
pub const AMBER: Color = hex(0xff9a3c);
pub const RED: Color = hex(0xff4d5e);
pub const MINT: Color = hex(0x63f2a8);
pub const VIOLET: Color = hex(0xb28bff);

/// The enemy's shots, the same in every wave so that they are never mistaken.
pub const HOT: Color = hex(0xff5a8a);

/// The colours of one picture made of blocks.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    pub edge: Color,
    pub body: Color,
    pub light: Color,
    pub spark: Color,
    pub halo: Color,
}

impl Paint {
    /// A bright rim round a dark body, with a halo of the same light.
    pub fn glowing(colour: Color, sky: Color) -> Self {
        Self {
            edge: colour,
            body: mix(colour, NIGHT, 0.58),
            light: mix(colour, WHITE, 0.82),
            spark: hex(0xfff3a0),
            halo: mix(mix(colour, sky, 0.72), NIGHT, 0.35),
        }
    }
}

/// How one wave looks.
#[derive(Debug, Clone, Copy)]
pub struct World {
    pub sky: Color,
    pub low: Color,
    pub planet: Color,
    pub shade: Color,
    pub hills: Color,
    pub ground: Color,
    /// The lights of eyes, wasps, drones and the special kinds.
    lights: [Color; 4],
}

const fn world(colours: [u32; 6], lights: [u32; 4]) -> World {
    World {
        sky: hex(colours[0]),
        low: hex(colours[1]),
        planet: hex(colours[2]),
        shade: hex(colours[3]),
        hills: hex(colours[4]),
        ground: hex(colours[5]),
        lights: [
            hex(lights[0]),
            hex(lights[1]),
            hex(lights[2]),
            hex(lights[3]),
        ],
    }
}

const WORLDS: [World; WAVES] = [
    // Blue night, with a blue and white world above.
    world(
        [0x12163f, 0x2c3f86, 0x3c78b8, 0x274f8e, 0x3d4a80, 0x8b95bd],
        [0xff6fa5, 0xffc24a, 0x5df09a, 0x6fd6ff],
    ),
    // Teal.
    world(
        [0x0b2438, 0x14646e, 0xc98f5a, 0x8d5a4c, 0x2c5f6c, 0x84a7a9],
        [0xffe066, 0xff7d5e, 0x7df7e6, 0xd79bff],
    ),
    // Violet.
    world(
        [0x231045, 0x6a2f86, 0xd56f9c, 0x8f3f86, 0x59377c, 0xa591bf],
        [0x7df0ff, 0xff9ad5, 0xffd166, 0x86ff9e],
    ),
    // Deep green.
    world(
        [0x0a2a2a, 0x1f6b4a, 0x9fc46a, 0x4f8a52, 0x2f6650, 0x92ab98],
        [0xff8fb8, 0x8fffc1, 0xffe27a, 0x9ab8ff],
    ),
    // Rust.
    world(
        [0x2c1030, 0x99403f, 0xe0a04f, 0xa85a3e, 0x7a3b4a, 0xb8958f],
        [0x8ff2ff, 0xffd76b, 0xff9a78, 0xc6a4ff],
    ),
    // Ice.
    world(
        [0x10264f, 0x3f86b8, 0xbfe3f2, 0x6fa3cf, 0x4a78a5, 0xa9bdd4],
        [0xffd35c, 0xc7fbff, 0xb79bff, 0xff6d6d],
    ),
    // Magenta dusk.
    world(
        [0x1c0f48, 0xa03a78, 0x6f7fe0, 0x4147a0, 0x6e3676, 0xb094b8],
        [0xffef8a, 0x7dffd2, 0xff9d5c, 0x8ad0ff],
    ),
    // Gold and slate.
    world(
        [0x1b1d3a, 0x8a6a3a, 0xc9584a, 0x7d3348, 0x5f543f, 0xb5a88c],
        [0x9dfcff, 0xff8f8f, 0xffe58a, 0xb6ff8a],
    ),
    // Red alert.
    world(
        [0x21082e, 0x8c1f3f, 0xf0b25a, 0xb2543f, 0x6a2442, 0xb18592],
        [0xffd35c, 0x8fe9ff, 0x9dffb0, 0xff8a5c],
    ),
];

impl World {
    pub fn of(wave: usize) -> &'static Self {
        &WORLDS[wave.clamp(1, WAVES) - 1]
    }

    pub fn light(&self, kind: Kind) -> Color {
        // Hawks are red in every sky, as a warning.
        if kind == Kind::Hawk {
            return hex(0xff5c5c);
        }
        self.lights[match kind {
            Kind::Eye => 0,
            Kind::Wasp => 1,
            Kind::Drone => 2,
            Kind::Splitter | Kind::Shard | Kind::Warden | Kind::Hawk => 3,
        }]
    }

    pub fn paint(&self, kind: Kind) -> Paint {
        Paint::glowing(self.light(kind), self.sky)
    }
}

/// The player's own colours.
pub fn ours(sky: Color) -> Paint {
    Paint {
        edge: PALE,
        body: BLUE,
        light: GOLD,
        spark: GOLD,
        halo: mix(mix(CYAN, sky, 0.6), NIGHT, 0.4),
    }
}
