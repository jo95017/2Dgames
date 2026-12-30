//! The colours of animals and things, and the few that each farm is printed in.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::river_hop::FARMS;
use crate::shared::ink::hex;
use crate::shared::model::Light;
pub use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};

pub const PAPER: Color = hex(0xfbeccb);
pub const CORAL: Color = hex(0xff6470);
pub const MINT: Color = hex(0x6cf0a0);
pub const SKY: Color = hex(0x84c4ff);
pub const RUBY: Color = hex(0xe0224a);
pub const TEAL: Color = hex(0x14909c);
pub const LEAF: Color = hex(0x1aa463);
pub const LIME: Color = hex(0x9bd84a);
pub const ORANGE: Color = hex(0xff8a24);
pub const PINK: Color = hex(0xff9cb4);
pub const VIOLET: Color = hex(0x7a4cd0);
pub const TYRE: Color = hex(0x342c68);
pub const GLASS: Color = hex(0xb4e4ff);
pub const BARK: Color = hex(0xa85e34);
pub const HEART: Color = hex(0xffd896);
pub const WICKER: Color = hex(0xdc9c50);
pub const FUR: Color = hex(0xb8683a);

pub const RINGS: usize = 6;

/// What one farm is printed in.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub light: Light,
    /// The middle of what the river reflects, and its rings.
    pub heart: Vec2,
    pub water: [Color; RINGS],
    pub glint: Color,
    /// Grass, and the tufts on it.
    pub grass: [Color; 2],
    /// The farm tracks, and the ruts in them.
    pub track: [Color; 2],
    pub hedge: Color,
    pub bloom: Color,
    /// What drifts on the wind.
    pub drift: Color,
}

/// The light comes from the upper left, the same all over the farm.
const fn light(sun: Color, shade: Color) -> Light {
    Light {
        at: vec2(-3_000.0, 0.0),
        sun,
        shade,
    }
}

const PALETTES: [Palette; FARMS] = [
    // Buttercup Farm: a high summer sun.
    Palette {
        light: light(hex(0xfff3b0), hex(0x4a4aa0)),
        heart: vec2(900.0, 180.0),
        water: [
            hex(0xfffbd8),
            hex(0xffdc5c),
            hex(0x58d0e4),
            hex(0x249cd8),
            hex(0x1a6cc4),
            hex(0x1549a0),
        ],
        glint: hex(0xf4ffff),
        grass: [hex(0x2cae5e), hex(0x1b8c50)],
        track: [hex(0xf0b45c), hex(0xd48e42)],
        hedge: hex(0x12804a),
        bloom: hex(0xffe04a),
        drift: hex(0xfff6c0),
    },
    // Orchard Farm: a pink morning, and blossom everywhere.
    Palette {
        light: light(hex(0xffe8cc), hex(0x6a4aa8)),
        heart: vec2(380.0, 180.0),
        water: [
            hex(0xfff4e4),
            hex(0xffc4b4),
            hex(0xf58cae),
            hex(0xac68c4),
            hex(0x5c50b8),
            hex(0x38389a),
        ],
        glint: hex(0xfff0f4),
        grass: [hex(0x5cbf62), hex(0x369a58)],
        track: [hex(0xf09a80), hex(0xd2705e)],
        hedge: hex(0xf07ca8),
        bloom: hex(0xffd4e2),
        drift: hex(0xffc4d8),
    },
    // Pumpkin Farm: a low red harvest sun.
    Palette {
        light: light(hex(0xffe49a), hex(0x6a2f86)),
        heart: vec2(640.0, 180.0),
        water: [
            hex(0xfff0a8),
            hex(0xffb838),
            hex(0xf07034),
            hex(0xb8385c),
            hex(0x702468),
            hex(0x441a60),
        ],
        glint: hex(0xffe69a),
        grass: [hex(0xd8a42c), hex(0xac7420)],
        track: [hex(0xa04a50), hex(0x7e3048)],
        hedge: hex(0xc84a2c),
        bloom: hex(0xff8a24),
        drift: hex(0xff9c3c),
    },
    // Frosty Farm: a white sun in a frozen sky.
    Palette {
        light: light(hex(0xffffff), hex(0x5068c0)),
        heart: vec2(960.0, 180.0),
        water: [
            hex(0xffffff),
            hex(0xb4f0ee),
            hex(0x56c4d8),
            hex(0x2884c0),
            hex(0x1b4e9e),
            hex(0x142f78),
        ],
        glint: hex(0xffffff),
        grass: [hex(0xe4f0ff), hex(0xb4cdf2)],
        track: [hex(0x86a4dc), hex(0x6484c4)],
        hedge: hex(0x1f7c8c),
        bloom: hex(0xffffff),
        drift: hex(0xffffff),
    },
    // Moonlight Farm: a full moon.
    Palette {
        light: light(hex(0xe6ecff), hex(0x4038a0)),
        heart: vec2(420.0, 180.0),
        water: [
            hex(0xfffce4),
            hex(0xffe9a2),
            hex(0x7e7cdc),
            hex(0x4844b4),
            hex(0x2c248a),
            hex(0x1a1060),
        ],
        glint: hex(0xfff4c4),
        grass: [hex(0x1a6a78), hex(0x114e66)],
        track: [hex(0x5450a8), hex(0x3e3a8c)],
        hedge: hex(0x14506e),
        bloom: hex(0xa8c0ff),
        drift: hex(0xe8ff7a),
    },
];

/// `farm` is from 1.
pub fn palette(farm: usize) -> &'static Palette {
    &PALETTES[farm.clamp(1, FARMS) - 1]
}
