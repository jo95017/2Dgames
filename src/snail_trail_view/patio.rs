//! The paving that the snail paints, the chalk that he copies, and his silver trail.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    CLAY, CLAY_TOO, CREAM, GOLD, GROUT, KERB, PINK, PLUM, SILVER, SLATE, SOOT, WHITE,
};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::snail_trail::{FIELD, Picture};

/// How long a step is, and where the paving's top left corner is.
pub const SIDE: f32 = 52.0;
pub const CORNER: Vec2 = vec2(34.0, 84.0);
/// The kerb round the paving.
const KERB_WIDE: Vec2 = vec2(22.0, 18.0);

pub type Line = (Vec2, Vec2);

/// Part of the trail, and whether it is off the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    pub from: Vec2,
    pub to: Vec2,
    pub astray: bool,
}

/// Where a place on the paving is in the picture.
pub fn place(at: Vec2) -> Vec2 {
    CORNER + at * SIDE
}

/// One step that way, in degrees clockwise from straight up.
pub fn way(facing: f32) -> Vec2 {
    let (sin, cos) = facing.to_radians().sin_cos();
    vec2(sin, -cos)
}

/// The lines of a picture, each of them once.
pub fn once(lines: &[Line]) -> Vec<Line> {
    let close = |a: Vec2, b: Vec2| a.distance(b) < 0.01;
    let mut kept: Vec<Line> = Vec::new();
    for &(a, b) in lines {
        let known = kept
            .iter()
            .any(|&(c, d)| (close(a, c) && close(b, d)) || (close(a, d) && close(b, c)));
        if !known {
            kept.push((a, b));
        }
    }
    kept
}

/// Cuts a line of the trail into what is on the picture and what is not.
pub fn stretches(picture: &Picture, (from, to): Line) -> Vec<Stretch> {
    /// How finely it is looked into, in steps.
    const FINE: f32 = 0.25;
    let whole = |astray| vec![Stretch { from, to, astray }];
    if picture.holds(from, to) {
        return whole(false);
    }
    let count = (from.distance(to) / FINE).ceil().max(1.0) as usize;
    let at = |k: usize| from.lerp(to, k as f32 / count as f32);
    let mut cut: Vec<Stretch> = Vec::new();
    for k in 0..count {
        let (a, b) = (at(k), at(k + 1));
        let astray = !picture.holds(a, b);
        match cut.last_mut() {
            Some(last) if last.astray == astray => last.to = b,
            _ => cut.push(Stretch {
                from: a,
                to: b,
                astray,
            }),
        }
    }
    cut
}

/// The slabs are laid from where the picture starts, so that steps can be counted along them.
pub fn paving(ink: &mut Ink, start: Vec2) {
    let size = FIELD * SIDE;
    let (low, high) = (CORNER - KERB_WIDE, CORNER + size + KERB_WIDE);
    ink.rect(
        low.x + 7.0,
        low.y + 8.0,
        high.x - low.x,
        high.y - low.y,
        fade(SOOT, 0.5),
    );
    ink.rect(low.x, low.y, high.x - low.x, high.y - low.y, KERB);
    ink.rect(
        low.x,
        low.y,
        high.x - low.x,
        4.0,
        mix(KERB, hex(0xffc890), 0.6),
    );
    ink.rect(
        low.x,
        low.y,
        4.0,
        high.y - low.y,
        mix(KERB, hex(0xffc890), 0.35),
    );
    ink.rect(CORNER.x, CORNER.y, size.x, size.y, CLAY);

    let first = vec2(start.x.fract(), start.y.fract());
    ink.hard = true;
    for j in -1..11 {
        for i in -1..15 {
            if (i + j) % 2 != 0 {
                continue;
            }
            let from = (first + vec2(i as f32, j as f32)).max(Vec2::ZERO);
            let to = (first + vec2(i as f32 + 1.0, j as f32 + 1.0)).min(FIELD);
            let (from, wide) = (place(from), (to - from) * SIDE);
            if wide.x > 0.5 && wide.y > 0.5 {
                ink.rect(from.x, from.y, wide.x, wide.y, CLAY_TOO);
            }
        }
    }
    ink.hard = false;
    for i in 0..=14 {
        let x = CORNER.x + (first.x + i as f32) * SIDE;
        if x < CORNER.x + size.x {
            ink.line(vec2(x, CORNER.y), vec2(x, CORNER.y + size.y), 1.5, GROUT);
        }
    }
    for j in 0..=10 {
        let y = CORNER.y + (first.y + j as f32) * SIDE;
        if y < CORNER.y + size.y {
            ink.line(vec2(CORNER.x, y), vec2(CORNER.x + size.x, y), 1.5, GROUT);
        }
    }
    shade(ink);
}

