//! The colours of people and things, and the few that each country is printed in.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::model::Light;
use crate::shared::ink::hex;

pub const WHITE: Color = hex(0xfffaf0);
/// Words and the darkest lines.
pub const SOOT: Color = hex(0x180b2c);
pub const PAPER: Color = hex(0xfbeccb);
pub const RED: Color = hex(0xe8264c);
pub const GOLD: Color = hex(0xffc848);
pub const TEAL: Color = hex(0x128a9a);
pub const LEAF: Color = hex(0x1aa463);

/// The wall's panels, and the jewel colours of the words and buttons on them.
pub const NIGHT: Color = hex(0x241668);
pub const CORAL: Color = hex(0xff6470);
pub const MINT: Color = hex(0x6cf0a0);
pub const SKY: Color = hex(0x84c4ff);
pub const SAPPHIRE: Color = hex(0x2358d8);
pub const RUBY: Color = hex(0xd01c46);
pub const EMERALD: Color = hex(0x0f8f58);

pub const SKIN: Color = hex(0xf0ad7c);
pub const BLUSH: Color = hex(0xec7f63);
pub const LIPS: Color = hex(0x7a2430);
pub const EYE: Color = hex(0x221626);
pub const STEEL: Color = hex(0xa6c0e4);
pub const SILVER: Color = hex(0xc6d8f4);
pub const BRONZE: Color = hex(0xd88a38);
pub const COPPER: Color = hex(0xd0693a);
pub const GILT: Color = hex(0xf8b830);
pub const CRIMSON: Color = hex(0xe8223e);
pub const CLOTH: Color = hex(0xc01238);
pub const LEATHER: Color = hex(0x84402c);

pub const GINGER: Color = hex(0xf4801c);
pub const STRAW: Color = hex(0xf8cc40);
pub const TAR: Color = hex(0x342c68);
pub const SLATE: Color = hex(0x8b8fae);
pub const FUR: Color = hex(0x8c5638);
pub const MOSS: Color = hex(0x1f9a68);
pub const PLAID: Color = hex(0x128a9a);
pub const CHECK: Color = hex(0xe8264c);
pub const LINEN: Color = hex(0xfdf3df);
pub const HORN: Color = hex(0xf6e4bd);
pub const WOAD: Color = hex(0x2a62e4);
pub const WICKER: Color = hex(0xd2924a);
pub const BREAD: Color = hex(0xeba24c);

/// How many rings there are round each sun.
pub const RINGS: usize = 7;

/// What one country is printed in.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub light: Light,
    /// The middle of the sky's rings, the first ring's size, and how much each adds.
    pub heart: Vec2,
    pub first: f32,
    pub step: f32,
    pub sky: [Color; RINGS],
    /// Land from the furthest to the nearest.
    pub land: [Color; 3],
    pub turf: Color,
    pub road: Color,
    pub shadow: Color,
    pub rock: Color,
    pub stone: Color,
    pub water: [Color; 2],
    pub glint: Color,
    /// The wall below, which takes the darkest of the country's colours.
    pub wall: Color,
}

