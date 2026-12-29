//! The food, the bins, the lunchbox and the mouse.

use macroquad::prelude::{Vec2, vec2};

use super::palette::*;
use super::sketch::{Mood, Part, Pen, bar, corners, dot, face, oval};
use crate::clean_plate::Kind;
use crate::shared::ink::{fade, mix};

/// Draws a food about 60 units tall. `melt` runs from 0 to 1 for ice cream.
pub fn food(pen: &mut Pen, kind: Kind, mood: Mood, look: Vec2, melt: f32) {
    match kind {
        Kind::Broccoli => broccoli(pen, mood, look),
        Kind::Carrot => carrot(pen, mood, look),
        Kind::PeaPod => pea_pod(pen, mood, look),
        Kind::Pea => pea(pen, mood, look),
        Kind::Chocolate => chocolate(pen, mood, look),
        Kind::IceCream => ice_cream(pen, mood, look, melt),
        Kind::Doughnut => doughnut(pen),
        Kind::Jelly => jelly(pen, mood, look),
    }
}

fn broccoli(pen: &mut Pen, mood: Mood, look: Vec2) {
    let stalk = [
        vec2(-7.0, -26.0),
        vec2(7.0, -26.0),
        vec2(10.0, -4.0),
        vec2(-10.0, -4.0),
    ];
    pen.figure(&[
        Part::Slab(&stalk, 6.0, LIME),
        dot(-21.0, 5.0, 13.0, FOREST),
        dot(21.0, 5.0, 13.0, FOREST),
        dot(-13.0, 20.0, 14.0, FOREST),
        dot(13.0, 20.0, 14.0, FOREST),
        dot(0.0, 26.0, 13.0, FOREST),
        oval(0.0, 7.0, 19.0, 15.0, FOREST),
    ]);
    pen.parts(&[
        dot(-22.0, 8.0, 9.0, LEAF),
        dot(20.0, 8.0, 9.0, LEAF),
        dot(-13.0, 23.0, 10.0, LEAF),
        dot(11.0, 23.0, 10.0, LEAF),
        dot(-1.0, 29.0, 8.5, LEAF),
        oval(-1.0, 9.0, 15.0, 11.0, LEAF),
        dot(-15.0, 27.0, 3.4, LIME),
        dot(-24.0, 11.0, 2.8, LIME),
        dot(3.0, 32.0, 2.8, LIME),
    ]);
    face(&mut pen.within(vec2(0.0, 3.0), 0.98, 0.0), mood, look);
}

fn carrot(pen: &mut Pen, mood: Mood, look: Vec2) {
    let root = [
        vec2(-1.0, -29.0),
        vec2(1.0, -29.0),
        vec2(9.0, 8.0),
        vec2(-9.0, 8.0),
    ];
    pen.figure(&[
        Part::Oval(vec2(-11.0, 29.0), vec2(6.0, 13.0), 0.6, FOREST),
        Part::Oval(vec2(11.0, 29.0), vec2(6.0, 13.0), -0.6, FOREST),
        Part::Oval(vec2(0.0, 32.0), vec2(6.5, 14.0), 0.0, LEAF),
        Part::Slab(&root, 9.0, ORANGE),
    ]);
    let lit = mix(ORANGE, SUN, 0.55);
    let dark = mix(ORANGE, TOMATO, 0.45);
    pen.parts(&[
        bar((-9.0, 9.0), (-5.0, -8.0), 5.0, lit),
        bar((4.0, -20.0), (8.0, -19.0), 3.0, dark),
        bar((-6.0, -26.0), (-2.0, -26.0), 3.0, dark),
        bar((9.0, -11.0), (13.0, -10.0), 3.0, dark),
    ]);
    face(&mut pen.within(vec2(0.0, 2.0), 0.95, 0.0), mood, look);
}

