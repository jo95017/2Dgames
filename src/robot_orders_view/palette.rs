//! The colours of the robot and its things, and the few that each pair of rooms is printed in.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::hex;
use crate::shared::model::Light;
pub use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};

pub const PAPER: Color = hex(0xfbeccb);
pub const CORAL: Color = hex(0xff6470);
pub const MINT: Color = hex(0x6cf0a0);
pub const SKY: Color = hex(0x84c4ff);
pub const RUBY: Color = hex(0xe0224a);
pub const TEAL: Color = hex(0x12a0a8);
pub const SAPPHIRE: Color = hex(0x2f6ae8);
pub const VIOLET: Color = hex(0x8a4ce0);
pub const ORANGE: Color = hex(0xff8a24);
pub const EMERALD: Color = hex(0x129a62);
pub const STEEL: Color = hex(0xe6ecff);
pub const IRON: Color = hex(0x3a3478);
pub const GLOW: Color = hex(0x7cf4ff);
pub const SCREEN: Color = hex(0x141046);

pub const RINGS: usize = 6;

/// What two rooms are printed in.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub light: Light,
    /// The planet from its middle out, and the sky round it.
    pub sky: [Color; RINGS],
    pub heart: Vec2,
    pub floor: [Color; 2],
    pub block: Color,
    pub slab: Color,
}

/// The light comes from the upper left, the same all over a room.
const fn light(sun: Color, shade: Color) -> Light {
    Light {
        at: vec2(-3_000.0, 0.0),
        sun,
        shade,
    }
}

const PALETTES: [Palette; 5] = [
    // An orange world at sunrise.
    Palette {
        light: light(hex(0xfff0c0), hex(0x5a3a98)),
        sky: [
            hex(0xfff2b4),
            hex(0xffcf58),
            hex(0xff9a48),
            hex(0xf0605c),
            hex(0xa83878),
            hex(0x582470),
        ],
        heart: vec2(300.0, 420.0),
        floor: [hex(0xfff0d4), hex(0xf8dcb8)],
        block: hex(0x1f9aa8),
        slab: hex(0x3c2070),
    },
    // A sea world.
    Palette {
        light: light(hex(0xf4ffe0), hex(0x3c4cb0)),
        sky: [
            hex(0xe8fff0),
            hex(0x9cf0d0),
            hex(0x40ccc4),
            hex(0x1c94c0),
            hex(0x1c5ca8),
            hex(0x162f7c),
        ],
        heart: vec2(620.0, 160.0),
        floor: [hex(0xf2fbff), hex(0xd2ecf4)],
        block: hex(0xff7a5c),
        slab: hex(0x122868),
    },
    // A world of blossom.
    Palette {
        light: light(hex(0xffeedc), hex(0x6040a8)),
        sky: [
            hex(0xfff0f0),
            hex(0xffc0cc),
            hex(0xf888b4),
            hex(0xb860c8),
            hex(0x6c48bc),
            hex(0x3a2c90),
        ],
        heart: vec2(240.0, 180.0),
        floor: [hex(0xfff2f4), hex(0xf6d8e6)],
        block: hex(0x6a46d4),
        slab: hex(0x2c1e78),
    },
    // A green world.
    Palette {
        light: light(hex(0xfffbc8), hex(0x3a4898)),
        sky: [
            hex(0xfcffc8),
            hex(0xd4f068),
            hex(0x74cc58),
            hex(0x229c70),
            hex(0x14686e),
            hex(0x103c5c),
        ],
        heart: vec2(560.0, 470.0),
        floor: [hex(0xfbfae0), hex(0xe4eec4)],
        block: hex(0xf0a020),
        slab: hex(0x0e304e),
    },
    // A gold moon by night.
    Palette {
        light: light(hex(0xf0ecff), hex(0x3c38a0)),
        sky: [
            hex(0xfffbe0),
            hex(0xffe69a),
            hex(0x8480e0),
            hex(0x4c48b8),
            hex(0x2c2690),
            hex(0x181060),
        ],
        heart: vec2(420.0, 250.0),
        floor: [hex(0xe4e6ff), hex(0xc6caf4)],
        block: hex(0xe03a6c),
        slab: hex(0x120c48),
    },
];

/// `room` is from 1.
pub fn palette(room: usize) -> &'static Palette {
    &PALETTES[(room.max(1) - 1) / 2 % PALETTES.len()]
}
