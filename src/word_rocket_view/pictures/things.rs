//! Things around the house.

use std::f32::consts::TAU;

use crate::shared::ink::hex;
use crate::word_rocket_view::palette::*;
use crate::word_rocket_view::pen::Pen;

/// Light on anything yellow.
const GLEAM: macroquad::prelude::Color = hex(0xfff0b0);

pub fn ball(pen: &mut Pen) {
    // A beach ball: panels that meet near the top.
    let pole = (-22.0, -34.0);
    pen.oval(0.0, 0.0, 86.0, 86.0, CREAM);
    for (i, colour) in [RED, YELLOW, BLUE].into_iter().enumerate() {
        let rim = |t: f32| {
            let (sin, cos) = (i as f32 / 3.0 * TAU + 0.35 + t).sin_cos();
            (cos * 86.0, sin * 86.0)
        };
        // Each seam bows a little on its way from the pole to the edge.
        let seam = |angle: f32| {
            let (x, y) = rim(angle);
            move |k: i32| {
                let t = k as f32 / 6.0;
                let bow = 0.36 * t * (1.0 - t);
                (
                    pole.0 + (x - pole.0) * t - y * bow,
                    pole.1 + (y - pole.1) * t + x * bow,
                )
            }
        };
        let points: Vec<(f32, f32)> = (0..=6)
            .map(seam(0.0))
            .chain((1..6).map(|k| rim(k as f32 / 36.0 * TAU)))
            .chain((1..=6).rev().map(seam(TAU / 6.0)))
            .collect();
        pen.patch(&points, colour);
    }
    pen.oval(pole.0, pole.1, 13.0, 13.0, WHITE);
}

pub fn bed(pen: &mut Pen) {
    pen.blob(
        &[
            (-94.0, 70.0),
            (-96.0, 0.0),
            (-88.0, -58.0),
            (-74.0, -58.0),
            (-70.0, 0.0),
            (-72.0, 70.0),
        ],
        BROWN,
    );
    pen.block(78.0, -8.0, 16.0, 78.0, BROWN);
    pen.oval(86.0, -14.0, 11.0, 11.0, BROWN);
    pen.block(-72.0, 34.0, 152.0, 18.0, BROWN_SHADE);
    pen.block(-72.0, 6.0, 152.0, 30.0, CREAM);
    pen.blob(
        &[
            (-70.0, -2.0),
            (-62.0, -26.0),
            (-30.0, -28.0),
            (-20.0, -4.0),
            (-30.0, 10.0),
            (-62.0, 10.0),
        ],
        WHITE,
    );
    pen.blob(
        &[
            (-26.0, 38.0),
            (-24.0, -6.0),
            (10.0, -20.0),
            (60.0, -14.0),
            (78.0, -2.0),
            (78.0, 38.0),
        ],
        BLUE,
    );
    pen.blob(
        &[
            (-28.0, 14.0),
            (-26.0, -10.0),
            (-6.0, -18.0),
            (-6.0, 36.0),
            (-26.0, 38.0),
        ],
        SKY,
    );
    for (x, y) in [
        (16.0, 2.0),
        (44.0, 12.0),
        (18.0, 26.0),
        (62.0, -2.0),
        (66.0, 26.0),
    ] {
        pen.oval(x, y, 6.0, 6.0, YELLOW);
    }
}

pub fn bell(pen: &mut Pen) {
    let ring = 7.0 * (pen.time * 5.0).sin();
    pen.oval(0.0, -84.0, 14.0, 14.0, GOLD);
    pen.oval(ring, 74.0, 17.0, 17.0, GOLD);
    pen.blob(
        &[
            (0.0, -76.0),
            (34.0, -62.0),
            (48.0, -14.0),
            (56.0, 26.0),
            (80.0, 56.0),
            (0.0, 64.0),
            (-80.0, 56.0),
            (-56.0, 26.0),
            (-48.0, -14.0),
            (-34.0, -62.0),
        ],
        YELLOW,
    );
    pen.bend(&[(-54.0, 30.0), (0.0, 38.0), (54.0, 30.0)], 7.0, GOLD);
    pen.bend(&[(-28.0, -46.0), (-34.0, -18.0), (-38.0, 10.0)], 9.0, GLEAM);
}

