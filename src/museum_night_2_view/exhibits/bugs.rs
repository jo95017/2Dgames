//! The bug house. Not all of them are behind the glass.

use macroquad::prelude::Color;

use super::kit::{BLUE, LEAF, PLUM, RED, TEAL, WOOD, bar, frame, glass, plinth};
use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{fade, hex, mix};

const AMBER: Color = hex(0xffb028);

fn beetle(b: &mut Brush, at: P, size: f32, paint: Color) {
    b.within(at, 0.0, (size, size), |b| {
        for y in [-6.0, 5.0] {
            b.mark(
                &[
                    (-13.0, y - 3.0),
                    (0.0, y + 1.4),
                    (13.0, y - 3.0),
                    (0.0, y - 1.4),
                ],
                DARK,
            );
        }
        b.mark(&[(-5.0, 8.0), (-3.0, 15.0), (3.0, 15.0), (5.0, 8.0)], DARK);
        b.line(&[(-6.0, 20.0), (0.0, 13.0), (6.0, 20.0)], 1.6, DARK);
        b.ball((0.0, -1.0), 8.0, 10.0, paint);
        b.line(&[(0.0, 8.0), (0.0, -10.0)], 1.6, DARK);
    });
}

/// Six beetles in a frame, in order of how cross they are.
pub fn beetles(b: &mut Brush) {
    frame(b, 96.0, 60.0, hex(0xf0e4c8), |b| {
        for (k, paint) in [RED, TEAL, PLUM, AMBER, BLUE, LEAF].into_iter().enumerate() {
            let (x, y) = (-31.0 + 31.0 * (k % 3) as f32, 13.0 - 28.0 * (k / 3) as f32);
            beetle(b, (x, y - 1.0), 0.86, paint);
        }
    });
}

/// It hangs from the ceiling, and hums in the dark.
pub fn bee(b: &mut Brush) {
    b.line(&[(-4.0, 16.0), (-4.0, 48.0)], 1.8, GOLD);
    for (x, lean) in [(-12.0, 0.5), (4.0, -0.1)] {
        b.within((x, 14.0), lean, (1.0, 1.0), |b| {
            b.patch(
                &[
                    (-5.0, 0.0),
                    (-10.0, 24.0),
                    (0.0, 32.0),
                    (9.0, 22.0),
                    (4.0, 0.0),
                ],
                fade(hex(0xc8f0ff), 0.75),
            );
        });
    }
    b.block(&[(-34.0, 2.0), (-46.0, -2.0), (-32.0, -6.0)], DARK);
    b.ball((-8.0, 0.0), 29.0, 17.0, AMBER);
    for x in [-22.0, -6.0, 9.0] {
        b.mark(
            &[
                (x - 4.0, -15.0),
                (x - 4.0, 15.0),
                (x + 4.0, 15.0),
                (x + 4.0, -15.0),
            ],
            DARK,
        );
    }
    b.ball((25.0, 2.0), 12.0, 12.0, mix(AMBER, DARK, 0.55));
    b.dot((29.0, 5.0), 4.0, 5.0, CREAM);
    b.dot((30.0, 5.0), 2.0, 3.0, DARK);
    b.line(&[(24.0, 13.0), (30.0, 24.0)], 2.0, DARK);
    b.line(&[(29.0, 12.0), (38.0, 20.0)], 2.0, DARK);
}

/// Ten thousand ants, less one.
pub fn ants(b: &mut Brush) {
    bar(b, -42.0, 0.0, 42.0, 12.0, WOOD);
    bar(b, -36.0, 12.0, 36.0, 62.0, hex(0xe0a458));
    let tunnel = hex(0x783c30);
    for way in [
        [(-28.0, 62.0), (-20.0, 44.0), (2.0, 40.0), (12.0, 22.0)],
        [(26.0, 62.0), (22.0, 46.0), (2.0, 40.0), (-22.0, 20.0)],
    ] {
        b.line(&way, 7.0, tunnel);
    }
    for (x, y) in [(12.0, 22.0), (-22.0, 21.0), (2.0, 40.0)] {
        b.dot((x, y), 9.0, 6.0, tunnel);
    }
    for (x, y) in [(-22.0, 21.0), (12.0, 22.0), (-17.0, 43.0), (23.0, 50.0)] {
        b.dot((x - 3.0, y), 2.6, 2.2, DARK);
        b.dot((x + 2.0, y + 0.4), 2.2, 1.8, RED);
    }
    glass(b, 78.0, 12.0, 74.0);
    // The one that is out.
    b.dot((50.0, 3.0), 3.4, 2.6, DARK);
    b.dot((56.0, 4.0), 2.8, 2.4, DARK);
}

