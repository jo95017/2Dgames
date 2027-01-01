//! Eyes. They are most of what anybody here says, so they are rounder than the shared ones,
//! and look where they are told.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{EYE, Nest, WHITE, disc};
use crate::shared::face::{self, Mood, Pose};
use crate::shared::ink::mix;
use crate::shared::model::Pen;

/// An eye. `lid` is the colour of what comes down over it.
pub fn eye(pen: &mut Pen, at: Vec2, radii: Vec2, pose: &Pose, lid: Color) {
    let blinks = (pose.time + 1.3).rem_euclid(3.7) < 0.13;
    let shut = matches!(pose.mood, Mood::Glad | Mood::Laugh | Mood::Wince);
    if shut || blinks && pose.mood != Mood::Shock {
        face::eye(pen, at, radii, pose, lid);
        return;
    }
    let size = radii.y * pen.place.scale.y.abs();
    let around = |share: f32| ((size * share).sqrt() * 4.2).clamp(7.0, 22.0) as usize;
    let (wide, ball) = match pose.mood {
        Mood::Shock => (1.24, 0.34),
        Mood::Keen => (1.1, 0.56),
        _ => (1.0, 0.56),
    };
    let radii = radii * wide;
    pen.flat(&disc(at, radii, around(1.0)), WHITE);
    let middle = at + pose.look * radii * vec2(0.42, 0.4);
    pen.flat(
        &disc(middle, radii * vec2(ball * 1.1, ball), around(0.5)),
        EYE,
    );
    let glint = middle + radii * vec2(-0.17, 0.2);
    pen.dot(glint, radii * 0.21, WHITE);

    let low = match pose.mood {
        Mood::Calm => 0.3,
        Mood::Cross => 0.42,
        _ => return,
    };
    // A heavy lid: the top of the oval, cut off flat.
    let lid_edge: Vec<Vec2> = (0..=8)
        .map(|k| {
            let turn = low + (PI - 2.0 * low) * k as f32 / 8.0;
            at + Vec2::from_angle(turn) * radii * 1.07
        })
        .collect();
    pen.flat(&lid_edge, lid);
    let line = mix(lid, EYE, 0.7);
    pen.ribbon(&[lid_edge[8], lid_edge[0]], |_| radii.y * 0.22, line);
}

/// A mouth. One that is at ease goes up at one side, which is as smug as it gets.
pub fn mouth(pen: &mut Pen, at: Vec2, wide: f32, pose: &Pose, lips: Color) {
    if pose.mood != Mood::Calm {
        face::mouth(pen, at, wide, pose, lips);
        return;
    }
    let smirk = [
        at + vec2(-wide * 0.85, 0.5),
        at + vec2(-wide * 0.3, -wide * 0.32),
        at + vec2(wide * 0.4, -wide * 0.2),
        at + vec2(wide * 1.05, wide * 0.42),
    ];
    pen.ribbon(&smirk, |t| wide * (0.2 + 0.1 * t), lips);
}