pub fn book(pen: &mut Pen) {
    // Open, with a picture on one page and lines of writing on the other.
    pen.patch(
        &[
            (-98.0, -46.0),
            (0.0, -34.0),
            (98.0, -46.0),
            (98.0, 62.0),
            (0.0, 74.0),
            (-98.0, 62.0),
        ],
        RED,
    );
    for side in [-1.0, 1.0] {
        pen.patch(
            &[
                (0.0, -40.0),
                (side * 24.0, -56.0),
                (side * 58.0, -60.0),
                (side * 90.0, -54.0),
                (side * 90.0, 50.0),
                (side * 58.0, 45.0),
                (side * 24.0, 49.0),
                (0.0, 64.0),
            ],
            CREAM,
        );
    }
    pen.line(&[(0.0, -38.0), (0.0, 62.0)], 4.0, CREAM_SHADE);
    for y in [-32.0, -12.0, 8.0, 28.0] {
        pen.line(&[(20.0, y), (46.0, y - 5.0), (76.0, y - 2.0)], 5.0, GREY);
    }
    pen.oval(-48.0, -8.0, 24.0, 24.0, SKY);
    pen.oval(-42.0, -14.0, 9.0, 9.0, YELLOW);
    pen.line(&[(-72.0, 28.0), (-50.0, 25.0), (-22.0, 30.0)], 5.0, GREY);
}

pub fn cardboard_box(pen: &mut Pen) {
    pen.patch(
        &[(-66.0, -22.0), (6.0, -44.0), (72.0, -24.0), (4.0, 2.0)],
        BROWN_SHADE,
    );
    pen.patch(
        &[(-66.0, -22.0), (6.0, -44.0), (-18.0, -74.0), (-92.0, -50.0)],
        TAN,
    );
    pen.patch(
        &[(6.0, -44.0), (72.0, -24.0), (98.0, -54.0), (32.0, -74.0)],
        hex(0xcf9a62),
    );
    pen.patch(
        &[(-66.0, -22.0), (4.0, 2.0), (4.0, 84.0), (-66.0, 54.0)],
        TAN,
    );
    pen.patch(
        &[(4.0, 2.0), (72.0, -24.0), (72.0, 50.0), (4.0, 84.0)],
        BROWN,
    );
    pen.patch(
        &[(-66.0, -22.0), (4.0, 2.0), (-20.0, 30.0), (-94.0, 4.0)],
        hex(0xf0c894),
    );
    pen.patch(
        &[(4.0, 2.0), (72.0, -24.0), (98.0, 0.0), (28.0, 30.0)],
        hex(0xc98f58),
    );
    pen.patch(
        &[(30.0, 46.0), (48.0, 39.0), (48.0, 58.0), (30.0, 65.0)],
        CREAM,
    );
}

pub fn door(pen: &mut Pen) {
    pen.block(-62.0, -94.0, 124.0, 184.0, CREAM_SHADE);
    pen.block(-74.0, 82.0, 148.0, 14.0, GREY);
    pen.block(-48.0, -80.0, 96.0, 162.0, GREEN);
    for y in [-6.0, 42.0] {
        pen.block(-36.0, y, 30.0, 34.0, GREEN_SHADE);
        pen.block(6.0, y, 30.0, 34.0, GREEN_SHADE);
    }
    pen.block(-34.0, -68.0, 68.0, 44.0, SKY);
    pen.line(&[(0.0, -65.0), (0.0, -27.0)], 5.0, GREEN);
    pen.block(-14.0, -17.0, 28.0, 7.0, YELLOW);
    pen.oval(39.0, 0.0, 7.0, 7.0, YELLOW);
}

pub fn drum(pen: &mut Pen) {
    let tap = 9.0 * (pen.time * 7.0).sin().max(0.0);
    pen.patch(
        &[
            (-72.0, -18.0),
            (72.0, -18.0),
            (72.0, 54.0),
            (40.0, 68.0),
            (0.0, 72.0),
            (-40.0, 68.0),
            (-72.0, 54.0),
        ],
        RED,
    );
    for i in 0..4 {
        let x = -66.0 + 33.0 * i as f32;
        pen.line(&[(x, 0.0), (x + 16.5, 48.0), (x + 33.0, 0.0)], 5.0, YELLOW);
    }
    pen.bend(&[(-68.0, 52.0), (0.0, 70.0), (68.0, 52.0)], 12.0, GOLD);
    pen.bend(&[(-68.0, -8.0), (0.0, 10.0), (68.0, -8.0)], 12.0, GOLD);
    pen.oval(0.0, -20.0, 74.0, 22.0, CREAM);
    for (side, end) in [(-1.0, -26.0 - tap), (1.0, -35.0 + tap)] {
        pen.line(&[(side * 84.0, -84.0), (side * 22.0, end)], 8.0, TAN);
        pen.oval(side * 22.0, end, 10.0, 10.0, BROWN);
    }
}

