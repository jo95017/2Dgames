//! The doll's house: rooms behind, and in front of them whatever one can stand on or climb.
//!
//! All floors have the same pale top, all ladders are gold, and nothing behind them is as
//! bright, so that the way is plain in every hall.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DARK, GOLD, P};
use super::exhibits::kit;
use super::halls::{ALL, Hall, Paper, Room};
use crate::museum_night::{Floor, LIFT, Ladder, Layout, Lift, WIDTH};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

/// Below the strip with the gauges.
const TOP: f32 = 52.0;
const STOREYS: [(f32, f32); 4] = [(TOP, 200.0), (200.0, 360.0), (360.0, 520.0), (520.0, 680.0)];

/// How thick a floor is.
const SLAB: f32 = 15.0;

/// Everything in a hall that keeps still.
pub fn print(number: usize, layout: &Layout, letters: &Lettering) -> Print {
    let hall = &ALL[number - 1];
    Print::new(1.5, |ink| {
        for (rooms, (top, foot)) in hall.storeys.iter().zip(STOREYS) {
            let mut left = 0.0;
            for room in *rooms {
                wall(ink, room, left, top, foot);
                left = room.0;
            }
        }
        for shaft in &layout.shafts {
            let (top, foot) = (shaft.stops[0], shaft.stops[shaft.stops.len() - 1]);
            hoistway(ink, shaft.x, top, foot);
        }
        for &(draw, x, y) in hall.shows {
            draw(&mut Brush::small(ink, vec2(x, y), 1.0));
        }
        ink.rect(
            -20.0,
            TOP - 20.0,
            WIDTH + 40.0,
            700.0,
            fade(hall.dusk, 0.33),
        );
        for &(words, x, y) in hall.notices {
            notice(ink, letters, words, vec2(x, y));
        }
        kit::mouse(&mut Brush::small(
            ink,
            vec2(hall.mouse.0, hall.mouse.1),
            1.0,
        ));
        ground(ink, hall, layout);
        door(ink, letters, hall, layout.door);
        for floor in &layout.floors {
            slab(ink, floor, hall.trim);
        }
        for it in &layout.ladders {
            ladder(ink, it);
        }
    })
}

/// One room, with its paper, a dado, and a lamp that is on.
pub fn wall(ink: &mut Ink, room: &Room, left: f32, top: f32, foot: f32) {
    let &(right, colour, paper) = room;
    let (wide, high) = (right - left, foot - top);
    ink.hard = true;
    ink.rect(left, top, wide, high, colour);
    pattern(
        ink,
        paper,
        mix(colour, CREAM, 0.13),
        vec2(left, top),
        vec2(right, foot - 42.0),
    );
    // The lower part of the wall is boarded.
    let wood = mix(colour, DARK, 0.4);
    ink.rect(left, foot - 42.0, wide, 42.0, wood);
    ink.rect(left, foot - 45.0, wide, 4.0, mix(colour, CREAM, 0.34));
    let boards = (wide / 38.0).round().max(1.0);
    for k in 0..boards as usize {
        let x = left + wide * (k as f32 + 0.5) / boards;
        let half = wide / boards / 2.0 - 5.0;
        ink.rect(
            x - half,
            foot - 36.0,
            half * 2.0,
            28.0,
            mix(colour, DARK, 0.26),
        );
        ink.rect(x - half, foot - 36.0, half * 2.0, 2.0, mix(wood, DARK, 0.5));
    }
    // A lamp in the middle, with its light in two hard-edged pools.
    let lamp = (left + right) / 2.0;
    for (near, far, bright) in [(18.0, 0.46, 0.13), (11.0, 0.28, 0.14)] {
        let reach = (wide * far).min(130.0);
        ink.convex(
            &[
                vec2(lamp - near, top + 34.0),
                vec2(lamp + near, top + 34.0),
                vec2(lamp + reach, foot),
                vec2(lamp - reach, foot),
            ],
            fade(hex(0xffd070), bright),
        );
    }
    ink.rect(left, top, wide, 6.0, mix(colour, DARK, 0.55));
    // The wall between this room and the next, which is cut through.
    ink.rect(right - 7.0, top, 7.0, high, mix(colour, DARK, 0.62));
    ink.rect(left, top, 3.0, high, mix(colour, CREAM, 0.3));
    ink.hard = false;
    let mut b = Brush::small(ink, vec2(lamp, top), 1.0);
    b.line(&[(0.0, 0.0), (0.0, -22.0)], 2.0, GOLD);
    b.block(
        &[(-6.0, -21.0), (-19.0, -35.0), (19.0, -35.0), (6.0, -21.0)],
        mix(colour, hex(0xff9040), 0.7),
    );
    b.dot((0.0, -36.0), 7.0, 4.0, CREAM);
}

