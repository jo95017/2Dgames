//! The five children: what they look like, and how they stand, run and feel.

mod face;

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use face::{back_hair, face_and_hair};

use super::palette::LINE;
use super::pen::Pen;
use crate::playground_tag::CHILDREN;
use crate::playground_tag::maze::Dir;
use crate::shared::ink::{Ink, fade, hex, mix};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hair {
    Tousled,
    Puffs,
    Neat,
    Bob,
    Curls,
}

#[derive(Debug, Clone, Copy)]
pub struct Looks {
    skin: Color,
    hair: Color,
    style: Hair,
    pub top: Color,
    trim: Color,
    legs: Color,
    shoes: Color,
    glasses: bool,
}

/// The player first, then the others in the rules' order.
pub const CAST: [Looks; CHILDREN] = [
    Looks {
        skin: hex(0xf2bd8f),
        hair: hex(0x7a4526),
        style: Hair::Tousled,
        top: hex(0xffd83a),
        trim: hex(0xf09a1e),
        legs: hex(0x3f67c4),
        shoes: hex(0xffffff),
        glasses: false,
    },
    Looks {
        skin: hex(0x8a5333),
        hair: hex(0x2d1c1c),
        style: Hair::Puffs,
        top: hex(0xf2783c),
        trim: hex(0xffffff),
        legs: hex(0x4a3f8f),
        shoes: hex(0x57e0c0),
        glasses: false,
    },
    Looks {
        skin: hex(0xffd9bd),
        hair: hex(0xd9692b),
        style: Hair::Neat,
        top: hex(0x3fa66b),
        trim: hex(0xd8f3c4),
        legs: hex(0x6b5145),
        shoes: hex(0x4a3b52),
        glasses: true,
    },
    Looks {
        skin: hex(0xe3aa78),
        hair: hex(0x2a2338),
        style: Hair::Bob,
        top: hex(0xb06be0),
        trim: hex(0xffd1f0),
        legs: hex(0xf5e9ff),
        shoes: hex(0xe8559a),
        glasses: false,
    },
    Looks {
        skin: hex(0xb97a4e),
        hair: hex(0x4a2c1d),
        style: Hair::Curls,
        top: hex(0x59c3f2),
        trim: hex(0xfff2b0),
        legs: hex(0x2f8f86),
        shoes: hex(0xff8f5a),
        glasses: false,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Happy,
    /// It, and after somebody.
    Eager,
    Scared,
    Puffed,
    Dreamy,
    /// Hands over the eyes, counting.
    Counting,
    Cheering,
    Sad,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub facing: Dir,
    pub mood: Mood,
    pub running: bool,
    /// Where the legs are in their swing, in radians.
    pub stride: f32,
    pub time: f32,
    /// A bobble hat and mittens.
    pub winter: bool,
    /// Above 1 stretches them upwards, below 1 squashes them.
    pub stretch: f32,
}

impl Pose {
    pub fn new(facing: Dir, mood: Mood, time: f32) -> Self {
        Self {
            facing,
            mood,
            running: false,
            stride: 0.0,
            time,
            winter: false,
            stretch: 1.0,
        }
    }

    pub fn running(self, stride: f32) -> Self {
        Self {
            running: true,
            stride,
            ..self
        }
    }
}

/// How far a running child's legs swing for each square they cover, in radians.
pub const STRIDE: f32 = TAU * 0.62;

/// Height of the middle of the head above the feet.
pub const HEAD: f32 = 32.0;
const HEAD_SIZE: f32 = 14.0;

/// Draws a child standing at `feet`. At scale 1 they are 50 units tall.
pub fn draw(ink: &mut Ink, who: usize, pose: &Pose, feet: Vec2, scale: f32) {
    let looks = &CAST[who.min(CAST.len() - 1)];
    ink.ellipse(
        feet + vec2(0.0, 1.0) * scale,
        vec2(13.0, 5.0) * scale,
        fade(LINE, 0.3),
    );

    let hop = match pose.mood {
        Mood::Cheering => (pose.time * 9.0 + who as f32).sin().abs() * 7.0,
        _ if pose.running => pose.stride.sin().abs() * 3.0,
        Mood::Puffed => (pose.time * 11.0).sin() * 0.8,
        _ => (pose.time * 2.6 + who as f32).sin() * 0.6,
    };
    let flip = if pose.facing == Dir::Left { -1.0 } else { 1.0 };
    let mut pen = Pen {
        ink,
        at: feet - vec2(0.0, hop * scale),
        scale,
        flip,
        line: 1.7,
    };

    let side = matches!(pose.facing, Dir::Left | Dir::Right);
    let swing = if pose.running { pose.stride.sin() } else { 0.0 };
    // A runner leans into it.
    let lean = if side && pose.running { 3.0 } else { 0.0 };
    let head = (lean, HEAD * pose.stretch);

    legs(&mut pen, looks, side, swing, hop);
    let behind = pose.facing == Dir::Up;
    if !behind {
        back_hair(&mut pen, looks, head, side);
    }
    if behind || side {
        arms(&mut pen, looks, pose, side, swing, lean);
    }
    body(&mut pen, looks, lean, behind);
    face_and_hair(&mut pen, looks, pose, head, side, behind);
    if !behind && !side {
        arms(&mut pen, looks, pose, side, swing, lean);
    }
    if side {
        near_arm(&mut pen, looks, pose, swing, lean);
    }
}

fn legs(pen: &mut Pen, looks: &Looks, side: bool, swing: f32, hop: f32) {
    let hip = 13.0;
    for (i, sign) in [1.0_f32, -1.0].into_iter().enumerate() {
        let (from, to) = if side {
            let reach = swing * sign * 9.0;
            let lift = (-swing * sign).max(0.0) * 4.0;
            ((sign * 1.5, hip), (reach + sign * 1.5, 2.5 + lift))
        } else {
            let lift = (swing * sign).max(0.0) * 6.0;
            ((sign * 4.0, hip), (sign * 4.5, 2.5 + lift - hop * 0.4))
        };
        // The far leg is in shade.
        let shade = if side && i == 1 { 0.25 } else { 0.0 };
        pen.limb(&[from, to], 5.5, mix(looks.legs, LINE, shade));
        let toe = if side { 2.0 } else { sign * 0.8 };
        pen.lined_disc(to.0 + toe, to.1, 4.6, 3.0, mix(looks.shoes, LINE, shade));
    }
}

fn body(pen: &mut Pen, looks: &Looks, lean: f32, behind: bool) {
    let shape = [
        (-5.5 + lean * 0.6, 24.0),
        (5.5 + lean * 0.6, 24.0),
        (8.0 + lean * 0.4, 20.0),
        (8.5, 11.5),
        (5.5, 9.5),
        (-5.5, 9.5),
        (-8.5, 11.5),
        (-8.0 + lean * 0.4, 20.0),
    ];
    pen.lined_convex(&shape, looks.top);
    pen.convex(
        &[(-8.3, 14.8), (8.3, 14.8), (8.5, 12.2), (-8.5, 12.2)],
        looks.trim,
    );
    if behind {
        // A satchel strap, so that a back is not a blank.
        pen.stroke(
            &[(-6.0, 23.0), (6.5, 12.5)],
            1.8,
            mix(looks.top, LINE, 0.45),
        );
    }
}

fn arms(pen: &mut Pen, looks: &Looks, pose: &Pose, side: bool, swing: f32, lean: f32) {
    let shade = if side { 0.2 } else { 0.0 };
    let sleeve = mix(looks.top, LINE, shade);
    let skin = mix(looks.skin, LINE, shade);
    if side {
        let hand = side_hand(pose, -swing, lean);
        pen.limb(&[(lean * 0.6, 20.5), hand], 4.4, sleeve);
        pen.lined_disc(hand.0, hand.1, 2.6, 2.6, hand_colour(pose, skin));
        return;
    }
    for sign in [1.0_f32, -1.0] {
        let wave = (pose.time * 9.0 + sign).sin();
        let hand = match pose.mood {
            Mood::Counting => (sign * 5.0, HEAD - 1.0),
            Mood::Cheering => (sign * (15.0 + wave), 37.0 + wave * 2.0),
            Mood::Eager => (sign * 13.5, 23.0 + swing * sign * 2.0),
            Mood::Scared if pose.running => (sign * 14.5, 27.0 + wave * 2.5),
            Mood::Puffed => (sign * 6.5, 11.5),
            _ => (sign * 11.5, 13.0 + swing * sign * 4.0),
        };
        pen.limb(&[(sign * 7.5, 20.5), hand], 4.4, sleeve);
        let size = if pose.mood == Mood::Counting {
            4.0
        } else {
            2.7
        };
        pen.lined_disc(hand.0, hand.1, size, size, hand_colour(pose, skin));
    }
}

fn near_arm(pen: &mut Pen, looks: &Looks, pose: &Pose, swing: f32, lean: f32) {
    let hand = side_hand(pose, swing, lean);
    pen.limb(&[(lean * 0.6 - 1.0, 19.5), hand], 4.4, looks.top);
    let size = if pose.mood == Mood::Counting {
        4.0
    } else {
        2.8
    };
    pen.lined_disc(hand.0, hand.1, size, size, hand_colour(pose, looks.skin));
}

fn hand_colour(pose: &Pose, skin: Color) -> Color {
    if pose.winter { hex(0xe0525c) } else { skin }
}

fn side_hand(pose: &Pose, swing: f32, lean: f32) -> (f32, f32) {
    match pose.mood {
        Mood::Counting => (7.0, HEAD - 1.0),
        Mood::Cheering => (6.0, 40.0),
        // Reaching out to tag somebody.
        Mood::Eager => (14.0 + lean, 21.0 + swing * 2.5),
        Mood::Puffed => (3.0, 12.0),
        _ => (swing * -10.0 + lean, 14.5 + swing.abs() * 3.0),
    }
}
