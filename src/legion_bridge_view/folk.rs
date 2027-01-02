//! What Romans and barbarians have in common: how they stand and walk, their shadows, and the
//! lunch they both want.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{BREAD, CHECK, LINEN, Palette, WICKER};
use super::{barbarians, romans};
use crate::shared::ink::{Ink, Place};
use crate::shared::model::{Lamp, Light, Pen, joint, limb};
use crate::shared::stage::WIDTH;

/// What a figure is doing. `way` is 1 facing right and -1 facing left.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub way: f32,
    pub walks: bool,
    pub cheers: bool,
    pub time: f32,
    /// How far through a stride he is when he walks, besides how far he has come.
    pub phase: f32,
}

impl Pose {
    pub fn standing(time: f32) -> Self {
        Self {
            way: 1.0,
            walks: false,
            cheers: false,
            time,
            phase: time,
        }
    }

    /// Up and down, in a cheer.
    fn hop(&self) -> f32 {
        if self.cheers {
            13.0 * (self.time * 6.0).sin().max(0.0)
        } else {
            0.0
        }
    }

    /// 1 with the eyes open and 0 with them shut.
    pub fn eyes(&self) -> f32 {
        let since = (self.time * 0.31).rem_euclid(1.0);
        if since < 0.035 { 0.12 } else { 1.0 }
    }

    pub fn breath(&self) -> f32 {
        if self.walks {
            0.0
        } else {
            (self.time * 2.6).sin()
        }
    }
}

/// A figure's legs in the middle of whatever they are doing.
#[derive(Debug, Clone, Copy)]
pub struct Gait {
    /// Each foot, the far one first, from the place between them.
    pub feet: [Vec2; 2],
    /// How far the body has sunk.
    pub dip: f32,
    /// From -1 to 1, as the near arm swings forward.
    pub swing: f32,
}

impl Gait {
    pub fn still() -> Self {
        Self::new(0.0, &Pose::standing(0.0), 0.0, 13.0)
    }

    /// The feet keep to the ground, however fast he goes. `apart` is how he stands.
    pub fn new(x: f32, pose: &Pose, stride: f32, apart: f32) -> Self {
        if !pose.walks {
            return Self {
                feet: [vec2(apart, 0.0), vec2(-apart, 0.0)],
                dip: 0.8 - 0.8 * pose.breath(),
                swing: 0.0,
            };
        }
        let along = (x * pose.way / (stride * 2.0) + pose.phase).rem_euclid(1.0);
        let foot = |along: f32| {
            let along = along.fract();
            if along < 0.5 {
                return vec2(stride * (0.5 - along * 2.0), 0.0);
            }
            let share = along * 2.0 - 1.0;
            let ease = share * share * (3.0 - 2.0 * share);
            vec2(stride * (ease - 0.5), stride * 0.3 * (share * PI).sin())
        };
        Self {
            feet: [foot(along), foot(along + 0.5)],
            dip: 2.0 + 2.5 * (along * TAU * 2.0).cos(),
            swing: -(along * TAU).cos(),
        }
    }
}

/// Rows of what casts a shadow: how high, how far to the front, and how wide.
type Outline = &'static [(f32, f32, f32)];

const ROMAN: Outline = &[
    (0.0, 0.0, 13.0),
    (40.0, 6.0, 26.0),
    (118.0, 8.0, 34.0),
    (128.0, 3.0, 17.0),
    (168.0, 0.0, 23.0),
    (190.0, -8.0, 10.0),
];
const BARBARIAN: Outline = &[
    (0.0, 0.0, 20.0),
    (24.0, 0.0, 44.0),
    (90.0, 4.0, 50.0),
    (135.0, 4.0, 30.0),
    (172.0, 0.0, 14.0),
];

/// Whether any of a figure that stands at a place is in the picture.
fn in_sight(x: f32) -> bool {
    (-66.0..WIDTH + 66.0).contains(&x)
}

/// Everyone and everything that stands in one country's light.
#[derive(Debug, Clone, Copy)]
pub struct Cast {
    pub light: Light,
    /// The ground where a shadow falls on it.
    pub shadow: Color,
}

impl Cast {
    pub fn of(colours: &Palette) -> Self {
        Self {
            light: colours.light,
            shadow: colours.shadow,
        }
    }

