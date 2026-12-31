//! Where one can stand, climb and ride. These look the same in every hall: a floor has a
//! bright edge on top, a ladder is gold, and a lift runs in a dark shaft with bulbs on it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::paint::{CREAM, GOLD, INK, PINK, TEAL};
use super::rooms::ROOMS;
use crate::museum_night::{Floor, Ladder, Layout, Lift};
use crate::shared::ink::{Ink, Print, fade, hex, mix};

/// How deep a floor is, except for the lowest.
const DEEP: f32 = 20.0;
const EDGE: Color = hex(0xfff2c4);

/// The two paints of a hall's floors.
pub type Tiles = (Color, Color);

/// Everything in a hall that one can stand on or climb, without its lifts.
pub fn structure(hall: usize, layout: &Layout) -> Print {
    let tiles = ROOMS[hall - 1].tiles;
    Print::new(1.5, |ink| {
        for shaft in &layout.shafts {
            let (Some(&top), Some(&bottom)) = (shaft.stops.first(), shaft.stops.last()) else {
                continue;
            };
            channel(ink, shaft.x, top, bottom);
        }
        home(ink, layout.door);
        for floor in &layout.floors {
            slab(ink, floor, tiles);
        }
        for ladder in &layout.ladders {
            rungs(ink, ladder);
        }
    })
}

fn slab(ink: &mut Ink, floor: &Floor, (one, two): Tiles) {
    let (left, wide) = (floor.left, floor.right - floor.left);
    let y = floor.y;
    let deep = if y > 660.0 { 44.0 } else { DEEP };
    // Its shadow on the wall.
    if deep == DEEP {
        ink.rect(left + 6.0, y + deep, wide, 9.0, fade(INK, 0.45));
    }
    ink.rect(left - 2.5, y - 2.0, wide + 5.0, deep + 4.0, INK);
    ink.hard = true;
    ink.rect(left, y, wide, deep, one);
    // Triangles, up and down, as on a painted tile.
    let count = (wide / 20.0).round() as usize;
    let (top, low) = (y + 6.5, y + DEEP - 2.0);
    for k in 0..count {
        let x = left + 20.0 * k as f32;
        ink.convex(
            &[vec2(x + 2.0, low), vec2(x + 18.0, low), vec2(x + 10.0, top)],
            two,
        );
        let dot = vec2(x + 20.0, y + 10.5);
        if k + 1 < count {
            let r = 2.1;
            ink.convex(
                &[
                    dot - vec2(0.0, r),
                    dot + vec2(r, 0.0),
                    dot + vec2(0.0, r),
                    dot - vec2(r, 0.0),
                ],
                EDGE,
            );
        }
    }
    if deep > DEEP {
        ink.rect(left, y + DEEP, wide, deep, mix(one, INK, 0.45));
        ink.rect(left, y + DEEP, wide, 3.0, mix(two, INK, 0.2));
    }
    ink.hard = false;
    ink.rect(left, y, wide, 5.0, EDGE);
}

fn rungs(ink: &mut Ink, ladder: &Ladder) {
    let (x, top, bottom) = (ladder.x, ladder.top + 1.0, ladder.bottom);
    let half = 13.0;
    ink.hard = true;
    let dark = mix(GOLD, INK, 0.45);
    for side in [-half, half] {
        ink.rect(x + side - 4.5, top, 9.0, bottom - top, INK);
    }
    let count = ((bottom - top) / 13.5).floor() as usize;
    let step = (bottom - top) / count as f32;
    for k in 0..count {
        let y = top + step * (k as f32 + 0.5);
        ink.rect(x - half, y - 3.8, half * 2.0, 8.4, INK);
        ink.rect(x - half, y - 2.0, half * 2.0, 4.6, dark);
        ink.rect(x - half, y - 2.0, half * 2.0, 2.4, EDGE);
    }
    for side in [-half, half] {
        ink.rect(x + side - 2.6, top, 5.2, bottom - top, GOLD);
        ink.rect(x + side + 0.8, top, 1.8, bottom - top, dark);
    }
    ink.hard = false;
}

/// The shaft that a lift runs in, which nobody can stand on.
fn channel(ink: &mut Ink, x: f32, top: f32, bottom: f32) {
    let (half, roof) = (43.0, top - 74.0);
    ink.rect(x - half, roof, half * 2.0, bottom - roof, fade(INK, 0.72));
    ink.hard = true;
    for side in [-half, half] {
        ink.rect(
            x + side - 1.5,
            roof,
            3.0,
            bottom - roof,
            mix(TEAL, INK, 0.45),
        );
    }
    let count = ((bottom - roof) / 26.0) as usize;
    for k in 0..count {
        let y = roof + 14.0 + 26.0 * k as f32;
        for side in [-half, half] {
            let (r, at) = (2.4, vec2(x + side, y));
            ink.convex(
                &[
                    at - vec2(0.0, r),
                    at + vec2(r, 0.0),
                    at + vec2(0.0, r),
                    at - vec2(r, 0.0),
                ],
                CREAM,
            );
        }
    }
    ink.hard = false;
    // The wheel that it hangs from.
    ink.circle(vec2(x, roof), 15.0, INK);
    ink.circle(vec2(x, roof), 12.0, TEAL);
    ink.circle(vec2(x, roof), 6.0, INK);
    ink.circle(vec2(x, roof), 3.0, GOLD);
}

pub fn lift(ink: &mut Ink, it: &Lift) {
    let (x, y) = (it.at.x, it.at.y);
    let (top, _) = it.reach();
    let half = crate::museum_night::LIFT;
    for side in [-half + 7.0, half - 7.0] {
        ink.line(
            vec2(x + side * 0.24, top - 74.0),
            vec2(x + side, y),
            2.4,
            mix(TEAL, CREAM, 0.4),
        );
    }
    ink.rect(x - half - 2.0, y - 2.0, half * 2.0 + 4.0, 20.0, INK);
    ink.rect(x - half, y, half * 2.0, 15.0, hex(0x0c8c94));
    for k in 0..5 {
        // Its bulbs chase each other the way it goes.
        let lit = (it.at.y / 9.0) as i32 % 5 == k;
        let at = vec2(x - 30.0 + 15.0 * k as f32, y + 10.0);
        ink.circle(at, 3.2, if lit { CREAM } else { GOLD });
    }
    ink.rect(x - half, y, half * 2.0, 5.0, EDGE);
}

/// Bonny's own case, with the light on and the door open. She wakes here.
fn home(ink: &mut Ink, door: Vec2) {
    let (x, y) = (door.x + 3.0, door.y);
    let arch = |half: f32, high: f32| -> Vec<Vec2> {
        let mut points = vec![vec2(x + half, y), vec2(x - half, y)];
        points.extend((0..=12).map(|k| {
            let turn = std::f32::consts::PI * (1.0 + k as f32 / 12.0);
            vec2(x, y - high + half) + Vec2::from_angle(turn) * half
        }));
        points
    };
    ink.convex(&arch(31.0, 92.0), INK);
    ink.convex(&arch(28.5, 89.0), PINK);
    ink.convex(&arch(23.0, 83.0), INK);
    ink.convex(&arch(21.0, 81.0), hex(0x5c2c7c));
    ink.convex(&arch(15.0, 70.0), hex(0x8c4498));
    for k in 0..9 {
        let turn = std::f32::consts::PI * (1.0 + (k as f32 + 0.5) / 9.0);
        let at = vec2(x, y - 92.0 + 31.0) + Vec2::from_angle(turn) * 26.0;
        ink.circle(at, 2.6, if k % 2 == 0 { GOLD } else { CREAM });
    }
}
