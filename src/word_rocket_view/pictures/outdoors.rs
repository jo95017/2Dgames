//! The sky, the garden, and things that go.

use std::f32::consts::TAU;

use crate::shared::ink::hex;
use crate::word_rocket_view::palette::*;
use crate::word_rocket_view::pen::Pen;

/// A five-pointed star.
pub fn five_points(x: f32, y: f32, across: f32) -> Vec<(f32, f32)> {
    (0..10)
        .map(|i| {
            let (sin, cos) = (i as f32 / 10.0 * TAU).sin_cos();
            let reach = if i % 2 == 0 { across } else { across * 0.5 };
            (x + sin * reach, y - cos * reach)
        })
        .collect()
}

pub fn boat(pen: &mut Pen) {
    let roll = 2.5 * (pen.time * 1.8).sin();
    let afloat = |points: &[(f32, f32)]| -> Vec<(f32, f32)> {
        points.iter().map(|&(x, y)| (x, y + roll)).collect()
    };
    pen.block(-6.0, -90.0 + roll, 8.0, 118.0, BROWN);
    pen.patch(&afloat(&[(8.0, -82.0), (76.0, 14.0), (8.0, 14.0)]), WHITE);
    pen.patch(
        &afloat(&[(-12.0, -66.0), (-12.0, 14.0), (-62.0, 14.0)]),
        ORANGE,
    );
    pen.patch(
        &afloat(&[(2.0, -104.0), (34.0, -95.0), (2.0, -84.0)]),
        YELLOW,
    );
    pen.patch(
        &afloat(&[(-88.0, 24.0), (90.0, 24.0), (62.0, 72.0), (-58.0, 72.0)]),
        RED,
    );
    pen.patch(
        &afloat(&[(-84.0, 32.0), (85.0, 32.0), (79.0, 42.0), (-78.0, 42.0)]),
        CREAM,
    );
    pen.water(62.0, 102.0, BLUE, SKY);
}

fn wheel(pen: &mut Pen, x: f32, y: f32, size: f32) {
    pen.oval(x, y, size, size, hex(0x33365c));
    pen.oval(x, y, size * 0.5, size * 0.5, GREY);
    pen.oval(x, y, size * 0.2, size * 0.2, SLATE);
}

pub fn bus(pen: &mut Pen) {
    pen.blob(
        &[
            (-88.0, -70.0),
            (0.0, -74.0),
            (84.0, -70.0),
            (96.0, -40.0),
            (97.0, 20.0),
            (92.0, 52.0),
            (0.0, 54.0),
            (-92.0, 52.0),
            (-97.0, 0.0),
            (-96.0, -50.0),
        ],
        RED,
    );
    for x in [-80.0, -40.0, 0.0] {
        pen.block(x, -52.0, 32.0, 34.0, SKY);
        pen.patch(
            &[
                (x + 4.0, -22.0),
                (x + 18.0, -48.0),
                (x + 26.0, -48.0),
                (x + 12.0, -22.0),
            ],
            WHITE,
        );
    }
    pen.block(44.0, -52.0, 40.0, 90.0, hex(0xa9dcf6));
    pen.line(&[(64.0, -50.0), (64.0, 36.0)], 4.0, RED_SHADE);
    pen.block(-92.0, -4.0, 130.0, 12.0, CREAM);
    pen.oval(92.0, 40.0, 6.0, 7.0, YELLOW);
    wheel(pen, -54.0, 56.0, 22.0);
    wheel(pen, 50.0, 56.0, 22.0);
}

pub fn car(pen: &mut Pen) {
    let glass = hex(0xc3eafb);
    pen.blob(
        &[
            (-56.0, -8.0),
            (-40.0, -46.0),
            (-8.0, -54.0),
            (28.0, -48.0),
            (56.0, -8.0),
            (0.0, 0.0),
        ],
        BLUE_SHADE,
    );
    pen.patch(
        &[(-46.0, -8.0), (-34.0, -38.0), (-6.0, -43.0), (-6.0, -8.0)],
        glass,
    );
    pen.patch(
        &[(4.0, -43.0), (24.0, -38.0), (44.0, -8.0), (4.0, -8.0)],
        glass,
    );
    pen.blob(
        &[
            (-94.0, 4.0),
            (-60.0, -10.0),
            (0.0, -11.0),
            (60.0, -9.0),
            (94.0, 8.0),
            (98.0, 34.0),
            (60.0, 42.0),
            (0.0, 42.0),
            (-60.0, 42.0),
            (-98.0, 34.0),
        ],
        BLUE,
    );
    pen.oval(88.0, 14.0, 8.0, 9.0, YELLOW);
    pen.oval(-90.0, 14.0, 6.0, 8.0, RED);
    pen.line(&[(-1.0, -6.0), (-1.0, 34.0)], 4.0, BLUE_SHADE);
    pen.line(&[(8.0, 8.0), (22.0, 8.0)], 5.0, CREAM);
    wheel(pen, -52.0, 42.0, 24.0);
    wheel(pen, 54.0, 42.0, 24.0);
}

