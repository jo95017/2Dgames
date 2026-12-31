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
    pub disc: Color,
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
        sky: sky([0x445cc7, 0x384bba, 0x2a3ab4, 0x202b94, 0x181f74, 0x111556]),
        sun: vec2(150.0, 430.0),
        disc: hex(0x556dbc),
        glow: hex(0xfff0b0),
        ground: [hex(0x3a48b4), hex(0x28308c), hex(0x161a58)],
        planet: [hex(0x9c571f), hex(0x80411f), hex(0x5f2b3c), hex(0x40205c)],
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
        sky: sky([0x19714b, 0x116045, 0x0f5140, 0x0a4238, 0x08342f, 0x062827]),
        sun: vec2(1130.0, 420.0),
        disc: hex(0x277a4e),
        glow: hex(0xfff4c0),
        ground: [hex(0x1c7c66), hex(0x105650), hex(0x062e34)],
        planet: [hex(0xb72840), hex(0x961b38), hex(0x6c1440), hex(0x34123c)],
        core: [hex(0x935c1d), hex(0x844a21), hex(0x68382a), hex(0x48283c)],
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
        sky: sky([0x8b54be, 0x7641aa, 0x613198, 0x4c2488, 0x361868, 0x241048]),
        sun: vec2(200.0, 400.0),
        disc: hex(0x9f71c2),
        glow: hex(0xf4f0ff),
        ground: [hex(0x6c40b8), hex(0x442486), hex(0x200e48)],
        planet: [hex(0x8672a8), hex(0x705a96), hex(0x5c4289), hex(0x3c2a74)],
        core: [hex(0x4c5cd0), hex(0x23379d), hex(0x2c3498), hex(0x242878)],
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
        sky: sky([0xbf4532, 0xac2833, 0x90203a, 0x841c42, 0x5e1438, 0x3e0e2c]),
        sun: vec2(1080.0, 440.0),
        disc: hex(0xba652d),
        glow: hex(0xfff0c8),
        ground: [hex(0x983446), hex(0x7c2048), hex(0x3a0c2c)],
        planet: [hex(0x9a6760), hex(0x97535a), hex(0x7c3248), hex(0x5c1c48)],
        core: [hex(0xae6331), hex(0x9c482f), hex(0x7f322d), hex(0x5c1c48)],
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
        sky: sky([0x156161, 0x11545c, 0x0f4755, 0x0e3b4b, 0x0b2e3e, 0x0a2332]),
        sun: vec2(230.0, 440.0),
        disc: hex(0x27675f),
        glow: hex(0xffeca8),
        ground: [hex(0x145562), hex(0x114155), hex(0x082c42)],
        planet: [hex(0x913e1d), hex(0x7e311f), hex(0x5f262e), hex(0x30264c)],
        core: [hex(0x88382c), hex(0x5c2034), hex(0x4c2840), hex(0x2c2444)],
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
        sky: sky([0x9e522f, 0x883f46, 0x6c3c74, 0x3e2e74, 0x26245e, 0x171a46]),
        sun: vec2(1110.0, 470.0),
        disc: hex(0xa65c28),
        glow: hex(0xffe0a0),
        ground: [hex(0x5a3c7c), hex(0x34286a), hex(0x141440)],
        planet: [hex(0x9b492c), hex(0x783a2a), hex(0x5c2c3c), hex(0x38204c)],
        core: [hex(0x905a37), hex(0x7f4935), hex(0x683440), hex(0x44285c)],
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
        sky: sky([0xb35085, 0x9d397a, 0x87286e, 0x7c2472, 0x561a5c, 0x361244]),
        sun: vec2(170.0, 420.0),
        disc: hex(0xbf5f86),
        glow: hex(0xfff0e0),
        ground: [hex(0x8d3674), hex(0x6c2068), hex(0x320e40)],
        planet: [hex(0x766aaa), hex(0x615399), hex(0x4d3d80), hex(0x34245c)],
        core: [hex(0x997391), hex(0x895d88), hex(0x6c406f), hex(0x5c3c80)],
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
        sky: sky([0xae4131, 0x9c3054, 0x68205c, 0x441858, 0x2c1048, 0x1a0a34]),
        sun: vec2(640.0, 330.0),
        disc: hex(0xa95a33),
        glow: hex(0xfffce0),
        ground: [hex(0x7c2860), hex(0x481854), hex(0x1a0830)],
        planet: [hex(0x9d5019), hex(0x863d1e), hex(0x6c2a26), hex(0x4c1c38)],
        core: [hex(0x9e5c19), hex(0x914a1d), hex(0x753b29), hex(0x602830)],
        rind: hex(0xf09010),
        flesh: hex(0xffd428),
        mark: hex(0xfff4b0),
        shade: hex(0xb85438),
    },
];