/// Shapes in rows on a wall, inside a rectangle.
fn pattern(ink: &mut Ink, paper: Paper, paint: Color, low: Vec2, high: Vec2) {
    let size = high - low;
    if paper == Paper::Stripes {
        let count = (size.x / 26.0).round().max(1.0);
        for k in 0..count as usize {
            let step = size.x / count;
            ink.rect(
                low.x + step * (k as f32 + 0.25),
                low.y,
                step / 2.0,
                size.y,
                paint,
            );
        }
        return;
    }
    if paper == Paper::Planks {
        let count = (size.y / 21.0).round().max(1.0);
        let step = size.y / count;
        for k in 0..count as usize {
            let y = low.y + step * k as f32;
            let lit = if k % 2 == 0 { 0.0 } else { 0.5 };
            ink.rect(
                low.x,
                y,
                size.x,
                step - 2.4,
                mix(paint, DARK, 0.2 + lit * 0.2),
            );
            let join = low.x + size.x * (0.23 + 0.31 * (k % 3) as f32);
            ink.rect(join, y, 2.4, step - 2.4, mix(paint, DARK, 0.5));
        }
        return;
    }
    let step = match paper {
        Paper::Bricks => vec2(52.0, 22.0),
        Paper::Checks => vec2(44.0, 44.0),
        Paper::Zigzag => vec2(44.0, 26.0),
        _ => vec2(42.0, 36.0),
    };
    let (columns, rows) = (
        (size.x / step.x).round().max(1.0),
        (size.y / step.y).round(),
    );
    let step = size / vec2(columns, rows);
    for row in 0..rows as usize {
        for column in 0..columns as usize {
            let odd = row % 2 == 1;
            let shift = if odd && paper != Paper::Checks {
                0.0
            } else {
                0.5
            };
            if shift == 0.0 && column == 0 {
                continue;
            }
            let at = low + step * vec2(column as f32 + shift, row as f32 + 0.5);
            let shape: &[P] = match paper {
                Paper::Dots => &[
                    (-5.0, 0.0),
                    (-2.5, -4.6),
                    (2.5, -4.6),
                    (5.0, 0.0),
                    (2.5, 4.6),
                    (-2.5, 4.6),
                ],
                Paper::Diamonds => &[(-9.0, 0.0), (0.0, -13.0), (9.0, 0.0), (0.0, 13.0)],
                Paper::Stars => {
                    for turn in [0.2, 0.2 + TAU / 4.0] {
                        let way = Vec2::from_angle(turn);
                        let (long, thin) = (way * 9.0, way.perp() * 2.6);
                        ink.convex(&[at - long, at - thin, at + long, at + thin], paint);
                    }
                    continue;
                }
                Paper::Leaves => &[(-9.0, 7.0), (-6.0, -5.0), (9.0, -9.0), (5.0, 5.0)],
                Paper::Bricks => &[(-23.0, -8.5), (23.0, -8.5), (23.0, 8.5), (-23.0, 8.5)],
                Paper::Checks if (row + column) % 2 == 0 => {
                    let half = step / 2.0;
                    ink.rect(at.x - half.x, at.y - half.y, step.x, step.y, paint);
                    continue;
                }
                Paper::Zigzag => {
                    for side in [-1.0, 1.0] {
                        let x = |by: f32| at.x + step.x * by * side;
                        ink.convex(
                            &[
                                vec2(at.x, at.y - 9.0),
                                vec2(x(0.5), at.y + 4.0),
                                vec2(x(0.5), at.y + 10.0),
                                vec2(at.x, at.y - 3.0),
                            ],
                            paint,
                        );
                    }
                    continue;
                }
                Paper::Notes => &[
                    (-7.0, 6.0),
                    (-5.0, 10.0),
                    (3.0, 9.0),
                    (4.0, -4.0),
                    (10.0, -1.0),
                    (9.0, -7.0),
                    (1.0, -11.0),
                    (0.0, 3.0),
                ],
                Paper::Checks | Paper::Stripes | Paper::Planks => continue,
            };
            let points: Vec<Vec2> = shape.iter().map(|&(x, y)| at + vec2(x, y)).collect();
            super::brush::fill(ink, &points, paint);
        }
    }
}

