//! The geese: those that walk about on the course, and the one with the microphone.

use macroquad::math::vec2;
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, IRON, ORANGE, RUBY, SKY, SOOT, WHITE};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve};
use crate::shared::nest::Nest;

const WING: Color = hex(0xbccaf6);
const BEAK: Color = hex(0xff8a24);
const THROAT: Color = hex(0x8a1c40);

/// A goose out for a walk, as wide as the rules say. The pen faces the way it goes. `cross`
/// runs from 1 to 0 after somebody has run into it.
pub fn walker(pen: &mut Pen, walk: f32, cross: f32) {
    let rock = 1.2 * (walk * 2.0).sin();
    let hop = 16.0 * (cross * 9.0).sin().abs() * cross;
    let up = |x: f32, y: f32| vec2(x, y + rock + hop);
    for (x, phase) in [(-4.0, 0.0), (4.0, std::f32::consts::PI)] {
        let foot = vec2(
            x + 5.0 * (walk + phase).sin(),
            hop + 2.4 * (walk + phase).cos().max(0.0) - 3.0,
        );
        pen.ribbon(&[up(x, 10.0), foot], |_| 2.8, ORANGE);
        let web = [
            foot + vec2(-2.6, 1.2),
            foot + vec2(7.0, 0.6),
            foot + vec2(1.0, -3.0),
        ];
        pen.flat(&web, ORANGE);
    }
    // A dark line right round keeps a white bird clear of the snow.
    pen.dot(up(-1.0, 18.0), vec2(18.6, 13.0), SOOT);
    pen.ribbon(&[up(9.0, 22.0), up(11.0, 42.0)], |_| 14.0, SOOT);
    pen.dot(up(11.5, 44.0), vec2(9.6, 8.6), SOOT);
    pen.flat(&[up(-13.0, 31.0), up(-23.0, 31.0), up(-14.0, 12.0)], SOOT);

    pen.form(&[up(-10.0, 27.0), up(-20.6, 29.4), up(-12.0, 13.0)], WHITE);
    pen.ribbon(&[up(9.0, 21.0), up(11.0, 42.0)], |t| 11.5 - 2.5 * t, WHITE);
    let body = pen.oval(up(-1.0, 18.0), vec2(16.8, 11.2));
    pen.form(&body, WHITE);
    if cross > 0.0 {
        let flap = (cross * 40.0).sin();
        for side in [-1.0, 1.0] {
            let wing = [
                up(-4.0 + 3.0 * side, 24.0),
                up(-8.0 + 17.0 * side, 34.0 + 9.0 * flap),
                up(-3.0 + 13.0 * side, 19.0),
            ];
            pen.form(&wing, WING);
        }
    } else {
        let wing = [
            up(-16.0, 23.0),
            up(-2.0, 25.0),
            up(7.0, 20.0),
            up(0.0, 11.0),
            up(-10.0, 12.0),
        ];
        pen.flat(&wing, WING);
    }
    pen.ribbon(&[up(3.6, 30.0), up(15.6, 31.0)], |_| 5.0, RUBY);
    pen.flat(
        &[up(4.0, 30.0), up(8.4, 30.0), up(4.4, 17.0), up(-0.4, 19.0)],
        RUBY,
    );
    pen.dot(up(11.5, 44.0), vec2(7.8, 6.8), WHITE);
    let gape = if cross > 0.0 { 3.6 } else { 0.0 };
    pen.flat(
        &[up(17.0, 48.0), up(28.4, 44.0 + gape), up(17.4, 43.0)],
        BEAK,
    );
    pen.flat(
        &[up(17.0, 43.0), up(26.0, 41.4 - gape), up(16.6, 40.0)],
        mix(BEAK, RUBY, 0.4),
    );
    pen.dot(up(13.4, 46.0), vec2(1.9, 2.5), SOOT);
    if cross > 0.0 {
        pen.ribbon(&[up(9.6, 50.6), up(16.4, 48.0)], |_| 2.0, SOOT);
    }
}

