//! What goes along the tracks: tractors, geese and wheelbarrows, and the dog on the grass.
//! Each is drawn round its middle, facing right, with its feet on the ground.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};

use super::palette::{
    CORAL, FUR, GLASS, GOLD, LEAF, LIME, ORANGE, PAPER, PINK, RUBY, SOOT, TEAL, TYRE, VIOLET, WHITE,
};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::shared::stage::WIDTH;

fn wheel(pen: &mut Pen, at: Vec2, radius: f32, turn: f32) {
    pen.small(&pen.oval(at, Vec2::splat(radius)), TYRE);
    pen.ink.hard = true;
    pen.flat(&pen.oval(at, Vec2::splat(radius * 0.58)), GOLD);
    for k in 0..3 {
        let arm = Vec2::from_angle(-turn / radius + TAU / 6.0 * k as f32) * radius * 0.52;
        pen.ribbon(&[at - arm, at + arm], |_| 2.2, mix(GOLD, SOOT, 0.5));
    }
    pen.ink.hard = false;
}

/// `gone` is how far it has driven.
pub fn tractor(pen: &mut Pen, gone: f32, time: f32) {
    for k in 0..3 {
        let t = (time * 0.9 + k as f32 / 3.0).fract();
        let puff = vec2(27.0 - 26.0 * t, 68.0 + 15.0 * t);
        let radius = 3.0 + 6.0 * t;
        pen.flat(
            &pen.oval(puff, Vec2::splat(radius)),
            fade(WHITE, 0.85 * (1.0 - t)),
        );
    }
    pen.small(&limb(vec2(28.0, 40.0), vec2(28.0, 62.0), 3.0, 3.6), TYRE);
    // The cab, with a pig at the wheel.
    let cab = [
        vec2(-36.0, 26.0),
        vec2(3.0, 26.0),
        vec2(-2.0, 68.0),
        vec2(-32.0, 68.0),
    ];
    pen.flat(&cab, GLASS);
    pen.ink.hard = true;
    pen.gleam(
        &[
            vec2(-30.0, 66.0),
            vec2(-22.0, 66.0),
            vec2(-29.0, 40.0),
            vec2(-34.0, 40.0),
        ],
        0.7,
    );
    pen.small(&pen.oval(vec2(-15.0, 49.0), vec2(11.0, 10.5)), PINK);
    pen.flat(
        &[vec2(-20.0, 57.0), vec2(-19.0, 65.0), vec2(-12.0, 58.0)],
        CORAL,
    );
    pen.flat(&pen.oval(vec2(-6.5, 47.0), vec2(4.2, 4.0)), CORAL);
    pen.flat(&pen.oval(vec2(-11.0, 52.0), vec2(1.7, 2.2)), SOOT);
    pen.ink.hard = false;
    for (foot, top) in [(-36.0, -32.0), (3.0, -2.0)] {
        pen.ribbon(&[vec2(foot, 26.0), vec2(top, 68.0)], |_| 3.8, RUBY);
    }
    let roof = [
        vec2(-40.0, 66.0),
        vec2(5.0, 66.0),
        vec2(3.0, 74.0),
        vec2(-37.0, 74.0),
    ];
    pen.small(&roof, RUBY);
    let hood = [
        vec2(-38.0, 16.0),
        vec2(56.0, 16.0),
        vec2(60.0, 24.0),
        vec2(58.0, 40.0),
        vec2(52.0, 45.0),
        vec2(-4.0, 45.0),
        vec2(-38.0, 34.0),
    ];
    pen.solid(&hood, RUBY);
    for k in 0..3 {
        let x = 34.0 + 6.0 * k as f32;
        pen.ribbon(
            &[vec2(x, 25.0), vec2(x, 37.0)],
            |_| 2.4,
            mix(RUBY, SOOT, 0.6),
        );
    }
    pen.flat(&pen.oval(vec2(58.0, 35.0), vec2(3.6, 5.0)), GOLD);
    wheel(pen, vec2(-28.0, 24.0), 24.0, gone);
    wheel(pen, vec2(41.0, 14.0), 14.0, gone);
}

/// Three geese in a line, 138 long.
pub fn geese(pen: &mut Pen, gone: f32) {
    let place = pen.place;
    for (k, x) in [-46.0, 0.0, 46.0].into_iter().enumerate() {
        pen.place.at = place.apply(vec2(x - 5.0, 0.0));
        if !(-36.0..WIDTH + 36.0).contains(&pen.place.at.x) {
            continue;
        }
        goose(pen, gone / 15.0 + k as f32 * 0.9, [TEAL, VIOLET, CORAL][k]);
    }
    pen.place = place;
}

fn goose(pen: &mut Pen, walk: f32, ribbon: macroquad::prelude::Color) {
    let rock = 1.5 * (walk * 2.0).sin();
    pen.ink.hard = true;
    for (x, phase) in [(-4.0, 0.0), (4.0, TAU / 2.0)] {
        let swing = (walk + phase).sin();
        let foot = vec2(x + 6.0 * swing, 1.5 + 3.0 * (walk + phase).cos().max(0.0));
        pen.ribbon(&[vec2(x, 14.0), foot], |_| 3.2, ORANGE);
        pen.flat(
            &[
                foot + vec2(-3.0, -1.5),
                foot + vec2(8.0, -1.5),
                foot + vec2(1.0, 3.0),
            ],
            ORANGE,
        );
    }
    pen.ink.hard = false;
    let up = |x: f32, y: f32| vec2(x, y + rock);
    pen.small(&[up(-27.0, 35.0), up(-8.0, 33.0), up(-14.0, 17.0)], WHITE);
    pen.small(&limb(up(10.0, 26.0), up(15.0, 52.0), 8.0, 5.4), WHITE);
    pen.small(&pen.oval(up(-1.0, 23.0), vec2(19.0, 13.0)), WHITE);
    let wing = [
        up(-19.0, 29.0),
        up(-4.0, 31.0),
        up(8.0, 26.0),
        up(2.0, 17.0),
        up(-10.0, 18.0),
    ];
    pen.ink.hard = true;
    pen.flat(&wing, hex(0xc4d0f8));
    pen.ink.hard = false;
    pen.ink.hard = true;
    pen.ribbon(&[up(7.6, 37.0), up(19.6, 39.0)], |_| 4.6, ribbon);
    pen.ink.hard = false;
    pen.small(&pen.oval(up(17.0, 55.0), vec2(8.6, 7.4)), WHITE);
    pen.small(&[up(23.5, 58.5), up(35.0, 53.0), up(23.0, 50.0)], ORANGE);
    pen.ink.hard = true;
    pen.flat(&pen.oval(up(19.0, 57.0), vec2(1.8, 2.3)), SOOT);
    pen.ink.hard = false;
}