pub fn flag(pen: &mut Pen) {
    pen.oval(-62.0, 90.0, 26.0, 8.0, SLATE);
    pen.block(-67.0, -84.0, 10.0, 172.0, TAN);
    pen.oval(-62.0, -90.0, 10.0, 10.0, YELLOW);
    // The cloth waves more the further it is from the pole.
    let time = pen.time;
    let wave = |x: f32| (x * 0.045 - time * 4.0).sin() * (x + 56.0) * 0.07;
    let cloth = |top: f32, foot: f32| {
        let along = (0..=8).map(|i| -56.0 + 18.5 * i as f32);
        let mut edge: Vec<(f32, f32)> = along.clone().map(|x| (x, top + wave(x))).collect();
        edge.extend(along.rev().map(|x| (x, foot + wave(x))));
        edge
    };
    pen.patch(&cloth(-76.0, 14.0), PURPLE);
    pen.patch(&five_points(18.0, -30.0 + wave(18.0), 32.0), YELLOW);
}

pub fn kite(pen: &mut Pen) {
    let sway = 8.0 * (pen.time * 2.0).sin();
    let tail = [
        (-18.0, 44.0),
        (-40.0 + sway, 62.0),
        (-22.0 - sway, 80.0),
        (-52.0 + sway, 98.0),
    ];
    pen.bend(&tail, 4.0, OUTLINE);
    for (&(x, y), colour) in tail[1..].iter().zip([YELLOW, TEAL, YELLOW]) {
        for side in [-15.0, 15.0] {
            pen.patch(&[(x + side, y - 9.0), (x, y), (x + side, y + 9.0)], colour);
        }
    }
    let (top, right, foot, left) = ((34.0, -98.0), (78.0, -36.0), (-18.0, 44.0), (-46.0, -62.0));
    let middle = (20.5, -51.0);
    pen.patch(&[top, right, middle], ORANGE);
    pen.patch(&[right, foot, middle], RED);
    pen.patch(&[foot, left, middle], PURPLE);
    pen.patch(&[left, top, middle], TEAL);
    pen.line(&[top, middle, foot], 4.0, OUTLINE);
    pen.line(&[left, middle, right], 4.0, OUTLINE);
}

pub fn leaf(pen: &mut Pen) {
    pen.bend(
        &[(-88.0, 88.0), (-70.0, 66.0), (-46.0, 46.0)],
        10.0,
        GREEN_SHADE,
    );
    pen.blob(
        &[
            (-52.0, 52.0),
            (-62.0, 0.0),
            (-28.0, -52.0),
            (30.0, -78.0),
            (88.0, -86.0),
            (80.0, -26.0),
            (52.0, 30.0),
            (2.0, 62.0),
        ],
        GREEN,
    );
    pen.bend(
        &[(-50.0, 50.0), (6.0, -8.0), (70.0, -70.0)],
        6.0,
        GREEN_SHADE,
    );
    for (x, y) in [(-22.0, 22.0), (8.0, -10.0), (36.0, -38.0)] {
        pen.line(&[(x, y), (x - 6.0, y - 34.0)], 5.0, GREEN_SHADE);
        pen.line(&[(x, y), (x + 34.0, y + 6.0)], 5.0, GREEN_SHADE);
    }
}

