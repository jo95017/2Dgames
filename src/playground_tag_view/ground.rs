//! The tarmac, the chalk drawn on it, the marbles and the treat.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::{Color, WHITE};

use super::palette::{LINE, Look, MARBLES, Weather, YOU};
use super::{TOP, place};
use crate::playground_tag::maze::{Cell, Maze};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

/// Lays the tarmac with its specks.
pub fn tarmac(ink: &mut Ink, look: &Look) {
    let sheet = [
        vec2(-20.0, TOP - 20.0),
        vec2(WIDTH + 20.0, TOP - 20.0),
        vec2(WIDTH + 20.0, HEIGHT + 20.0),
        vec2(-20.0, HEIGHT + 20.0),
    ];
    ink.convex_blend(&sheet, (TOP, look.ground), (HEIGHT, look.ground_low));
    for i in 0..130 {
        let at = vec2(hash(11, i) * WIDTH, TOP + hash(12, i) * (HEIGHT - TOP));
        let size = 1.5 + 2.0 * hash(13, i);
        ink.line(at, at + vec2(size, size * 0.3), 1.8, look.speck);
    }
}

/// Chalk drawings here and there along the paths.
pub fn chalk(ink: &mut Ink, letters: &Lettering, maze: &Maze, look: &Look, seed: u64) {
    let colour = fade(look.chalk, 0.5);
    for (i, &cell) in maze.open().iter().enumerate() {
        if maze.is_tunnel(cell) || hash(seed, i as i64) > 0.16 {
            continue;
        }
        let at = place(cell.centre());
        let turn = (hash(seed + 1, i as i64) - 0.5) * 0.6;
        match (hash(seed + 2, i as i64) * 7.0) as u8 {
            0 => {
                let points: Vec<Vec2> = (0..10)
                    .map(|k| {
                        let far = if k % 2 == 0 { 15.0 } else { 6.5 };
                        at + Vec2::from_angle(turn + k as f32 / 10.0 * TAU) * far
                    })
                    .collect();
                ink.stroke(&points, 2.4, colour, true);
            }
            1 => {
                for k in 0..5 {
                    let petal = Vec2::from_angle(turn + k as f32 / 5.0 * TAU) * 10.0;
                    ink.ring(at + petal, 5.5, 2.2, colour);
                }
            }
            2 => {
                let points: Vec<Vec2> = (0..22)
                    .map(|k| {
                        let k = k as f32;
                        at + Vec2::from_angle(turn + k * 0.7) * (2.0 + k * 0.7)
                    })
                    .collect();
                ink.stroke(&points, 2.4, colour, false);
            }
            3 => {
                ink.ring(at, 14.0, 2.4, colour);
                ink.circle(at + vec2(-5.0, -3.0), 1.9, colour);
                ink.circle(at + vec2(5.0, -3.0), 1.9, colour);
                let smile: Vec<Vec2> = (0..6)
                    .map(|k| at + Vec2::from_angle(0.5 + k as f32 * 0.43) * 8.0)
                    .collect();
                ink.stroke(&smile, 2.4, colour, false);
            }
            4 => {
                ink.ring(at, 8.0, 2.4, colour);
                for k in 0..8 {
                    let ray = Vec2::from_angle(turn + k as f32 / 8.0 * TAU);
                    ink.line(at + ray * 12.0, at + ray * 17.0, 2.4, colour);
                }
            }
            _ => hopscotch(ink, letters, at, colour, i),
        }
    }
}

fn hopscotch(ink: &mut Ink, letters: &Lettering, at: Vec2, colour: Color, i: usize) {
    let half = 15.0;
    let square = [
        at + vec2(-half, -half),
        at + vec2(half, -half),
        at + vec2(half, half),
        at + vec2(-half, half),
    ];
    ink.stroke(&square, 2.4, colour, true);
    let number = (1 + i % 9).to_string();
    letters.write(
        ink,
        &number,
        at - vec2(0.0, 8.0),
        &Style::new(16.0, colour).weight(0.15).centred(),
    );
}

/// Which of the marbles' colours the one on a square has.
pub fn marble_kind(cell: Cell) -> usize {
    (cell.x * 7 + cell.y * 3).unsigned_abs() as usize % MARBLES.len()
}

