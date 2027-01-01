//! Whoever has come to watch, up to the waist in the deep snow.

use macroquad::math::vec2;
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, MINT, ORANGE, PAPER, PINK, RUBY, SOOT, TEAL, VIOLET, WHITE};
use crate::shared::ink::{hex, mix};
use crate::shared::model::Pen;
use crate::shared::nest::Nest;

pub const KINDS: usize = 6;

const SCARVES: [Color; 5] = [RUBY, TEAL, GOLD, VIOLET, CORAL];

/// An onlooker about 46 units tall. `glee` from 0 to 1 is how much there is to cheer at.
pub fn fan(pen: &mut Pen, kind: usize, which: usize, glee: f32, time: f32) {
    let beat = time * (5.0 + (which % 3) as f32) + which as f32 * 1.7;
    let hop = glee * 11.0 * beat.sin().abs();
    let scarf = SCARVES[which % SCARVES.len()];
    let at = |x: f32, y: f32| vec2(x, y + hop);
    let head = at(0.0, 27.0);
    let (fur, belly) = match kind {
        0 => (hex(0xd8c8f0), WHITE),
        1 => (hex(0xa4683c), PAPER),
        2 => (hex(0xf07830), WHITE),
        3 => (hex(0x3a3478), WHITE),
        4 => (hex(0xb0b4cc), PINK),
        _ => (hex(0x8c9c58), PAPER),
    };
    let dark = mix(fur, SOOT, 0.62);

    // A flag on a stick, or a paw in the air.
    let wave = 7.0 * (beat * 0.9).sin() * (0.3 + glee);
    if which.is_multiple_of(3) {
        let top = at(17.0 + wave, 50.0);
        pen.ribbon(&[at(13.0, 14.0), top], |_| 2.2, SOOT);
        let cloth = [top, top + vec2(17.0, -4.0), top + vec2(-1.0, -12.0)];
        pen.flat(&cloth, scarf);
    }
    for side in [-1.0, 1.0] {
        let paw = at(15.0 * side + wave * 0.4, 14.0 + 20.0 * glee);
        pen.ribbon(&[at(9.0 * side, 12.0), paw], |_| 5.4, mix(fur, dark, 0.3));
    }

    pen.ball(at(0.0, 10.0), vec2(12.0, 13.6), fur);
    pen.dot(head, vec2(14.4, 12.6), dark);
    for side in [-1.0, 1.0] {
        match kind {
            // A rabbit, a bear, a fox, a penguin, a mouse and a frog.
            0 => {
                let ear = [at(5.0 * side, 35.0), at(9.0 * side + wave * 0.2, 55.0)];
                pen.ribbon(&ear, |_| 8.6, dark);
                pen.ribbon(&ear, |_| 6.0, fur);
                pen.ribbon(&ear, |_| 2.4, PINK);
            }
            1 => pen.ball(at(9.6 * side, 37.0), vec2(5.2, 5.0), fur),
            2 => {
                let ear = [
                    at(3.0 * side, 36.0),
                    at(12.0 * side, 48.0),
                    at(13.4 * side, 30.0),
                ];
                pen.form(&ear, fur);
            }
            4 => {
                pen.dot(at(12.0 * side, 38.0), vec2(8.6, 8.4), dark);
                pen.dot(at(12.0 * side, 38.0), vec2(7.2, 7.0), fur);
                pen.dot(at(12.0 * side, 37.6), vec2(4.4, 4.4), PINK);
            }
            5 => {
                pen.dot(at(7.0 * side, 38.0), vec2(5.8, 5.8), dark);
                pen.dot(at(7.0 * side, 38.0), vec2(4.6, 4.6), fur);
            }
            _ => {}
        }
    }
    pen.ball(head, vec2(13.0, 11.2), fur);
    // There are a great many of them, and what follows lies inside their edges.
    let before = std::mem::replace(&mut pen.ink.hard, true);
    match kind {
        3 => {
            for side in [-1.0, 1.0] {
                pen.dot(at(4.6 * side, 28.0), vec2(5.6, 6.6), WHITE);
            }
        }
        5 => {}
        _ => pen.dot(at(0.0, 23.0), vec2(7.6, 5.4), belly),
    }
    let high = if kind == 5 { 38.0 } else { 30.0 };
    let apart = if kind == 5 { 7.0 } else { 5.2 };
    for side in [-1.0, 1.0] {
        pen.dot(at(apart * side, high), vec2(1.9, 2.5), SOOT);
    }
    match kind {
        3 => pen.flat(&[at(-3.4, 27.0), at(3.4, 27.0), at(0.0, 20.6)], ORANGE),
        5 => pen.ribbon(
            &[at(-8.0, 26.0), at(0.0, 22.0), at(8.0, 26.0)],
            |_| 1.8,
            SOOT,
        ),
        _ => pen.dot(at(0.0, 26.0), vec2(2.4, 1.8), SOOT),
    }
    if glee > 0.4 && kind != 3 {
        pen.dot(at(0.0, 20.6), vec2(3.4, 2.8), hex(0x6c1038));
    }
    pen.ribbon(
        &[at(-11.5, 16.0), at(0.0, 13.4), at(11.5, 16.0)],
        |_| 5.4,
        scarf,
    );
    if kind != 0 && kind != 5 && which.is_multiple_of(2) {
        // A woolly hat.
        let hat = [
            at(-10.0, 34.0),
            at(10.0, 34.0),
            at(7.0, 42.0),
            at(0.0, 45.0),
            at(-7.0, 42.0),
        ];
        let wool = if scarf == GOLD { TEAL } else { MINT };
        pen.flat(&hat, wool);
        pen.ribbon(&[hat[0], hat[1]], |_| 3.6, WHITE);
        pen.dot(at(0.0, 46.0), vec2(3.4, 3.4), WHITE);
    }
    pen.ink.hard = before;
}
