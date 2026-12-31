//! The good ship Rarebit: enamel, brass and fins.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::captain;
use super::lands::brush;
use crate::moon_cheese::CRACKER;
use crate::shared::face::Pose;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::{Lamp, Pen};
use crate::shared::nest::Nest;
use crate::shared::poster::{GOLD, SOOT, WHITE};

pub const ENAMEL: Color = hex(0xfff4e0);
pub const RED: Color = hex(0xf0283c);
const TEAL: Color = hex(0x18b0b8);

const FIN: [(f32, f32); 5] = [
    (9.0, -3.0),
    (18.5, -14.0),
    (19.5, -28.0),
    (13.0, -22.0),
    (7.0, -20.0),
];
const HULL: [(f32, f32); 11] = [
    (0.0, 40.0),
    (5.0, 31.0),
    (10.0, 17.0),
    (11.5, 2.0),
    (10.0, -11.0),
    (7.0, -20.0),
    (-7.0, -20.0),
    (-10.0, -11.0),
    (-11.5, 2.0),
    (-10.0, 17.0),
    (-5.0, 31.0),
];

/// The rocket with its nose up, about 60 long. `flame` runs from 0 to 1, and `pose` is the
/// mouse's. His seat is hung so that he is never quite upside down.
pub fn rocket(pen: &mut Pen, pose: &Pose, flame: f32) {
    if flame > 0.0 {
        let flick = 1.0 + 0.22 * (pose.time * 47.0).sin() + 0.1 * (pose.time * 31.0).sin();
        let long = 27.0 * flame * flick;
        for (wide, share, paint) in [
            (8.0, 1.0, hex(0xff5020)),
            (5.6, 0.74, GOLD),
            (3.0, 0.44, WHITE),
        ] {
            pen.plain(
                &[
                    (-wide * 0.7, -22.0),
                    (wide * 0.7, -22.0),
                    (wide, -22.0 - long * 0.36 * share),
                    (0.0, -22.0 - long * share),
                    (-wide, -22.0 - long * 0.36 * share),
                ],
                paint,
            );
        }
    }
    let hang = pen.place.angle;
    let sits = -hang + 0.4 * hang.sin();
    // A pale edge round it all, as only friends have.
    outline(pen, WHITE, 9.0);
    pen.within(Vec2::ZERO, sits, Vec2::splat(0.34), |pen| {
        silhouette(pen, 9.0, WHITE);
    });
    hull(pen, 2.6);
    pen.dot(vec2(0.0, 0.0), vec2(11.0, 11.0), SOOT);
    // Silk streams aft, whichever way up its owner is.
    pen.within(vec2(-4.0, -5.0), 1.15, Vec2::splat(0.36), |pen| {
        captain::scarf(pen, Vec2::ZERO, 92.0, 15.0, pose.time);
    });
    pen.within(vec2(0.0, 0.0), sits, Vec2::splat(0.34), |pen| {
        silhouette(pen, 0.0, SOOT);
        captain::head(pen, pose);
    });
}

/// The shape of his head and ears, a little larger than they are.
fn silhouette(pen: &mut Pen, more: f32, colour: Color) {
    pen.dot(vec2(-25.0, 25.0), Vec2::splat(22.5 + more), colour);
    pen.dot(vec2(27.0, 25.0), Vec2::splat(22.5 + more), colour);
    pen.dot(vec2(1.0, 1.0), vec2(34.0, 31.0) + more, colour);
}

/// Fins, nozzle, body and nose.
fn hull(pen: &mut Pen, edge: f32) {
    outline(pen, SOOT, edge);
    for side in [-1.0, 1.0] {
        let fin = FIN.map(|(x, y)| (x * side, y));
        pen.cut(&fin, TEAL);
        pen.line(&[(side * 11.5, -10.0), (side * 16.8, -20.0)], 1.7, GOLD);
    }
    pen.cut(
        &[(-5.5, -19.0), (5.5, -19.0), (7.5, -25.0), (-7.5, -25.0)],
        GOLD,
    );
    let hull: Vec<Vec2> = HULL.iter().map(|&(x, y)| vec2(x, y)).collect();
    pen.bold(&hull, ENAMEL);
    pen.cut(
        &[
            (0.0, 40.0),
            (5.0, 31.0),
            (8.4, 22.0),
            (-8.4, 22.0),
            (-5.0, 31.0),
        ],
        RED,
    );
    pen.line(&[(-8.8, 21.0), (8.8, 21.0)], 2.4, GOLD);
    pen.cut(
        &[(-10.4, -9.0), (10.4, -9.0), (8.8, -15.0), (-8.8, -15.0)],
        TEAL,
    );
    pen.line(&[(0.0, -14.0), (0.0, -27.0)], 3.4, TEAL);
}

fn outline(pen: &mut Pen, colour: Color, wide: f32) {
    let left = FIN.map(|(x, y)| (-x, y));
    for shape in [&HULL[..], &FIN, &left] {
        let points: Vec<Vec2> = shape
            .iter()
            .map(|&(x, y)| pen.place.apply(vec2(x, y)))
            .collect();
        let wide = wide * pen.place.scale.y;
        pen.ink.stroke(&points, wide, colour, true);
    }
}

/// A small one, for counting those that are left.
pub fn badge(pen: &mut Pen) {
    outline(pen, WHITE, 8.0);
    outline(pen, SOOT, 2.6);
    for side in [-1.0, 1.0] {
        pen.plain(&FIN.map(|(x, y)| (x * side, y)), TEAL);
    }
    pen.plain(&HULL, ENAMEL);
    pen.plain(
        &[
            (0.0, 40.0),
            (5.0, 31.0),
            (8.4, 22.0),
            (-8.4, 22.0),
            (-5.0, 31.0),
        ],
        RED,
    );
    pen.dot(vec2(0.0, 6.0), vec2(5.4, 5.4), hex(0x2468b8));
}

