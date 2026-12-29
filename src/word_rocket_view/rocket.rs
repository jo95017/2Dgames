//! The rocket, its crew, its flame and the tower that builds it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::*;
use super::pen::{Mood, Pen, Spot, sticker};
use super::pictures;
use crate::shared::ink::{Ink, fade, hex};

/// Parts the rocket is built from, in the order they arrive.
pub const PARTS: usize = 9;

/// Height of the rocket above its own origin, in its own units.
pub const TALL: f32 = 400.0;

/// How far the fins reach below the origin.
pub const LEGS: f32 = 26.0;

/// Seconds a part takes to come down, and then to settle.
pub const DROP: f32 = 0.34;
const SETTLE: f32 = 0.3;

/// The crew, from the bottom window up: the window's height and size.
const CREW: [(&str, f32, f32); 3] = [
    ("PIG", 88.0, 29.0),
    ("BEAR", 169.0, 33.0),
    ("CAT", 248.0, 29.0),
];

/// How the rocket looks at one moment.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// Seconds since each part was let go. Below 0 it has not come yet.
    pub parts: [f32; PARTS],
    pub mood: Mood,
    /// How strongly the engine burns, from 0 to 1.
    pub power: f32,
    /// Whether the crew is at the windows.
    pub aboard: bool,
}

impl Look {
    pub fn whole() -> Self {
        Self {
            parts: [10.0; PARTS],
            mood: Mood::Awake,
            power: 1.0,
            aboard: true,
        }
    }
}

/// Half the body's width at a height.
fn half(height: f32) -> f32 {
    if height < 170.0 {
        66.0 - 22.0 * ((170.0 - height) / 170.0).powi(2)
    } else {
        let up = ((height - 170.0) / (TALL - 170.0)).min(1.0);
        66.0 * (1.0 - up * up).powf(0.62)
    }
}

/// A slice of the body between two heights, from `left` to `right` of its half width.
fn slice(low: f32, high: f32, left: f32, right: f32) -> Vec<(f32, f32)> {
    let steps = ((high - low) / 9.0).ceil() as i32;
    let edge = |i: i32, side: f32| {
        let height = low + (high - low) * i as f32 / steps as f32;
        (half(height) * side, -height)
    };
    (0..=steps)
        .map(|i| edge(i, right))
        .chain((0..=steps).rev().map(|i| edge(i, left)))
        .collect()
}

fn hull(pen: &mut Pen, low: f32, high: f32, colour: Color, shade: Color) {
    pen.patch(&slice(low, high, -1.0, 1.0), colour);
    if !pen.is_outlining() {
        pen.patch(&slice(low, high, 0.52, 1.0), shade);
    }
}

fn fins(pen: &mut Pen) {
    for (side, colour) in [(-1.0, RED), (1.0, RED_SHADE)] {
        pen.blob(
            &[
                (side * 40.0, -140.0),
                (side * 74.0, -116.0),
                (side * 106.0, -58.0),
                (side * 116.0, LEGS - 2.0),
                (side * 96.0, LEGS),
                (side * 72.0, -14.0),
                (side * 40.0, -34.0),
            ],
            colour,
        );
    }
}

/// One part, resting in its place.
fn part(pen: &mut Pen, index: usize, look: &Look) {
    match index {
        0 => {
            pen.patch(
                &[(-24.0, 0.0), (24.0, 0.0), (34.0, 22.0), (-34.0, 22.0)],
                SLATE,
            );
            hull(pen, 0.0, 42.0, TEAL, TEAL_SHADE);
        }
        1 => hull(pen, 42.0, 128.0, CREAM, CREAM_SHADE),
        2 => fins(pen),
        3 => {
            hull(pen, 128.0, 210.0, CREAM, CREAM_SHADE);
            hull(pen, 122.0, 132.0, ORANGE, hex(0xd97726));
        }
        5 => {
            hull(pen, 210.0, 296.0, CREAM, CREAM_SHADE);
            hull(pen, 205.0, 215.0, ORANGE, hex(0xd97726));
        }
        8 => {
            hull(pen, 296.0, TALL - 2.0, RED, RED_SHADE);
            pen.line(&[(0.0, -TALL + 4.0), (0.0, -TALL - 14.0)], 6.0, SLATE);
            pen.oval(0.0, -TALL - 18.0, 9.0, 9.0, YELLOW);
        }
        _ => {
            let (name, height, size) =
                CREW[[7, 4, 6].iter().position(|&i| i == index).unwrap_or(0)];
            window(pen, name, height, size, look);
        }
    }
}

