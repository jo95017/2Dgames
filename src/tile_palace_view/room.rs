//! The palace's rooms, each in its own jewel colours, and dark enough not to outshine the wall.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{GILT, GOLD, Nest, RUBY, SOOT, WARM, WHITE, WINE, pen};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::model::curve;
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::tile_palace::WALLS;

/// Where the wall meets the floor.
pub const FLOOR: f32 = 560.0;

struct Colours {
    paper: Color,
    pattern: Color,
    panel: Color,
    floor: [Color; 2],
}

const ROOMS: [Colours; WALLS] = [
    Colours {
        paper: hex(0x1c2c8c),
        pattern: hex(0x2a48b8),
        panel: hex(0x141c60),
        floor: [hex(0x2c1c60), hex(0x5a4cb0)],
    },
    Colours {
        paper: hex(0x7c1448),
        pattern: hex(0xa8245c),
        panel: hex(0x4c0c38),
        floor: [hex(0x34104c), hex(0x8c4a94)],
    },
    Colours {
        paper: hex(0x0c5c5c),
        pattern: hex(0x148080),
        panel: hex(0x0a3850),
        floor: [hex(0x14284c), hex(0x3c7cac)],
    },
    Colours {
        paper: hex(0x542088),
        pattern: hex(0x7434b0),
        panel: hex(0x341460),
        floor: [hex(0x24145c), hex(0x6860c4)],
    },
    Colours {
        paper: hex(0x8c3028),
        pattern: hex(0xb84c34),
        panel: hex(0x541838),
        floor: [hex(0x3c1448), hex(0xa06494)],
    },
    Colours {
        paper: hex(0x14583c),
        pattern: hex(0x1e7c50),
        panel: hex(0x0c3444),
        floor: [hex(0x142848), hex(0x4884a4)],
    },
];

/// `in_play`, paper that the gauges would cover is left bare.
pub fn all(in_play: bool) -> Vec<Print> {
    ROOMS
        .iter()
        .map(|colours| Print::new(1.5, |ink| room(ink, colours, in_play)))
        .collect()
}

fn room(ink: &mut Ink, colours: &Colours, in_play: bool) {
    ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, colours.paper);
    for row in 0..4 {
        for column in 0..15 {
            let across = 92.0 * column as f32 + if row % 2 == 0 { 0.0 } else { 46.0 };
            // Nobody can see the paper behind the frame.
            let framed = (330.0..950.0).contains(&across);
            let beside = (30.0..286.0).contains(&across) || (1_023.0..1_225.0).contains(&across);
            if !framed && !(in_play && row < 2 && beside) {
                damask(
                    ink,
                    vec2(across, 54.0 + 112.0 * row as f32),
                    colours.pattern,
                );
            }
        }
    }
    let dado = 470.0;
    ink.rect(-20.0, dado, WIDTH + 40.0, FLOOR - dado, colours.panel);
    let light = mix(colours.panel, colours.pattern, 0.6);
    let dark = mix(colours.panel, SOOT, 0.5);
    for x in [14.0, 164.0, 976.0, 1_126.0] {
        ink.rect(x, dado + 22.0, 138.0, 54.0, dark);
        ink.rect(x + 4.0, dado + 26.0, 134.0, 50.0, light);
        ink.rect(x + 4.0, dado + 26.0, 130.0, 46.0, colours.panel);
    }
    let mut pen = pen(ink, WARM, vec2(0.0, 0.0), 1.0);
    for y in [dado, FLOOR - 4.0] {
        pen.rope(&[vec2(-20.0, -y), vec2(WIDTH + 20.0, -y)], |_| 11.0, GILT);
    }
    floor(ink, colours);
}

/// A flower as no garden ever grew it.
fn damask(ink: &mut Ink, at: Vec2, colour: Color) {
    for (turn, long) in [(0.0, 40.0), (0.62, 30.0), (-0.62, 30.0), (PI, 26.0)] {
        let way = Vec2::from_angle(turn - PI / 2.0);
        let side = way.perp() * long * 0.24;
        let root = at + way * 5.0;
        ink.convex(
            &[
                root,
                root + way * long * 0.55 + side,
                root + way * long,
                root + way * long * 0.55 - side,
            ],
            colour,
        );
    }
}

