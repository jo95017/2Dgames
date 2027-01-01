//! The orders as pictures, the same in the list, on the buttons and on the dial.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{AMBER, CREAM, ROSE, SOOT, TEAL, VIOLET, WHITE};
use super::patio::way;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Align, Lettering, Style};
use crate::snail_trail::Order;

/// Each kind has its own colour, and its own shape.
pub fn colour(order: Order) -> Color {
    match order {
        Order::Forward(_) => TEAL,
        Order::Left(_) => mix(AMBER, SOOT, 0.12),
        Order::Right(_) => ROSE,
        Order::Repeat(_) | Order::End => VIOLET,
    }
}

/// A line with a point at its end.
pub fn arrow(ink: &mut Ink, from: Vec2, to: Vec2, wide: f32, colour: Color) {
    let along = (to - from).normalize_or_zero();
    let neck = to - along * wide * 2.3;
    ink.line(from, neck + along * 0.5, wide, colour);
    head(ink, to, along, wide * 1.7, colour);
}

/// The point of an arrow.
pub fn head(ink: &mut Ink, tip: Vec2, along: Vec2, size: f32, colour: Color) {
    let side = along.perp() * size;
    let back = tip - along * size * 1.4;
    ink.convex(&[tip, back + side, back - side], colour);
}

/// A slice of a circle, from one way round to another, in degrees clockwise from straight up.
pub fn slice(ink: &mut Ink, at: Vec2, radius: f32, from: f32, sweep: f32, colour: Color) {
    // No piece is more than a quarter, so that each is without hollows.
    let pieces = (sweep.abs() / 90.0).ceil().max(1.0);
    let each = sweep / pieces;
    for piece in 0..pieces as usize {
        let begin = from + each * piece as f32;
        let mut points = vec![at];
        let count = (each.abs() / 9.0).ceil().max(1.0);
        points.extend(
            (0..=count as usize).map(|k| at + way(begin + each * k as f32 / count) * radius),
        );
        ink.convex(&points, colour);
    }
}

/// An arc with a point at its end, which shows how far something turns.
pub fn arc(ink: &mut Ink, at: Vec2, radius: f32, from: f32, sweep: f32, wide: f32, colour: Color) {
    let back = (wide * 2.0 / radius).to_degrees().min(sweep.abs() * 0.6) * sweep.signum();
    let count = (sweep.abs() / 9.0).ceil().max(2.0) as usize;
    let points: Vec<Vec2> = (0..=count)
        .map(|k| at + way(from + (sweep - back) * k as f32 / count as f32) * radius)
        .collect();
    ink.stroke(&points, wide, colour, false);
    let tip = at + way(from + sweep) * radius;
    let along = (tip - at - way(from + sweep - back) * radius).normalize_or_zero();
    head(ink, tip + along * wide * 0.3, along, wide * 1.45, colour);
}

/// A turn: straight on is a faint line, and the slice between is what the snail turns. It is
/// as large as fits in a square with sides twice `half`. `sweep` is clockwise.
pub fn turn(ink: &mut Ink, middle: Vec2, half: f32, sweep: f32, colour: Color) {
    let bends = (0..=8).map(|k| way(sweep * k as f32 / 8.0));
    let (low, high) = bends.fold((Vec2::ZERO, Vec2::ZERO), |(low, high), to| {
        (low.min(to), high.max(to))
    });
    let radius = (half * 2.0 / (high - low).max_element()).min(half * 1.8);
    let at = middle - (low + high) / 2.0 * radius;
    slice(ink, at, radius * 0.72, 0.0, sweep, fade(colour, 0.5));
    ink.line(at, at - vec2(0.0, radius), half * 0.15, fade(colour, 0.8));
    arrow(ink, at, at + way(sweep) * radius, half * 0.3, colour);
    ink.circle(at, half * 0.2, colour);
}

/// Round and round.
pub fn round(ink: &mut Ink, at: Vec2, radius: f32, colour: Color) {
    arc(ink, at, radius, 40.0, 300.0, radius * 0.3, colour);
}

/// A number of degrees, with its little ring. Returns its width.
pub fn degrees(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style) -> f32 {
    let ring = style.size * 0.15;
    let all = letters.width(text, style) + ring * 3.0;
    let left = match style.align {
        Align::Left => at.x,
        Align::Centre => at.x - letters.width(text, style) / 2.0,
        Align::Right => at.x - all,
    };
    let plain = Style {
        align: Align::Left,
        ..*style
    };
    let wide = letters.write(ink, text, vec2(left, at.y), &plain);
    ink.ring(
        vec2(left + wide + ring * 1.9, at.y + ring * 1.1),
        ring,
        style.size * 0.09,
        style.colour,
    );
    all
}

/// The picture of an order at the left of a place `wide` across and `high` tall.
pub fn picture(ink: &mut Ink, order: Order, corner: Vec2, wide: f32, high: f32, paint: Color) {
    let middle = corner + vec2(high * 0.5, high * 0.5);
    match order {
        Order::Forward(long) => {
            // As many pieces as there are steps.
            let piece = (wide / 9.6).min(high * 0.62);
            let y = middle.y;
            let end = corner.x + 6.0 + piece * f32::from(long);
            for k in 0..long {
                let x = corner.x + 6.0 + piece * f32::from(k);
                let last = k + 1 == long;
                let wide = if last { piece * 0.5 } else { piece - 2.2 };
                ink.rect(x, y - high * 0.11, wide, high * 0.22, paint);
            }
            head(ink, vec2(end + 2.0, y), vec2(1.0, 0.0), high * 0.25, paint);
        }
        Order::Left(angle) => turn(ink, middle, high * 0.5, -f32::from(angle), paint),
        Order::Right(angle) => turn(ink, middle, high * 0.5, f32::from(angle), paint),
        Order::Repeat(_) => round(ink, middle, high * 0.27, paint),
        Order::End => {
            // Back up to the top.
            let (x, y) = (corner.x + high * 0.34, middle.y + high * 0.16);
            ink.line(vec2(x + high * 0.55, y), vec2(x, y), high * 0.12, paint);
            arrow(
                ink,
                vec2(x, y + high * 0.06),
                vec2(x, y - high * 0.5),
                high * 0.12,
                paint,
            );
        }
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

/// The name of a key, on a little white cap with its middle at `at`.
pub fn cap(ink: &mut Ink, letters: &Lettering, key: &str, at: Vec2, size: f32) {
    let style = Style::new(size, SOOT).weight(0.2).centred().lightest();
    let wide = (letters.width(key, &style) + size * 0.9).max(size * 1.75);
    let high = size * 1.7;
    let corner = at - vec2(wide, high) / 2.0;
    ink.convex(
        &plate(corner + vec2(0.0, 1.8), vec2(wide, high), 2.5),
        mix(CREAM, SOOT, 0.55),
    );
    ink.convex(&plate(corner, vec2(wide, high), 2.5), WHITE);
    letters.write(ink, key, vec2(at.x, at.y - size / 2.0), &style);
}