/// The shadows of the wall, and of a bean that has climbed it.
fn shade(ink: &mut Ink) {
    let dark = fade(PLUM, 0.15);
    ink.rect(CORNER.x, CORNER.y, FIELD.x * SIDE, 12.0, dark);
    let root = CORNER + vec2(0.0, 12.0);
    let (top, tip) = (root + vec2(18.0, 0.0), root + vec2(74.0, 300.0));
    ink.line(top, tip, 7.0, dark);
    for (share, out, long) in [
        (0.1, vec2(0.95, -0.02), 118.0),
        (0.36, vec2(0.9, 0.3), 132.0),
        (0.66, vec2(0.84, 0.42), 104.0),
        (1.0, vec2(0.3, 0.9), 84.0),
    ] {
        let from = top.lerp(tip, share) + out * 4.0;
        let along = out.normalize() * long;
        let side = along.perp() * 0.27;
        ink.convex(
            &[
                from,
                from + along * 0.28 + side,
                from + along * 0.64 + side * 0.84,
                from + along,
                from + along * 0.64 - side * 0.84,
                from + along * 0.28 - side,
            ],
            dark,
        );
    }
}

/// The picture to copy, in chalk. `share` of it has been drawn, and `missing` glows.
pub fn chalk(ink: &mut Ink, lines: &[Line], share: f32, missing: f32) {
    const DASH: f32 = 21.0;
    let drawn = share * lines.len() as f32;
    let shown = || {
        lines.iter().enumerate().filter_map(move |(k, &(a, b))| {
            let part = (drawn - k as f32).clamp(0.0, 1.0);
            (part > 0.0).then(|| (place(a), place(a.lerp(b, part))))
        })
    };
    for (a, b) in shown() {
        let way = (b - a).normalize_or_zero() * 6.0;
        ink.line(a - way, b + way, 15.0, fade(hex(0x5c1c20), 0.34));
    }
    let glow = mix(CREAM, GOLD, missing);
    let wide = 6.6 + 4.0 * missing;
    for (a, b) in shown() {
        let long = a.distance(b);
        let way = (b - a) / long.max(0.1);
        // A dash at each end, and the rest evenly between.
        let gaps = ((long - 12.0) / DASH).round().max(1.0);
        for k in 0..=gaps as usize {
            let middle = (long - 12.0) * k as f32 / gaps + 6.0;
            let half = 6.0_f32.min(long / 2.0);
            let at = a + way * middle.min(long);
            ink.line(at - way * half, at + way * half, wide, glow);
        }
    }
}

/// Where the picture starts, and which way the snail will face there.
pub fn start(ink: &mut Ink, picture: &Picture) {
    let at = place(picture.start);
    let ahead = way(f32::from(picture.facing));
    for (grow, colour) in [(3.0, SLATE), (0.0, GOLD)] {
        let side = ahead.perp() * (14.0 + grow * 1.6);
        ink.convex(
            &[
                at + ahead * (40.0 + grow * 1.6),
                at + ahead * (19.0 - grow) + side,
                at + ahead * (19.0 - grow) - side,
            ],
            colour,
        );
        ink.circle(at, 12.0 + grow, colour);
    }
    ink.circle(at, 5.0, SLATE);
}

/// Where the snail waits, so that he does not stand on the mark of the start or in the way of the
/// picture: to one side of it, or behind it if the picture is on both sides.
pub fn waiting_place(picture: &Picture) -> Vec2 {
    /// In steps, from the start to the middle of his shell.
    const ASIDE: f32 = 1.35;
    const BEHIND: f32 = 2.2;
    /// As much room as he needs.
    const ENOUGH: f32 = 1.0;
    let ahead = way(f32::from(picture.facing));
    let room = |at: &Vec2| {
        let near = |&(a, b): &Line| {
            let along = (*at - a).dot(b - a) / (b - a).length_squared();
            at.distance(a.lerp(b, along.clamp(0.0, 1.0)))
        };
        picture.lines.iter().map(near).fold(ENOUGH, f32::min)
    };
    let ends = || picture.lines.iter().flat_map(|&(a, b)| [a, b]);
    let low = ends().fold(Vec2::MAX, Vec2::min);
    let high = ends().fold(Vec2::MIN, Vec2::max);
    let side = ahead.perp() * ASIDE;
    let inwards = side.dot((low + high) / 2.0 - picture.start) > 0.0;
    let outside = if inwards { -side } else { side };
    // He may stand on the kerb, but not under the wall or the vegetable bed.
    let edge = vec2(0.0, 0.6);
    let clear = |at: &Vec2| at.distance(picture.start) > 0.95;
    // The last of those with the most room is taken.
    [-ahead * BEHIND, -outside, outside]
        .map(|aside| (picture.start + aside).clamp(edge, FIELD - edge))
        .into_iter()
        .filter(clear)
        .max_by(|a, b| room(a).total_cmp(&room(b)))
        .unwrap_or(picture.start)
}

