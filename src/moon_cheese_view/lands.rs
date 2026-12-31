//! The eight worlds: the colours of their skies and of their cheese.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::moon_cheese::PATCHES;
use crate::shared::ink::{Ink, Place, hex};
use crate::shared::model::{Lamp, Light, Pen};

/// What a cheese is like inside, and so what is drawn on a cut face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Emmental,
    Edam,
    Stilton,
    Brie,
    Cheddar,
    Smoked,
    Goat,
    Golden,
}

pub struct Land {
    pub kind: Kind,
    pub name: &'static str,
    /// What the travel poster promises.
    pub promise: &'static str,
    /// Said when the last lump has gone.
    pub farewell: &'static str,
    /// Bands of sky, from round the sun outwards.
    pub sky: [Color; 6],
    pub sun: Vec2,
    pub glow: Color,
    /// Ruins on the horizon, from far to near.
    pub ground: [Color; 3],
    /// The planet in four lights, from bright to dark, and whatever it is made of inside.
    /// They are never as bright as a lump.
    pub planet: [Color; 4],
    pub core: [Color; 4],
    pub rind: Color,
    pub flesh: Color,
    /// The insides of holes, veins and rings.
    pub mark: Color,
    /// Multiplies whatever the sun does not reach.
    pub shade: Color,
}

impl Land {
    pub fn lamp(&self) -> Lamp {
        // The sun is low, but never so low that holes look like bumps.
        let way = (self.sun - vec2(640.0, 760.0)).normalize();
        Lamp {
            light: Light {
                at: self.sun,
                sun: self.glow,
                shade: self.shade,
            },
            way,
        }
    }
}

/// A pen that draws upwards from `at`, at any size.
pub fn brush(ink: &mut Ink, lamp: Lamp, at: Vec2, size: f32) -> Pen<'_> {
    Pen {
        ink,
        lamp,
        place: Place::new(at).scaled(size, size),
    }
}

/// The light in which the people are drawn on the title and at the ends.
pub fn limelight() -> Lamp {
    LANDS[0].lamp()
}

const fn sky(bands: [u32; 6]) -> [Color; 6] {
    [
        hex(bands[0]),
        hex(bands[1]),
        hex(bands[2]),
        hex(bands[3]),
        hex(bands[4]),
        hex(bands[5]),
    ]
}