fn pea_pod(pen: &mut Pen, mood: Mood, look: Vec2) {
    let mut pen = pen.within(Vec2::ZERO, 1.0, 0.22);
    pen.figure(&[
        bar((-42.0, 9.0), (-50.0, 18.0), 6.0, FOREST),
        Part::Oval(vec2(0.0, -2.0), vec2(43.0, 17.0), 0.0, LEAF),
        dot(-23.0, 4.0, 14.0, LEAF),
        dot(0.0, 6.0, 16.5, LEAF),
        dot(23.0, 4.0, 14.0, LEAF),
    ]);
    pen.parts(&[
        dot(-23.0, 5.0, 10.5, LIME),
        dot(0.0, 6.0, 14.0, LIME),
        dot(23.0, 5.0, 10.5, LIME),
        oval(0.0, -13.0, 30.0, 4.5, FOREST),
    ]);
    face(&mut pen.within(vec2(0.0, 5.0), 0.78, -0.22), mood, look);
}

fn pea(pen: &mut Pen, mood: Mood, look: Vec2) {
    pen.figure(&[dot(0.0, 0.0, 19.0, LEAF)]);
    pen.parts(&[
        dot(-1.5, 2.0, 16.0, LIME),
        Part::Oval(vec2(-8.0, 11.0), vec2(5.0, 2.8), 0.6, CREAM),
    ]);
    face(&mut pen.within(vec2(0.0, -1.0), 0.82, 0.0), mood, look);
}

fn chocolate(pen: &mut Pen, mood: Mood, look: Vec2) {
    let slab = corners(-18.0, -26.0, 18.0, 26.0);
    let wrapper = corners(-22.0, -29.0, 22.0, -13.0);
    pen.figure(&[
        Part::Slab(&slab, 5.0, COCOA),
        Part::Slab(&wrapper, 4.0, TOMATO),
    ]);
    for x in [-11.0, 11.0] {
        for y in [22.0, 3.0] {
            let square = corners(x - 6.5, y - 5.5, x + 6.5, y + 5.5);
            pen.parts(&[Part::Slab(&square, 2.0, COCOA_LIT)]);
        }
    }
    pen.parts(&[
        // Torn foil shows above the paper.
        Part::Slab(
            &[
                vec2(-24.0, -10.0),
                vec2(24.0, -10.0),
                vec2(18.0, -6.0),
                vec2(-18.0, -6.0),
            ],
            1.5,
            STEEL_LIT,
        ),
        bar((-19.0, -20.0), (19.0, -20.0), 5.0, SUN),
    ]);
    face(&mut pen.within(vec2(0.0, 9.0), 1.0, 0.0), mood, look);
}

fn ice_cream(pen: &mut Pen, mood: Mood, look: Vec2, melt: f32) {
    let cone = [vec2(0.0, -36.0), vec2(14.0, -6.0), vec2(-14.0, -6.0)];
    let sag = 1.0 - 0.18 * melt;
    pen.figure(&[
        Part::Slab(&cone, 4.0, WAFFLE),
        dot(0.0, 33.0 * sag, 6.5, TOMATO),
        oval(0.0, 9.0 * sag, 23.0 + 3.0 * melt, 22.0 * sag, PINK),
        bar((-17.0, 0.0), (-17.0, -8.0 - 12.0 * melt), 11.0, PINK),
        bar((15.0, 0.0), (15.0, -5.0 - 18.0 * melt), 12.0, PINK),
        bar((-2.0, -4.0), (-2.0, -9.0 - 7.0 * melt), 12.0, PINK),
    ]);
    pen.parts(&[
        bar((-7.0, -19.0), (4.0, -28.0), 2.2, WAFFLE_DARK),
        bar((7.0, -19.0), (-3.0, -29.0), 2.2, WAFFLE_DARK),
        Part::Oval(vec2(-11.0, 22.0 * sag), vec2(6.0, 3.5), 0.6, CREAM),
        dot(-2.0, 35.0 * sag, 1.8, WHITE),
    ]);
    face(&mut pen.within(vec2(0.0, 7.0 * sag), 1.0, 0.0), mood, look);
}

