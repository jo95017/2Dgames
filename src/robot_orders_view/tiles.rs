//! The orders as pictures on tiles, the same in the list and on the buttons.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{EMERALD, GOLD, ORANGE, SAPPHIRE, SOOT, TEAL, VIOLET, WHITE};
use crate::robot_orders::Order;
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};

pub fn colour(order: Order) -> Color {
    match order {
        Order::Up | Order::Down | Order::Left | Order::Right => SAPPHIRE,
        Order::Forward => TEAL,
        Order::TurnLeft | Order::TurnRight => VIOLET,
        Order::Repeat(_) | Order::End => ORANGE,
        Order::Call => EMERALD,
    }
}

/// A rectangle with its corners cut off.
pub fn plate(corner: Vec2, size: Vec2, cut: f32) -> [Vec2; 8] {
    let (a, b) = (corner, corner + size);
    [
        vec2(a.x + cut, a.y),
        vec2(b.x - cut, a.y),
        vec2(b.x, a.y + cut),
        vec2(b.x, b.y - cut),
        vec2(b.x - cut, b.y),
        vec2(a.x + cut, b.y),
        vec2(a.x, b.y - cut),
        vec2(a.x, a.y + cut),
    ]
}

/// A tile with an order on it. `lit` is the one that the robot is doing.
pub fn tile(ink: &mut Ink, letters: &Lettering, order: Order, corner: Vec2, size: Vec2, lit: bool) {
    let (corner, size) = if lit {
        (corner - vec2(3.0, 6.0), size + vec2(6.0, 6.0))
    } else {
        (corner, size)
    };
    let paint = if lit { GOLD } else { colour(order) };
    let under = plate(corner + vec2(0.0, 4.0), size, 8.0);
    ink.convex(&under, mix(paint, SOOT, 0.6));
    let face = plate(corner, size, 8.0);
    ink.convex(&face, paint);
    ink.crescent(&face, vec2(-0.5, -0.86), 1.0, 3.0, mix(paint, WHITE, 0.6));
    let ink_colour = if lit { SOOT } else { WHITE };
    picture(ink, letters, order, corner + size / 2.0, size.y, ink_colour);
}

/// An order's picture, `size` tall with the space round it.
pub fn picture(
    ink: &mut Ink,
    letters: &Lettering,
    order: Order,
    at: Vec2,
    size: f32,
    colour: Color,
) {
    let quarter = |turns: f32| Vec2::from_angle(turns * TAU / 4.0);
    match order {
        Order::Up | Order::Forward => arrow(ink, at, quarter(-1.0), size, colour),
        Order::Right => arrow(ink, at, quarter(0.0), size, colour),
        Order::Down => arrow(ink, at, quarter(1.0), size, colour),
        Order::Left => arrow(ink, at, quarter(2.0), size, colour),
        Order::TurnLeft => bent(ink, at, -1.0, size, colour),
        Order::TurnRight => bent(ink, at, 1.0, size, colour),
        Order::Repeat(times) => {
            round(ink, at, size, colour);
            let style = Style::new(size * 0.3, colour).weight(0.24).centred();
            let text = times.to_string();
            letters.write(ink, &text, at - vec2(0.0, size * 0.15), &style);
        }
        Order::End => {
            let point = |x: f32, y: f32| at + vec2(x, y) * size;
            let bracket = [
                point(-0.08, -0.28),
                point(0.12, -0.28),
                point(0.12, 0.28),
                point(-0.08, 0.28),
            ];
            ink.stroke(&bracket, size * 0.11, colour, false);
        }
        Order::Call => {
            let page = plate(at - vec2(0.24, 0.31) * size, vec2(0.48, 0.62) * size, 4.0);
            ink.convex(&page, colour);
            let print = if colour == WHITE { EMERALD } else { GOLD };
            let style = Style::new(size * 0.34, print).weight(0.22).centred();
            letters.write(ink, "2", at - vec2(0.0, size * 0.17), &style);
        }
    }
}

fn arrow(ink: &mut Ink, at: Vec2, way: Vec2, size: f32, colour: Color) {
    let side = way.perp();
    let point = |along: f32, across: f32| at + (way * along + side * across) * size;
    ink.convex(
        &[
            point(-0.31, -0.075),
            point(0.08, -0.075),
            point(0.08, 0.075),
            point(-0.31, 0.075),
        ],
        colour,
    );
    ink.convex(
        &[point(0.02, -0.25), point(0.34, 0.0), point(0.02, 0.25)],
        colour,
    );
}

/// An arrow that goes up and then to one side.
fn bent(ink: &mut Ink, at: Vec2, side: f32, size: f32, colour: Color) {
    let point = |x: f32, y: f32| at + vec2(x * side, y) * size;
    let path = [
        point(-0.22, 0.3),
        point(-0.22, 0.02),
        point(-0.17, -0.09),
        point(-0.06, -0.14),
        point(0.1, -0.14),
    ];
    ink.stroke(&path, size * 0.15, colour, false);
    ink.convex(
        &[point(0.06, -0.37), point(0.33, -0.14), point(0.06, 0.09)],
        colour,
    );
}

/// An arrow nearly all the way round.
fn round(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let radius = size * 0.33;
    let path: Vec<Vec2> = (0..=14)
        .map(|k| at + Vec2::from_angle(-0.9 + k as f32 / 14.0 * 5.0) * radius)
        .collect();
    ink.stroke(&path, size * 0.085, colour, false);
    let end = Vec2::from_angle(4.1);
    let tip = at + end * radius;
    let on = end.perp();
    ink.convex(
        &[
            tip + end * size * 0.15,
            tip + on * size * 0.24,
            tip - end * size * 0.15,
        ],
        colour,
    );
}
