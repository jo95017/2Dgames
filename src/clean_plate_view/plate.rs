//! The plate itself, with its face and whatever is piled on it.

use macroquad::prelude::{Vec2, vec2};

use super::foods;
use super::palette::*;
use super::sketch::{Mood, Pen, bar, face, oval};
use crate::clean_plate::Kind;
use crate::shared::ink::mix;

/// How many vegetables lie in each layer of the pile, from the bottom.
const LAYERS: [usize; 6] = [6, 5, 5, 4, 3, 1];

pub struct Pose<'a> {
    pub mood: Mood,
    pub look: Vec2,
    pub pile: &'a [Kind],
    pub lean: f32,
    /// A bandaged plate, for the end of a lost game.
    pub mended: bool,
}

impl Default for Pose<'_> {
    fn default() -> Self {
        Self {
            mood: Mood::Happy,
            look: Vec2::ZERO,
            pile: &[],
            lean: 0.0,
            mended: false,
        }
    }
}

/// Where a vegetable lies, with y up from the plate's middle.
pub fn heap(index: usize, lean: f32) -> Vec2 {
    let mut first = 0;
    for (layer, &wide) in LAYERS.iter().enumerate() {
        if index < first + wide {
            let along = (index - first) as f32 - (wide as f32 - 1.0) / 2.0;
            let up = layer as f32 * 16.0;
            let sway = lean * (up + 6.0) * 0.62;
            return vec2(along * 18.5 + sway, 17.0 + up - sway.abs() * 0.16);
        }
        first += wide;
    }
    vec2(0.0, 17.0)
}

/// A plate about 132 units wide.
pub fn plate(pen: &mut Pen, pose: &Pose) {
    pen.figure(&[oval(0.0, 0.0, 65.0, 52.0, CREAM)]);
    pen.parts(&[
        oval(0.0, -3.0, 62.0, 47.0, SHADE),
        oval(0.0, 1.0, 62.0, 48.0, WHITE),
        oval(0.0, 0.0, 53.5, 41.0, SKY),
        oval(0.0, 0.0, 50.0, 38.0, WHITE),
        oval(0.0, 0.0, 46.0, 34.5, mix(SHADE, WHITE, 0.35)),
        oval(0.0, -2.0, 44.0, 32.0, CREAM),
    ]);
    pen.parts(&[
        bar((-52.0, 20.0), (-42.0, 32.0), 5.0, WHITE),
        bar((-34.0, 38.0), (-31.0, 39.5), 5.0, WHITE),
    ]);
    if pose.mended {
        bandage(&mut pen.within(vec2(30.0, 22.0), 1.0, -0.6));
    }

    // The highest lie furthest back.
    for (i, &kind) in pose.pile.iter().enumerate().rev() {
        let at = heap(i, pose.lean);
        let tilt = ((i * 7) % 5) as f32 * 0.24 - 0.48 - pose.lean * 0.4;
        foods::morsel(&mut pen.within(at, 1.0, tilt), kind);
    }

    let low = if pose.pile.is_empty() { -1.0 } else { -14.0 };
    face(
        &mut pen.within(vec2(0.0, low), 1.5, 0.0),
        pose.mood,
        pose.look,
    );
}

fn bandage(pen: &mut Pen) {
    pen.figure_with(&[bar((-17.0, 0.0), (17.0, 0.0), 14.0, WAFFLE)], 2.6);
    let pad = super::sketch::corners(-5.0, -5.0, 5.0, 5.0);
    pen.parts(&[super::sketch::Part::Slab(&pad, 1.0, CREAM)]);
}
