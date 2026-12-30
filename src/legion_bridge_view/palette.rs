//! The colours of people and things, and the few that each country is printed in.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::model::Light;
use crate::shared::ink::hex;

pub const WHITE: Color = hex(0xfffaf0);
/// Words and the darkest lines.
pub const SOOT: Color = hex(0x2a1a2e);
pub const PAPER: Color = hex(0xfbeccb);
pub const RED: Color = hex(0xd8362a);
pub const GOLD: Color = hex(0xffc23d);
pub const TEAL: Color = hex(0x14808a);
pub const LEAF: Color = hex(0x3f8a3a);

pub const SKIN: Color = hex(0xf0ad7c);
pub const BLUSH: Color = hex(0xec7f63);
pub const LIPS: Color = hex(0x7a2430);
pub const EYE: Color = hex(0x221626);
pub const STEEL: Color = hex(0xb9cbdc);
pub const SILVER: Color = hex(0xc9d6e2);
pub const BRONZE: Color = hex(0xd99a45);
pub const COPPER: Color = hex(0xd0693a);
pub const GILT: Color = hex(0xf6b52e);
pub const CRIMSON: Color = hex(0xe02c2c);
pub const CLOTH: Color = hex(0xc4202f);
pub const LEATHER: Color = hex(0x8a4a2c);

