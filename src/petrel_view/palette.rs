//! The inks for each part of the mission, and how one set turns into the next.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{hex, mix};
use crate::storm_petrel::course::{FINISH, Stage};
use crate::storm_petrel::random::smoothstep;

/// Inks that stay the same throughout: the paper, and everything printed on it.
pub const PAPER: Color = hex(0xf6ead2);
pub const PAPER_SHADE: Color = hex(0xe3d1b0);
pub const INK: Color = hex(0x1b2138);
pub const RUST: Color = hex(0xdf5226);
pub const RUST_SHADE: Color = hex(0xa93a22);
pub const TEAL: Color = hex(0x43f0d6);
pub const AMBER: Color = hex(0xffc247);
pub const WHITE_HOT: Color = hex(0xfffbe8);

pub const RINGS: usize = 6;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub sun: Color,
    pub sun_at: Vec2,
    pub sun_radius: f32,
    /// The sky, from around the sun outwards.
    pub sky: [Color; RINGS],
    pub cloud_lit: Color,
    pub cloud_shade: Color,
    /// How much of the sky has clouds in it, from 0 to 1.
    pub cloudy: f32,
    pub ridge_far: Color,
    pub ridge_near: Color,
    pub sea_far: Color,
    pub sea_near: Color,
    pub foam: Color,
    /// Sunlit edge of the land, then its face, then its depths.
    pub land_lit: Color,
    pub land: Color,
    pub land_deep: Color,
    /// How strongly it rains, from 0 to 1.
    pub rain: f32,
}

const DAWN: Palette = Palette {
    sun: hex(0xfff3cf),
    sun_at: vec2(880.0, 392.0),
    sun_radius: 76.0,
    sky: [
        hex(0xffdf9f),
        hex(0xffc385),
        hex(0xf79f7c),
        hex(0xd97f86),
        hex(0x97698f),
        hex(0x5a5688),
    ],
    cloud_lit: hex(0xffe9c9),
    cloud_shade: hex(0xe39a8b),
    cloudy: 0.55,
    ridge_far: hex(0xc9869a),
    ridge_near: hex(0x5d5a8c),
    sea_far: hex(0xe59c86),
    sea_near: hex(0x2c4a72),
    foam: hex(0xffe6c4),
    land_lit: hex(0xe8a87c),
    land: hex(0x6b5575),
    land_deep: hex(0x2f2f55),
    rain: 0.0,
};

const NOON: Palette = Palette {
    sun: hex(0xfffdf0),
    sun_at: vec2(980.0, 96.0),
    sun_radius: 52.0,
    sky: [
        hex(0xfdf0c0),
        hex(0xdcecc6),
        hex(0xabdccf),
        hex(0x76c7cd),
        hex(0x47aabf),
        hex(0x2688a8),
    ],
    cloud_lit: hex(0xffffff),
    cloud_shade: hex(0xb5dcda),
    cloudy: 0.45,
    ridge_far: hex(0x7cc2c4),
    ridge_near: hex(0x2f8288),
    sea_far: hex(0x4fb9c0),
    sea_near: hex(0x0c5670),
    foam: hex(0xf4fff4),
    land_lit: hex(0xffd980),
    land: hex(0xd98b45),
    land_deep: hex(0x8f3f2c),
    rain: 0.0,
};

const DUSK: Palette = Palette {
    sun: hex(0xfff2ba),
    sun_at: vec2(760.0, 300.0),
    sun_radius: 118.0,
    sky: [
        hex(0xffd878),
        hex(0xfcb24d),
        hex(0xee8638),
        hex(0xd05c35),
        hex(0x99403e),
        hex(0x5d2c42),
    ],
    cloud_lit: hex(0xffcf8c),
    cloud_shade: hex(0xc05a42),
    cloudy: 0.4,
    ridge_far: hex(0xd8703d),
    ridge_near: hex(0x7a2f38),
    sea_far: hex(0xd8703d),
    sea_near: hex(0x4a2036),
    foam: hex(0xffd79a),
    land_lit: hex(0xe88a45),
    land: hex(0x7c3030),
    land_deep: hex(0x351627),
    rain: 0.0,
};

