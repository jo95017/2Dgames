//! The wedding cake: a stack of tiers with one cross face on the lowest.

use macroquad::prelude::{Vec2, vec2};

use super::palette::*;
use super::sketch::{Mood, Part, Pen, bar, corners, dot, face, oval};
use crate::clean_plate::{Cake, TIER_HEIGHT};
use crate::shared::ink::{Ink, Place, mix};

const SPONGES: [macroquad::prelude::Color; 5] = [PINK, MINT, SUN, PINK, MINT];

pub fn draw(ink: &mut Ink, cake: &Cake, look: Vec2) {
    let count = cake.tiers.len();
    let jolt = (-cake.struck * 9.0).exp() * (cake.struck * 45.0).sin();
    let breathe = 0.012 * (cake.age * 5.0).sin();
    let place = Place::new(cake.pos)
        .scaled(1.0 + 0.05 * jolt - breathe, 1.0 - 0.05 * jolt + breathe)
        .turned(0.03 * (cake.age * 2.3).sin() + 0.02 * jolt);
    let mut pen = Pen::with(ink, place);

    // A silver stand under it all, on frilly paper.
    let foot = Cake::half_width(count.saturating_sub(1));
    pen.figure(&[oval(0.0, -3.0, foot + 20.0, 9.0, STEEL_LIT)]);
    pen.parts(&[oval(0.0, 0.0, foot + 13.0, 5.5, WHITE)]);

    for i in (0..count).rev() {
        let from_top = count - 1 - i;
        let bottom = i as f32 * TIER_HEIGHT + cake.drop;
        let mut tier = pen.within(vec2(0.0, bottom), 1.0, 0.0);
        let left = cake.tiers[i] as f32 / cake.icing.max(1) as f32;
        draw_tier(&mut tier, from_top, left);
    }
    topper(
        &mut pen.within(vec2(0.0, count as f32 * TIER_HEIGHT + cake.drop), 1.0, 0.0),
        cake.age,
    );

    let mood = if cake.struck < 0.14 {
        Mood::Hurt
    } else if count == 1 {
        Mood::Worried
    } else {
        Mood::Cheeky
    };
    let size = if count == 1 { 1.05 } else { 1.4 };
    face(
        &mut pen.within(vec2(0.0, 15.0 + cake.drop), size, 0.0),
        mood,
        look,
    );
}

fn draw_tier(pen: &mut Pen, from_top: usize, left: f32) {
    let half = Cake::half_width(from_top);
    let sponge = SPONGES[from_top % SPONGES.len()];
    let body = corners(-half + 8.0, 8.0, half - 8.0, TIER_HEIGHT - 8.0);
    pen.figure(&[Part::Slab(&body, 8.0, sponge)]);
    pen.parts(&[bar(
        (-half + 9.0, 9.0),
        (half - 9.0, 9.0),
        9.0,
        mix(sponge, INK, 0.14),
    )]);

    // Piped icing along the top, in drips.
    let drips = (half / 11.0) as i32;
    let mut icing = vec![bar((-half + 7.0, 38.0), (half - 7.0, 38.0), 12.0, WHITE)];
    for k in -drips..=drips {
        let x = k as f32 * (half - 9.0) / drips as f32;
        let long = if k.rem_euclid(3) == 0 { 15.0 } else { 9.0 };
        icing.push(bar((x, 38.0), (x, 38.0 - long), 9.0, WHITE));
    }
    pen.parts(&icing);

    // Bites are taken out of it as it is hit, from both ends.
    let bites = ((1.0 - left) * 6.0).ceil() as i32;
    for k in 0..bites {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let along = (k / 2) as f32;
        let at = vec2(side * (half - 2.0 - along * 13.0), 26.0 - along * 9.0);
        pen.parts(&[
            dot(at.x, at.y, 13.0, INK),
            dot(at.x, at.y, 9.5, mix(WAFFLE, COCOA, 0.25)),
            dot(at.x + 3.0, at.y + 2.0, 2.0, COCOA),
            dot(at.x - 3.0, at.y - 3.0, 1.6, COCOA),
        ]);
    }
    if from_top > 0 {
        for side in [-1.0, 1.0] {
            let x = side * (half - 26.0) * if bites > 2 { 0.6 } else { 0.86 };
            pen.figure_with(&[dot(x, 47.0, 6.5, TOMATO)], 2.6);
            pen.parts(&[dot(x - 2.0, 49.0, 1.8, WHITE)]);
        }
    }
}

/// A little heart on a stick.
fn topper(pen: &mut Pen, age: f32) {
    let beat = 1.0 + 0.08 * (age * 6.0).sin();
    pen.parts(&[bar((0.0, 0.0), (0.0, 12.0), 5.0, INK)]);
    heart(&mut pen.within(vec2(0.0, 22.0), beat, 0.0));
}

pub fn heart(pen: &mut Pen) {
    let point = [vec2(0.0, -10.0), vec2(9.5, 1.0), vec2(-9.5, 1.0)];
    pen.figure_with(
        &[
            dot(-6.0, 4.0, 7.0, TOMATO),
            dot(6.0, 4.0, 7.0, TOMATO),
            Part::Slab(&point, 2.0, TOMATO),
        ],
        3.0,
    );
    pen.parts(&[Part::Oval(vec2(-7.0, 6.0), vec2(2.8, 1.8), 0.6, WHITE)]);
}