/// How the commentator feels about it all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spirits {
    Merry,
    Aghast,
    /// Beside itself.
    Wild,
}

/// The commentator from the chest up, facing right, about 74 units tall. `talk` is how wide
/// its beak is, from 0 to 1.
pub fn commentator(pen: &mut Pen, spirits: Spirits, talk: f32, time: f32) {
    let sway = if spirits == Spirits::Wild {
        3.0 * (time * 11.0).sin()
    } else {
        1.2 * (time * 2.3).sin()
    };
    let head = vec2(3.0 + sway, 52.0);
    let neck = curve(vec2(-4.0, 0.0), vec2(-9.0, 26.0), head, 7);
    pen.ribbon(&neck, |t| 34.0 - 13.0 * t, SOOT);
    pen.dot(head, vec2(18.2, 16.6), SOOT);
    pen.ribbon(&neck, |t| 29.0 - 12.0 * t, WHITE);
    pen.ribbon(&neck[..5], |_| 6.0, WING);
    pen.form(&pen.oval(head, vec2(16.0, 14.4)), WHITE);
    // A bow tie, for the occasion.
    for side in [-1.0, 1.0] {
        let wing = [(0.0, 15.0), (11.0, 21.0), (11.0, 9.0)].map(|(x, y)| vec2(x * side - 5.0, y));
        pen.form(&wing, RUBY);
    }
    pen.dot(vec2(-5.0, 15.0), vec2(3.0, 3.4), GOLD);

    let gape = 1.0 + 11.0 * talk;
    let at = |x: f32, y: f32| head + vec2(x, y);
    pen.flat(
        &[
            at(8.0, -1.0),
            at(29.0, 1.0 - gape * 0.2),
            at(25.0, -gape),
            at(8.0, -8.0 - gape * 0.3),
        ],
        THROAT,
    );
    pen.form(
        &[
            at(7.0, 7.0),
            at(20.0, 5.0),
            at(33.0, 1.0 + gape * 0.3),
            at(8.0, -3.0),
        ],
        BEAK,
    );
    pen.form(
        &[
            at(8.0, -5.0 - gape * 0.2),
            at(27.0, -1.6 - gape),
            at(9.0, -9.0 - gape * 0.4),
        ],
        mix(BEAK, RUBY, 0.35),
    );
    for (x, size) in [(9.0, 5.4), (-2.4, 6.0)] {
        let size = if spirits == Spirits::Merry {
            size
        } else {
            size * 1.24
        };
        pen.dot(at(x, 7.0), vec2(size, size * 1.14) + 1.1, SOOT);
        pen.dot(at(x, 7.0), vec2(size, size * 1.14), WHITE);
        let pupil = if spirits == Spirits::Aghast { 1.7 } else { 2.9 };
        pen.dot(at(x + 1.6, 6.4), vec2(pupil, pupil * 1.2), SOOT);
    }
    // Headphones, and a very small hat.
    let band = curve(at(-8.0, 2.0), at(-10.0, 27.0), at(4.0, 15.0), 6);
    pen.ribbon(&band, |_| 3.4, IRON);
    pen.ball(at(-9.0, 0.0), vec2(6.4, 7.4), CORAL);
    let arm = curve(at(-7.0, -4.0), at(4.0, -24.0), at(22.0, -17.0), 6);
    pen.ribbon(&arm, |_| 2.2, IRON);
    pen.dot(at(23.0, -16.6), vec2(4.2, 3.6), IRON);
    let hat = [
        at(-3.0, 15.0),
        at(12.0, 13.0),
        at(13.0, 25.0),
        at(0.0, 27.0),
    ];
    pen.form(&hat, hex(0x3a2f9c));
    pen.ribbon(&[at(-8.0, 15.6), at(17.0, 12.4)], |_| 3.4, hex(0x3a2f9c));
    pen.ribbon(&[at(-2.6, 18.4), at(12.4, 16.4)], |_| 3.0, SKY);
}
