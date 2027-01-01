//! The jewel colours of a vegetable garden at noon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

pub use crate::shared::face::MOUTH;
use crate::shared::ink::{Ink, Place, hex, mix};
use crate::shared::model::{Lamp, Light, Pen};
pub use crate::shared::nest::Nest;
pub use crate::shared::poster::{GOLD, SOOT, WHITE};

pub const CREAM: Color = hex(0xfff0cf);
pub const PAPER: Color = hex(0xfde6b6);
/// The dark of panels and hedges.
pub const PINE: Color = hex(0x0c3a40);
pub const HEDGE: Color = hex(0x0f6a4c);
pub const EMERALD: Color = hex(0x159c5c);
pub const LIME: Color = hex(0x8ed43a);
pub const SPROUT: Color = hex(0xd2f07a);
pub const TEAL: Color = hex(0x10929c);
pub const SAPPHIRE: Color = hex(0x2a5ae0);
pub const SKY: Color = hex(0x7cc8f8);
pub const VIOLET: Color = hex(0x7a3cc8);
pub const PLUM: Color = hex(0x431250);
pub const RUBY: Color = hex(0xd81e44);
pub const ROSE: Color = hex(0xe0307c);
pub const PINK: Color = hex(0xff5aa0);
pub const CORAL: Color = hex(0xff6a5c);
pub const AMBER: Color = hex(0xf0861c);
pub const SKIN: Color = hex(0xf6c878);
pub const SOIL: Color = hex(0x5c2c34);

/// The paving, and the lines between its slabs.
pub const CLAY: Color = hex(0xd06a3e);
pub const CLAY_TOO: Color = hex(0xc96238);
pub const GROUT: Color = hex(0xb0502e);
pub const KERB: Color = hex(0x8c3430);

/// The trail, and the dark edge that lifts it off the paving.
pub const SILVER: Color = hex(0xcfe2f8);
pub const SLATE: Color = hex(0x2a2c60);

/// Falls on everything, from the upper left.
pub const NOON: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff2b4),
    shade: hex(0x86489a),
};

/// A pen that draws upwards from `at`, at any size.
pub fn pen(ink: &mut Ink, at: Vec2, size: f32) -> Pen<'_> {
    Pen {
        ink,
        lamp: Lamp {
            light: NOON,
            way: vec2(-0.6, -0.8),
        },
        place: Place::new(at).scaled(size, size),
    }
}

/// A rounded, living thing. Its shade is a neighbour of its own colour, since a darker one
/// looks like dirt on a face.
pub fn flesh(pen: &mut Pen, points: &[Vec2], colour: Color, shade: Color) {
    let points = pen.all(points);
    let way = pen.lamp.way;
    pen.ink.convex(&points, colour);
    pen.ink
        .facet(&points, way, 0.3, 26.0, mix(colour, WHITE, 0.32));
    pen.ink.facet(&points, -way, 0.36, f32::MAX, shade);
    pen.ink
        .facet(&points, way, 0.3, 2.2, mix(colour, NOON.sun, 0.85));
}
