//! The picnic: one long trestle table beside the board, where everybody who is taken finds a
//! seat and a dish. Romans sit down its left side and barbarians down its right, so whoever
//! has taken more can be seen at once.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    BERRY, CHEESE, CORAL, CREAM, CRIMSON, CRUST, EYE, GILT, GRAPE, LEAF, MINT, Nest, PAPER,
    PEACOCK, SOOT, WHITE, WOOD, disc, pen, spots,
};
use crate::picnic_chess::{Kind, Side};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::model::Pen;

/// Size of somebody at the table, against one unit of a square.
pub const SEATED: f32 = 0.62;
const PITCH: f32 = 54.0;
const MIDDLE: f32 = 986.0;

/// Where the table is, and how many sit along each side of it in each of two rows.
#[derive(Debug, Clone, Copy)]
pub struct Table {
    /// Its far edge.
    pub top: f32,
    pub rows: usize,
}

/// Beside a game, and beside a lesson, where there are fewer to seat.
pub const LONG: Table = Table {
    top: 192.0,
    rows: 8,
};
pub const SHORT: Table = Table {
    top: 404.0,
    rows: 4,
};

/// A place to sit: how far from the table, and how far down it.
pub type Seat = (usize, usize);

impl Table {
    /// A seat for each, in the order that they came, so that nobody ever has to move. Pawns sit
    /// at the back, and their betters next to the table, for as long as there is room.
    pub fn seats(&self, guests: &[Kind]) -> Vec<Seat> {
        let mut rows = [0, 0];
        guests
            .iter()
            .map(|&kind| {
                let liked = usize::from(kind == Kind::Pawn);
                let back = if rows[liked] < self.rows {
                    liked
                } else {
                    1 - liked
                };
                let seat = (back, rows[back]);
                rows[back] += 1;
                seat
            })
            .collect()
    }

    /// Where somebody in a seat has their feet.
    pub fn place(&self, side: Side, (back, down): Seat) -> Vec2 {
        let out = 166.0 + 62.0 * back as f32 + 3.0 * down as f32;
        let sign = if side == Side::Romans { -1.0 } else { 1.0 };
        let y = self.top + 50.0 + PITCH * down as f32 - 8.0 * back as f32;
        vec2(MIDDLE + sign * out, y)
    }

    fn dish(&self, side: Side, (back, down): Seat) -> Vec2 {
        let out = 106.0 - 46.0 * back as f32 + 2.4 * down as f32;
        let sign = if side == Side::Romans { -1.0 } else { 1.0 };
        let y = self.top + 36.0 + PITCH * down as f32 - 8.0 * back as f32;
        vec2(MIDDLE + sign * out, y)
    }

    fn bottom(&self) -> f32 {
        self.top + 20.0 + PITCH * self.rows as f32
    }

