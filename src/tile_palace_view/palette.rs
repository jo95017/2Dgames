//! The jewel colours that the palace is printed in, and the lamp that lights it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

pub use crate::shared::face::{EYE, LIPS, MOUTH};
use crate::shared::ink::{Ink, Place, hex};
use crate::shared::model::{Lamp, Light, Pen};
pub use crate::shared::nest::Nest;
pub use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};

pub const PAPER: Color = hex(0xfbeccb);
pub const CORAL: Color = hex(0xff6470);
pub const MINT: Color = hex(0x6cf0a0);
pub const SKY: Color = hex(0x84c4ff);

pub const RUBY: Color = hex(0xe02048);
pub const WINE: Color = hex(0x8c1450);
pub const SAPPHIRE: Color = hex(0x2a62e4);
pub const EMERALD: Color = hex(0x12a068);
pub const TEAL: Color = hex(0x12929e);
pub const VIOLET: Color = hex(0x7a3cc8);
pub const AMBER: Color = hex(0xf6962c);
pub const GILT: Color = hex(0xf8b830);
pub const ROSE: Color = hex(0xff8fa8);

pub const SKIN: Color = hex(0xf8c09a);
pub const BLUSH: Color = hex(0xf4708a);
pub const LILAC: Color = hex(0xb48ae8);
/// The powdered wig, and other linen.
pub const POWDER: Color = hex(0xf4e4fc);
pub const LINEN: Color = hex(0xfdf3df);
pub const VELVET: Color = hex(0x6a56b4);
pub const MAUVE: Color = hex(0x8a70c0);
pub const PINK: Color = hex(0xff9c9c);
pub const WOOD: Color = hex(0xb0643a);
pub const DARK_WOOD: Color = hex(0x7a3a34);
pub const STEEL: Color = hex(0xb4c8ec);
pub const PLASTER: Color = hex(0xe8dcd4);
pub const GRASS: Color = hex(0x2f9e54);

/// The lamp that hangs in every room, and lights every picture, from the upper left.
pub const WARM: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff0b8),
    shade: hex(0x84408c),
};
/// The same by night, for pictures with a moon.
pub const COOL: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xf0f4ff),
    shade: hex(0x5a50b8),
};

/// A pen that draws upwards from `at`, at any size.
pub fn pen(ink: &mut Ink, light: Light, at: Vec2, size: f32) -> Pen<'_> {
    Pen {
        ink,
        lamp: Lamp {
            light,
            way: vec2(-0.6, -0.8),
        },
        place: Place::new(at).scaled(size, size),
    }
}