pub fn eye(pen: &mut Pen) {
    for (x, y, tip) in [
        (-62.0, -38.0, -80.0),
        (-32.0, -54.0, -42.0),
        (0.0, -60.0, 0.0),
        (32.0, -54.0, 42.0),
        (62.0, -38.0, 80.0),
    ] {
        pen.line(&[(x, y), (tip, y - 26.0)], 5.0, OUTLINE);
    }
    pen.blob(
        &[
            (-100.0, 4.0),
            (-56.0, -38.0),
            (0.0, -54.0),
            (56.0, -38.0),
            (100.0, 4.0),
            (56.0, 42.0),
            (0.0, 54.0),
            (-56.0, 42.0),
        ],
        WHITE,
    );
    let look = 13.0 * (pen.time * 1.1).sin();
    pen.oval(look, 0.0, 43.0, 43.0, BLUE);
    pen.oval(look, 0.0, 34.0, 34.0, SKY);
    pen.oval(look, 0.0, 20.0, 20.0, OUTLINE);
    pen.oval(look - 13.0, -14.0, 9.0, 9.0, WHITE);
}

pub fn hand(pen: &mut Pen) {
    let skin = hex(0xd99a6c);
    let crease = hex(0xb87647);
    pen.line(&[(-34.0, 6.0), (-52.0, -50.0)], 20.0, skin);
    pen.line(&[(-12.0, 0.0), (-18.0, -78.0)], 21.0, skin);
    pen.line(&[(13.0, 0.0), (18.0, -74.0)], 21.0, skin);
    pen.line(&[(34.0, 10.0), (52.0, -44.0)], 19.0, skin);
    pen.bend(&[(-30.0, 48.0), (-62.0, 24.0), (-86.0, -2.0)], 23.0, skin);
    pen.blob(
        &[
            (-46.0, 0.0),
            (0.0, -14.0),
            (46.0, 2.0),
            (46.0, 44.0),
            (28.0, 72.0),
            (-26.0, 72.0),
            (-46.0, 48.0),
        ],
        skin,
    );
    pen.block(-34.0, 66.0, 66.0, 28.0, RED);
    pen.bend(&[(-26.0, 22.0), (4.0, 14.0), (36.0, 24.0)], 4.0, crease);
    pen.bend(&[(-18.0, 54.0), (-14.0, 34.0), (6.0, 28.0)], 4.0, crease);
}

pub fn hat(pen: &mut Pen) {
    // A top hat, with a band.
    pen.oval(0.0, 48.0, 98.0, 24.0, PURPLE);
    pen.blob(
        &[
            (-56.0, -72.0),
            (0.0, -66.0),
            (56.0, -72.0),
            (46.0, 0.0),
            (52.0, 46.0),
            (0.0, 56.0),
            (-52.0, 46.0),
            (-46.0, 0.0),
        ],
        PURPLE,
    );
    pen.oval(0.0, -72.0, 56.0, 13.0, hex(0xab86ec));
    pen.patch(
        &[
            (-46.0, 10.0),
            (0.0, 20.0),
            (46.0, 10.0),
            (49.0, 38.0),
            (0.0, 48.0),
            (-49.0, 38.0),
        ],
        YELLOW,
    );
}

pub fn key(pen: &mut Pen) {
    pen.line(&[(-20.0, 0.0), (88.0, 0.0)], 17.0, YELLOW);
    pen.block(48.0, 2.0, 15.0, 40.0, YELLOW);
    pen.block(76.0, 2.0, 15.0, 32.0, YELLOW);
    pen.oval(-52.0, 0.0, 46.0, 46.0, YELLOW);
    pen.oval(-52.0, 0.0, 34.0, 34.0, GOLD);
    pen.oval(-52.0, 0.0, 21.0, 21.0, OUTLINE);
    pen.line(&[(0.0, -3.0), (82.0, -3.0)], 4.0, GLEAM);
}

pub fn lamp(pen: &mut Pen) {
    pen.oval(0.0, 84.0, 46.0, 11.0, BLUE_SHADE);
    pen.blob(
        &[
            (-10.0, -4.0),
            (10.0, -4.0),
            (12.0, 12.0),
            (32.0, 44.0),
            (22.0, 78.0),
            (-22.0, 78.0),
            (-32.0, 44.0),
            (-12.0, 12.0),
        ],
        BLUE,
    );
    pen.egg(-14.0, 46.0, 5.0, 15.0, 0.1, SKY);
    pen.patch(
        &[(-38.0, -92.0), (38.0, -92.0), (76.0, -8.0), (-76.0, -8.0)],
        YELLOW,
    );
    pen.patch(
        &[(-18.0, -92.0), (4.0, -92.0), (0.0, -8.0), (-44.0, -8.0)],
        GLEAM,
    );
    pen.line(&[(-74.0, -10.0), (74.0, -10.0)], 7.0, ORANGE);
    pen.line(&[(-37.0, -90.0), (37.0, -90.0)], 7.0, ORANGE);
    pen.line(&[(44.0, -4.0), (44.0, 22.0)], 3.0, OUTLINE);
    pen.oval(44.0, 26.0, 5.0, 5.0, RED);
}