fn window(pen: &mut Pen, name: &str, height: f32, size: f32, look: &Look) {
    if pen.is_outlining() {
        return;
    }
    pen.oval(0.0, -height, size + 7.0, size + 7.0, OUTLINE);
    pen.oval(0.0, -height, size + 4.0, size + 4.0, GOLD);
    pen.oval(0.0, -height, size - 1.0, size - 1.0, hex(0x9fe0f5));
    let face = pictures::drawing(name).filter(|_| look.aboard);
    let Some(face) = face else {
        return;
    };
    // They do not all blink at once.
    let before = (pen.mood, pen.time);
    (pen.mood, pen.time) = (look.mood, pen.time + height * 0.017);
    pen.inside(0.0, -height + size * 0.08, size * 0.0088, face);
    (pen.mood, pen.time) = before;
    pen.line(
        &[
            (-size * 0.72, -height - size * 0.42),
            (-size * 0.45, -height - size * 0.72),
        ],
        3.0,
        WHITE,
    );
}

/// Where a part is on its way down: how far above its place, and its squash.
fn descent(age: f32) -> (f32, f32) {
    if age < DROP {
        let t = age / DROP;
        return (300.0 * (1.0 - t * t), 1.0);
    }
    let t = ((age - DROP) / SETTLE).min(1.0);
    (
        0.0,
        1.0 - 0.14 * (t * std::f32::consts::TAU).sin() * (1.0 - t),
    )
}

/// Draws the rocket standing at `spot`, with a pale plan of whatever is still to come.
pub fn draw(ink: &mut Ink, spot: Spot, look: &Look, time: f32) {
    if look.parts.iter().any(|&age| age < DROP + SETTLE) {
        plan(ink, spot);
    }
    if look.power > 0.0 {
        flame(ink, spot, look.power, time);
    }

    // The fins go behind the body, and the crew in front.
    sticker(ink, spot, 5.0, time, |pen| {
        for index in [2, 0, 1, 3, 5, 8, 7, 4, 6] {
            let age = look.parts[index];
            if age < 0.0 {
                continue;
            }
            let (above, squash) = descent(age);
            if above == 0.0 && squash == 1.0 {
                part(pen, index, look);
            } else {
                pen.inside(0.0, -above, squash, |pen| part(pen, index, look));
            }
        }
    });
}

/// The shape of the finished rocket, to show what is being built.
fn plan(ink: &mut Ink, spot: Spot) {
    let place = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| spot.apply(x, y)).collect()
    };
    let body = place(&slice(0.0, TALL - 2.0, -1.0, 1.0));
    ink.convex(&body, fade(SKY, 0.13));
    dashes(ink, &body, fade(SKY, 0.75));
    for side in [-1.0, 1.0] {
        let fin = [
            (side * 62.0, -112.0),
            (side * 100.0, -66.0),
            (side * 116.0, LEGS),
            (side * 92.0, LEGS),
            (side * 52.0, -30.0),
        ];
        dashes(ink, &place(&fin), fade(SKY, 0.75));
    }
}

/// A dashed line round the points.
fn dashes(ink: &mut Ink, points: &[Vec2], colour: Color) {
    const DASH: f32 = 9.0;
    let mut along = 0.0;
    for (i, &from) in points.iter().enumerate() {
        let to = points[(i + 1) % points.len()];
        let length = from.distance(to);
        let mut done = 0.0;
        while done < length {
            let until = (done + DASH - along % DASH).min(length);
            if (along / DASH) as i32 % 2 == 0 {
                let way = (to - from) / length;
                ink.line(from + way * done, from + way * until, 2.5, colour);
            }
            along += until - done + 1e-3;
            done = until + 1e-3;
        }
    }
}

pub fn flame(ink: &mut Ink, spot: Spot, power: f32, time: f32) {
    let flicker = 0.9 + 0.1 * (time * 47.0).sin() + 0.06 * (time * 71.0).sin();
    for (wide, long, colour) in [
        (44.0, 190.0, RED),
        (34.0, 140.0, ORANGE),
        (22.0, 92.0, YELLOW),
        (11.0, 50.0, WHITE),
    ] {
        let long = 20.0 + long * power * flicker;
        let sway = 5.0 * (time * 31.0 + wide).sin();
        let tongue = [
            (-wide * 0.62, 18.0),
            (wide * 0.62, 18.0),
            (wide, 18.0 + long * 0.32),
            (wide * 0.6 + sway * 0.5, 18.0 + long * 0.68),
            (sway, 18.0 + long),
            (-wide * 0.6 + sway * 0.5, 18.0 + long * 0.68),
            (-wide, 18.0 + long * 0.32),
        ];
        let placed: Vec<Vec2> = super::pen::curve(&tongue, true)
            .into_iter()
            .map(|(x, y)| spot.apply(x, y))
            .collect();
        ink.convex(&placed, colour);
    }
}