    /// The table with nobody at it, which keeps still.
    pub fn draw(&self, ink: &mut Ink) {
        for side in [Side::Romans, Side::Barbarians] {
            for down in 0..self.rows {
                for back in [1, 0] {
                    stool(&mut pen(ink, self.place(side, (back, down)), 1.0));
                }
            }
        }
        let (top, bottom) = (self.top, self.bottom());
        let edge = |y: f32| 126.0 + 24.0 * (y - top) / (LONG.bottom() - LONG.top);
        let band = |from: f32, to: f32, low: f32, high: f32| {
            [(from, low), (to, low), (to, high), (from, high)]
                .map(|(share, y)| vec2(MIDDLE + edge(y) * share, y))
        };
        ink.convex(
            &band(-1.05, 1.09, top + 14.0, bottom + 22.0),
            fade(SOOT, 0.4),
        );
        for side in [-0.8, 0.8] {
            let x = MIDDLE + edge(bottom) * side;
            let legs = [
                vec2(x - 9.0, bottom),
                vec2(x + 9.0, bottom),
                vec2(x + 5.0, bottom + 26.0),
                vec2(x - 5.0, bottom + 26.0),
            ];
            ink.convex(&legs, mix(WOOD, SOOT, 0.3));
        }
        // The cloth hangs over the near end.
        ink.convex(&band(-1.0, 1.0, top, bottom + 13.0), mix(PAPER, GRAPE, 0.3));
        ink.convex(&band(-1.0, 1.0, top, bottom), PAPER);
        ink.convex(&band(-1.0, -0.9, top, bottom + 13.0), CRIMSON);
        ink.convex(
            &band(0.9, 1.0, top, bottom + 13.0),
            mix(CRIMSON, SOOT, 0.25),
        );
        ink.convex(&band(-0.9, 0.9, top, top + 7.0), CORAL);
        // A runner of checks down the middle, and a plate for everybody who may come.
        let checks = self.rows * 2 + 1;
        let high = (bottom - top - 7.0) / checks as f32;
        for k in 0..checks {
            let y = top + 7.0 + high * k as f32;
            let (left, right) = if k % 2 == 0 {
                (-0.17, 0.0)
            } else {
                (0.0, 0.17)
            };
            ink.convex(&band(left, right, y, y + high), mix(PAPER, CORAL, 0.38));
        }
        for side in [Side::Romans, Side::Barbarians] {
            for down in 0..self.rows {
                for back in [1, 0] {
                    plate(&mut pen(ink, self.dish(side, (back, down)), 0.95));
                }
            }
        }
        for k in (0..self.rows).step_by(2) {
            let y = top + 50.0 + PITCH * k as f32;
            let at = vec2(MIDDLE, y + 6.0);
            if k % 4 == 0 {
                jug(&mut pen(ink, at, 1.0));
            } else {
                flowers(&mut pen(ink, at, 1.0));
            }
        }
    }

    /// The dishes: one for each who sits there.
    pub fn serve(&self, ink: &mut Ink, side: Side, seats: &[(Seat, usize, f32)], time: f32) {
        for &(seat, order, here) in seats {
            let mut at = self.dish(side, seat);
            // It lands with a wobble.
            at.y -= 46.0 * (1.0 - here) * (1.0 - here);
            helping(&mut pen(ink, at, 0.95), order, time);
        }
    }
}

/// How many kinds of dish there are.
pub const DISHES: usize = 8;

fn stool(pen: &mut Pen) {
    pen.plain(
        &[(-15.0, 0.0), (15.0, 0.0), (17.0, -17.0), (-17.0, -17.0)],
        mix(WOOD, SOOT, 0.55),
    );
    pen.flat(&disc(Vec2::ZERO, vec2(20.0, 6.5), 12), WOOD);
}

fn plate(pen: &mut Pen) {
    pen.dot(vec2(1.5, -2.0), vec2(21.0, 9.5), fade(GRAPE, 0.4));
    pen.flat(&disc(Vec2::ZERO, vec2(20.0, 9.0), 14), WHITE);
    pen.dot(vec2(0.0, -0.4), vec2(13.0, 5.2), mix(WHITE, GRAPE, 0.16));
}

fn jug(pen: &mut Pen) {
    pen.dot(vec2(3.0, 0.0), vec2(15.0, 5.0), fade(GRAPE, 0.4));
    pen.rope(
        &spots(&[(10.0, 24.0), (20.0, 22.0), (18.0, 10.0), (9.0, 8.0)]),
        |_| 4.0,
        PEACOCK,
    );
    let body = [
        (-9.0, 0.0),
        (9.0, 0.0),
        (13.0, 11.0),
        (7.0, 24.0),
        (9.0, 33.0),
        (-10.0, 33.0),
        (-7.0, 24.0),
        (-13.0, 11.0),
    ];
    for part in [&body[..4], &body[3..7]] {
        pen.cut(part, PEACOCK);
    }
    pen.cut(&[body[0], body[3], body[6], body[7]], PEACOCK);
    pen.line(&[(-11.5, 15.0), (11.5, 15.0)], 3.0, PAPER);
}

