//! The colours of the carnival, and the few that each mountain is printed in.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, hex};
use crate::shared::model::{Lamp, Light, Pen};
pub use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE};
use crate::tea_tray_derby::RUNS;

pub const PAPER: Color = hex(0xfbeccb);
pub const RUBY: Color = hex(0xe0224a);
pub const CORAL: Color = hex(0xff6470);
pub const ORANGE: Color = hex(0xff8a24);
pub const MINT: Color = hex(0x5ff0a8);
pub const LEAF: Color = hex(0x149a62);
pub const TEAL: Color = hex(0x10929c);
pub const SKY: Color = hex(0x7cc4ff);
pub const COBALT: Color = hex(0x2660d8);
pub const VIOLET: Color = hex(0x7a4cd0);
pub const PINK: Color = hex(0xff9cb4);
pub const COCOA: Color = hex(0x8a4630);
pub const WOOD: Color = hex(0xc87a40);
pub const TIN: Color = hex(0xb4c4e0);
pub const IRON: Color = hex(0x4a4a80);
/// Where something would be on a panel, and is not.
pub const EMPTY: Color = hex(0x140b44);
pub const STONE: Color = hex(0x7a70a8);

/// One mountain, and the event that is held on it.
pub struct Mountain {
    pub name: &'static str,
    pub light: Light,
    /// The course, and the broad stripes across it.
    pub piste: [Color; 2],
    /// Heaped snow, and its shady side.
    pub heap: [Color; 2],
    /// The mountainside, from beside the course outwards.
    pub bands: [Color; 4],
    /// Ice, and what shines on it.
    pub ice: [Color; 2],
    pub bunting: [Color; 3],
}

/// The light comes from the upper left, the same all over the mountain.
const fn light(sun: u32, shade: u32) -> Light {
    Light {
        at: vec2(-3_000.0, 0.0),
        sun: hex(sun),
        shade: hex(shade),
    }
}

const fn three(a: u32, b: u32, c: u32) -> [Color; 3] {
    [hex(a), hex(b), hex(c)]
}

pub const MOUNTAINS: [Mountain; RUNS] = [
    Mountain {
        name: "COCOA HILL",
        light: light(0xfff6c8, 0x5060c0),
        piste: [hex(0xfffdf2), hex(0xe9f2ff)],
        heap: [hex(0xffffff), hex(0xa9c8f8)],
        bands: [hex(0x8cc0fa), hex(0x4f95ee), hex(0x2c6cd8), hex(0x1c4cb0)],
        ice: [hex(0x54d4ec), hex(0xd8fcff)],
        bunting: three(0xe0224a, 0xffc848, 0xfffaf0),
    },
    Mountain {
        name: "FROZEN LAUNDRY",
        light: light(0xffffff, 0x4878b0),
        piste: [hex(0xf6fff8), hex(0xd8f6ec)],
        heap: [hex(0xffffff), hex(0x9adcd4)],
        bands: [hex(0x74d8c4), hex(0x34b8ac), hex(0x14909c), hex(0x0c6880)],
        ice: [hex(0x6cb4ff), hex(0xe4f4ff)],
        bunting: three(0xff6470, 0xfffaf0, 0x2660d8),
    },
    Mountain {
        name: "SNOWMAN SHOW",
        light: light(0xffecd8, 0x6450c0),
        piste: [hex(0xfffaff), hex(0xeee4ff)],
        heap: [hex(0xffffff), hex(0xc4b0f4)],
        bands: [hex(0xb8a0f4), hex(0x9274e4), hex(0x6c4cc8), hex(0x4c30a0)],
        ice: [hex(0x50d0e0), hex(0xdcfcff)],
        bunting: three(0xff8a24, 0x5ff0a8, 0xfffaf0),
    },
    Mountain {
        name: "LANTERN NIGHT",
        light: light(0xffe2a0, 0x3c38a8),
        piste: [hex(0xa8b0f4), hex(0x949ae8)],
        heap: [hex(0xd0d6ff), hex(0x6c70cc)],
        bands: [hex(0x4a48b4), hex(0x343096), hex(0x241f7a), hex(0x17135a)],
        ice: [hex(0x3cc8e8), hex(0xc8fbff)],
        bunting: three(0xffb838, 0xff6a3c, 0xffe9a2),
    },
    Mountain {
        name: "ROOFTOP RUN",
        light: light(0xffe49a, 0x7a3c98),
        piste: [hex(0xfff2e4), hex(0xffdfd0)],
        heap: [hex(0xfffaf0), hex(0xf4ac9c)],
        bands: [hex(0xff9c78), hex(0xf06c58), hex(0xbc4060), hex(0x7c2a60)],
        ice: [hex(0x58c8f0), hex(0xe0f8ff)],
        bunting: three(0x2660d8, 0xffe066, 0xfffaf0),
    },
    Mountain {
        name: "BRASS BAND BRAE",
        light: light(0xfffbd0, 0x8a4a80),
        piste: [hex(0xfffbe4), hex(0xfff0bc)],
        heap: [hex(0xfffdf0), hex(0xf2c860)],
        bands: [hex(0xffd454), hex(0xffb02c), hex(0xee8420), hex(0xc45c1c)],
        ice: [hex(0x48c0e8), hex(0xdcf8ff)],
        bunting: three(0xd01c48, 0x3c2ca0, 0xfffaf0),
    },
    Mountain {
        name: "JELLY PEAK",
        light: light(0xfff4dc, 0x8a3c98),
        piste: [hex(0xfff6fa), hex(0xffe0ec)],
        heap: [hex(0xffffff), hex(0xffa8c8)],
        bands: [hex(0xff98c0), hex(0xf464a0), hex(0xd03884), hex(0x98246c)],
        ice: [hex(0x60d8dc), hex(0xe0ffff)],
        bunting: three(0x14b0a8, 0xffe066, 0xfffaf0),
    },
    Mountain {
        name: "THE GRAND FINAL",
        light: light(0xd8ffe8, 0x205090),
        piste: [hex(0xc0f4e4), hex(0xa4e6d8)],
        heap: [hex(0xe8fff6), hex(0x58bcb8)],
        bands: [hex(0x1c9c8c), hex(0x10706e), hex(0x0c4a58), hex(0x0a2844)],
        ice: [hex(0x5c9cff), hex(0xe0f0ff)],
        bunting: three(0xff5c9c, 0xffd23c, 0xfffaf0),
    },
];

/// `run` is from 1.
pub fn mountain(run: usize) -> &'static Mountain {
    &MOUNTAINS[run.clamp(1, RUNS) - 1]
}

/// A pen for a figure with its feet at `at`, in the light that falls there.
pub fn pen(ink: &mut Ink, light: Light, at: Vec2, scale: f32) -> Pen<'_> {
    Pen {
        ink,
        lamp: Lamp::at(light, at.x),
        place: Place::new(at).scaled(scale, scale),
    }
}