pub fn moon(pen: &mut Pen) {
    // The outer edge one way round, then the inner edge back.
    let arc = |x: f32, size: f32, from: f32, sweep: f32| {
        move |i: i32| {
            let (sin, cos) = (from + i as f32 / 18.0 * sweep).sin_cos();
            (x + cos * size, sin * size)
        }
    };
    let crescent: Vec<(f32, f32)> = (0..=18)
        .map(arc(12.0, 88.0, 0.75, 4.78))
        .chain((1..18).rev().map(arc(46.0, 67.0, 1.02, 4.24)))
        .collect();
    pen.patch(&crescent, YELLOW);
    pen.oval(-50.0, -34.0, 10.0, 12.0, GOLD);
    pen.oval(-26.0, 62.0, 8.0, 7.0, GOLD);
    pen.eye(-46.0, 0.0, 7.0);
    pen.smile(-46.0, 18.0, 22.0);
    pen.patch(&five_points(44.0, -26.0, 19.0), CREAM);
    pen.patch(&five_points(64.0, 28.0, 13.0), CREAM);
}

pub fn nest(pen: &mut Pen) {
    for (x, turn) in [(-36.0, -0.25), (36.0, 0.25), (0.0, 0.0)] {
        let shell = if x == 0.0 { 0xb8ecf2 } else { 0x86c8d4 };
        pen.egg(x, -16.0, 24.0, 33.0, turn, hex(shell));
        pen.oval(x - 7.0, -28.0, 4.0, 4.0, TEAL_SHADE);
        pen.oval(x + 8.0, -20.0, 3.0, 3.0, TEAL_SHADE);
    }
    pen.blob(
        &[
            (-90.0, 2.0),
            (-40.0, 12.0),
            (0.0, 14.0),
            (40.0, 12.0),
            (90.0, 2.0),
            (72.0, 50.0),
            (30.0, 72.0),
            (-30.0, 72.0),
            (-72.0, 50.0),
        ],
        BROWN,
    );
    for (i, colour) in [BROWN_SHADE, TAN, BROWN_SHADE, TAN].into_iter().enumerate() {
        let y = 18.0 + 13.0 * i as f32;
        let half = 78.0 - 14.0 * i as f32;
        pen.bend(
            &[
                (-half, y - 5.0),
                (-half * 0.3, y + 9.0),
                (half * 0.4, y + 1.0),
                (half, y - 4.0),
            ],
            5.0,
            colour,
        );
    }
    for twig in [
        [(-84.0, 8.0), (-102.0, -12.0)],
        [(80.0, 10.0), (102.0, -4.0)],
        [(-66.0, 48.0), (-90.0, 58.0)],
        [(66.0, 50.0), (88.0, 64.0)],
    ] {
        pen.line(&twig, 6.0, BROWN);
    }
}

pub fn rain(pen: &mut Pen) {
    for (i, x) in [-58.0, -26.0, 6.0, 38.0, 66.0].into_iter().enumerate() {
        let fall = (pen.time * 0.9 + i as f32 * 0.37).fract();
        let y = 26.0 + 58.0 * fall;
        let drop = [
            (x + 5.0, y - 18.0),
            (x + 9.0, y),
            (x, y + 10.0),
            (x - 9.0, y),
        ];
        pen.blob(&drop, BLUE);
    }
    cloud(pen, 0.0, hex(0x93a4cc));
    pen.oval(-26.0, -60.0, 20.0, 15.0, hex(0xb9c6e4));
    pen.eye(-20.0, -22.0, 7.0);
    pen.eye(22.0, -22.0, 7.0);
    pen.smile(1.0, -12.0, 20.0);
}

/// A cloud about 200 across, `down` from the middle.
pub fn cloud(pen: &mut Pen, down: f32, colour: macroquad::prelude::Color) {
    for (x, y, size) in [
        (-56.0, -22.0, 34.0),
        (-18.0, -50.0, 42.0),
        (34.0, -42.0, 38.0),
        (64.0, -18.0, 30.0),
    ] {
        pen.oval(x, y + down, size, size, colour);
    }
    pen.block(-58.0, -30.0 + down, 124.0, 41.0, colour);
}

pub fn star(pen: &mut Pen) {
    pen.patch(&five_points(0.0, 4.0, 104.0), YELLOW);
    pen.patch(&five_points(0.0, 4.0, 76.0), hex(0xffe178));
    pen.eye(-17.0, -4.0, 8.0);
    pen.eye(17.0, -4.0, 8.0);
    pen.smile(0.0, 12.0, 28.0);
}