fn flowers(pen: &mut Pen) {
    pen.dot(vec2(3.0, 0.0), vec2(14.0, 5.0), fade(GRAPE, 0.4));
    for (x, y) in [(-10.0, 24.0), (0.0, 31.0), (10.0, 25.0)] {
        pen.line(&[(0.0, 10.0), (x, y)], 2.4, LEAF);
    }
    pen.cut(&[(-7.0, 0.0), (7.0, 0.0), (9.0, 15.0), (-9.0, 15.0)], BERRY);
    for (x, y, colour) in [
        (-10.0, 24.0, CHEESE),
        (0.0, 31.0, CORAL),
        (10.0, 25.0, CHEESE),
    ] {
        pen.ball(vec2(x, y), vec2(7.0, 6.4), colour);
        pen.dot(vec2(x, y), vec2(2.4, 2.4), BERRY);
    }
}

/// One of the dishes, 40 units wide, for a plate that is there already.
fn helping(pen: &mut Pen, kind: usize, time: f32) {
    match kind % DISHES {
        0 => pie(pen, time),
        1 => {
            // Cheese, with a hole or two.
            pen.cut(
                &[(-14.0, 0.0), (12.0, -3.0), (12.0, 10.0), (-14.0, 11.0)],
                CHEESE,
            );
            pen.cut(
                &[(-14.0, 11.0), (12.0, 10.0), (3.0, 19.0)],
                mix(CHEESE, WHITE, 0.45),
            );
            for (x, y) in [(-6.0, 5.0), (5.0, 3.0), (1.0, 7.0)] {
                pen.dot(vec2(x, y), vec2(2.4, 2.0), mix(CHEESE, CRUST, 0.9));
            }
        }
        2 => {
            // Jelly, which is never quite still.
            let lean = 1.4 * (time * 3.0).sin();
            pen.cut(
                &[
                    (-14.0, 0.0),
                    (14.0, 0.0),
                    (10.0 + lean, 16.0),
                    (4.0 + lean, 20.0),
                    (-4.0 + lean, 20.0),
                    (-10.0 + lean, 16.0),
                ],
                BERRY,
            );
            pen.dot(vec2(-4.0 + lean, 15.0), vec2(3.0, 2.0), WHITE);
            pen.dot(vec2(lean, 22.0), vec2(3.4, 3.4), CORAL);
        }
        3 => {
            // Sausages, in a heap.
            for (x, y) in [(-5.0, 3.0), (5.0, 4.0), (0.0, 9.0)] {
                pen.rope(
                    &spots(&[(x - 9.0, y - 1.0), (x, y + 1.5), (x + 9.0, y)]),
                    |_| 8.0,
                    mix(CRUST, BERRY, 0.45),
                );
            }
        }
        4 => {
            for (x, y) in [
                (-8.0, 4.0),
                (0.0, 3.0),
                (8.0, 4.0),
                (-4.0, 10.0),
                (4.0, 10.0),
                (0.0, 16.0),
            ] {
                pen.ball(vec2(x, y), vec2(5.4, 5.4), mix(GRAPE, BERRY, 0.4));
            }
            pen.line(&[(0.0, 19.0), (4.0, 25.0)], 2.2, LEAF);
        }
        5 => {
            // A cake in two storeys.
            pen.cut(
                &[(-14.0, 0.0), (14.0, 0.0), (14.0, 9.0), (-14.0, 9.0)],
                CORAL,
            );
            pen.cut(&[(-9.0, 9.0), (9.0, 9.0), (9.0, 17.0), (-9.0, 17.0)], CREAM);
            pen.line(&[(-14.0, 8.0), (14.0, 8.0)], 3.0, WHITE);
            pen.dot(vec2(0.0, 19.5), vec2(3.4, 3.4), CRIMSON);
        }
        6 => {
            // A fish, which was not asked.
            let fish = [
                (-15.0, 5.0),
                (-4.0, 0.0),
                (8.0, 3.0),
                (8.0, 8.0),
                (-4.0, 11.0),
            ];
            pen.cut(&fish, mix(MINT, GRAPE, 0.35));
            pen.cut(
                &[(7.0, 5.5), (16.0, 0.0), (16.0, 11.0)],
                mix(MINT, GRAPE, 0.5),
            );
            pen.dot(vec2(-8.5, 6.6), vec2(2.4, 2.4), WHITE);
            pen.dot(vec2(-8.9, 6.6), vec2(1.2, 1.2), EYE);
        }
        _ => {
            // Bread, with three cuts across the top.
            pen.form(&disc(vec2(0.0, 7.0), vec2(16.0, 8.5), 12), CRUST);
            for x in [-7.0, 0.0, 7.0] {
                pen.line(&[(x - 2.0, 11.0), (x + 2.0, 6.0)], 2.2, CREAM);
            }
        }
    }
}

