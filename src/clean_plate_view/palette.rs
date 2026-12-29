//! The colours of the game: bright ones, all outlined in the same dark plum.

use macroquad::prelude::Color;

use crate::clean_plate::{Course, Kind};
use crate::shared::ink::hex;

pub const INK: Color = hex(0x3b1d3f);
pub const CREAM: Color = hex(0xfff5de);
pub const WHITE: Color = hex(0xffffff);
pub const TOMATO: Color = hex(0xec4141);
pub const SUN: Color = hex(0xffcb3d);
pub const ORANGE: Color = hex(0xff8f2e);
pub const LEAF: Color = hex(0x5cbf4a);
pub const FOREST: Color = hex(0x3a9a48);
pub const LIME: Color = hex(0xb5e36a);
pub const COCOA: Color = hex(0x8a4f2b);
pub const COCOA_LIT: Color = hex(0xb0703f);
pub const PINK: Color = hex(0xff9dc4);
pub const ROSE: Color = hex(0xf0679d);
pub const WAFFLE: Color = hex(0xf2b661);
pub const WAFFLE_DARK: Color = hex(0xd08a3c);
pub const DOUGH: Color = hex(0xe9a654);
pub const SKY: Color = hex(0x58b7e8);
pub const DEEP: Color = hex(0x2f7fc1);
pub const MINT: Color = hex(0x7fdcc4);
pub const TEAL: Color = hex(0x1fa59a);
pub const GRAPE: Color = hex(0x9a62d0);
pub const STEEL: Color = hex(0x8fa6b8);
pub const STEEL_LIT: Color = hex(0xc4d3de);
pub const MOUSE: Color = hex(0xb3a6b5);
pub const SHADE: Color = hex(0xe5d9c4);

/// Colours for sprinkles and confetti.
pub const SWEETS: [Color; 6] = [TOMATO, SUN, SKY, LEAF, PINK, GRAPE];

pub fn crumbs(kind: Kind) -> Color {
    match kind {
        Kind::Broccoli | Kind::PeaPod | Kind::Pea => LEAF,
        Kind::Carrot => ORANGE,
        Kind::Chocolate => COCOA,
        Kind::IceCream => PINK,
        Kind::Doughnut => DOUGH,
        Kind::Jelly => TOMATO,
    }
}

/// How the table is woven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weave {
    Gingham,
    Spots,
    Zigzag,
    Diamonds,
    Doilies,
}

/// What the table stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ground {
    Tiles,
    Boards,
    Grass,
    Carpet,
}

/// The look of one course: its cloth and the floor beside it.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub cloth: Color,
    pub thread: Color,
    pub hem: Color,
    pub weave: Weave,
    pub floor: Color,
    pub floor_dark: Color,
    pub ground: Ground,
    pub chair: Color,
}

impl Look {
    pub fn of(course: Course) -> Self {
        match course {
            Course::Breakfast => Self {
                cloth: hex(0xfff3cf),
                thread: hex(0x8fcdee),
                hem: hex(0x4ba3da),
                weave: Weave::Gingham,
                floor: hex(0xf6cf8b),
                floor_dark: hex(0xecba6b),
                ground: Ground::Tiles,
                chair: hex(0xe58a4e),
            },
            Course::Lunch => Self {
                cloth: hex(0xcdeed8),
                thread: hex(0xfdfbea),
                hem: hex(0x35a583),
                weave: Weave::Spots,
                floor: hex(0xdba06a),
                floor_dark: hex(0xc98a55),
                ground: Ground::Boards,
                chair: hex(0xf2c14e),
            },
            Course::Picnic => Self {
                cloth: hex(0xfff4e8),
                thread: hex(0xf59a94),
                hem: hex(0xe25555),
                weave: Weave::Gingham,
                floor: hex(0x96d16a),
                floor_dark: hex(0x7cbd54),
                ground: Ground::Grass,
                chair: hex(0x7cbd54),
            },
            Course::Party => Self {
                cloth: hex(0xd9e4ff),
                thread: hex(0xb9a7f0),
                hem: hex(0x7e5bd6),
                weave: Weave::Zigzag,
                floor: hex(0xf7a8c4),
                floor_dark: hex(0xee8fb2),
                ground: Ground::Boards,
                chair: hex(0x59b8e0),
            },
            Course::Banquet => Self {
                cloth: hex(0xf3d6a6),
                thread: hex(0xe3b56c),
                hem: hex(0xa8344f),
                weave: Weave::Diamonds,
                floor: hex(0xb8506a),
                floor_dark: hex(0xa03f5a),
                ground: Ground::Carpet,
                chair: hex(0xe0a53a),
            },
        }
    }

    /// The table laid for the wedding cake.
    pub fn wedding() -> Self {
        Self {
            cloth: hex(0xe3f1f7),
            thread: hex(0xffffff),
            hem: hex(0xe887ab),
            weave: Weave::Doilies,
            floor: hex(0xc7b3ea),
            floor_dark: hex(0xb49bdf),
            ground: Ground::Carpet,
            chair: hex(0xffffff),
        }
    }
}
