//! Whoever gets away does so behind the evening paper, with two holes cut in it.

use macroquad::math::{Vec2, vec2};

use super::pictures::LARGE;
use super::pictures::kit::{CREAM, DARK, Eye, Gaze, draw_eye, iris};
use crate::shared::ink::{Ink, Place, Print, hex, mix};
use crate::shared::lettering::{Lettering, Style};

/// Seconds until it is lowered, and until it is down.
pub const HIDDEN: f32 = 1.3;
pub const LOWERED: f32 = HIDDEN + 0.5;

const HOLES: [Vec2; 2] = [vec2(142.0, 176.0), vec2(278.0, 176.0)];

/// The front page, as large as the large portrait, with its corner at the origin.
pub fn front_page(letters: &Lettering) -> Print {
    let print = Print::new(1.5, |ink| {
        let grey = mix(CREAM, DARK, 0.38);
        ink.rect(0.0, 0.0, LARGE, LARGE, CREAM);
        // The fold down the middle, and the half that is turned from the lamp.
        ink.rect(LARGE / 2.0, 0.0, LARGE / 2.0, LARGE, mix(CREAM, DARK, 0.09));
        let head = |size: f32| Style::new(size, DARK).weight(0.2).narrow(0.9).centred();
        letters.write(ink, "THE NIGHT POST", vec2(210.0, 20.0), &head(38.0));
        ink.rect(24.0, 70.0, 372.0, 4.0, DARK);
        letters.write(ink, "NOBODY SAW A THING", vec2(210.0, 86.0), &head(28.0));
        ink.rect(24.0, 124.0, 372.0, 2.0, DARK);
        for column in 0..3 {
            for row in 0..11 {
                let at = vec2(28.0 + 126.0 * column as f32, 236.0 + 16.0 * row as f32);
                let short = if (row + column * 2) % 5 == 4 {
                    0.6
                } else {
                    1.0
                };
                // The middle column has a picture of the moon, which saw everything.
                if column != 1 || row > 6 {
                    ink.rect(at.x, at.y, 112.0 * short, 6.0, grey);
                }
            }
        }
        ink.rect(154.0, 232.0, 112.0, 108.0, hex(0x3c3478));
        ink.circle(vec2(210.0, 286.0), 38.0, hex(0xf4dca0));
        for hole in HOLES {
            ink.circle(hole, 41.0, mix(CREAM, DARK, 0.3));
            ink.circle(hole, 37.0, hex(0x140c30));
        }
        // It wears gloves, so there is no telling.
        for (edge, way) in [(0.0, 1.0), (LARGE, -1.0)] {
            for k in 0..4 {
                let at = vec2(edge + way * 14.0, 262.0 + 25.0 * k as f32);
                ink.ellipse(at, vec2(27.0, 13.0), hex(0x501c58));
                ink.ellipse(at - vec2(0.0, 2.0), vec2(25.0, 10.0), hex(0x8c3c90));
            }
        }
    });
    print.piece(Vec2::ZERO, Vec2::splat(LARGE))
}

/// Draws it over a portrait whose middle is at `card`, so long after the page came up.
pub fn hide(ink: &mut Ink, page: &Print, card: &Place, gaze: &Gaze, age: f32) {
    let part = ((age - HIDDEN) / (LOWERED - HIDDEN)).clamp(0.0, 1.0);
    let down = part * part * LARGE;
    if part >= 1.0 {
        return;
    }
    let half = LARGE / 2.0;
    let place = |at: Vec2| card.apply(vec2(at.x - half, half - at.y - down));
    if down > 0.0 {
        // What has gone below the frame is not seen.
        let left = page.piece(Vec2::ZERO, vec2(LARGE, LARGE - down));
        ink.print_by(&left, place);
    } else {
        ink.print_by(page, place);
    }
    if down < half {
        for hole in HOLES {
            let eye = Eye {
                at: hole - half + vec2(0.0, down),
                size: vec2(29.0, 29.0),
                angle: 0.0,
                look: iris(hex(0xf0a830), hex(0x6c4468)),
            };
            draw_eye(ink, card, &eye, gaze, 0.4);
        }
    }
}
