//! The castles of boxes, their flags, and the ogre who builds them.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::gun::pole;
use super::palette::{BARK, CARDS, CREAM, GOLD, OGRE, RED, WHITE};
use super::paper::{card, cut, disc, turned};
use crate::castle_cannon::{BOX_TALL, BOX_WIDE, Castle};
use crate::shared::ink::{Ink, fade, hex, mix};

/// How the ogre feels about it all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Smug,
    Cross,
    Dismayed,
    Merry,
}

/// The card of a box, by where it stands.
pub fn paint(column: usize, row: usize) -> Color {
    CARDS[(column * 3 + row * 2) % CARDS.len()]
}

pub fn carton(ink: &mut Ink, at: Vec2, angle: f32, colour: Color) {
    let half = vec2(BOX_WIDE, BOX_TALL) / 2.0;
    card(ink, at, half - vec2(0.8, 0.8), angle, colour);
    let spot = |x: f32, y: f32| turned(at, angle, vec2(x, y) * half);
    // A strip of tape, and the edge of the lid.
    let tape = [
        spot(-0.14, -0.96),
        spot(0.14, -0.96),
        spot(0.14, 0.05),
        spot(-0.14, 0.05),
    ];
    ink.convex(&tape, mix(colour, WHITE, 0.42));
    ink.line(spot(-0.94, -0.62), spot(0.94, -0.62), 1.8, fade(BARK, 0.3));
    ink.line(spot(0.4, 0.6), spot(0.78, 0.6), 2.4, fade(BARK, 0.4));
}

/// The battlements on a column: a painted box lid.
fn battlements(ink: &mut Ink, x: f32, top: f32, colour: Color) {
    let paint = mix(colour, BARK, 0.22);
    for k in 0..3 {
        let left = x + 1.0 + 16.5 * k as f32;
        ink.rect(left, top - 9.0, 11.0, 10.0, paint);
    }
}

pub fn castle(ink: &mut Ink, castle: &Castle) {
    for (index, column) in castle.columns.iter().enumerate() {
        for row in 0..column.boxes {
            let hang = if row >= column.below {
                column.hang
            } else {
                0.0
            };
            let at = vec2(
                column.x + BOX_WIDE / 2.0,
                castle.base - (row as f32 + 0.5) * BOX_TALL - hang,
            );
            carton(ink, at, 0.0, paint(index, row));
            // A window drawn in felt pen.
            if row + 1 == column.boxes && column.boxes > 1 {
                ink.disc_above(at + vec2(0.0, 6.0), vec2(7.0, 10.0), at.y + 9.0, BARK);
            }
        }
        if column.boxes > 0 {
            battlements(ink, column.x, castle.top(column), CARDS[1]);
        }
    }
    let middle = castle.columns.len() / 2;
    let gate = &castle.columns[middle];
    if gate.boxes > 1 {
        let at = vec2(gate.x + BOX_WIDE / 2.0, castle.base - 14.0);
        ink.disc_above(at, vec2(13.0, 17.0), castle.base, BARK);
    }
}

/// The flag to hit. `reach` is how near its middle counts, and it is drawn that big.
pub fn flag(ink: &mut Ink, at: Vec2, foot: f32, reach: f32, time: f32) {
    let mast = at.x - reach * 0.8;
    pole(ink, vec2(mast, foot), vec2(mast, at.y - reach * 0.95));
    ink.circle(vec2(mast, at.y - reach * 0.98), 5.0, GOLD);

    let wave = |x: f32| 0.09 * reach * (time * 5.0 - x * 2.6).sin() * (x + 1.0);
    let edge = |y: f32| -> Vec<Vec2> {
        (0..=8)
            .map(|k| {
                let x = -0.8 + 0.2 * k as f32;
                at + vec2(x * reach, y * reach + wave(x))
            })
            .collect()
    };
    let (top, low) = (edge(-0.72), edge(0.62));
    for k in 0..8 {
        let cloth = [top[k], top[k + 1], low[k + 1], low[k]];
        let shadow = cloth.map(|corner| corner + vec2(4.0, 5.0));
        ink.convex(&shadow, fade(BARK, 0.2));
    }
    for k in 0..8 {
        let cloth = [top[k], top[k + 1], low[k + 1], low[k]];
        ink.convex(&cloth, RED);
    }
    // A target on the cloth: this is the thing to hit.
    let middle = at + vec2(0.0, wave(0.0) - 0.05 * reach);
    ink.circle(middle, reach * 0.46, WHITE);
    ink.circle(middle, reach * 0.3, RED);
    ink.circle(middle, reach * 0.14, WHITE);
}