/// Where a lift runs: a dark recess with rails, and a wheel over it.
fn hoistway(ink: &mut Ink, x: f32, top: f32, foot: f32) {
    let (left, wide) = (x - LIFT, LIFT * 2.0);
    let above = top - 104.0;
    ink.rect(left, above, wide, foot - above, hex(0x140a30));
    for side in [-1.0, 1.0] {
        ink.rect(
            x + side * (LIFT - 4.0) - 2.0,
            above,
            4.0,
            foot - above,
            hex(0x6a4c9c),
        );
    }
    let mut y = above + 18.0;
    while y < foot - 10.0 {
        ink.rect(left + 6.0, y, wide - 12.0, 3.0, hex(0x281850));
        y += 26.0;
    }
    ink.circle(vec2(x, above + 12.0), 13.0, GOLD);
    ink.circle(vec2(x, above + 12.0), 7.0, hex(0x7c4818));
}

/// A small card on the wall.
fn notice(ink: &mut Ink, letters: &Lettering, words: &str, at: Vec2) {
    let style = Style::new(8.6, hex(0x401c50))
        .weight(0.17)
        .spread(0.07)
        .narrow(0.94)
        .lightest()
        .centred();
    let lines = letters.lines(words, &style, 96.0);
    let wide = lines
        .iter()
        .map(|line| letters.width(line, &style))
        .fold(0.0, f32::max)
        + 14.0;
    let high = 13.0 * lines.len() as f32 + 7.0;
    let corner = at - vec2(wide, high) / 2.0;
    ink.rect(corner.x + 2.0, corner.y + 3.0, wide, high, fade(DARK, 0.5));
    ink.rect(corner.x, corner.y, wide, high, hex(0xd0b48c));
    for (k, line) in lines.iter().enumerate() {
        letters.write(
            ink,
            line,
            vec2(at.x, corner.y + 6.0 + 13.0 * k as f32),
            &style,
        );
    }
}

/// Whatever the lowest floor stands on.
fn ground(ink: &mut Ink, hall: &Hall, layout: &Layout) {
    let y = layout.door.y;
    ink.hard = true;
    ink.rect(-20.0, y, WIDTH + 40.0, 60.0, hall.ground);
    for row in 0..2 {
        for k in 0..27 {
            let x = -20.0 + 50.0 * k as f32 + 25.0 * row as f32;
            ink.rect(
                x,
                y + 17.0 + 13.0 * row as f32,
                46.0,
                10.0,
                mix(hall.ground, CREAM, 0.1),
            );
        }
    }
    ink.hard = false;
}

/// The door at which the player wakes.
fn door(ink: &mut Ink, letters: &Lettering, hall: &Hall, at: Vec2) {
    let mut b = Brush::new(ink, vec2(at.x + 10.0, at.y), 1.0);
    b.coat(
        &[
            (-34.0, 0.0),
            (-34.0, 70.0),
            (-24.0, 92.0),
            (0.0, 102.0),
            (24.0, 92.0),
            (34.0, 70.0),
            (34.0, 0.0),
        ],
        CREAM,
    );
    b.coat(
        &[
            (-28.0, 0.0),
            (-28.0, 68.0),
            (-19.0, 86.0),
            (0.0, 95.0),
            (19.0, 86.0),
            (28.0, 68.0),
            (28.0, 0.0),
        ],
        hall.door,
    );
    for (x, y, wide, high) in [
        (-12.0, 48.0, 9.0, 20.0),
        (12.0, 48.0, 9.0, 20.0),
        (-12.0, 18.0, 9.0, 13.0),
        (12.0, 18.0, 9.0, 13.0),
    ] {
        b.mark(
            &[
                (x - wide, y - high),
                (x - wide, y + high),
                (x + wide, y + high),
                (x + wide, y - high),
            ],
            mix(hall.door, DARK, 0.26),
        );
    }
    b.dot((21.0, 34.0), 3.2, 3.2, GOLD);
    // A moon on it, since this is where the beds are.
    b.dot((0.0, 78.0), 8.0, 8.0, GOLD);
    b.dot((3.6, 80.0), 6.6, 6.6, hall.door);
    let style = Style::new(9.0, CREAM).weight(0.2).light().centred();
    ink.rect(at.x - 18.0, at.y - 116.0, 56.0, 15.0, DARK);
    letters.write(ink, "BEDS", vec2(at.x + 10.0, at.y - 113.0), &style);
}

