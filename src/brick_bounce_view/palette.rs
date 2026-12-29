//! The colours: four glasses, a sky and a neon tube for each wall.

use macroquad::prelude::Color;

use crate::brick_bounce::GiftKind;
use crate::shared::ink::hex;

pub const WHITE: Color = hex(0xffffff);
/// Outlines and deep shadow: never quite black.
pub const NIGHT: Color = hex(0x140f30);
/// Words on the dark.
pub const PALE: Color = hex(0xeae6ff);
/// Bursting bricks look the same in every wall, and so do unbreakable ones.
pub const HOT: Color = hex(0xff5a1f);
pub const EMBER: Color = hex(0xffd34d);
pub const STEEL: Color = hex(0x8c93b8);
pub const STEEL_DARK: Color = hex(0x474c72);

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub top: Color,
    pub low: Color,
    /// The great shape behind the wall.
    pub motif: Color,
    pub neon: Color,
    pub glass: [Color; 4],
}

const fn palette(top: u32, low: u32, motif: u32, neon: u32, glass: [u32; 4]) -> Palette {
    Palette {
        top: hex(top),
        low: hex(low),
        motif: hex(motif),
        neon: hex(neon),
        glass: [hex(glass[0]), hex(glass[1]), hex(glass[2]), hex(glass[3])],
    }
}

const PALETTES: [Palette; 9] = [
    // First light: a sunrise.
    palette(
        0x2b1b5e,
        0xa8386b,
        0xff8a5c,
        0xffb45e,
        [0xffe27a, 0xffa94a, 0xff6f61, 0xe0529c],
    ),
    // Viaduct: a river valley at noon.
    palette(
        0x0f4a63,
        0x1c8a86,
        0x7fe0c4,
        0x7df5d5,
        [0xf6f0c4, 0xffb347, 0xef6a4c, 0x58d6b4],
    ),
    // Fuses: violet and lime.
    palette(
        0x2a0f4a,
        0x5b2190,
        0xb05cff,
        0xc6ff4a,
        [0xc6ff4a, 0x4de8ff, 0x7fc93a, 0x3f9be0],
    ),
    // Tide: deep water.
    palette(
        0x0b2c66,
        0x1168a6,
        0x4cc3f0,
        0x62e0ff,
        [0xd4f7ff, 0x62e0ff, 0x4a9dff, 0x8f7bff],
    ),
    // Gatehouse: rose and wine.
    palette(
        0x44103c,
        0x8e2350,
        0xff7fa5,
        0xff9ec2,
        [0xffc4d6, 0xff5f8f, 0xb96bff, 0xffa65c],
    ),
    // Clockwork: brass on bottle green.
    palette(
        0x0d3b3a,
        0x24705a,
        0xe6b450,
        0xffd36a,
        [0xffe9a8, 0xf2b63c, 0xd9803a, 0x7fe3b0],
    ),
    // Skyline: city lights at dusk.
    palette(
        0x141c52,
        0x6a3a8c,
        0xff9a7a,
        0xff7ad9,
        [0xffd76a, 0x59d8ff, 0xff7ad9, 0xf4f0ff],
    ),
    // Lift shafts: cold steel and signal lights.
    palette(
        0x182a45,
        0x3a5f80,
        0x9fd0e8,
        0x7cf0ff,
        [0x7cf0ff, 0xb8f06a, 0xffd24d, 0xff7a6b],
    ),
    // The vault: gold and violet.
    palette(
        0x2c1250,
        0x7a2f6e,
        0xffcf5c,
        0xffd95e,
        [0xc99bff, 0xffd95e, 0x5ce0d8, 0xfff3c0],
    ),
];

pub fn of_wall(wall: usize) -> &'static Palette {
    &PALETTES[wall.clamp(1, PALETTES.len()) - 1]
}

pub fn of_gift(kind: GiftKind) -> Color {
    match kind {
        GiftKind::Wide => hex(0x35c8f0),
        GiftKind::Three => hex(0xffc93c),
        GiftKind::Slow => hex(0x8f7bff),
        GiftKind::Magnet => hex(0xff4d6d),
        GiftKind::Net => hex(0x3ddc84),
        GiftKind::Rush => hex(0xff8a1f),
    }
}
