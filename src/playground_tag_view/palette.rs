//! Colours: one set for the children and the signs, and one for each playground.

use macroquad::prelude::Color;

use crate::shared::ink::hex;
use crate::shared::screens::Theme;

/// Outlines, and the darkest words.
pub const LINE: Color = hex(0x2b2140);
pub const CREAM: Color = hex(0xfff6e0);
pub const BOARD: Color = hex(0x24453f);
pub const BOARD_DEEP: Color = hex(0x1b3531);
pub const WOOD: Color = hex(0xc98a4b);
pub const WOOD_DARK: Color = hex(0x8f5a2e);

/// Whoever is it. Nothing else in the game is this red.
pub const IT: Color = hex(0xff3b30);
pub const IT_DEEP: Color = hex(0xb81620);
/// The player. Nothing else is this yellow.
pub const YOU: Color = hex(0xffd83a);
/// Whoever cannot be tagged.
pub const SAFE: Color = hex(0x8fe6ff);
pub const STAR: Color = hex(0xffc62e);

pub const THEME: Theme = Theme {
    ink: LINE,
    paper: CREAM,
    shade: hex(0xe6d8b8),
    accent: hex(0xe8452f),
    lit: YOU,
    bright: hex(0xffffff),
};

pub const MARBLES: [(Color, Color); 5] = [
    (hex(0x35b6ff), hex(0xc9f1ff)),
    (hex(0xff7ac0), hex(0xffe0f1)),
    (hex(0x63d64f), hex(0xe2ffd0)),
    (hex(0xff9a3c), hex(0xffe9c4)),
    (hex(0xa97bff), hex(0xeadfff)),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Petals,
    Clear,
    Leaves,
    Snow,
    Bunting,
}

/// How one playground looks.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub name: &'static str,
    pub weather: Weather,
    pub ground: Color,
    pub ground_low: Color,
    /// Ground under a hedge's edge.
    pub shadow: Color,
    pub speck: Color,
    pub chalk: Color,
    pub hedge_line: Color,
    pub hedge_side: Color,
    pub hedge_top: Color,
    pub hedge_leaf: Color,
    /// Something scattered on the hedge: blossom, snow or turning leaves.
    pub hedge_spot: Color,
    pub canopy: Color,
    pub canopy_lit: Color,
    pub frame: [Color; 2],
    pub mat: Color,
}

pub const LOOKS: [Look; 5] = [
    Look {
        name: "MORNING PLAY",
        weather: Weather::Petals,
        ground: hex(0x8d97ad),
        ground_low: hex(0x7f89a2),
        shadow: hex(0x68718b),
        speck: hex(0x9ea8bd),
        chalk: hex(0xf4f7ff),
        hedge_line: hex(0x1f5538),
        hedge_side: hex(0x2f7d47),
        hedge_top: hex(0x57b356),
        hedge_leaf: hex(0x83d268),
        hedge_spot: hex(0xffc4dc),
        canopy: hex(0x4fa851),
        canopy_lit: hex(0x86d168),
        frame: [hex(0xf0574a), hex(0x3f8df0)],
        mat: hex(0x4f7fae),
    },
    Look {
        name: "LUNCH TIME",
        weather: Weather::Clear,
        ground: hex(0xb9a58e),
        ground_low: hex(0xab957d),
        shadow: hex(0x8f7a66),
        speck: hex(0xcab8a2),
        chalk: hex(0xfffbf0),
        hedge_line: hex(0x2c5a2a),
        hedge_side: hex(0x478336),
        hedge_top: hex(0x7cbd4a),
        hedge_leaf: hex(0xaade66),
        hedge_spot: hex(0xffffff),
        canopy: hex(0x5aa544),
        canopy_lit: hex(0x94d35c),
        frame: [hex(0x2fb5a5), hex(0xff9d3a)],
        mat: hex(0x7b6ab0),
    },
    Look {
        name: "AUTUMN LEAVES",
        weather: Weather::Leaves,
        ground: hex(0x968a92),
        ground_low: hex(0x877b85),
        shadow: hex(0x6d626e),
        speck: hex(0xa79ba2),
        chalk: hex(0xfff3e2),
        hedge_line: hex(0x5c3a1f),
        hedge_side: hex(0x8a5a26),
        hedge_top: hex(0xc58a35),
        hedge_leaf: hex(0xe6b24d),
        hedge_spot: hex(0xd9532c),
        canopy: hex(0xe0702c),
        canopy_lit: hex(0xf7a83e),
        frame: [hex(0x3f8df0), hex(0xf3c33a)],
        mat: hex(0x5b6b8c),
    },
    Look {
        name: "SNOW DAY",
        weather: Weather::Snow,
        ground: hex(0xc3d5e8),
        ground_low: hex(0xb2c7de),
        shadow: hex(0x94adca),
        speck: hex(0xdbe8f5),
        chalk: hex(0xffffff),
        hedge_line: hex(0x1f4a50),
        hedge_side: hex(0x2e6b66),
        hedge_top: hex(0x4d9180),
        hedge_leaf: hex(0x6fb09a),
        hedge_spot: hex(0xffffff),
        canopy: hex(0x3f8576),
        canopy_lit: hex(0xf4faff),
        frame: [hex(0xe0525c), hex(0x5a6fe0)],
        mat: hex(0x7d93b8),
    },
    Look {
        name: "LAST DAY OF TERM",
        weather: Weather::Bunting,
        ground: hex(0xc98f74),
        ground_low: hex(0xba7f66),
        shadow: hex(0x9a6654),
        speck: hex(0xd9a58b),
        chalk: hex(0xfff8e6),
        hedge_line: hex(0x23553f),
        hedge_side: hex(0x33805a),
        hedge_top: hex(0x55b873),
        hedge_leaf: hex(0x8adb8c),
        hedge_spot: hex(0xffe066),
        canopy: hex(0x4aa564),
        canopy_lit: hex(0x86d682),
        frame: [hex(0xe95fa5), hex(0x37a6e6)],
        mat: hex(0x6a5fa8),
    },
];

/// The look of a playground, counting from 0.
pub fn look(round: usize) -> &'static Look {
    &LOOKS[round.min(LOOKS.len() - 1)]
}