/// Marbles, which look dull while the player may not pick them up.
pub fn marbles(ink: &mut Ink, marbles: &[Cell], time: f32, ready: bool) {
    for cell in marbles {
        let (deep, light) = MARBLES[marble_kind(*cell)];
        let sway = (time * 3.0 + (cell.x + cell.y) as f32 * 0.9).sin();
        let at = place(cell.centre()) + vec2(0.0, 6.0);
        ink.ellipse(at + vec2(2.0, 6.0), vec2(9.0, 4.0), fade(LINE, 0.25));
        if !ready {
            ink.circle(at, 8.0, fade(deep, 0.35));
            continue;
        }
        let at = at - vec2(0.0, 1.5 + sway * 1.5);
        ink.circle(at, 10.6, LINE);
        ink.circle(at, 9.0, deep);
        ink.ellipse(at + vec2(1.0, 2.2), vec2(6.0, 4.0), mix(deep, light, 0.55));
        ink.circle(at + vec2(-3.0, -3.6), 2.7, WHITE);
    }
}

/// An ice lolly, or a hot chocolate in the snow.
pub fn treat(ink: &mut Ink, look: &Look, at: Vec2, time: f32, left: f32) {
    // It blinks before it goes.
    if left < 3.0 && (left * 5.0).fract() < 0.35 {
        return;
    }
    let bob = (time * 4.0).sin() * 3.0;
    for k in 0..8 {
        let ray = Vec2::from_angle(time * 0.8 + k as f32 / 8.0 * TAU);
        ink.line(at + ray * 23.0, at + ray * 29.0, 3.5, YOU);
    }
    ink.ellipse(at + vec2(0.0, 18.0), vec2(12.0, 4.5), fade(LINE, 0.3));
    let at = at - vec2(0.0, 2.0 + bob);
    if look.weather == Weather::Snow {
        cocoa(ink, at, time);
    } else {
        lolly(ink, at, 1.0);
    }
}

pub fn lolly(ink: &mut Ink, at: Vec2, scale: f32) {
    let stick = |ink: &mut Ink, wide: f32, colour| {
        ink.line(
            at + vec2(0.0, 8.0) * scale,
            at + vec2(0.0, 19.0) * scale,
            wide * scale,
            colour,
        );
    };
    stick(ink, 8.0, LINE);
    stick(ink, 4.4, hex(0xf0cf96));
    let bar = |grow: f32, top: f32, bottom: f32| {
        let wide = 8.5 + grow;
        [
            vec2(-wide, bottom + grow),
            vec2(-wide, top + 6.0),
            vec2(-wide * 0.72, top + 1.5 - grow),
            vec2(0.0, top - grow),
            vec2(wide * 0.72, top + 1.5 - grow),
            vec2(wide, top + 6.0),
            vec2(wide, bottom + grow),
        ]
        .map(|point| at + point * scale)
    };
    ink.convex(&bar(2.2, -17.0, 9.0), LINE);
    ink.convex(&bar(0.0, -17.0, 9.0), hex(0xff5f8f));
    ink.convex(
        &[
            at + vec2(-8.5, -3.0) * scale,
            at + vec2(8.5, -3.0) * scale,
            at + vec2(8.5, 9.0) * scale,
            at + vec2(-8.5, 9.0) * scale,
        ],
        hex(0xffc13a),
    );
    ink.line(
        at + vec2(-4.0, -11.0) * scale,
        at + vec2(-4.0, 4.0) * scale,
        2.8 * scale,
        fade(WHITE, 0.7),
    );
}

fn cocoa(ink: &mut Ink, at: Vec2, time: f32) {
    ink.ring(at + vec2(12.0, 3.0), 6.0, 7.0, LINE);
    ink.ring(at + vec2(12.0, 3.0), 6.0, 3.4, hex(0xe0525c));
    let cup = |grow: f32| {
        [
            at + vec2(-12.0 - grow, -7.0 - grow),
            at + vec2(12.0 + grow, -7.0 - grow),
            at + vec2(9.5 + grow, 13.0 + grow),
            at + vec2(-9.5 - grow, 13.0 + grow),
        ]
    };
    ink.convex(&cup(2.2), LINE);
    ink.convex(&cup(0.0), hex(0xe0525c));
    ink.ellipse(at + vec2(0.0, -7.0), vec2(12.0, 4.6), LINE);
    ink.ellipse(at + vec2(0.0, -7.0), vec2(10.0, 3.2), hex(0x7a4a2c));
    ink.circle(at + vec2(-3.0, -8.0), 2.7, WHITE);
    ink.circle(at + vec2(3.0, -7.0), 2.7, hex(0xffd3e2));
    for k in [-1.0_f32, 1.0] {
        let steam: Vec<Vec2> = (0..5)
            .map(|i| {
                let up = i as f32 * 3.5;
                at + vec2(
                    k * 4.0 + (time * 4.0 + i as f32 + k).sin() * 2.0,
                    -14.0 - up,
                )
            })
            .collect();
        ink.stroke(&steam, 2.2, fade(WHITE, 0.75), false);
    }
}