const PALETTES: [Palette; 6] = [
    // The Tiber: a giant gold sun going down behind Rome.
    Palette {
        light: Light {
            at: vec2(735.0, 190.0),
            sun: hex(0xfff0b0),
            shade: hex(0x6a2f86),
        },
        heart: vec2(735.0, 178.0),
        first: 118.0,
        step: 88.0,
        sky: [
            hex(0xfffbe0),
            hex(0xffe67e),
            hex(0xffbe40),
            hex(0xf6862e),
            hex(0xdc4e3e),
            hex(0xa02858),
            hex(0x5c1864),
        ],
        land: [hex(0xc4525c), hex(0x862a5e), hex(0x4a1852)],
        turf: hex(0x2f8a56),
        road: hex(0xf0ac68),
        shadow: hex(0x7c2c5c),
        rock: hex(0x8a3260),
        stone: hex(0xfdd68c),
        water: [hex(0xf28c48), hex(0x1e1862)],
        glint: hex(0xffe69a),
        wall: hex(0x1c1048),
    },
    // The Po: the first sun of the day on the Alps.
    Palette {
        light: Light {
            at: vec2(760.0, 200.0),
            sun: hex(0xffe0c4),
            shade: hex(0x3c50b4),
        },
        heart: vec2(735.0, 262.0),
        first: 74.0,
        step: 92.0,
        sky: [
            hex(0xfff8e0),
            hex(0xffd2a4),
            hex(0xf2a09a),
            hex(0x9c80c8),
            hex(0x5064bc),
            hex(0x263f9c),
            hex(0x132a78),
        ],
        land: [hex(0x5c80c4), hex(0x2c5ea4), hex(0x123c78)],
        turf: hex(0x1f9e7c),
        road: hex(0xdfeafa),
        shadow: hex(0x4c68b4),
        rock: hex(0x30529c),
        stone: hex(0xffe2a2),
        water: [hex(0x8fbcf2), hex(0x0c2a74)],
        glint: hex(0xffffff),
        wall: hex(0x0b1d52),
    },
    // The Rhone: a lavender dusk and a great moon.
    Palette {
        light: Light {
            at: vec2(790.0, 170.0),
            sun: hex(0xffeec0),
            shade: hex(0x4a2c9c),
        },
        heart: vec2(790.0, 146.0),
        first: 112.0,
        step: 84.0,
        sky: [
            hex(0xfff2c4),
            hex(0xffb4bc),
            hex(0xea7cba),
            hex(0xb450c2),
            hex(0x7834b4),
            hex(0x4a1e92),
            hex(0x2a106a),
        ],
        land: [hex(0x8e4cc4), hex(0x5c2ca2), hex(0x34186e)],
        turf: hex(0xa45cf0),
        road: hex(0xf2bcd2),
        shadow: hex(0x60349c),
        rock: hex(0x5e3094),
        stone: hex(0xffdca2),
        water: [hex(0xda7cca), hex(0x1c1464)],
        glint: hex(0xfff0c4),
        wall: hex(0x190d4a),
    },
    // The Rhine: shafts of sun through a dark forest.
    Palette {
        light: Light {
            at: vec2(720.0, 100.0),
            sun: hex(0xfff6a4),
            shade: hex(0x14606c),
        },
        heart: vec2(720.0, 70.0),
        first: 60.0,
        step: 86.0,
        sky: [
            hex(0xfffcd4),
            hex(0xf4f08a),
            hex(0xaee474),
            hex(0x50cc84),
            hex(0x1ea47e),
            hex(0x0d7872),
            hex(0x07525c),
        ],
        land: [hex(0x2ea47c), hex(0x0f6e60), hex(0x053c42)],
        turf: hex(0x1ca866),
        road: hex(0xecda8a),
        shadow: hex(0x2c7464),
        rock: hex(0x1e605c),
        stone: hex(0xfce4a4),
        water: [hex(0x80dc94), hex(0x05343f)],
        glint: hex(0xfbffc4),
        wall: hex(0x05242c),
    },
    // The Thames: a rainbow after the rain, or during it.
    Palette {
        light: Light {
            at: vec2(1500.0, 120.0),
            sun: hex(0xfff4cc),
            shade: hex(0x34508c),
        },
        heart: vec2(720.0, 338.0),
        first: 194.0,
        step: 21.0,
        sky: [
            hex(0xc8f2ea),
            hex(0x9a5cf0),
            hex(0x2f8cf8),
            hex(0x2cd07c),
            hex(0xffdc40),
            hex(0xff5a48),
            hex(0x2e6096),
        ],
        land: [hex(0x5ca0b4), hex(0x207e72), hex(0x0d4c52)],
        turf: hex(0x3cb868),
        road: hex(0xe8e0bc),
        shadow: hex(0x4e7090),
        rock: hex(0x3c6084),
        stone: hex(0xffe8b0),
        water: [hex(0x88bcd4), hex(0x0f3262)],
        glint: hex(0xf4fbff),
        wall: hex(0x0b2246),
    },
    // The Tyne: northern lights over the Wall, and a chain of beacons.
    Palette {
        light: Light {
            at: vec2(1064.0, 150.0),
            sun: hex(0xffbe5c),
            shade: hex(0x38329c),
        },
        heart: vec2(1064.0, 116.0),
        first: 26.0,
        step: 58.0,
        sky: [
            hex(0xffe28c),
            hex(0xb44a7c),
            hex(0x7c3692),
            hex(0x4c2a92),
            hex(0x2e2282),
            hex(0x1d196a),
            hex(0x110f4e),
        ],
        land: [hex(0x3e2e92), hex(0x2b1d72), hex(0x170f4a)],
        turf: hex(0xb446a4),
        road: hex(0xc4acdc),
        shadow: hex(0x3c2e7e),
        rock: hex(0x4c3692),
        stone: hex(0xffdaa2),
        water: [hex(0x5c54c4), hex(0x0f0d46)],
        glint: hex(0x9df5c4),
        wall: hex(0x0d0936),
    },
];

/// What the country at a bridge, from 1 to 6, is printed in.
pub fn palette(bridge: usize) -> &'static Palette {
    &PALETTES[bridge.clamp(1, PALETTES.len()) - 1]
}
