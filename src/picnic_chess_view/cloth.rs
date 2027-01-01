//! The board, which is a picnic cloth seen from straight above, and every mark made on it.
//! None of the marks is told by its colour alone.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    CORAL, CRIMSON, CRUST, GOLD, GRAPE, JADE, PAPER, PLUM, SOOT, STRAW, WHITE, disc, pen,
};
use super::table::pie;
use crate::picnic_chess::{Square, file, row};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

/// Width of a square, and the top left corner of the board.
pub const SQUARE: f32 = 80.0;
pub const CORNER: Vec2 = vec2(38.0, 30.0);
/// Size of a piece, against one that fills its square.
pub const STANDING: f32 = 0.79;

pub fn corner(at: Square) -> Vec2 {
    CORNER + vec2(file(at) as f32, 7.0 - row(at) as f32) * SQUARE
}

/// The middle of a square in the picture.
pub fn middle(at: Square) -> Vec2 {
    corner(at) + Vec2::splat(SQUARE / 2.0)
}

/// Where a piece has its feet.
pub fn foot(at: Square) -> Vec2 {
    corner(at) + vec2(SQUARE / 2.0, SQUARE - 1.5)
}

/// The square under a place in the picture.
pub fn square_at(at: Vec2) -> Option<Square> {
    let place = ((at - CORNER) / SQUARE).floor();
    let on = 0.0..8.0;
    (on.contains(&place.x) && on.contains(&place.y))
        .then_some(((7.0 - place.y) * 8.0 + place.x) as Square)
}

/// The evening behind everything: one low sun, with the sky in rings round it.
pub fn evening(ink: &mut Ink, sun: Vec2) {
    let rings = [
        (104.0, hex(0xffc048)),
        (176.0, hex(0xf88448)),
        (262.0, hex(0xd84c5c)),
        (366.0, hex(0xa2367a)),
        (490.0, hex(0x782c82)),
        (640.0, hex(0x5a2478)),
        (830.0, hex(0x441c66)),
        (1_500.0, hex(0x341454)),
    ];
    ink.target(sun, &rings);
}

/// The board with nobody on it, which keeps still.
pub fn board(ink: &mut Ink, letters: &Lettering) {
    let size = SQUARE * 8.0;
    ink.rect(
        CORNER.x - 4.0,
        CORNER.y - 2.0,
        size + 18.0,
        size + 18.0,
        fade(SOOT, 0.45),
    );
    ink.rect(
        CORNER.x - 9.0,
        CORNER.y - 9.0,
        size + 18.0,
        size + 18.0,
        CRUST,
    );
    ink.rect(
        CORNER.x - 9.0,
        CORNER.y - 9.0,
        size + 18.0,
        3.0,
        mix(CRUST, WHITE, 0.6),
    );
    ink.rect(CORNER.x - 4.0, CORNER.y - 4.0, size + 8.0, size + 8.0, PLUM);
    ink.rect(CORNER.x, CORNER.y, size, size, STRAW);
    for at in (0..64).filter(|&at| (file(at) + row(at)) % 2 == 0) {
        let place = corner(at);
        ink.rect(place.x, place.y, SQUARE, SQUARE, JADE);
    }
    let style = Style::new(12.0, PAPER).weight(0.18).centred().light();
    for k in 0..8 {
        let along = SQUARE * (k as f32 + 0.5);
        let letter = char::from(b'A' + k as u8).to_string();
        let below = CORNER + vec2(along, size + 15.0);
        letters.write(ink, &letter, below, &style);
        let beside = CORNER + vec2(-20.0, size - along - 6.0);
        letters.write(ink, &(k + 1).to_string(), beside, &style);
    }
}

/// The side whose turn it is has the edge of the board lit, with arrows pointing inwards.
pub fn turn(ink: &mut Ink, romans: bool) {
    let size = SQUARE * 8.0;
    let (y, up) = if romans {
        (CORNER.y + size + 6.5, -1.0)
    } else {
        (CORNER.y - 6.5, 1.0)
    };
    ink.rect(CORNER.x - 9.0, y - 3.5, size + 18.0, 7.0, GOLD);
    for k in 0..4 {
        let x = CORNER.x + size * (0.125 + 0.25 * k as f32);
        let arrow = [
            vec2(x - 11.0, y + 2.0),
            vec2(x + 11.0, y + 2.0),
            vec2(x, y + 11.0 * up),
        ];
        ink.convex(&arrow, GOLD);
    }
}