fn floor(ink: &mut Ink, colours: &Colours) {
    let high = HEIGHT + 20.0 - FLOOR;
    ink.rect(-20.0, FLOOR, WIDTH + 40.0, high, colours.floor[0]);
    let rows = [0.0, 0.16, 0.42, 1.0];
    for (row, pair) in rows.windows(2).enumerate() {
        for column in -10..10 {
            if (row as i32 + column) % 2 == 0 {
                continue;
            }
            let edge = |column: i32, share: f32| {
                let spread = 92.0 + 90.0 * share;
                vec2(640.0 + spread * column as f32, FLOOR + high * share)
            };
            ink.convex(
                &[
                    edge(column, pair[0]),
                    edge(column + 1, pair[0]),
                    edge(column + 1, pair[1]),
                    edge(column, pair[1]),
                ],
                colours.floor[1],
            );
        }
    }
    ink.rect(-20.0, FLOOR, WIDTH + 40.0, 12.0, fade(SOOT, 0.4));
}

/// A pair of curtains across everything. 1 is shut, and 0 is out of sight.
pub fn curtains(ink: &mut Ink, shut: f32, time: f32) {
    if shut <= 0.0 {
        return;
    }
    const FOLDS: usize = 9;
    let reach = shut * (WIDTH / 2.0 + 26.0);
    for way in [1.0, -1.0] {
        let edge = if way > 0.0 { -10.0 } else { WIDTH + 10.0 };
        for k in (0..FOLDS).rev() {
            let fold = |k: usize| reach * k as f32 / FOLDS as f32;
            let (a, b) = (fold(k), fold(k + 1));
            let sway =
                |y: f32| 9.0 * (time * 9.0 + y * 0.006 + k as f32).sin() * shut * (1.0 - shut);
            for (from, to, paint) in [
                (0.0, 0.42, RUBY),
                (0.42, 0.62, mix(RUBY, WHITE, 0.24)),
                (0.62, 1.04, mix(WINE, SOOT, 0.25)),
            ] {
                let x = |share: f32, y: f32| edge + way * (a + (b - a) * share + sway(y));
                ink.convex(
                    &[
                        vec2(x(from, 0.0), -20.0),
                        vec2(x(to, 0.0), -20.0),
                        vec2(x(to, HEIGHT), HEIGHT + 20.0),
                        vec2(x(from, HEIGHT), HEIGHT + 20.0),
                    ],
                    paint,
                );
            }
        }
        let hem = edge + way * reach;
        ink.rect(hem - 7.0, -20.0, 14.0, HEIGHT + 40.0, GOLD);
    }
}

/// A curtain over one wall, put up in a hurry.
pub fn cover(ink: &mut Ink, corner: Vec2, wide: f32, time: f32) {
    let mut pen = pen(ink, WARM, corner, 1.0);
    let folds = 8;
    for k in 0..folds {
        let step = (wide + 60.0) / folds as f32;
        let x = -30.0 + step * (k as f32 + 0.5);
        // One ring has come off already.
        let slip = if k == folds - 2 { 34.0 } else { 0.0 };
        let sway = 6.0 * (time * 1.3 + k as f32 * 0.7).sin();
        let fold = curve(
            vec2(x, 22.0 - slip),
            vec2(x + 7.0, -wide * 0.5),
            vec2(x + sway, -wide * 0.86 - slip * 0.5),
            6,
        );
        pen.cord(&fold, |t| step * (1.06 + 0.06 * t), RUBY);
        for row in 0..4 {
            let at = vec2(
                x + 5.0,
                -60.0 - slip - row as f32 * 104.0 - 52.0 * (k % 2) as f32,
            );
            if at.y > -wide * 0.8 {
                pen.dot(at, vec2(13.0, 15.0), GOLD);
            }
        }
        if slip == 0.0 {
            pen.dot(vec2(x, 30.0), vec2(8.0, 10.0), GILT);
        }
    }
    pen.rope(
        &[vec2(-62.0, 36.0), vec2(wide + 62.0, 28.0)],
        |_| 13.0,
        GILT,
    );
    for x in [-66.0, wide + 66.0] {
        pen.solid(&pen.oval(vec2(x, 32.0), vec2(16.0, 16.0)), GILT);
    }
}