pub fn ring(pen: &mut Pen) {
    let band: Vec<(f32, f32)> = (0..=28)
        .map(|i| {
            let (sin, cos) = (i as f32 / 28.0 * TAU).sin_cos();
            (sin * 54.0, 32.0 - cos * 54.0)
        })
        .collect();
    pen.line(&band, 17.0, YELLOW);
    pen.bend(&[(-54.0, 34.0), (-40.0, 70.0), (-4.0, 86.0)], 5.0, GLEAM);
    pen.patch(
        &[(-24.0, -24.0), (24.0, -24.0), (14.0, -4.0), (-14.0, -4.0)],
        GOLD,
    );
    pen.patch(
        &[
            (-28.0, -86.0),
            (28.0, -86.0),
            (52.0, -60.0),
            (0.0, -10.0),
            (-52.0, -60.0),
        ],
        SKY,
    );
    pen.patch(&[(-28.0, -86.0), (0.0, -60.0), (-52.0, -60.0)], WHITE);
    pen.patch(&[(28.0, -86.0), (0.0, -60.0), (52.0, -60.0)], hex(0xc3eafb));
    pen.patch(&[(-20.0, -60.0), (20.0, -60.0), (0.0, -10.0)], BLUE);
}

pub fn shoe(pen: &mut Pen) {
    // A trainer, side on.
    pen.blob(
        &[
            (-86.0, 34.0),
            (-84.0, -14.0),
            (-76.0, -48.0),
            (-44.0, -40.0),
            (-18.0, -48.0),
            (6.0, -20.0),
            (42.0, 0.0),
            (84.0, 10.0),
            (94.0, 36.0),
        ],
        RED,
    );
    pen.blob(
        &[(56.0, 5.0), (84.0, 11.0), (94.0, 36.0), (50.0, 36.0)],
        CREAM,
    );
    pen.oval(-47.0, -44.0, 27.0, 8.0, hex(0x5c2338));
    pen.blob(
        &[
            (-90.0, 32.0),
            (0.0, 34.0),
            (98.0, 32.0),
            (96.0, 54.0),
            (0.0, 56.0),
            (-88.0, 54.0),
        ],
        WHITE,
    );
    pen.line(&[(-84.0, 46.0), (92.0, 46.0)], 5.0, BLUE);
    for (x, y) in [(-8.0, -30.0), (10.0, -14.0), (30.0, -4.0)] {
        pen.line(&[(x - 14.0, y + 14.0), (x + 7.0, y - 3.0)], 7.0, WHITE);
    }
    pen.bend(&[(-70.0, 16.0), (-46.0, 24.0), (-16.0, 6.0)], 8.0, YELLOW);
}

pub fn sock(pen: &mut Pen) {
    pen.blob(
        &[
            (-22.0, -90.0),
            (32.0, -90.0),
            (33.0, -30.0),
            (34.0, 18.0),
            (22.0, 58.0),
            (-24.0, 80.0),
            (-70.0, 78.0),
            (-82.0, 50.0),
            (-58.0, 34.0),
            (-26.0, 20.0),
            (-20.0, -20.0),
        ],
        TEAL,
    );
    pen.patch(
        &[(-20.0, -40.0), (33.0, -40.0), (33.0, -24.0), (-20.0, -24.0)],
        YELLOW,
    );
    pen.patch(
        &[(-20.0, -8.0), (33.0, -8.0), (34.0, 9.0), (-22.0, 9.0)],
        YELLOW,
    );
    pen.blob(
        &[
            (-54.0, 34.0),
            (-46.0, 56.0),
            (-52.0, 80.0),
            (-70.0, 77.0),
            (-80.0, 52.0),
        ],
        ORANGE,
    );
    pen.blob(
        &[
            (33.0, 22.0),
            (24.0, 54.0),
            (4.0, 66.0),
            (4.0, 38.0),
            (18.0, 24.0),
        ],
        ORANGE,
    );
    pen.block(-26.0, -96.0, 62.0, 26.0, ORANGE);
}