const NEON: Palette = Palette {
    sun: hex(0xffa9a4),
    sun_at: vec2(860.0, 262.0),
    sun_radius: 128.0,
    sky: [
        hex(0xf2578c),
        hex(0xc04088),
        hex(0x843281),
        hex(0x522b73),
        hex(0x312460),
        hex(0x1c1a48),
    ],
    cloud_lit: hex(0xa6488f),
    cloud_shade: hex(0x55296c),
    cloudy: 0.5,
    ridge_far: hex(0x7c327e),
    ridge_near: hex(0x2a1f55),
    sea_far: hex(0xa03a80),
    sea_near: hex(0x11133a),
    foam: hex(0xff9fb0),
    land_lit: hex(0x6f6fb0),
    land: hex(0x33366b),
    land_deep: hex(0x14163a),
    rain: 0.0,
};

const SLATE: Palette = Palette {
    sun: hex(0xdce5de),
    sun_at: vec2(700.0, 40.0),
    sun_radius: 30.0,
    sky: [
        hex(0xb4c4c4),
        hex(0x93a8ae),
        hex(0x748c97),
        hex(0x58707e),
        hex(0x415866),
        hex(0x2e414f),
    ],
    cloud_lit: hex(0x8da3ab),
    cloud_shade: hex(0x485e6c),
    cloudy: 1.0,
    ridge_far: hex(0x78909a),
    ridge_near: hex(0x33485a),
    sea_far: hex(0x5f7883),
    sea_near: hex(0x182935),
    foam: hex(0xdce9e6),
    land_lit: hex(0x8a9ca0),
    land: hex(0x3e505c),
    land_deep: hex(0x1b2833),
    rain: 1.0,
};

/// The far side of the storm, with the light breaking through over the *Fulmar*.
const CLEARING: Palette = Palette {
    sun: hex(0xfff8dc),
    sun_at: vec2(900.0, 368.0),
    sun_radius: 84.0,
    sky: [
        hex(0xffe7a6),
        hex(0xfbcb8c),
        hex(0xdeab8f),
        hex(0xa79a9e),
        hex(0x708a9b),
        hex(0x456580),
    ],
    cloud_lit: hex(0xffeed2),
    cloud_shade: hex(0xb79a99),
    cloudy: 0.7,
    ridge_far: hex(0xc0a39c),
    ridge_near: hex(0x587387),
    sea_far: hex(0xe9b48c),
    sea_near: hex(0x24475d),
    foam: hex(0xfff1d6),
    land_lit: hex(0xe8b98c),
    land: hex(0x6d7383),
    land_deep: hex(0x2c4256),
    rain: 0.0,
};

/// Where each set of inks is reached, and how far before that it starts to appear.
const CHANGES: [(f32, f32, Palette); 5] = [
    (20_500.0, 3_500.0, NOON),
    (43_000.0, 3_500.0, DUSK),
    (63_000.0, 3_000.0, NEON),
    (77_500.0, 2_500.0, SLATE),
    (FINISH - 1_500.0, 4_500.0, CLEARING),
];

impl Palette {
    pub fn at(x: f32) -> Self {
        CHANGES.iter().fold(DAWN, |palette, (full, before, next)| {
            palette.towards(next, smoothstep(full - before, *full, x))
        })
    }

    /// The inks of a stage at its height, for the title and end screens.
    pub fn of(stage: Stage) -> Self {
        match stage {
            Stage::Sea => DAWN,
            Stage::Shelf => NOON,
            Stage::Caldera => DUSK,
            Stage::Harbour => NEON,
            Stage::Storm => SLATE,
        }
    }

    pub fn home() -> Self {
        CLEARING
    }

    fn towards(self, next: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return self;
        }

        let number = |a: f32, b: f32| a + (b - a) * t;
        Self {
            sun: mix(self.sun, next.sun, t),
            sun_at: self.sun_at.lerp(next.sun_at, t),
            sun_radius: number(self.sun_radius, next.sun_radius),
            sky: std::array::from_fn(|i| mix(self.sky[i], next.sky[i], t)),
            cloud_lit: mix(self.cloud_lit, next.cloud_lit, t),
            cloud_shade: mix(self.cloud_shade, next.cloud_shade, t),
            cloudy: number(self.cloudy, next.cloudy),
            ridge_far: mix(self.ridge_far, next.ridge_far, t),
            ridge_near: mix(self.ridge_near, next.ridge_near, t),
            sea_far: mix(self.sea_far, next.sea_far, t),
            sea_near: mix(self.sea_near, next.sea_near, t),
            foam: mix(self.foam, next.foam, t),
            land_lit: mix(self.land_lit, next.land_lit, t),
            land: mix(self.land, next.land, t),
            land_deep: mix(self.land_deep, next.land_deep, t),
            rain: number(self.rain, next.rain),
        }
    }
}
