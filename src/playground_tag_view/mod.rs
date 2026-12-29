//! What Playground Tag looks and sounds like. It reads the rules' state and events and
//! never changes them.

pub mod blocks;
pub mod child;
pub mod effects;
pub mod front;
pub mod game;
pub mod ground;
pub mod naming;
pub mod palette;
pub mod pen;
pub mod players;
pub mod screens;
pub mod sound;

pub use game::PlaygroundTag;

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::Ink;

/// Size of a square of the playground in the picture.
pub const TILE: f32 = 50.0;

/// Height of the board along the top.
pub const TOP: f32 = 70.0;

/// The left edge of the playground. A little of its outer hedge is out of the picture.
const LEFT: f32 = 15.0;

/// Where a place in the playground is in the picture.
pub fn place(at: Vec2) -> Vec2 {
    vec2(LEFT, TOP) + (at + Vec2::splat(0.5)) * TILE
}

/// A line of big words about what has just happened.
pub struct Message {
    pub text: String,
    pub colour: Color,
    pub age: f32,
}

/// A five-pointed star with soft corners.
pub fn star(ink: &mut Ink, at: Vec2, size: f32, turn: f32, colour: Color) {
    let point = |i: f32, far: f32| at + Vec2::from_angle(turn - TAU / 4.0 + i / 10.0 * TAU) * far;
    for i in 0..5 {
        let i = i as f32 * 2.0;
        ink.convex(
            &[
                at,
                point(i - 1.0, size * 0.52),
                point(i, size),
                point(i + 1.0, size * 0.52),
            ],
            colour,
        );
    }
}

/// A round burst with short spikes, for the sign over whoever is it.
pub fn burst(ink: &mut Ink, at: Vec2, size: f32, spikes: u16, colour: Color) {
    let point = |i: f32, far: f32| at + Vec2::from_angle(i / f32::from(spikes) * TAU) * far;
    ink.circle(at, size * 0.8, colour);
    for i in 0..spikes {
        let i = f32::from(i);
        ink.convex(
            &[
                point(i - 0.5, size * 0.78),
                point(i, size),
                point(i + 0.5, size * 0.78),
                at,
            ],
            colour,
        );
    }
}