/// One of the dishes on a plate of its own.
pub fn dish(pen: &mut Pen, kind: usize, time: f32) {
    plate(pen);
    helping(pen, kind, time);
}

/// The pie that all of this is about, with steam, 40 units wide.
pub fn pie(pen: &mut Pen, time: f32) {
    pen.cut(
        &[(-16.0, 9.0), (16.0, 9.0), (12.0, -1.0), (-12.0, -1.0)],
        GILT,
    );
    let lid: Vec<Vec2> = (0..=8)
        .map(|k| vec2(0.0, 9.0) + Vec2::from_angle(k as f32 / 8.0 * PI) * vec2(17.0, 10.0))
        .collect();
    pen.form(&lid, CRUST);
    for x in [-7.0, 0.0, 7.0] {
        pen.line(&[(x, 11.0), (x * 0.6, 16.0)], 2.0, BERRY);
    }
    pen.line(&[(-17.0, 9.0), (17.0, 9.0)], 3.4, mix(CRUST, WHITE, 0.45));
    for k in 0..2 {
        let t = (time * 0.35 + 0.5 * k as f32).fract();
        let at = vec2(
            -5.0 + 10.0 * k as f32 + 2.0 * (t * TAU).sin(),
            21.0 + 12.0 * t,
        );
        let size = 2.6 * (t * PI).sin();
        pen.dot(at, vec2(size, size * 1.3), fade(WHITE, 0.8));
    }
}

/// The goose at the head of the table, who was not asked either. `gape` is how wide its beak
/// is open, from 0 to 1, and `colour` is that of its napkin.
pub fn goose(pen: &mut Pen, gape: f32, look: f32, time: f32, colour: Color) {
    let sway = 2.0 * (time * 1.3).sin();
    let body = disc(vec2(0.0, 12.0), vec2(34.0, 24.0), 16);
    pen.bold(&body, WHITE);
    let neck = [
        vec2(0.0, 22.0),
        vec2(-5.0, 44.0),
        vec2(sway, 62.0),
        vec2(sway + 2.0 * look, 74.0),
    ];
    pen.rope(&neck, |t| 20.0 - 5.0 * t, WHITE);
    let head = vec2(sway + 2.0 * look, 78.0);
    pen.form(&disc(head, vec2(13.5, 12.0), 13), WHITE);
    let way = if look < 0.0 { -1.0 } else { 1.0 };
    let beak = |y: f32, tip: f32, low: f32| {
        [(7.0, y), (29.0, tip), (8.0, low)].map(|(x, y)| (head.x + x * way, head.y + y))
    };
    pen.cut(
        &beak(-2.0, -5.0 - 12.0 * gape, -8.0),
        mix(CRUST, CRIMSON, 0.5),
    );
    pen.cut(&beak(5.0, -1.0 + 7.0 * gape, -3.0), CRUST);
    for side in [-1.0, 1.0] {
        let eye = head + vec2(3.0 * way + 4.0 * side, 4.5);
        pen.dot(eye, vec2(3.9, 4.6), mix(WHITE, GRAPE, 0.2));
        pen.dot(eye + vec2(1.2 * look, 0.0), vec2(1.9, 2.4), EYE);
    }
    pen.cut(
        &[
            (-15.0, 38.0),
            (13.0, 38.0),
            (16.0, 8.0),
            (-1.0, 0.0),
            (-18.0, 8.0),
        ],
        colour,
    );
    pen.line(&[(-14.0, 37.0), (12.0, 37.0)], 5.0, mix(colour, WHITE, 0.4));
}