pub fn sun(pen: &mut Pen) {
    let spin = pen.time * 0.25;
    for i in 0..10 {
        let turn = spin + i as f32 / 10.0 * TAU;
        let way = |angle: f32, reach: f32| (angle.cos() * reach, angle.sin() * reach);
        pen.patch(
            &[
                way(turn - 0.24, 64.0),
                way(turn, 102.0),
                way(turn + 0.24, 64.0),
            ],
            ORANGE,
        );
    }
    pen.oval(0.0, 0.0, 62.0, 62.0, YELLOW);
    pen.oval(-34.0, 12.0, 10.0, 7.0, ORANGE);
    pen.oval(34.0, 12.0, 10.0, 7.0, ORANGE);
    pen.eye(-20.0, -8.0, 9.0);
    pen.eye(20.0, -8.0, 9.0);
    pen.smile(0.0, 12.0, 34.0);
}

pub fn tent(pen: &mut Pen) {
    pen.oval(0.0, 76.0, 100.0, 13.0, GREEN);
    pen.line(&[(-8.0, -78.0), (6.0, -60.0)], 6.0, BROWN);
    pen.line(&[(10.0, -78.0), (-4.0, -60.0)], 6.0, BROWN);
    pen.patch(&[(0.0, -66.0), (88.0, 74.0), (-88.0, 74.0)], ORANGE);
    pen.patch(&[(0.0, -66.0), (-42.0, 74.0), (-66.0, 74.0)], YELLOW);
    pen.patch(&[(0.0, -66.0), (66.0, 74.0), (42.0, 74.0)], YELLOW);
    pen.patch(&[(0.0, -30.0), (28.0, 74.0), (-28.0, 74.0)], hex(0x3a2f5c));
    pen.blob(
        &[
            (0.0, -30.0),
            (24.0, 20.0),
            (40.0, 72.0),
            (26.0, 74.0),
            (12.0, 24.0),
        ],
        CREAM,
    );
}

pub fn tree(pen: &mut Pen) {
    pen.patch(
        &[(-14.0, 6.0), (14.0, 6.0), (22.0, 92.0), (-22.0, 92.0)],
        BROWN,
    );
    pen.line(&[(5.0, 52.0), (7.0, 78.0)], 4.0, BROWN_SHADE);
    for (x, y, size) in [
        (-46.0, 0.0, 36.0),
        (46.0, 0.0, 36.0),
        (-34.0, -42.0, 38.0),
        (36.0, -42.0, 38.0),
        (0.0, -62.0, 38.0),
        (0.0, -14.0, 44.0),
    ] {
        pen.oval(x, y, size, size, GREEN);
    }
    pen.bend(
        &[(-58.0, -2.0), (-44.0, 14.0), (-26.0, 8.0)],
        6.0,
        GREEN_SHADE,
    );
    pen.bend(
        &[(14.0, -62.0), (26.0, -46.0), (46.0, -52.0)],
        6.0,
        GREEN_SHADE,
    );
    for (x, y) in [
        (-34.0, -46.0),
        (4.0, -28.0),
        (46.0, -10.0),
        (-10.0, 8.0),
        (2.0, -76.0),
    ] {
        pen.oval(x, y, 9.0, 9.0, RED);
    }
}

pub fn web(pen: &mut Pen) {
    let silk = hex(0xdfe8ff);
    let way = |i: usize, reach: f32| {
        let (sin, cos) = (i as f32 / 8.0 * TAU + 0.2).sin_cos();
        (cos * reach, sin * reach)
    };
    for i in 0..8 {
        pen.line(&[(0.0, 0.0), way(i, 98.0)], 4.0, silk);
    }
    for reach in [28.0, 54.0, 82.0] {
        for i in 0..8 {
            let (from, to) = (way(i, reach), way(i + 1, reach));
            // Each thread sags towards the middle.
            let sag = ((from.0 + to.0) * 0.42, (from.1 + to.1) * 0.42);
            pen.bend(&[from, sag, to], 4.0, silk);
        }
    }
    let y = 3.0 * (pen.time * 2.0).sin();
    for side in [-1.0, 1.0] {
        for (reach, knee, foot) in [
            (42.0, -34.0, -50.0),
            (56.0, -20.0, -6.0),
            (56.0, 6.0, 30.0),
            (40.0, 26.0, 56.0),
        ] {
            pen.bend(
                &[
                    (side * 12.0, y),
                    (side * reach * 0.7, y + knee),
                    (side * reach, y + foot),
                ],
                5.0,
                PURPLE,
            );
        }
    }
    pen.oval(0.0, y, 28.0, 26.0, PURPLE);
    pen.eye(-10.0, y - 4.0, 7.0);
    pen.eye(10.0, y - 4.0, 7.0);
    pen.smile(0.0, y + 8.0, 16.0);
}