/// A rabbit with a barrow of vegetables, 84 long.
pub fn barrow(pen: &mut Pen, gone: f32) {
    let walk = gone / 11.0;
    pen.ink.hard = true;
    for phase in [TAU / 2.0, 0.0] {
        let swing = (walk + phase).sin();
        let foot = vec2(
            -31.0 + 8.0 * swing,
            3.0 + 3.0 * (walk + phase).cos().max(0.0),
        );
        pen.small(&limb(vec2(-31.0, 16.0), foot, 5.0, 4.2), VIOLET);
    }
    pen.ink.hard = false;
    let bob = 1.2 * (walk * 2.0).sin();
    let up = |x: f32, y: f32| vec2(x, y + bob);
    let grey = hex(0xd8c8f0);
    pen.small(&limb(up(-35.0, 50.0), up(-41.0, 70.0), 4.4, 4.0), grey);
    pen.small(&pen.oval(up(-31.0, 25.0), vec2(9.5, 13.0)), VIOLET);
    pen.small(&limb(up(-29.0, 50.0), up(-31.0, 72.0), 4.6, 4.2), grey);
    pen.small(&pen.oval(up(-29.0, 45.0), vec2(11.0, 10.0)), grey);
    pen.ink.hard = true;
    pen.flat(&pen.oval(up(-24.0, 47.0), vec2(1.9, 2.6)), SOOT);
    pen.flat(&pen.oval(up(-18.5, 43.5), vec2(2.2, 1.8)), CORAL);
    pen.ink.hard = false;

    pen.small(&pen.oval(vec2(-3.0, 42.0), vec2(13.0, 11.0)), LIME);
    pen.small(&pen.oval(vec2(22.0, 43.0), vec2(14.5, 12.0)), ORANGE);
    pen.ink.hard = true;
    pen.flat(
        &[vec2(20.0, 54.0), vec2(25.0, 54.0), vec2(24.0, 60.0)],
        LEAF,
    );
    pen.ink.hard = false;
    let tub = [
        vec2(-17.0, 40.0),
        vec2(39.0, 40.0),
        vec2(30.0, 17.0),
        vec2(-8.0, 14.0),
    ];
    pen.solid(&tub, TEAL);
    pen.ribbon(&[vec2(-8.0, 24.0), up(-26.0, 29.0)], |_| 4.0, GOLD);
    pen.ribbon(&[vec2(-6.0, 16.0), vec2(-10.0, 3.0)], |_| 3.6, GOLD);
    wheel(pen, vec2(29.0, 11.0), 11.0, gone);
}

/// The farm dog, trotting. About 80 long with its nose.
pub fn dog(pen: &mut Pen, gone: f32, time: f32) {
    let walk = gone / 13.0;
    let wag = 8.0 * (time * 13.0).sin();
    let tail = curve(
        vec2(-24.0, 32.0),
        vec2(-36.0, 36.0),
        vec2(-38.0 + wag, 54.0),
        6,
    );
    pen.cord(&tail, |t| 7.0 - 2.0 * t, FUR);
    for (x, phase) in [(-17.0, 0.0), (13.0, 2.2), (-21.0, 3.1), (9.0, 5.3)] {
        let swing = (walk + phase).sin();
        let foot = vec2(x + 10.0 * swing, 4.0 + 5.0 * (walk + phase).cos().max(0.0));
        pen.small(&limb(vec2(x, 22.0), foot, 6.0, 4.6), WHITE);
    }
    pen.solid(&pen.oval(vec2(-4.0, 29.0), vec2(25.0, 14.0)), FUR);
    pen.flat(&pen.oval(vec2(11.0, 25.0), vec2(9.0, 9.5)), WHITE);
    let nod = 1.5 * (walk * 2.0).sin();
    let up = |x: f32, y: f32| vec2(x, y + nod);
    pen.ribbon(&[up(6.0, 40.0), up(22.0, 31.0)], |_| 5.0, RUBY);
    pen.flat(
        &[
            up(29.0, 38.0),
            up(36.0, 38.0),
            up(35.0, 27.0),
            up(30.0, 27.0),
        ],
        CORAL,
    );
    pen.solid(&pen.oval(up(20.0, 49.0), vec2(15.5, 14.0)), FUR);
    pen.small(&pen.oval(up(31.0, 44.0), vec2(11.0, 7.6)), PAPER);
    pen.flat(&pen.oval(up(40.0, 47.0), vec2(4.2, 3.6)), SOOT);
    pen.flat(&pen.oval(up(25.0, 53.0), vec2(2.4, 3.4)), SOOT);
    pen.small(
        &limb(up(11.0, 57.0), up(6.0, 40.0), 5.0, 7.0),
        mix(FUR, SOOT, 0.35),
    );
}
