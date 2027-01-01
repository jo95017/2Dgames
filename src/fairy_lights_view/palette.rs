//! The jewel colours of the garden, by night and when its lamps are lit.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

pub use crate::shared::face::{EYE, MOUTH};
use crate::shared::ink::{Ink, Place, hex, mix};
use crate::shared::model::{Lamp, Light, Pen};
pub use crate::shared::nest::Nest;
pub use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};

pub const PAPER: Color = hex(0xfbeccb);
pub const CORAL: Color = hex(0xff6470);
pub const MINT: Color = hex(0x6cf0a0);
pub const SKY: Color = hex(0x84c4ff);
pub const ROSE: Color = hex(0xff8fc0);

pub const RUBY: Color = hex(0xe02048);
pub const WINE: Color = hex(0x8c1450);
pub const SAPPHIRE: Color = hex(0x2a62e4);
pub const EMERALD: Color = hex(0x12a068);
pub const TEAL: Color = hex(0x12929e);
pub const VIOLET: Color = hex(0x7a3cc8);
pub const AMBER: Color = hex(0xf6962c);
pub const PUMPKIN: Color = hex(0xf4702a);
pub const GILT: Color = hex(0xf8b830);
pub const LILAC: Color = hex(0xb48ae8);
pub const LINEN: Color = hex(0xfdf3df);
pub const STEEL: Color = hex(0xb4c8ec);
pub const WOOD: Color = hex(0xb0643a);
pub const DARK_WOOD: Color = hex(0x7a3a34);
pub const LEAF: Color = hex(0x2fae5a);
pub const MOSS: Color = hex(0x5cb83c);

/// A lamp's light, and the glass of one that is out.
pub const GLOW: Color = hex(0xffd63c);
pub const GLASS: Color = hex(0x2a2f74);

/// Falls on everything that is lit, from the upper left.
pub const WARM: Light = Light {
    at: vec2(0.0, 0.0),
    sun: hex(0xfff0b8),
    shade: hex(0x84408c),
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

/// How a village's things are coloured, and where its people are to be looked for.
pub struct Hue {
    /// None once the lamps are lit. By night, the colour that everything sinks into.
    night: Option<Color>,
    /// The middles of the windows and the feet of the doors, in the picture.
    pub windows: Vec<Vec2>,
    pub doors: Vec<Vec2>,
}

impl Hue {
    pub fn new(night: Option<Color>) -> Self {
        Self {
            night,
            windows: Vec::new(),
            doors: Vec::new(),
        }
    }

    pub fn is_lit(&self) -> bool {
        self.night.is_none()
    }

    /// A colour as it looks now.
    pub fn of(&self, colour: Color) -> Color {
        let Some(night) = self.night else {
            return colour;
        };
        // The moon leaves a little of every colour.
        let dim = Color::new(colour.r * 0.44, colour.g * 0.40, colour.b * 0.56, colour.a);
        mix(dim, night, 0.48)
    }

    pub fn light(&self) -> Light {
        match self.night {
            None => WARM,
            Some(night) => Light {
                sun: mix(night, SKY, 0.34),
                shade: hex(0x7468b0),
                ..WARM
            },
        }
    }
}
