//! Gem Drop's colours: jewels and gold against deep rock.

use macroquad::prelude::Color;

use crate::gem_drop::board::Colour;
use crate::shared::ink::hex;
use crate::shared::screens::Theme;

pub const NIGHT: Color = hex(0x160d2e);
pub const IVORY: Color = hex(0xf4e7cb);
pub const WHITE: Color = hex(0xffffff);
pub const GOLD_DEEP: Color = hex(0x7a4310);
pub const GOLD_DARK: Color = hex(0xb9761c);
pub const GOLD: Color = hex(0xeeb03a);
pub const GOLD_PALE: Color = hex(0xffe39a);

pub const THEME: Theme = Theme {
    ink: hex(0x21123f),
    paper: IVORY,
    shade: hex(0xd9c59c),
    accent: hex(0xb3224f),
    lit: hex(0xffc64a),
    bright: hex(0xfff6e2),
};

/// A gem's colours, from its darkest facet to its brightest glint.
pub type Tones = [Color; 5];

pub fn tones(colour: Colour) -> Tones {
    match colour {
        Colour::Ruby => [0x4d0319, 0x9c0c2e, 0xe0234a, 0xff6b7c, 0xffdcd8],
        Colour::Emerald => [0x03382a, 0x08704a, 0x18b068, 0x66eb9b, 0xe0ffe8],
        Colour::Sapphire => [0x0b1a66, 0x1741bd, 0x2f7ef2, 0x80bcff, 0xe4f2ff],
        Colour::Topaz => [0x6e3300, 0xc46a08, 0xf8a91c, 0xffd95e, 0xfff8d6],
        Colour::Amethyst => [0x35106b, 0x6a25b8, 0xa055ee, 0xd3a0ff, 0xf6e8ff],
        Colour::Diamond => [0x4a6786, 0x86aac6, 0xc4e0ee, 0xeefaff, 0xffffff],
    }
    .map(hex)
}

/// The light in the cavern, different in each level.
#[derive(Clone, Copy)]
pub struct Tint {
    /// Rock in shadow, rock in light, and the glow behind the board.
    pub deep: Color,
    pub mid: Color,
    pub glow: Color,
    pub crystal: Tones,
}

pub fn tint(level: usize) -> Tint {
    let (deep, mid, glow, crystal) = match level % 7 {
        0 => (0x2a1436, 0x6b3148, 0xd98848, Colour::Topaz),
        1 => (0x0e2348, 0x215c8c, 0x7fcbe6, Colour::Diamond),
        2 => (0x0c2a30, 0x1c6460, 0x72c990, Colour::Emerald),
        3 => (0x2e1040, 0x7a2a6c, 0xe07aa6, Colour::Ruby),
        4 => (0x12174e, 0x3a3f9e, 0x86a4f4, Colour::Sapphire),
        5 => (0x0a2440, 0x14607c, 0x4fc4c4, Colour::Sapphire),
        _ => (0x260f48, 0x5e2c94, 0xe0a860, Colour::Amethyst),
    };
    Tint {
        deep: hex(deep),
        mid: hex(mid),
        glow: hex(glow),
        crystal: tones(crystal),
    }
}