pub const GINGER: Color = hex(0xf07a22);
pub const STRAW: Color = hex(0xf5cf62);
pub const TAR: Color = hex(0x3c3350);
pub const SLATE: Color = hex(0x8b8fae);
pub const FUR: Color = hex(0x8c5638);
pub const MOSS: Color = hex(0x4f8a52);
pub const PLAID: Color = hex(0x2f7f8c);
pub const CHECK: Color = hex(0xd63c3c);
pub const LINEN: Color = hex(0xfdf3df);
pub const HORN: Color = hex(0xf6e4bd);
pub const WOAD: Color = hex(0x2f62c0);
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
            shade: hex(0x7c4a86),
        },
        heart: vec2(735.0, 178.0),
        first: 118.0,
        step: 88.0,
        sky: [
            hex(0xfffbe0),
            hex(0xffeea6),
            hex(0xffd971),
            hex(0xffbd55),
            hex(0xfb9a4e),
            hex(0xee7452),
            hex(0xcf5162),
        ],
        land: [hex(0xe89a6c), hex(0xb0647a), hex(0x6f4478)],
        turf: hex(0x7d8a3c),
        road: hex(0xffd79a),
        shadow: hex(0xa65f74),
        rock: hex(0xc97058),
        stone: hex(0xfbe6c2),
        water: [hex(0xf6a45e), hex(0x4b2f6e)],
        glint: hex(0xfff3bd),
        wall: hex(0x40204c),
    },
    // The Po: the first sun of the day on the Alps.
    Palette {
        light: Light {
            at: vec2(760.0, 200.0),
            sun: hex(0xffe3cf),
            shade: hex(0x5470b4),
        },
        heart: vec2(735.0, 262.0),
        first: 74.0,
        step: 92.0,
        sky: [
            hex(0xfffdf0),
            hex(0xffeed0),
            hex(0xffd9bd),
            hex(0xbfe0dc),
            hex(0x7cc8d4),
            hex(0x44a5c4),
            hex(0x2b7fae),
        ],
        land: [hex(0x8fb8c4), hex(0x4f97a0), hex(0x2b7078)],
        turf: hex(0x5fb04c),
        road: hex(0xfbe8cf),
        shadow: hex(0x7f93b4),
        rock: hex(0x6f8db0),
        stone: hex(0xfdf4e6),
        water: [hex(0xa8dcdc), hex(0x175a86)],
        glint: hex(0xffffff),
        wall: hex(0x143c5e),
    },
    // The Rhone: a lavender dusk and a great moon.
    Palette {
        light: Light {
            at: vec2(790.0, 170.0),
            sun: hex(0xfff1c8),
            shade: hex(0x5a48a4),
        },
        heart: vec2(790.0, 146.0),
        first: 112.0,
        step: 84.0,
        sky: [
            hex(0xfff6d4),
            hex(0xf6b9cf),
            hex(0xdb97d0),
            hex(0xb67acb),
            hex(0x8c60bd),
            hex(0x6549a6),
            hex(0x46358a),
        ],
        land: [hex(0x9b77c4), hex(0x6d54ac), hex(0x443a88)],
        turf: hex(0x9a62d8),
        road: hex(0xf2d5dc),
        shadow: hex(0x7a62ae),
        rock: hex(0x8a68b4),
        stone: hex(0xfbeadf),
        water: [hex(0xd79bd0), hex(0x2f2a78)],
        glint: hex(0xfff3cf),
        wall: hex(0x2c2160),
    },
    // The Rhine: shafts of sun through a dark forest.
    Palette {
        light: Light {
            at: vec2(720.0, 100.0),
            sun: hex(0xfff7b0),
            shade: hex(0x2f6a70),
        },
        heart: vec2(720.0, 70.0),
        first: 60.0,
        step: 86.0,
        sky: [
            hex(0xfffde0),
            hex(0xf6f6b0),
            hex(0xd9ec94),
            hex(0xaedb8c),
            hex(0x7cc48c),
            hex(0x4fa88a),
            hex(0x2f8882),
        ],
        land: [hex(0x7dbf90), hex(0x35806f), hex(0x124c50)],
        turf: hex(0x5a9a3a),
        road: hex(0xf0e2a4),
        shadow: hex(0x5e8a68),
        rock: hex(0x5f8a78),
        stone: hex(0xf6efd2),
        water: [hex(0xb4dc98), hex(0x0f4a55)],
        glint: hex(0xfdffd0),
        wall: hex(0x0c3438),
    },
    // The Thames: a rainbow after the rain, or during it.
    Palette {
        light: Light {
            at: vec2(1500.0, 120.0),
            sun: hex(0xfff6d8),
            shade: hex(0x4c6488),
        },
        heart: vec2(720.0, 338.0),
        first: 194.0,
        step: 21.0,
        sky: [
            hex(0xd9eee6),
            hex(0x9a6fd6),
            hex(0x3f9be8),
            hex(0x4fcb82),
            hex(0xffe052),
            hex(0xff6f4a),
            hex(0x5f94b4),
        ],
        land: [hex(0x86b8b0), hex(0x4f9a80), hex(0x22685c)],
        turf: hex(0x76b843),
        road: hex(0xf1e4c4),
        shadow: hex(0x7d9196),
        rock: hex(0x7a8c90),
        stone: hex(0xf8f1e0),
        water: [hex(0xa9c6cf), hex(0x23506e)],
        glint: hex(0xf4fbff),
        wall: hex(0x17364a),
    },
    // The Tyne: northern lights over the Wall, and a chain of beacons.
    Palette {
        light: Light {
            at: vec2(1064.0, 150.0),
            sun: hex(0xffc268),
            shade: hex(0x4452a8),
        },
        heart: vec2(1064.0, 116.0),
        first: 26.0,
        step: 58.0,
        sky: [
            hex(0xffe9a0),
            hex(0x8a5a78),
            hex(0x5f4a86),
            hex(0x3f3f86),
            hex(0x2b3478),
            hex(0x1f2a68),
            hex(0x172058),
        ],
        land: [hex(0x3a4a94), hex(0x2c3878), hex(0x1b2358)],
        turf: hex(0x7a4c9c),
        road: hex(0xc9bfd6),
        shadow: hex(0x4b4a8a),
        rock: hex(0x5a5c9c),
        stone: hex(0xe6dfe6),
        water: [hex(0x3f7f94), hex(0x131c50)],
        glint: hex(0x9df5c4),
        wall: hex(0x10163c),
    },
];

/// What the country at a bridge, from 1 to 6, is printed in.
pub fn palette(bridge: usize) -> &'static Palette {
    &PALETTES[bridge.clamp(1, PALETTES.len()) - 1]
}