/// The ogre, with his feet at `at`.
pub fn ogre(ink: &mut Ink, at: Vec2, size: f32, mood: Mood, time: f32) {
    let breath = 1.5 * (time * 2.2).sin();
    let jump = match mood {
        Mood::Merry => 10.0 * (time * 5.0).sin().abs(),
        Mood::Cross => 3.0 * (time * 22.0).sin().abs(),
        _ => 0.0,
    };
    let spot = |x: f32, y: f32| at + vec2(x, y - jump) * size;
    let dark = mix(OGRE, BARK, 0.25);

    for side in [-1.0, 1.0] {
        disc(
            ink,
            spot(11.0 * side, -4.0),
            vec2(12.0, 7.0) * size,
            hex(0x6b4630),
        );
    }
    disc(
        ink,
        spot(0.0, -28.0),
        vec2(26.0, 25.0 + breath * 0.4) * size,
        hex(0x7a4fa0),
    );
    ink.ellipse(
        spot(0.0, -20.0),
        vec2(16.0, 13.0) * size,
        mix(hex(0x7a4fa0), WHITE, 0.25),
    );
    for side in [-1.0, 1.0] {
        let shoulder = spot(22.0 * side, -38.0);
        let hand = match mood {
            Mood::Smug => spot(17.0 * side, -20.0),
            Mood::Cross => spot(34.0 * side, -24.0 + 4.0 * (time * 16.0).sin()),
            Mood::Dismayed => spot(24.0 * side, -76.0),
            Mood::Merry => spot(38.0 * side, -72.0 + 6.0 * (time * 9.0 + side).sin()),
        };
        ink.line(shoulder, hand, 10.0 * size, OGRE);
        ink.circle(hand, 7.0 * size, OGRE);
    }

    let head = spot(0.0, -66.0 + breath);
    let on = |x: f32, y: f32| head + vec2(x, y) * size;
    for side in [-1.0, 1.0] {
        cut(
            ink,
            &[
                on(18.0 * side, -8.0),
                on(40.0 * side, -16.0),
                on(20.0 * side, 6.0),
            ],
            dark,
        );
        cut(
            ink,
            &[
                on(9.0 * side, -18.0),
                on(15.0 * side, -34.0),
                on(17.0 * side, -13.0),
            ],
            CREAM,
        );
    }
    disc(ink, head, vec2(25.0, 22.0) * size, OGRE);
    ink.ellipse(
        on(0.0, 9.0),
        vec2(20.0, 12.0) * size,
        mix(OGRE, WHITE, 0.22),
    );
    ink.ellipse(on(0.0, 1.0), vec2(7.0, 5.0) * size, dark);

    let wide = if mood == Mood::Dismayed { 7.5 } else { 5.6 };
    for side in [-1.0, 1.0] {
        let eye = on(10.0 * side, -7.0);
        ink.circle(eye, wide * size, WHITE);
        ink.circle(eye - vec2(1.6, 0.0) * size, 2.6 * size, BARK);
        let (inner, outer) = match mood {
            Mood::Cross => (-9.0, -16.0),
            Mood::Dismayed => (-19.0, -15.0),
            _ => (-14.0, -14.0),
        };
        ink.line(
            on(4.0 * side, inner),
            on(17.0 * side, outer),
            3.2 * size,
            BARK,
        );
    }
    match mood {
        Mood::Dismayed => ink.ellipse(on(0.0, 13.0), vec2(6.0, 7.0) * size, BARK),
        Mood::Cross => {
            let frown = [on(-10.0, 16.0), on(0.0, 11.0), on(10.0, 16.0)];
            ink.stroke(&frown, 3.0 * size, BARK, false);
        }
        Mood::Smug | Mood::Merry => {
            let grin = [on(-11.0, 9.0), on(-5.0, 14.0), on(5.0, 14.0), on(11.0, 9.0)];
            ink.stroke(&grin, 3.0 * size, BARK, false);
        }
    }
    // Two teeth stick up whatever the mood.
    for side in [-1.0, 1.0] {
        ink.convex(
            &[
                on(6.0 * side - 2.5, 14.0),
                on(6.0 * side, 7.0),
                on(6.0 * side + 2.5, 14.0),
            ],
            WHITE,
        );
    }
}