/// Its hole is its mouth.
fn doughnut(pen: &mut Pen) {
    pen.figure(&[dot(0.0, 0.0, 33.0, DOUGH)]);
    let icing: Vec<Part> = (0..9)
        .map(|i| {
            let way = Vec2::from_angle(i as f32 * 0.698) * 17.5;
            let size = if i % 2 == 0 { 11.5 } else { 10.0 };
            dot(way.x, way.y, size, ROSE)
        })
        .collect();
    pen.parts(&icing);
    pen.parts(&[dot(0.0, 0.0, 20.0, ROSE)]);
    for i in 0..12 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6 + 0.2);
        let at = way * if i % 2 == 0 { 24.0 } else { 17.0 };
        // Sprinkles keep clear of the eyes.
        if at.y > 4.0 && at.x.abs() < 20.0 {
            continue;
        }
        let side = Vec2::from_angle(i as f32 * 1.9) * 2.6;
        pen.parts(&[Part::Bar(at - side, at + side, 3.4, SWEETS[i % 5 + 1])]);
    }
    pen.parts(&[
        dot(0.0, -7.0, 11.0, INK),
        dot(0.0, -7.0, 7.6, mix(COCOA, INK, 0.5)),
    ]);
    for x in [-10.0_f32, 10.0] {
        pen.parts(&[
            oval(x, 13.0, 7.6, 9.0, INK),
            oval(x, 13.0, 5.8, 7.2, WHITE),
            dot(x * 0.85, 11.5, 3.5, INK),
            dot(x * 0.85 + 1.2, 13.2, 1.3, WHITE),
        ]);
        pen.curve(&[vec2(x * 0.4, 21.0), vec2(x * 1.7, 25.0)], 3.4, INK);
    }
}

fn jelly(pen: &mut Pen, mood: Mood, look: Vec2) {
    let mould = [
        vec2(-24.0, -20.0),
        vec2(24.0, -20.0),
        vec2(18.0, 10.0),
        vec2(8.0, 20.0),
        vec2(-8.0, 20.0),
        vec2(-18.0, 10.0),
    ];
    let glow = mix(TOMATO, ORANGE, 0.35);
    pen.figure(&[
        oval(0.0, -27.0, 41.0, 8.0, STEEL_LIT),
        Part::Slab(&mould, 9.0, TOMATO),
    ]);
    pen.parts(&[
        oval(0.0, -20.0, 26.0, 7.0, mix(TOMATO, INK, 0.18)),
        bar((-19.0, -12.0), (-14.0, 12.0), 7.0, glow),
        bar((19.0, -12.0), (14.0, 12.0), 7.0, glow),
        Part::Oval(vec2(-7.0, 22.0), vec2(8.0, 3.4), 0.1, PINK),
        dot(6.0, 24.0, 2.4, PINK),
    ]);
    face(&mut pen.within(vec2(0.0, 1.0), 1.1, 0.0), mood, look);
}

/// A vegetable in the pile, about 26 units wide: simpler, because there may be many.
pub fn morsel(pen: &mut Pen, kind: Kind) {
    match kind {
        Kind::Carrot => {
            let root = [vec2(0.0, -10.0), vec2(4.0, 4.0), vec2(-4.0, 4.0)];
            pen.figure_with(
                &[
                    Part::Oval(vec2(0.0, 12.0), vec2(6.0, 5.0), 0.0, LEAF),
                    Part::Slab(&root, 5.0, ORANGE),
                ],
                2.6,
            );
            pen.parts(&[bar((-4.0, 4.0), (-2.0, -3.0), 2.6, SUN)]);
        }
        Kind::Pea | Kind::PeaPod => {
            pen.figure_with(&[dot(0.0, 0.0, 9.5, LEAF)], 2.6);
            pen.parts(&[dot(-1.5, 1.5, 6.5, LIME)]);
        }
        _ => {
            pen.figure_with(
                &[
                    bar((0.0, -9.0), (0.0, 0.0), 8.0, LIME),
                    dot(-7.0, 2.0, 7.0, FOREST),
                    dot(7.0, 2.0, 7.0, FOREST),
                    dot(0.0, 7.0, 8.0, LEAF),
                ],
                2.6,
            );
        }
    }
}