fn frame(ink: &mut Ink, at: Square, inset: f32, width: f32, colour: Color) {
    let place = corner(at) + Vec2::splat(inset);
    let side = SQUARE - 2.0 * inset;
    let points = [
        place,
        place + vec2(side, 0.0),
        place + vec2(side, side),
        place + vec2(0.0, side),
    ];
    ink.stroke(&points, width, colour, true);
}

/// The last move: footprints where it began, and a double line where it ended.
pub fn last(ink: &mut Ink, from: Square, to: Square) {
    for at in [from, to] {
        let place = corner(at);
        ink.rect(place.x, place.y, SQUARE, SQUARE, fade(hex(0xffa83c), 0.5));
    }
    frame(ink, to, 2.5, 2.0, fade(PLUM, 0.7));
    frame(ink, to, 6.5, 1.2, fade(PLUM, 0.5));
    let way = (middle(to) - middle(from)).normalize_or(vec2(0.0, -1.0));
    for (k, side) in [-1.0, 1.0, -1.0].into_iter().enumerate() {
        let sole = middle(from) + way * (20.0 * k as f32 - 20.0) + way.perp() * 9.0 * side;
        let points = disc(Vec2::ZERO, vec2(8.0, 4.6), 9);
        let points: Vec<Vec2> = points.iter().map(|&p| sole + way.rotate(p)).collect();
        ink.convex(&points, fade(PLUM, 0.62));
        let heel = disc(sole - way * 11.0, vec2(3.6, 3.6), 7);
        ink.convex(&heel, fade(PLUM, 0.62));
    }
}

/// The square that the keys are on, or the mouse: four gold corners.
pub fn pointed(ink: &mut Ink, at: Square, off: f32, bold: bool) {
    let place = corner(at) + vec2(off, 0.0);
    let (wide, long) = if bold { (5.0, 23.0) } else { (3.2, 16.0) };
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
        let (dx, dy) = (1.0 - 2.0 * x, 1.0 - 2.0 * y);
        let tip = place + vec2(x, y) * SQUARE + vec2(dx, dy) * 3.0;
        let points = [tip + vec2(long * dx, 0.0), tip, tip + vec2(0.0, long * dy)];
        ink.stroke(&points, wide + 3.0, SOOT, false);
        ink.stroke(&points, wide, GOLD, false);
    }
}

/// The square that the piece in the hand came from.
pub fn picked(ink: &mut Ink, at: Square) {
    let place = corner(at);
    ink.rect(place.x, place.y, SQUARE, SQUARE, hex(0xffe060));
    frame(ink, at, 3.0, 4.0, GRAPE);
}

/// Somewhere that the piece in the hand can go: a clean plate.
pub fn plate(ink: &mut Ink, at: Vec2, size: f32) {
    ink.ellipse(
        at + vec2(1.5, 3.0) * size,
        Vec2::splat(15.0 * size),
        fade(SOOT, 0.35),
    );
    ink.circle(at, 15.0 * size, WHITE);
    ink.ring(at, 9.0 * size, 2.0 * size, mix(WHITE, GRAPE, 0.4));
}

/// Somewhere that it can go and take something: teeth all round the square, and a pie.
pub fn treat(ink: &mut Ink, corner: Vec2, side: f32) {
    for k in 0..4 {
        let turn = Vec2::from_angle(PI / 2.0 * k as f32);
        let middle = corner + Vec2::splat(side / 2.0);
        for t in [-0.375, -0.125, 0.125, 0.375] {
            let tooth = [(t - 0.11, -0.5), (t + 0.11, -0.5), (t, -0.37)]
                .map(|(x, y)| middle + turn.rotate(vec2(x, y) * side));
            ink.convex(&tooth, CRIMSON);
        }
    }
}

/// The pie that goes with [`treat`], over whoever stands there.
pub fn slice(ink: &mut Ink, corner: Vec2, side: f32, time: f32) {
    let at = corner + vec2(side * 0.83, side * 0.27);
    ink.circle(at - vec2(0.0, side * 0.06), side * 0.17, SOOT);
    ink.circle(at - vec2(0.0, side * 0.06), side * 0.145, WHITE);
    pie(
        &mut pen(ink, at + vec2(0.0, side * 0.02), side * 0.0068),
        time,
    );
}

