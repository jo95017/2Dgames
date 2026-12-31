//! Whoever has not yet sat for a portrait hides behind the evening paper.

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, Sketch, iris, whole};
use crate::shared::ink::{hex, mix};

pub fn paper(group: &str) -> Color {
    match group {
        "mammal" => hex(0x5c38b0),
        "bird" => hex(0x1c50b8),
        "reptile" => hex(0x8c1c48),
        "amphibian" => hex(0x6c1c70),
        "fish" => hex(0x2c2c94),
        _ => hex(0x0c6c80),
    }
}

/// Eyes over a newspaper, whose picture gives away the group.
pub fn stranger(p: &mut Sketch, group: &str) {
    let coat = match group {
        "mammal" => hex(0xb87848),
        "bird" => hex(0xe8b040),
        "reptile" => hex(0x58a048),
        "amphibian" => hex(0x50b890),
        "fish" => hex(0x50a0d8),
        _ => hex(0xe88058),
    };
    p.both(|p| match group {
        "mammal" => {
            p.coat(
                &[(20.0, 50.0), (34.0, 78.0), (50.0, 74.0), (50.0, 44.0)],
                coat,
            );
        }
        "bird" => p.coat(
            &[(2.0, 60.0), (4.0, 88.0), (14.0, 82.0), (16.0, 60.0)],
            coat,
        ),
        "fish" => p.coat(
            &[(40.0, 30.0), (74.0, 46.0), (70.0, 16.0), (44.0, 4.0)],
            coat,
        ),
        "reptile" | "amphibian" => p.ball((24.0, 58.0), 20.0, 20.0, coat),
        _ => {
            p.taper(&[(14.0, 60.0), (24.0, 80.0), (44.0, 88.0)], 4.0, 3.0, coat);
            p.ball((45.0, 88.0), 6.0, 6.0, coat);
        }
    });
    p.coat(
        &whole(&[
            (0.0, 68.0),
            (34.0, 62.0),
            (52.0, 34.0),
            (54.0, -10.0),
            (62.0, -104.0),
            (0.0, -104.0),
        ]),
        coat,
    );
    p.both(|p| {
        p.eye(
            (20.0, 38.0),
            14.0,
            15.0,
            iris(hex(0x3c8cf0), coat).droop(0.12).frown(-0.15),
        );
        p.taper(&[(8.0, 60.0), (22.0, 64.0), (36.0, 58.0)], 5.0, 3.0, DARK);
    });
    // The paper, open, and a hand at each edge.
    p.both(|p| {
        p.block(
            &[(0.0, 12.0), (76.0, 20.0), (78.0, -104.0), (0.0, -112.0)],
            CREAM,
        )
    });
    p.line(&[(0.0, 12.0), (0.0, -112.0)], 2.0, mix(CREAM, DARK, 0.4));
    let print = mix(CREAM, DARK, 0.62);
    p.chip(
        &[(-66.0, 8.0), (-8.0, 2.0), (-8.0, -10.0), (-66.0, -4.0)],
        DARK,
    );
    for k in 0..5 {
        let y = -16.0 - 14.0 * k as f32;
        p.chip(
            &[
                (-66.0, y),
                (-8.0, y - 5.0),
                (-8.0, y - 10.0),
                (-66.0, y - 5.0),
            ],
            mix(CREAM, print, 0.5),
        );
    }
    p.chip(
        &[(10.0, 1.0), (66.0, 7.0), (66.0, -58.0), (10.0, -63.0)],
        mix(coat, CREAM, 0.55),
    );
    p.within((38.0, -28.0), 0.1, 1.0, |p| emblem(p, group, print));
    p.both(|p| {
        for y in [-34.0, -44.0, -54.0] {
            p.limb((80.0, y), (68.0, y - 1.0), 6.0, 5.0, coat);
        }
    });
}

fn emblem(p: &mut Sketch, group: &str, ink: Color) {
    match group {
        // A paw print, a feather, a coiled snake, a frog's foot, a fish, and a beetle.
        "mammal" => {
            p.dot((0.0, -8.0), 12.0, 10.0, ink);
            for (x, y) in [(-15.0, 4.0), (-5.0, 12.0), (6.0, 12.0), (15.0, 4.0)] {
                p.dot((x, y), 4.6, 6.4, ink);
            }
        }
        "bird" => {
            p.patch(
                &[
                    (-12.0, -18.0),
                    (-14.0, 4.0),
                    (8.0, 24.0),
                    (14.0, 12.0),
                    (4.0, -12.0),
                ],
                ink,
            );
            p.line(&[(-18.0, -28.0), (0.0, 2.0)], 3.0, ink);
        }
        "reptile" => p.line(
            &[
                (-18.0, -20.0),
                (16.0, -18.0),
                (12.0, -4.0),
                (-12.0, -2.0),
                (-10.0, 12.0),
                (12.0, 16.0),
            ],
            7.0,
            ink,
        ),
        "amphibian" => {
            for x in [-15.0, -5.0, 5.0, 15.0] {
                p.line(&[(0.0, -20.0), (x, 12.0)], 4.0, ink);
                p.dot((x, 14.0), 4.4, 4.4, ink);
            }
        }
        "fish" => {
            p.patch(&[(-20.0, 0.0), (0.0, 13.0), (16.0, 0.0), (0.0, -13.0)], ink);
            p.chip(&[(10.0, 0.0), (24.0, 13.0), (24.0, -13.0)], ink);
        }
        _ => {
            p.dot((0.0, -4.0), 11.0, 15.0, ink);
            p.dot((0.0, 14.0), 7.0, 6.0, ink);
            for y in [-12.0, -2.0, 8.0] {
                p.line(&[(-20.0, y - 3.0), (0.0, y), (20.0, y - 3.0)], 2.6, ink);
            }
        }
    }
}
