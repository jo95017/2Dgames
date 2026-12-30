//! The papers: a set for each landscape, and the ones that never change.

use macroquad::prelude::Color;

use crate::shared::ink::hex;

pub const WHITE: Color = hex(0xfffdf6);
/// Outlines, words and shadows: a warm brown, never quite black.
pub const BARK: Color = hex(0x3a2418);
pub const CREAM: Color = hex(0xfff1d6);
pub const ORANGE: Color = hex(0xf5821f);
pub const RUST: Color = hex(0xc9560f);
pub const LEAF: Color = hex(0x4f8a2f);
pub const RED: Color = hex(0xd8342b);
pub const GOLD: Color = hex(0xffc83d);
pub const TEAL: Color = hex(0x1f9e96);
pub const PINK: Color = hex(0xef5a8c);
pub const OGRE: Color = hex(0x8fc04a);
pub const CARDS: [Color; 4] = [hex(0xd9a566), hex(0xc99153), hex(0xe2b478), hex(0xbf8547)];

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub top: Color,
    pub low: Color,
    pub sun: Color,
    pub far: Color,
    pub mid: Color,
    pub edge: Color,
    pub ground: Color,
    pub deep: Color,
}

const fn palette(papers: [u32; 8]) -> Palette {
    Palette {
        top: hex(papers[0]),
        low: hex(papers[1]),
        sun: hex(papers[2]),
        far: hex(papers[3]),
        mid: hex(papers[4]),
        edge: hex(papers[5]),
        ground: hex(papers[6]),
        deep: hex(papers[7]),
    }
}

const PALETTES: [Palette; 8] = [
    // Daisy meadow: a spring morning.
    palette([
        0x6cc5ee, 0xd8f2f4, 0xfff3b0, 0xa9dcc0, 0x7fc98a, 0xb5e05a, 0x6bb845, 0x3f8a3a,
    ]),
    // Rolling hills: late summer gold.
    palette([
        0x58b4e0, 0xfdeec2, 0xffe48a, 0xe8d28a, 0xd0b45a, 0xf2cf57, 0xc99a35, 0x8f6a26,
    ]),
    // Duck pond: soft and green.
    palette([
        0x86cfd8, 0xeaf6dc, 0xffffff, 0xaed9b6, 0x74b896, 0x9bd66a, 0x4fa36a, 0x2f7454,
    ]),
    // The big hill: heather in the evening.
    palette([
        0x7a6fc4, 0xffc9a8, 0xffe0a0, 0xc79ac4, 0x9a6fae, 0xc58ad0, 0x7d5599, 0x54386f,
    ]),
    // Cliff top: chalk and sea air.
    palette([
        0x3fa0dc, 0xcdeefa, 0xfff6cf, 0x9fd4e6, 0x6fb4cf, 0x9ad06a, 0xe9e2cc, 0xb9ad8c,
    ]),
    // Red canyon.
    palette([
        0xf29a4a, 0xffe2a6, 0xfff0b8, 0xe9a060, 0xd0713f, 0xf0894a, 0xb84a2a, 0x7d2d20,
    ]),
    // Snowy peaks.
    palette([
        0x5a86c8, 0xdfeaf8, 0xffffff, 0xb4cbe8, 0x89a8d2, 0xffffff, 0xc4d8ee, 0x7e9cc4,
    ]),
    // Ogre island: a stormy sunset.
    palette([
        0x3b2a66, 0xf2708a, 0xffd27a, 0x8d4a86, 0x64376f, 0x8fae4a, 0x55703a, 0x34482e,
    ]),
];

pub fn of_castle(castle: usize) -> &'static Palette {
    &PALETTES[castle.clamp(1, PALETTES.len()) - 1]
}