/// The soap bubble round a rocket that nothing can hurt. It winks before it bursts. What is
/// `behind` the rocket is drawn first.
pub fn bubble(ink: &mut Ink, at: Vec2, left: f32, time: f32, behind: bool) {
    if left < 0.9 && (left * 7.0).fract() < 0.4 {
        return;
    }
    let reach = 48.0 + 1.4 * (time * 5.0).sin();
    if behind {
        ink.circle(at, reach, fade(hex(0x90f0ff), 0.3));
        return;
    }
    ink.ring(at, reach, 2.6, hex(0xc8fcff));
    for (from, long, paint) in [
        (0.0, 1.0, hex(0xff90e0)),
        (2.1, 0.8, hex(0xa0ffb0)),
        (4.2, 0.9, GOLD),
    ] {
        let arc: Vec<Vec2> = (0..=6)
            .map(|k| {
                at + Vec2::from_angle(time * 1.6 + from + long * k as f32 / 6.0) * (reach - 4.5)
            })
            .collect();
        ink.stroke(&arc, 3.0, paint, false);
    }
    let gleam: Vec<Vec2> = (0..=5)
        .map(|k| at + Vec2::from_angle(-2.6 + 0.8 * k as f32 / 5.0) * (reach - 11.0))
        .collect();
    ink.ribbon(&gleam, |k| (5.0 - (k as f32 - 2.5).abs() * 1.6, WHITE));
}

/// A firecracker on its way, with its fuse alight.
pub fn cracker(ink: &mut Ink, at: Vec2, velocity: Vec2, time: f32) {
    let way = velocity.normalize_or_zero();
    let side = way.perp();
    let tail = [at - way * 8.0, at - way * 30.0];
    ink.ribbon(&tail, |k| ([5.0, 0.5][k], fade(GOLD, [0.95, 0.0][k])));
    let bar = |long: f32, wide: f32| {
        [
            at + way * long,
            at + way * long * 0.5 + side * wide,
            at - way * long + side * wide,
            at - way * long - side * wide,
            at + way * long * 0.5 - side * wide,
        ]
    };
    ink.convex(&bar(CRACKER + 7.0, CRACKER + 0.6), WHITE);
    ink.convex(&bar(CRACKER + 4.6, CRACKER - 1.6), RED);
    ink.line(at - side * 3.4, at + side * 3.4, 3.0, GOLD);
    spark(ink, at - way * 10.0, 7.0, time * 20.0, WHITE);
}

/// A star with four points.
pub fn spark(ink: &mut Ink, at: Vec2, size: f32, angle: f32, colour: Color) {
    let points: Vec<Vec2> = (0..8)
        .map(|k| {
            let far = if k % 2 == 0 { size } else { size * 0.3 };
            at + Vec2::from_angle(angle + k as f32 / 8.0 * TAU) * far
        })
        .collect();
    // Two bars that cross, since a star has hollows.
    for k in [0, 2] {
        ink.convex(
            &[points[k], points[k + 1], points[k + 4], points[k + 5]],
            colour,
        );
        ink.convex(
            &[points[k], points[(k + 7) % 8], points[k + 4], points[k + 3]],
            colour,
        );
    }
}

/// What a rocket comes to: a nose, two sides, two fins, a spring and the captain's teapot.
pub const PARTS: usize = 8;

pub fn part(ink: &mut Ink, lamp: Lamp, kind: usize, at: Vec2, angle: f32, size: f32) {
    let mut pen = brush(ink, lamp, at, size);
    pen.place.angle = angle;
    let pen = &mut pen;
    match kind {
        0 => pen.cut(
            &[
                (0.0, 12.0),
                (5.5, 4.0),
                (9.0, -6.0),
                (-9.0, -6.0),
                (-5.5, 4.0),
            ],
            RED,
        ),
        1 | 2 => pen.cut(
            &[
                (0.0, 14.0),
                (9.0, 10.0),
                (11.0, -4.0),
                (8.0, -14.0),
                (1.0, -12.0),
            ],
            ENAMEL,
        ),
        3 | 4 => pen.cut(&FIN.map(|(x, y)| (x - 14.0, y + 14.0)), TEAL),
        5 => {
            let coil: Vec<Vec2> = (0..12)
                .map(|k| vec2(if k % 2 == 0 { -6.0 } else { 6.0 }, -16.0 + 3.0 * k as f32))
                .collect();
            pen.ribbon(&coil, |_| 2.2, GOLD);
        }
        6 => {
            pen.ball(Vec2::ZERO, vec2(10.0, 8.0), TEAL);
            pen.cut(&[(8.0, -1.0), (18.0, 7.0), (15.0, 9.0), (7.0, 4.0)], TEAL);
            pen.dot(vec2(0.0, 9.0), vec2(2.6, 2.6), GOLD);
        }
        _ => {
            pen.ball(Vec2::ZERO, vec2(8.0, 8.0), GOLD);
            pen.dot(Vec2::ZERO, vec2(3.4, 3.4), mix(SOOT, GOLD, 0.2));
        }
    }
}

/// The same with nobody in it, for when he has got out to be looked at.
pub fn parked(pen: &mut Pen) {
    hull(pen, 1.6);
    pen.ball(vec2(0.0, 1.0), vec2(8.6, 8.6), GOLD);
    pen.dot(vec2(0.0, 1.0), vec2(6.8, 6.8), hex(0x2468b8));
    pen.plain(
        &[(-4.0, 0.0), (0.0, 6.0), (2.6, 5.4), (-2.0, -2.4)],
        hex(0x8ce8ff),
    );
}