pub const LANDS: [Land; PATCHES] = [
    Land {
        kind: Kind::Emmental,
        name: "THE HOLES OF EMMENTAL",
        promise: "MIND THE GAPS",
        farewell: "NOT A HOLE LEFT",
        sky: sky([0x5a70f0, 0x3c50d4, 0x2a3ab4, 0x202b94, 0x181f74, 0x111556]),
        sun: vec2(150.0, 430.0),
        glow: hex(0xfff0b0),
        ground: [hex(0x3a48b4), hex(0x28308c), hex(0x161a58)],
        planet: [hex(0xc08030), hex(0x9c5a28), hex(0x6c3440), hex(0x40205c)],
        core: [hex(0x6c3440), hex(0x40205c), hex(0x301858), hex(0x241450)],
        rind: hex(0xe8a020),
        flesh: hex(0xffd84a),
        mark: hex(0xb86414),
        shade: hex(0xb0586c),
    },
    Land {
        kind: Kind::Edam,
        name: "THE RED MOONS OF EDAM",
        promise: "WAXED DAILY",
        farewell: "EDAM GOOD JOB",
        sky: sky([0x3cc08a, 0x1f966c, 0x14745a, 0x0e564c, 0x0a403e, 0x072c2e]),
        sun: vec2(1130.0, 420.0),
        glow: hex(0xfff4c0),
        ground: [hex(0x1c7c66), hex(0x105650), hex(0x062e34)],
        planet: [hex(0xc43040), hex(0xa01c3c), hex(0x6c1440), hex(0x34123c)],
        core: [hex(0xd09838), hex(0xa86c2c), hex(0x70402c), hex(0x48283c)],
        rind: hex(0xe8283c),
        flesh: hex(0xffd45c),
        mark: hex(0xd08a28),
        shade: hex(0x9c4870),
    },
    Land {
        kind: Kind::Stilton,
        name: "THE STILTON CAVERNS",
        promise: "BREATHE THROUGH YOUR MOUTH",
        farewell: "THE AIR IS CLEAR",
        sky: sky([0xb070ec, 0x8a4ccc, 0x6834a8, 0x4c2488, 0x361868, 0x241048]),
        sun: vec2(200.0, 400.0),
        glow: hex(0xf4f0ff),
        ground: [hex(0x6c40b8), hex(0x442486), hex(0x200e48)],
        planet: [hex(0xb49cd4), hex(0x8c74bc), hex(0x5c4498), hex(0x3c2a74)],
        core: [hex(0x4c5cd0), hex(0x3848b8), hex(0x2c3498), hex(0x242878)],
        rind: hex(0xc89a68),
        flesh: hex(0xfff0cc),
        mark: hex(0x2c58c8),
        shade: hex(0x8c6cb8),
    },
    Land {
        kind: Kind::Brie,
        name: "THE WHITE WASTES OF BRIE",
        promise: "NEVER QUITE SOLID",
        farewell: "A BRIE-F VISIT",
        sky: sky([0xff7058, 0xdc4050, 0xb02848, 0x841c42, 0x5e1438, 0x3e0e2c]),
        sun: vec2(1080.0, 440.0),
        glow: hex(0xfff0c8),
        ground: [hex(0xb03c58), hex(0x7c2048), hex(0x3a0c2c)],
        planet: [hex(0xecaca4), hex(0xcc8088), hex(0x943c64), hex(0x5c1c48)],
        core: [hex(0xe89c58), hex(0xbc6848), hex(0x8c3c44), hex(0x5c1c48)],
        rind: hex(0xfffaf0),
        flesh: hex(0xffe08c),
        mark: hex(0xf0b850),
        shade: hex(0xa070a0),
    },
    Land {
        kind: Kind::Cheddar,
        name: "THE CLIFFS OF CHEDDAR",
        promise: "DANGER: CRUMBLY EDGE",
        farewell: "GORGE-OUS",
        sky: sky([0x4cd0d0, 0x20a0b0, 0x147a92, 0x105874, 0x0c405a, 0x082a40]),
        sun: vec2(230.0, 440.0),
        glow: hex(0xffeca8),
        ground: [hex(0x1c7c94), hex(0x145470), hex(0x082c42)],
        planet: [hex(0xb85828), hex(0x943c28), hex(0x70303c), hex(0x30264c)],
        core: [hex(0x88382c), hex(0x702c38), hex(0x4c2840), hex(0x2c2444)],
        rind: hex(0xc8501c),
        flesh: hex(0xff9c30),
        mark: hex(0xb84414),
        shade: hex(0xb04858),
    },
    Land {
        kind: Kind::Smoked,
        name: "THE SMOKE RINGS",
        promise: "NO NAKED CRACKERS",
        farewell: "UP IN SMOKE",
        sky: sky([0xf08c4c, 0xb0545c, 0x6c3c74, 0x3e2e74, 0x26245e, 0x171a46]),
        sun: vec2(1110.0, 470.0),
        glow: hex(0xffe0a0),
        ground: [hex(0x5a3c7c), hex(0x34286a), hex(0x141440)],
        planet: [hex(0xb0603c), hex(0x88442c), hex(0x5c2c3c), hex(0x38204c)],
        core: [hex(0xb0703f), hex(0x8c5038), hex(0x6c3c4c), hex(0x44285c)],
        rind: hex(0xa4582c),
        flesh: hex(0xffc878),
        mark: hex(0xc87834),
        shade: hex(0x9c5078),
    },
    Land {
        kind: Kind::Goat,
        name: "THE ASHES OF CHEVRE",
        promise: "THE GOATS HAVE GONE",
        farewell: "KID'S PLAY",
        sky: sky([0xff88b8, 0xdc50a0, 0xac3488, 0x7c2472, 0x561a5c, 0x361244]),
        sun: vec2(170.0, 420.0),
        glow: hex(0xfff0e0),
        ground: [hex(0xa83c8c), hex(0x6c2068), hex(0x320e40)],
        planet: [hex(0x9484b8), hex(0x7060a0), hex(0x4c3a80), hex(0x34245c)],
        core: [hex(0xe0c0dc), hex(0xb890c4), hex(0x84609c), hex(0x5c3c80)],
        rind: hex(0x7c84a0),
        flesh: hex(0xfffcf4),
        mark: hex(0x505870),
        shade: hex(0x7c80b8),
    },
    Land {
        kind: Kind::Golden,
        name: "THE GOLDEN HEART",
        promise: "NO MOUSE HAS EVER RETURNED FOR SECONDS",
        farewell: "THE MOON IS SPOTLESS",
        sky: sky([0xd85848, 0x9c3054, 0x68205c, 0x441858, 0x2c1048, 0x1a0a34]),
        sun: vec2(640.0, 330.0),
        glow: hex(0xfffce0),
        ground: [hex(0x7c2860), hex(0x481854), hex(0x1a0830)],
        planet: [hex(0xc07c28), hex(0x9c5424), hex(0x702c2c), hex(0x4c1c38)],
        core: [hex(0xd09030), hex(0xac6424), hex(0x84402c), hex(0x602830)],
        rind: hex(0xf09010),
        flesh: hex(0xffd428),
        mark: hex(0xfff4b0),
        shade: hex(0xb85438),
    },
];