/// He is faster than he looks.
pub fn snail(b: &mut Brush) {
    let skin = hex(0xd8b878);
    b.coat(
        &[
            (-48.0, 0.0),
            (-30.0, 10.0),
            (14.0, 12.0),
            (30.0, 32.0),
            (44.0, 34.0),
            (48.0, 22.0),
            (36.0, 0.0),
        ],
        skin,
    );
    for (x, tip) in [(36.0, 34.0), (43.0, 50.0)] {
        b.line(&[(x, 30.0), (tip, 50.0)], 3.0, skin);
        b.ball((tip, 52.0), 4.0, 4.0, CREAM);
        b.dot((tip + 1.0, 52.0), 1.8, 1.8, DARK);
    }
    b.ball((-8.0, 34.0), 28.0, 27.0, PLUM);
    let swirl: Vec<P> = (0..14)
        .map(|k| {
            let turn = k as f32 * 0.72;
            let out = 21.0 - 1.45 * k as f32;
            (-8.0 + out * turn.cos(), 34.0 + out * turn.sin())
        })
        .collect();
    b.line(&swirl, 3.4, AMBER);
    b.line(&[(38.0, 18.0), (44.0, 20.0)], 2.0, DARK);
}

/// A plant, and whoever is eating it.
pub fn leaf(b: &mut Brush) {
    b.tube(
        &[(0.0, 20.0), (3.0, 60.0), (-4.0, 98.0)],
        5.0,
        3.0,
        mix(LEAF, DARK, 0.3),
    );
    for (x, y, side) in [
        (1.0, 38.0, 1.0),
        (2.0, 54.0, -1.0),
        (-2.0, 74.0, 1.0),
        (-4.0, 88.0, -1.0),
    ] {
        b.coat(
            &[
                (x, y),
                (x + 16.0 * side, y + 15.0),
                (x + 42.0 * side, y + 10.0),
                (x + 26.0 * side, y - 5.0),
            ],
            LEAF,
        );
    }
    // Lunch, with a bite out of it.
    for k in 0..5 {
        let (x, y) = (
            14.0 + 7.0 * k as f32,
            53.0 + if k % 2 == 0 { 0.0 } else { 4.0 },
        );
        b.ball((x, y), 5.4, 5.4, if k == 4 { RED } else { hex(0xb8e030) });
    }
    b.dot((44.0, 54.0), 1.6, 1.8, DARK);
    b.block(
        &[(-15.0, 0.0), (-19.0, 24.0), (19.0, 24.0), (15.0, 0.0)],
        hex(0xd8602c),
    );
}

/// A web, and a spider who has turned in.
pub fn web(b: &mut Brush) {
    let silk = fade(CREAM, 0.75);
    let spokes: Vec<P> = (0..8)
        .map(|k| {
            let turn = k as f32 / 8.0 * std::f32::consts::TAU + 0.2;
            (turn.cos(), turn.sin())
        })
        .collect();
    for &(x, y) in &spokes[..4] {
        b.line(&[(-38.0 * x, -38.0 * y), (38.0 * x, 38.0 * y)], 1.5, silk);
    }
    for out in [13.0, 24.0, 34.0] {
        let ring: Vec<P> = spokes
            .iter()
            .chain(&spokes[..1])
            .map(|(x, y)| (x * out, y * out))
            .collect();
        b.line(&ring, 1.4, silk);
    }
    for (x, y) in [(-17.0, 9.0), (-18.0, -3.0), (17.0, 9.0), (18.0, -3.0)] {
        b.line(&[(0.0, 0.0), (x * 0.7, y + 5.0), (x, y - 6.0)], 2.2, DARK);
    }
    b.ball((0.0, 0.0), 10.0, 10.0, hex(0x5c3c98));
    b.block(&[(-8.0, 7.0), (12.0, 22.0), (8.0, 6.0)], RED);
    b.dot((12.0, 22.0), 3.0, 3.0, CREAM);
    b.line(&[(-5.0, 1.0), (-1.5, -0.6)], 1.6, CREAM);
    b.line(&[(2.0, -0.6), (5.5, 1.0)], 1.6, CREAM);
}

/// Fireflies, who are the night light.
pub fn jar(b: &mut Brush) {
    plinth(b, 44.0, 28.0, TEAL);
    b.dot((0.0, 52.0), 28.0, 28.0, fade(hex(0xf8ff80), 0.22));
    b.coat(
        &[
            (-17.0, 29.0),
            (-19.0, 56.0),
            (-11.0, 68.0),
            (11.0, 68.0),
            (19.0, 56.0),
            (17.0, 29.0),
        ],
        hex(0x70a8b0),
    );
    for (x, y) in [
        (-8.0, 40.0),
        (7.0, 46.0),
        (-3.0, 56.0),
        (9.0, 60.0),
        (2.0, 36.0),
    ] {
        b.dot((x, y), 4.4, 4.4, fade(hex(0xf8ff80), 0.5));
        b.dot((x, y), 2.2, 2.2, hex(0xffffd0));
    }
    bar(b, -13.0, 67.0, 13.0, 75.0, RED);
}
