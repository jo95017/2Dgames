//! Romans, barbarians and the lunch they both want, from their pictures.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::PLAIN;
use crate::shared::ink::{Ink, fade};
use crate::shared::pictures::Pictures;

/// Pictures in a walk, and how far a figure goes in that time.
const STRIDES: usize = 8;
pub const ROMAN_STRIDE: f32 = 133.0;
const BARBARIAN_STRIDE: f32 = 161.0;

/// How many kinds of barbarian there are.
const KINDS: usize = 3;

/// What a figure is doing. `way` is 1 facing right and -1 facing left.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub way: f32,
    pub walks: bool,
    pub cheers: bool,
    pub time: f32,
}

impl Pose {
    pub fn standing(time: f32) -> Self {
        Self {
            way: 1.0,
            walks: false,
            cheers: false,
            time,
        }
    }

    /// Up and down, in a cheer.
    fn hop(&self) -> f32 {
        if self.cheers {
            14.0 * (self.time * 6.0).sin().max(0.0)
        } else {
            0.0
        }
    }
}

/// Everything here is lit by the country it is in.
pub struct Cast<'a> {
    pub pictures: &'a Pictures,
    pub light: Color,
}

impl Cast<'_> {
    /// A soldier with his feet at `at`.
    pub fn roman(&self, ink: &mut Ink, at: Vec2, pose: Pose) {
        self.figure(ink, "roman", "cheer", ROMAN_STRIDE, at, pose);
    }

    /// A barbarian with his feet at `at`.
    pub fn barbarian(&self, ink: &mut Ink, at: Vec2, kind: usize, pose: Pose) {
        const WHO: [&str; KINDS] = ["barbarian0", "barbarian1", "barbarian2"];
        self.figure(ink, WHO[kind % KINDS], "rage", BARBARIAN_STRIDE, at, pose);
    }

    fn figure(&self, ink: &mut Ink, who: &str, cheer: &str, stride: f32, at: Vec2, pose: Pose) {
        let picture = if pose.walks {
            // The feet keep to the ground, however fast he goes.
            let along = (at.x * pose.way / stride + pose.time).rem_euclid(1.0);
            format!("{who}_walk{}", (along * STRIDES as f32) as usize % STRIDES)
        } else if pose.cheers {
            let beat = [0, 1, 2, 1][(pose.time * 7.6).rem_euclid(4.0) as usize % 4];
            format!("{who}_{cheer}{beat}")
        } else {
            format!("{who}_stand0")
        };
        let hop = pose.hop();
        self.shadow(ink, at, vec2(1.7, 0.36) * (1.0 - hop * 0.02), 0.6);
        let breath = if pose.walks {
            1.0
        } else {
            1.0 + 0.007 * (pose.time * 2.4).sin()
        };
        self.pictures.put(
            ink,
            &picture,
            at - vec2(0.0, hop),
            vec2(pose.way, breath),
            self.light,
        );
    }

    pub fn shadow(&self, ink: &mut Ink, at: Vec2, size: Vec2, depth: f32) {
        self.pictures
            .put(ink, "shadow", at, size, fade(PLAIN, depth));
    }

    /// The legion's eagle and banner, which nod as they are carried.
    pub fn standard(&self, ink: &mut Ink, at: Vec2, walks: bool, time: f32) {
        let bob = if walks {
            3.0 * (time * 11.0).sin().abs()
        } else {
            0.0
        };
        self.shadow(ink, at, vec2(0.5, 0.18), 0.6);
        let at = at - vec2(0.0, bob);
        self.pictures
            .put(ink, "standard", at, Vec2::ONE, self.light);
    }

    /// A basket of lunch that stands at `at`, about 66 units wide at size 1.
    pub fn lunch(&self, ink: &mut Ink, at: Vec2, size: f32) {
        self.shadow(ink, at - vec2(0.0, 2.0), vec2(1.25, 0.3) * size, 0.7);
        self.pictures
            .put(ink, "lunch", at, Vec2::splat(size), self.light);
    }
}
