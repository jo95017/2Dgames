//! The dial: how far the snail will turn, from the way that he will be facing.

use macroquad::math::{Vec2, vec2};

use super::artist::{Plan, from_above};
use super::palette::{CREAM, GOLD, KERB, PAPER, PINE, SILVER, SLATE, SOOT, WHITE};
use super::patio::way;
use super::tokens::{arc, arrow, colour, slice};
use crate::shared::face::Mood;
use crate::shared::ink::{Ink, fade, mix};
use crate::snail_trail::{Order, World, end_of};

pub const MIDDLE: Vec2 = vec2(1_154.0, 296.0);
pub const RADIUS: f32 = 90.0;
/// Too near the middle to say which way.
const HUB: f32 = 16.0;
/// How near the pointer must be to one of the marks to take it, in degrees.
const NEAR: f32 = 1.6;

/// How far a list turns the snail, clockwise. A Repeat that is not closed is gone through once.
fn turned(list: &[Order]) -> i32 {
    let (mut at, mut sum) = (0, 0);
    while at < list.len() {
        match list[at] {
            Order::Left(angle) => sum -= i32::from(angle),
            Order::Right(angle) => sum += i32::from(angle),
            Order::Repeat(times) => {
                let end = end_of(list, at);
                if end < list.len() {
                    sum += i32::from(times) * turned(&list[at + 1..end]);
                    at = end;
                }
            }
            Order::Forward(_) | Order::End => {}
        }
        at += 1;
    }
    sum
}

/// The turn before the cursor, which the dial changes.
fn in_hand(world: &World) -> Option<Order> {
    let last = world.list[..world.cursor].last().copied();
    last.filter(|order| matches!(order, Order::Left(_) | Order::Right(_)))
}

/// Which way the snail faces before the turn that the dial shows.
pub fn ahead(world: &World) -> f32 {
    let before = world.cursor - usize::from(in_hand(world).is_some());
    let sum = i32::from(world.picture.facing) + turned(&world.list[..before]);
    sum.rem_euclid(360) as f32
}

/// The turn that the pointer is over: clockwise if more than nothing.
pub fn under(world: &World, pointer: Vec2) -> Option<i32> {
    let off = pointer - MIDDLE;
    if !(HUB..RADIUS + 6.0).contains(&off.length()) {
        return None;
    }
    let bearing = off.x.atan2(-off.y).to_degrees();
    let turn = (bearing - ahead(world) + 540.0).rem_euclid(360.0) - 180.0;
    let size = turn.abs();
    let nearest = world.skill.turns.iter().copied().min_by(|&a, &b| {
        (f32::from(a) - size)
            .abs()
            .total_cmp(&(f32::from(b) - size).abs())
    })?;
    let angle = if world.skill.any_turn && (f32::from(nearest) - size).abs() > NEAR {
        (size.round() as u16).clamp(1, 180)
    } else {
        nearest
    };
    Some(i32::from(angle) * if turn < 0.0 { -1 } else { 1 })
}

/// Where to press for a turn, clockwise if more than nothing.
pub fn spot(world: &World, turn: i32) -> Vec2 {
    MIDDLE + way(ahead(world) + turn as f32) * RADIUS * 0.82
}

pub fn dial(ink: &mut Ink, world: &World, hover: Option<i32>, time: f32) {
    let facing = ahead(world);
    ink.circle(MIDDLE + vec2(3.0, 4.0), RADIUS + 9.0, SOOT);
    ink.circle(MIDDLE, RADIUS + 9.0, GOLD);
    ink.circle(MIDDLE, RADIUS + 4.0, mix(GOLD, SOOT, 0.6));
    ink.circle(MIDDLE, RADIUS + 1.5, CREAM);
    // The half in front of him is the lighter one.
    slice(ink, MIDDLE, RADIUS + 1.0, facing + 90.0, 180.0, PAPER);

    for &turn in world.skill.turns {
        for side in [-1.0, 1.0] {
            let to = way(facing + side * f32::from(turn));
            let chosen = turn == world.angle;
            ink.line(
                MIDDLE + to * (RADIUS - if chosen { 15.0 } else { 10.0 }),
                MIDDLE + to * (RADIUS - 1.0),
                if chosen { 5.0 } else { 3.0 },
                if chosen { SOOT } else { mix(KERB, PAPER, 0.25) },
            );
        }
    }

    // The trail that he comes along, and straight on.
    let on = way(facing);
    for (wide, paint) in [(11.0, SLATE), (7.0, SILVER)] {
        ink.line(MIDDLE, MIDDLE - on * (RADIUS - 2.0), wide, paint);
    }
    for k in 0..6 {
        let from = 34.0 + 9.5 * k as f32;
        ink.line(MIDDLE + on * from, MIDDLE + on * (from + 5.0), 3.0, PINE);
    }

    let angle = i32::from(world.angle);
    // (the turn, how strongly it shows)
    let turns = match (hover, in_hand(world)) {
        (Some(turn), _) => vec![(turn, 1.0)],
        (None, Some(Order::Left(_))) => vec![(-angle, 1.0)],
        (None, Some(_)) => vec![(angle, 1.0)],
        (None, None) => vec![(-angle, 0.62), (angle, 0.62)],
    };
    for &(turn, strong) in &turns {
        let order = if turn < 0 {
            Order::Left(0)
        } else {
            Order::Right(0)
        };
        let paint = colour(order);
        let sweep = turn as f32;
        slice(ink, MIDDLE, 46.0, facing, sweep, fade(paint, 0.3 * strong));
        let to = way(facing + sweep);
        let solid = mix(CREAM, paint, strong);
        arrow(ink, MIDDLE, MIDDLE + to * (RADIUS - 8.0), 8.0, solid);
        arc(ink, MIDDLE, 46.0, facing, sweep, 6.0, solid);
    }
    let plan = Plan {
        facing,
        mood: Mood::Keen,
        look: on,
        time,
        rush: 0.0,
    };
    from_above(ink, MIDDLE, 0.4, &plan);
    ink.circle(MIDDLE - vec2(1.0, 1.0), 2.0, WHITE);
}