/// A dab at a joint, with so many sides.
fn dab(ink: &mut Ink, at: Vec2, radius: f32, sides: usize, colour: Color) {
    let round: Vec<Vec2> = (0..sides)
        .map(|k| at + Vec2::from_angle(TAU * k as f32 / sides as f32) * radius)
        .collect();
    ink.convex(&round, colour);
}

/// The trail. What is right is smooth silver, and what is astray is a jagged scribble.
/// `glint` runs along it from 0 to 1.
pub fn trail(ink: &mut Ink, stretches: &[Stretch], glint: Option<f32>) {
    // A line that was gone over twice is drawn once.
    let mut seen: Vec<Stretch> = Vec::new();
    for &stretch in stretches {
        let back = Stretch {
            from: stretch.to,
            to: stretch.from,
            ..stretch
        };
        let close = |one: &Stretch, two: &Stretch| {
            one.from.distance(two.from) < 0.01
                && one.to.distance(two.to) < 0.01
                && one.astray == two.astray
        };
        if !seen
            .iter()
            .any(|old| close(old, &stretch) || close(old, &back))
        {
            seen.push(stretch);
        }
    }
    let good: Vec<Line> = seen
        .iter()
        .filter(|stretch| !stretch.astray)
        .map(|stretch| (place(stretch.from), place(stretch.to)))
        .collect();
    let mut joints: Vec<Vec2> = Vec::new();
    for at in good.iter().flat_map(|&(a, b)| [a, b]) {
        if joints.iter().all(|joint| joint.distance(at) > 0.5) {
            joints.push(at);
        }
    }
    // A very long trail is drawn more plainly, for the sake of a small computer.
    let sides = if joints.len() > 40 { 6 } else { 10 };
    for (wide, colour) in [(16.0, SLATE), (11.0, SILVER)] {
        for &(a, b) in &good {
            ink.line(a, b, wide, colour);
        }
        for &at in &joints {
            dab(ink, at, wide / 2.0, sides, colour);
        }
    }
    for &(a, b) in &good {
        // Wet, and lit from the upper left.
        let side = (b - a).normalize_or_zero().perp();
        let side = if side.dot(vec2(-0.6, -0.8)) < 0.0 {
            -side
        } else {
            side
        };
        ink.line(a + side * 2.4, b + side * 2.4, 2.8, WHITE);
    }
    let astray = || seen.iter().filter(|stretch| stretch.astray);
    let long: f32 = astray()
        .map(|stretch| stretch.from.distance(stretch.to) * SIDE)
        .sum();
    let pitch = (long / 300.0).max(9.0);
    for stretch in astray() {
        scribble(ink, place(stretch.from), place(stretch.to), pitch);
    }
    if let Some(t) = glint
        && !good.is_empty()
    {
        let along = t * good.len() as f32;
        let (a, b) = good[(along as usize).min(good.len() - 1)];
        super::effects::star(ink, a.lerp(b, along.fract()), 34.0, WHITE);
    }
}

/// A jagged line, which turns once in every `pitch`.
fn scribble(ink: &mut Ink, from: Vec2, to: Vec2, pitch: f32) {
    let long = from.distance(to);
    let count = (long / pitch).round().max(1.0) as usize;
    let side = (to - from).normalize_or_zero().perp() * 6.0;
    let points: Vec<Vec2> = (0..=count)
        .map(|k| {
            let bend = match k {
                0 => 0.0,
                k if k == count => 0.0,
                k if k % 2 == 0 => 1.0,
                _ => -1.0,
            };
            from.lerp(to, k as f32 / count as f32) + side * bend
        })
        .collect();
    ink.stroke(&points, 13.0, PLUM, false);
    ink.stroke(&points, 6.0, PINK, false);
}

/// A picture made small, on a board `size` wide and high with its middle at `middle`.
pub fn miniature(ink: &mut Ink, lines: &[Line], middle: Vec2, size: Vec2, wide: f32, chalk: bool) {
    let ends = || lines.iter().flat_map(|&(a, b)| [a, b]);
    let low = ends().fold(Vec2::MAX, Vec2::min);
    let high = ends().fold(Vec2::MIN, Vec2::max);
    let span = (high - low).max(Vec2::splat(0.5));
    let scale = (size / span).min_element();
    let at = |point: Vec2| middle + (point - (low + high) / 2.0) * scale;
    let mut all = |wide: f32, colour: Color| {
        for &(a, b) in lines {
            let (a, b) = (at(a), at(b));
            let way = (b - a).normalize_or_zero() * wide * 0.5;
            ink.line(a - way, b + way, wide, colour);
        }
    };
    if chalk {
        all(wide, CREAM);
    } else {
        all(wide * 1.8, SLATE);
        all(wide, SILVER);
    }
}