/// A tiny rocket, for a spare launch or a place on the map.
pub fn tiny(ink: &mut Ink, at: Vec2, size: f32, turn: f32, bright: bool) {
    let spot = Spot::new(at, size / TALL).turned(turn);
    let tint = |colour| if bright { colour } else { SLATE };
    sticker(ink, spot, 2.0, 0.0, |pen| {
        for side in [-1.0, 1.0] {
            pen.patch(
                &[
                    (side * 30.0, 60.0),
                    (side * 170.0, 210.0),
                    (side * 40.0, 190.0),
                ],
                tint(RED),
            );
        }
        pen.blob(
            &[
                (0.0, -230.0),
                (90.0, -90.0),
                (90.0, 80.0),
                (55.0, 200.0),
                (-55.0, 200.0),
                (-90.0, 80.0),
                (-90.0, -90.0),
            ],
            tint(CREAM),
        );
        pen.oval(0.0, -40.0, 46.0, 46.0, tint(TEAL));
    });
}

/// The tower beside the rocket. `foot` is on the ground, and `open` runs from 0, with its
/// arms round the rocket, to 1, with them drawn back.
pub fn tower(ink: &mut Ink, foot: Vec2, open: f32, hook: f32, time: f32) {
    const RISE: f32 = 420.0;
    const WIDE: f32 = 44.0;
    let steel = hex(0xd9614a);
    let dark = hex(0x8c3350);
    let top = foot.y - RISE;

    // The arms are drawn back into the tower before the rocket goes.
    for (height, reach) in [(300.0, 92.0), (150.0, 78.0)] {
        let y = foot.y - height;
        let tip = foot.x - (reach * (1.0 - open)).max(6.0);
        ink.line(vec2(foot.x, y), vec2(tip, y), 13.0, OUTLINE);
        ink.line(vec2(foot.x, y), vec2(tip, y), 7.0, YELLOW);
        ink.circle(vec2(tip, y), 8.0, OUTLINE);
        ink.circle(vec2(tip, y), 5.0, ORANGE);
    }

    let bays = 7;
    for bay in 0..bays {
        let (low, high) = (
            foot.y - RISE * bay as f32 / bays as f32,
            foot.y - RISE * (bay + 1) as f32 / bays as f32,
        );
        let (left, right) = (foot.x, foot.x + WIDE);
        ink.line(vec2(left, low), vec2(right, high), 5.0, dark);
        ink.line(vec2(right, low), vec2(left, high), 5.0, dark);
        ink.line(vec2(left, high), vec2(right, high), 6.0, steel);
    }
    for x in [foot.x, foot.x + WIDE] {
        ink.line(vec2(x, foot.y), vec2(x, top - 4.0), 12.0, OUTLINE);
        ink.line(vec2(x, foot.y), vec2(x, top - 4.0), 7.0, steel);
    }

    // The crane along the top, with the hook that lets the parts down.
    let jib = vec2(foot.x - 176.0, top);
    ink.line(vec2(foot.x + WIDE + 20.0, top), jib, 16.0, OUTLINE);
    ink.line(vec2(foot.x + WIDE + 20.0, top), jib, 10.0, steel);
    ink.line(
        vec2(foot.x + 20.0, top - 30.0),
        jib + vec2(20.0, -4.0),
        4.0,
        dark,
    );
    ink.line(
        vec2(foot.x + 20.0, top - 30.0),
        vec2(foot.x + WIDE + 14.0, top),
        4.0,
        dark,
    );
    let cable = jib + vec2(36.0, 0.0);
    let end = cable + vec2(2.0 * (time * 1.7).sin(), 16.0 + hook);
    ink.line(cable, end, 3.0, CREAM_SHADE);
    ink.circle(end, 6.0, YELLOW);

    let lit = if time % 1.2 < 0.6 { RED } else { dark };
    ink.circle(vec2(foot.x + 20.0, top - 34.0), 7.0, lit);
}
