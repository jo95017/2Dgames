//! The jewel colours of a picnic at sunset, and the light that falls on everybody there.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

pub use crate::shared::face::{EYE, LIPS};
use crate::shared::ink::{Ink, Place, hex};
use crate::shared::model::{Lamp, Light, Pen};
pub use crate::shared::nest::Nest;
pub use crate::shared::poster::{GOLD, SOOT, WHITE};

pub const PAPER: Color = hex(0xfdf0d2);
pub const PLUM: Color = hex(0x2c1250);
pub const GRAPE: Color = hex(0x4a1c78);
pub const CORAL: Color = hex(0xff5c60);
pub const MINT: Color = hex(0x7cf0a8);
pub const SKY: Color = hex(0x8accff);

/// The cloth that the game is played on.
pub const STRAW: Color = hex(0xf6d684);
pub const JADE: Color = hex(0x2a8f72);

/// Whatever the Romans wear, and then the barbarians.
pub const IVORY: Color = hex(0xfff4dc);
pub const CRIMSON: Color = hex(0xe2264a);
pub const GILT: Color = hex(0xf8b830);
pub const INDIGO: Color = hex(0x3c3690);
pub const PEACOCK: Color = hex(0x1478a0);
pub const BRONZE: Color = hex(0xdc8c3c);

pub const SKINS: [Color; 4] = [hex(0xf4b485), hex(0xc8805a), hex(0xf0a070), hex(0x9a5a44)];
pub const GINGER: Color = hex(0xf47c1c);
pub const WHEAT: Color = hex(0xf6c440);
pub const CHESTNUT: Color = hex(0xa4502c);
pub const SNOW: Color = hex(0xd6d4ec);
pub const BLUSH: Color = hex(0xf0705c);

pub const CRUST: Color = hex(0xe89c44);
pub const CREAM: Color = hex(0xfff3da);
pub const LEAF: Color = hex(0x38b05c);
pub const BERRY: Color = hex(0xb82058);
pub const CHEESE: Color = hex(0xffd03c);
pub const SILVER: Color = hex(0xc8d4f0);
pub const WOOD: Color = hex(0xb0643a);
pub const SWEAT: Color = hex(0x58c8ff);

/// A low sun to the upper left.
pub const SUNSET: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff0b8),
    shade: hex(0x94488c),
};

/// A pen that draws upwards from `at`, at any size.
pub fn pen(ink: &mut Ink, at: Vec2, size: f32) -> Pen<'_> {
    Pen {
        ink,
        lamp: Lamp {
            light: SUNSET,
            way: vec2(-0.6, -0.8),
        },
        place: Place::new(at).scaled(size, size),
    }
}

/// Points round an ellipse, as many as are asked for.
pub fn disc(at: Vec2, radii: Vec2, count: usize) -> Vec<Vec2> {
    (0..count)
        .map(|k| {
            let turn = k as f32 / count as f32 * std::f32::consts::TAU;
            at + Vec2::from_angle(turn) * radii
        })
        .collect()
}

/// Plain numbers as places.
pub fn spots(points: &[(f32, f32)]) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

/// Goes from 0 to 1 gently at both ends.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