/// A tiny bin. `lid` runs from 0, shut, to 1, wide open.
pub fn bin(pen: &mut Pen, lid: f32, mood: Mood) {
    let tub = [
        vec2(-9.0, -15.0),
        vec2(9.0, -15.0),
        vec2(12.0, 7.0),
        vec2(-12.0, 7.0),
    ];
    let hinge = vec2(-13.0, 11.0);
    let swing = lid * 1.9;
    {
        let mut top = pen.within(hinge, 1.0, swing);
        top.figure_with(
            &[
                bar((13.0, 6.0), (13.0, 8.0), 7.0, STEEL),
                bar((1.0, 2.0), (25.0, 2.0), 6.0, STEEL_LIT),
            ],
            3.0,
        );
    }
    pen.figure_with(&[Part::Slab(&tub, 3.5, SKY)], 3.0);
    pen.parts(&[
        bar((-12.0, 7.5), (12.0, 7.5), 4.0, DEEP),
        bar((-9.0, 0.0), (-7.5, -13.0), 2.6, mix(SKY, WHITE, 0.6)),
    ]);
    face(
        &mut pen.within(vec2(1.0, -4.0), 0.55, 0.0),
        mood,
        vec2(0.0, 1.0),
    );
}

/// The lunchbox. `lid` runs from 0, shut, to 1, open.
pub fn lunchbox(pen: &mut Pen, lid: f32, mood: Mood) {
    let base = corners(-40.0, -26.0, 40.0, 6.0);
    let up = 26.0 * lid;
    let cover = corners(-40.0, 14.0 + up, 40.0, 22.0 + up);
    pen.figure(&[
        bar((-14.0, 34.0 + up), (14.0, 34.0 + up), 7.0, TOMATO),
        bar((-14.0, 26.0 + up), (-14.0, 34.0 + up), 7.0, TOMATO),
        bar((14.0, 26.0 + up), (14.0, 34.0 + up), 7.0, TOMATO),
        Part::Slab(&cover, 8.0, MINT),
        Part::Slab(
            &corners(-40.0, 4.0, 40.0, 10.0 + up),
            5.0,
            mix(TEAL, INK, 0.45),
        ),
        Part::Slab(&base, 8.0, TEAL),
    ]);
    pen.parts(&[
        bar(
            (-38.0, 24.0 + up),
            (20.0, 24.0 + up),
            4.0,
            mix(MINT, WHITE, 0.6),
        ),
        bar((-40.0, 6.0), (40.0, 6.0), 7.0, MINT),
        bar((-30.0, 10.0), (-30.0, 2.0), 7.0, SUN),
        bar((30.0, 10.0), (30.0, 2.0), 7.0, SUN),
    ]);
    face(
        &mut pen.within(vec2(0.0, -12.0), 1.05, 0.0),
        mood,
        vec2(0.0, -1.0),
    );
}

/// The mouse runs to the right; a place turned round makes it run left.
pub fn mouse(pen: &mut Pen, age: f32, carries: Option<Kind>) {
    let stride = (age * 26.0).sin();
    let tail: Vec<Vec2> = (0..9)
        .map(|i| {
            let back = i as f32 * 5.0;
            vec2(
                -24.0 - back,
                -6.0 + (age * 14.0 - back * 0.12).sin() * 5.0 + back * 0.3,
            )
        })
        .collect();
    pen.curve(&tail, 7.0, INK);
    pen.curve(&tail, 3.0, PINK);
    if let Some(kind) = carries {
        let mut load = pen.within(vec2(4.0, 32.0), 1.5, 0.3 * stride);
        morsel(&mut load, kind);
    }
    pen.figure(&[
        bar((-12.0, -16.0), (-12.0 + 9.0 * stride, -23.0), 7.0, PINK),
        bar((10.0, -16.0), (10.0 - 9.0 * stride, -23.0), 7.0, PINK),
        oval(-4.0, -4.0, 25.0, 17.0, MOUSE),
        dot(9.0, 14.0, 11.0, MOUSE),
        dot(24.0, 12.0, 8.0, MOUSE),
        Part::Slab(
            &[vec2(14.0, -8.0), vec2(36.0, -6.0), vec2(16.0, 6.0)],
            5.0,
            MOUSE,
        ),
    ]);
    pen.parts(&[
        dot(9.0, 14.0, 6.5, PINK),
        dot(24.0, 12.0, 4.5, PINK),
        dot(40.0, -5.0, 4.5, INK),
        oval(23.0, 1.0, 5.4, 6.6, INK),
        oval(23.0, 1.0, 4.0, 5.2, WHITE),
        dot(24.8, 0.6, 2.8, INK),
        oval(-6.0, -11.0, 15.0, 6.0, fade(CREAM, 0.6)),
    ]);
}