    pub fn pen<'a>(&self, ink: &'a mut Ink, at: Vec2, way: f32, size: f32) -> Pen<'a> {
        Pen {
            ink,
            lamp: Lamp::at(self.light, at.x),
            place: Place::new(at).scaled(way * size, size),
        }
    }

    /// A long shadow on the ground, away from the sun.
    fn shadow(&self, ink: &mut Ink, at: Vec2, way: f32, size: f32, outline: Outline) {
        let lean = -Lamp::at(self.light, at.x).way.x * 1.05;
        let place = |&(high, forward, half): &(f32, f32, f32), side: f32| {
            // It lies on ground that is seen almost from the side, so it is wide and thin.
            let along = forward * way + high * lean + half * side * 0.5;
            at + vec2(along, high * 0.075 + half * side * 0.13) * size
        };
        for pair in outline.windows(2) {
            let [low, high] = [&pair[0], &pair[1]];
            let points = [
                place(low, -1.0),
                place(high, -1.0),
                place(high, 1.0),
                place(low, 1.0),
            ];
            ink.convex(&points, self.shadow);
        }
    }

    /// A soldier with his feet at `at`.
    pub fn roman(&self, ink: &mut Ink, at: Vec2, pose: Pose, kind: romans::Kind) {
        if !in_sight(at.x) {
            return;
        }
        self.shadow(ink, at, pose.way, 1.0, ROMAN);
        let gait = Gait::new(at.x, &pose, 56.0, 13.0);
        let at = at - vec2(0.0, pose.hop());
        romans::draw(&mut self.pen(ink, at, pose.way, 1.0), &pose, &gait, kind);
    }

    /// A barbarian with his feet at `at`.
    pub fn barbarian(&self, ink: &mut Ink, at: Vec2, kind: usize, pose: Pose) {
        if !in_sight(at.x) {
            return;
        }
        self.shadow(ink, at, pose.way, 1.0, BARBARIAN);
        let gait = Gait::new(at.x, &pose, 50.0, 19.0);
        let at = at - vec2(0.0, pose.hop());
        barbarians::draw(&mut self.pen(ink, at, pose.way, 1.0), &pose, &gait, kind);
    }

    /// A basket of lunch that stands at `at`, about 66 units wide at size 1.
    pub fn lunch(&self, ink: &mut Ink, at: Vec2, size: f32) {
        const LUNCH: Outline = &[(0.0, 0.0, 28.0), (44.0, 0.0, 30.0)];
        self.shadow(ink, at, 1.0, size, LUNCH);
        lunch(&mut self.pen(ink, at, 1.0, size));
    }
}

/// A leg from the hip to a foot, with the knee where it must be.
pub fn leg(pen: &mut Pen, hip: Vec2, foot: Vec2, length: f32, thick: (f32, f32), colour: Color) {
    let ankle = foot + vec2(-3.0, 9.0);
    let knee = joint(hip, ankle, length, length, 1.0);
    pen.small(&limb(hip, knee, thick.0, thick.1 + 0.5), colour);
    pen.small(&limb(knee, ankle, thick.1 + 0.5, thick.1 * 0.72), colour);
}

/// A closed hand, with its fingers wrapped round.
pub fn fist(pen: &mut Pen, at: Vec2, size: f32, colour: Color) {
    pen.small(&pen.oval(at, vec2(size, size)), colour);
    let crease = pen.lamp.tones(colour).deep;
    for k in 0..2 {
        let y = size * (0.24 - 0.48 * k as f32);
        let finger = [
            at + vec2(size * 0.05, y),
            at + vec2(size * 0.82, y - size * 0.06),
        ];
        pen.ribbon(&finger, |_| 1.5, crease);
    }
}

/// Bread and an apple under a checked cloth, in a basket with a handle.
fn lunch(pen: &mut Pen) {
    let handle: Vec<Vec2> = (0..=8)
        .map(|i| vec2(0.0, 24.0) + Vec2::from_angle(i as f32 / 8.0 * PI) * vec2(27.0, 36.0))
        .collect();
    pen.cord(&handle, |_| 6.0, WICKER);
    let loaf = limb(vec2(-12.0, 34.0), vec2(6.0, 52.0), 9.0, 8.0);
    pen.small(&loaf, BREAD);
    pen.small(&pen.oval(vec2(14.0, 37.0), vec2(9.5, 9.5)), CHECK);
    let tub = [
        vec2(-32.0, 31.0),
        vec2(32.0, 31.0),
        vec2(26.0, 3.0),
        vec2(22.0, 0.0),
        vec2(-22.0, 0.0),
        vec2(-26.0, 3.0),
    ];
    pen.small(&tub, WICKER);
    let weave = pen.lamp.tones(WICKER).shade;
    for row in 0..2 {
        let y = 7.0 + 7.0 * row as f32;
        pen.ribbon(&[vec2(-26.0, y), vec2(26.0, y)], |_| 1.6, weave);
    }
    // The cloth hangs in points over the side.
    for k in 0..4 {
        let x = -33.0 + 16.5 * k as f32;
        let flap = [
            vec2(x, 34.0),
            vec2(x + 16.5, 34.0),
            vec2(x + 16.5, 24.0),
            vec2(x + 8.2, 15.0),
            vec2(x, 24.0),
        ];
        let colour = if k % 2 == 0 { LINEN } else { CHECK };
        pen.small(&flap, colour);
    }
}