/// A badge with an exclamation mark, for a king in check or a piece about to be lost.
pub fn alarm(ink: &mut Ink, at: Square, time: f32) {
    let place = corner(at) + vec2(SQUARE - 12.0, 13.0);
    let size = 1.0 + 0.08 * (time * 6.0).sin();
    let star: Vec<Vec2> = (0..20)
        .map(|k| {
            let reach = if k % 2 == 0 { 19.0 } else { 13.5 };
            place + Vec2::from_angle(k as f32 / 20.0 * 2.0 * PI) * reach * size
        })
        .collect();
    for k in 0..20 {
        ink.convex(&[place, star[k], star[(k + 1) % 20]], SOOT);
    }
    ink.circle(place, 14.0 * size, CORAL);
    let bang = [(-3.4, -9.5), (3.4, -9.5), (1.9, 3.0), (-1.9, 3.0)];
    ink.convex(&bang.map(|(x, y)| place + vec2(x, y) * size), WHITE);
    ink.circle(place + vec2(0.0, 7.4) * size, 2.7, WHITE);
}

/// Under a king in check: his square goes red, with lines that close in on him.
pub fn check(ink: &mut Ink, at: Square, time: f32) {
    let place = corner(at);
    ink.rect(place.x, place.y, SQUARE, SQUARE, CRIMSON);
    for k in 0..3 {
        let t = (time * 0.5 + k as f32 / 3.0).fract();
        frame(ink, at, 2.0 + 26.0 * t, 3.0, fade(GOLD, 1.0 - t));
    }
}

/// A move that was warned of, in dashes, from where it began to where it would end.
pub fn doubtful(ink: &mut Ink, from: Square, to: Square, time: f32) {
    let (a, b) = (middle(from), middle(to));
    let long = a.distance(b);
    let way = (b - a) / long;
    let mut along = 8.0 + 20.0 * (time * 0.8).fract();
    while along < long - 16.0 {
        let dash = [a + way * along, a + way * (along + 10.0)];
        ink.line(dash[0], dash[1], 9.0, SOOT);
        ink.line(dash[0], dash[1], 5.0, GOLD);
        along += 20.0;
    }
    let head = |back: f32, half: f32| {
        [
            b + way * (6.0 + back * 0.3),
            b - way * (16.0 + back * 0.4) + way.perp() * half,
            b - way * (16.0 + back * 0.4) - way.perp() * half,
        ]
    };
    ink.convex(&head(6.0, 17.0), SOOT);
    ink.convex(&head(0.0, 11.0), GOLD);
}

/// A cross on a square that somebody could not go to.
pub fn refused(ink: &mut Ink, at: Square, age: f32) {
    let place = middle(at);
    let size = 20.0 * (1.0 - (-age * 18.0).exp());
    for (width, colour) in [(14.0, SOOT), (8.5, CORAL)] {
        for way in [vec2(1.0, 1.0), vec2(1.0, -1.0)] {
            ink.line(place - way * size, place + way * size, width, colour);
        }
    }
}

/// The far side, for a pawn to race to: a row of chequered flags.
pub fn finish(ink: &mut Ink, time: f32) {
    for k in 0..8 {
        let at = CORNER + vec2(SQUARE * k as f32 + 6.0, 24.0);
        ink.line(at, at - vec2(0.0, 23.0), 3.0, SOOT);
        let wave = 1.5 * (time * 2.0 + k as f32).sin();
        for x in 0..4 {
            for y in 0..2 {
                let colour = if (x + y) % 2 == 0 { WHITE } else { SOOT };
                let (left, top) = (7.0 * x as f32, 6.0 * y as f32);
                let sway = |x: f32| wave * x / 28.0;
                let points = [
                    at + vec2(left + 1.0, top - 23.0 + sway(left)),
                    at + vec2(left + 8.0, top - 23.0 + sway(left + 7.0)),
                    at + vec2(left + 8.0, top - 17.0 + sway(left + 7.0)),
                    at + vec2(left + 1.0, top - 17.0 + sway(left)),
                ];
                ink.convex(&points, colour);
            }
        }
    }
}

/// Rings round whoever must be caught.
pub fn target(ink: &mut Ink, at: Square, time: f32) {
    let size = 1.0 + 0.05 * (time * 2.4).sin();
    for (radius, colour) in [
        (38.0, CRIMSON),
        (31.0, WHITE),
        (24.0, CRIMSON),
        (17.0, WHITE),
    ] {
        ink.circle(middle(at), radius * size, colour);
    }
}