/// A floor: a pale edge to stand on, a coloured front, and a shadow under it.
fn slab(ink: &mut Ink, floor: &Floor, trim: Color) {
    let (left, wide, y) = (floor.left, floor.right - floor.left, floor.y);
    ink.rect(left, y + SLAB, wide, 11.0, fade(DARK, 0.42));
    ink.rect(left - 1.6, y - 1.6, wide + 3.2, SLAB + 3.2, DARK);
    ink.rect(left, y, wide, SLAB, trim);
    ink.rect(left, y + 10.0, wide, SLAB - 10.0, mix(trim, DARK, 0.42));
    ink.hard = true;
    let count = (wide / 40.0).round() as usize;
    for k in 0..count {
        let x = left + 40.0 * k as f32 + 20.0;
        let peg = [
            vec2(x - 5.0, y + 8.6),
            vec2(x, y + 6.0),
            vec2(x + 5.0, y + 8.6),
            vec2(x, y + 12.0),
        ];
        ink.convex(&peg, mix(trim, CREAM, 0.45));
    }
    ink.hard = false;
    ink.rect(left, y, wide, 5.0, CREAM);
    // Brass at the ends, where it is a long way down.
    for (x, off) in [(left, 0.0), (floor.right - 5.0, 0.0)] {
        if x > 1.0 && x < WIDTH - 6.0 {
            ink.rect(x + off, y, 5.0, SLAB, GOLD);
        }
    }
}

fn ladder(ink: &mut Ink, ladder: &Ladder) {
    let (x, top, foot) = (ladder.x, ladder.top - 9.0, ladder.bottom);
    ink.rect(
        x - 11.0,
        top + 10.0,
        22.0,
        foot - top - 10.0,
        fade(DARK, 0.45),
    );
    let rungs = ((foot - top) / 15.0) as usize;
    for k in 0..rungs {
        let y = foot - 9.0 - 15.0 * k as f32;
        ink.rect(x - 13.0, y - 1.4, 26.0, 6.8, DARK);
        ink.rect(x - 13.0, y, 26.0, 4.0, hex(0xffe49a));
    }
    for side in [-1.0, 1.0] {
        let x = x + 14.0 * side;
        ink.rect(x - 4.4, top - 1.5, 8.8, foot - top + 1.5, DARK);
        ink.rect(x - 2.9, top, 5.8, foot - top, hex(0xffb020));
        ink.rect(x - 2.9, top, 2.2, foot - top, hex(0xffe49a));
        ink.circle(vec2(x, top), 5.6, DARK);
        ink.circle(vec2(x, top), 4.2, GOLD);
    }
}

/// A lift. Its board looks like a floor, since it is one.
pub fn lift(ink: &mut Ink, lift: &Lift, time: f32) {
    let (x, y) = (lift.at.x, lift.at.y);
    let above = lift.reach().0 - 92.0;
    for side in [-1.0, 1.0] {
        ink.rect(
            x + side * 9.0 - 1.2,
            above,
            2.4,
            y - above - 60.0,
            hex(0xc8a0e0),
        );
        ink.line(
            vec2(x + side * 9.0, y - 61.0),
            vec2(x + side * (LIFT - 5.0), y),
            2.4,
            hex(0xc8a0e0),
        );
    }
    ink.rect(x - LIFT - 1.8, y - 1.8, LIFT * 2.0 + 3.6, 21.0, DARK);
    ink.rect(x - LIFT, y, LIFT * 2.0, 17.0, hex(0xe02c60));
    ink.rect(x - LIFT, y + 11.0, LIFT * 2.0, 6.0, hex(0x8c1450));
    ink.rect(x - LIFT, y, LIFT * 2.0, 5.0, CREAM);
    // It says which way it goes next, and thinks about it while it waits.
    let lit = lift.waiting <= 0.0 || (time * 6.0) as i32 % 2 == 0;
    let up = if lift.rising { -1.0 } else { 1.0 };
    for side in [-22.0, 0.0, 22.0] {
        let paint = if lit { GOLD } else { hex(0x8c1450) };
        let at = vec2(x + side, y + 11.0);
        ink.convex(
            &[
                at + vec2(-6.0, -3.0 * up),
                at + vec2(6.0, -3.0 * up),
                at + vec2(0.0, 4.0 * up),
            ],
            paint,
        );
    }
}
