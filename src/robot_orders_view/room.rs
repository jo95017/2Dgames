//! A room, with the robot in it: a slab that floats before a planet, with blocks for walls.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GLOW, GOLD, MINT, Palette, RUBY, SOOT, TEAL, WHITE, palette};
use super::robot::{Pose, bolt, robot};
use super::tiles::plate;
use crate::robot_orders::{Cell, Order, Room, Way, World};
use crate::shared::ink::{Ink, Place, fade, mix};
use crate::shared::model::{Lamp, Pen, oval};
use crate::shared::random::hash;

/// The middle of the part of the picture that a room may fill, and how large that is.
const MIDDLE: Vec2 = vec2(412.0, 338.0);
const SPACE: Vec2 = vec2(744.0, 522.0);
/// How tall a block is, as a share of a square.
const TALL: f32 = 0.17;

/// Where a room is in the picture.
#[derive(Debug, Clone, Copy)]
pub struct Plan {
    corner: Vec2,
    pub cell: f32,
}

impl Plan {
    pub fn of(room: &Room) -> Self {
        let (wide, tall) = (room.wide as f32, room.tall as f32);
        let cell = (SPACE.x / wide).min(SPACE.y / (tall + TALL)).min(124.0);
        let corner = MIDDLE - vec2(wide, tall - TALL) * cell / 2.0;
        Self { corner, cell }
    }

    /// The middle of a square, which may be part of the way to the next.
    pub fn middle(&self, x: f32, y: f32) -> Vec2 {
        self.corner + vec2(x + 0.5, y + 0.5) * self.cell
    }

    pub fn at(&self, (x, y): Cell) -> Vec2 {
        self.middle(x as f32, y as f32)
    }
}

pub fn pen<'a>(ink: &'a mut Ink, colours: &Palette, at: Vec2, way: f32, size: f32) -> Pen<'a> {
    Pen {
        ink,
        lamp: Lamp::at(colours.light, at.x),
        place: Place::new(at).scaled(way * size, size),
    }
}

pub fn sky(ink: &mut Ink, colours: &Palette, time: f32) {
    let mut rings = [(0.0, WHITE); 6];
    for (k, colour) in colours.sky.iter().enumerate() {
        rings[k] = (130.0 + 118.0 * k as f32, *colour);
    }
    rings[5].0 = 1_700.0;
    ink.target(colours.heart, &rings);
    // Stars keep to the dark.
    for k in 0..44_i64 {
        let at = vec2(1_280.0 * hash(51, k), 640.0 * hash(52, k));
        if at.distance(colours.heart) < 640.0 {
            continue;
        }
        let glow = 0.55 + 0.45 * (time * (0.6 + hash(53, k)) + k as f32).sin();
        star(ink, at, 2.0 + 4.0 * hash(54, k), fade(colours.sky[0], glow));
    }
}

/// A star with four points.
pub fn star(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    for way in [vec2(1.0, 0.28), vec2(0.28, 1.0)] {
        let points = [
            vec2(-1.0, 0.0),
            vec2(0.0, -1.0),
            vec2(1.0, 0.0),
            vec2(0.0, 1.0),
        ];
        ink.convex(&points.map(|point| at + point * way * size), colour);
    }
}

/// The slab, its floor, and everything that lies flat on it.
fn ground(ink: &mut Ink, colours: &Palette, world: &World, plan: Plan, time: f32) {
    let room = &world.room;
    let cell = plan.cell;
    let edge = 13.0;
    let corner = plan.corner - Vec2::splat(edge);
    let size = vec2(room.wide as f32, room.tall as f32) * cell + Vec2::splat(2.0 * edge);
    let deep = 24.0;
    ink.convex(
        &plate(corner + vec2(14.0, deep + 16.0), size, 14.0),
        fade(SOOT, 0.3),
    );
    ink.convex(
        &plate(corner + vec2(0.0, deep), size, 14.0),
        mix(colours.slab, SOOT, 0.55),
    );
    let top = plate(corner, size, 14.0);
    ink.convex(&top, colours.slab);
    ink.crescent(
        &top,
        vec2(-0.6, -0.8),
        1.0,
        3.4,
        mix(colours.slab, colours.sky[1], 0.6),
    );

    for y in 0..room.tall {
        for x in 0..room.wide {
            if !room.is_floor((x, y)) {
                continue;
            }
            let at = plan.corner + vec2(x as f32, y as f32) * cell;
            let paint = colours.floor[((x + y) % 2) as usize];
            let square = plate(at + Vec2::splat(2.0), Vec2::splat(cell - 4.0), cell * 0.07);
            ink.convex(&square, paint);
            // A block above or to the left throws a shadow.
            let shade = fade(colours.slab, 0.26);
            if !room.is_floor((x - 1, y)) && x > 0 {
                ink.rect(at.x + 2.0, at.y + 4.0, cell * 0.16, cell - 8.0, shade);
            }
        }
    }

    let size = cell / 100.0;
    charger(
        ink,
        colours,
        plan.at(room.charger),
        size,
        world.bolts_left().is_empty(),
        time,
    );
    for (k, door) in room.doors.iter().enumerate() {
        let mut pen = pen(ink, colours, plan.at(door.switch), 1.0, size);
        switch(&mut pen, world.is_open(k));
    }
}

fn charger(ink: &mut Ink, colours: &Palette, at: Vec2, size: f32, ready: bool, time: f32) {
    let ring = |ink: &mut Ink, radius: f32, colour: Color| {
        ink.convex(&oval(at, vec2(radius, radius * 0.86) * size), colour);
    };
    if ready {
        ring(ink, 45.0 + 3.0 * (time * 4.0).sin(), fade(MINT, 0.5));
    }
    ring(ink, 40.0, mix(TEAL, SOOT, 0.45));
    ring(ink, 36.0, TEAL);
    ring(ink, 27.0, if ready { MINT } else { mix(TEAL, SOOT, 0.35) });
    let mut pen = pen(ink, colours, at, 1.0, size);
    bolt(&mut pen, Vec2::ZERO, 21.0, if ready { SOOT } else { GOLD });
}

fn switch(pen: &mut Pen, pressed: bool) {
    let base = pen.oval(vec2(0.0, -4.0), vec2(31.0, 25.0));
    pen.flat(&base, mix(RUBY, SOOT, 0.65));
    let lift = if pressed { -3.0 } else { 6.0 };
    let cap = pen.oval(vec2(0.0, lift), vec2(24.0, 18.0));
    let under = pen.oval(vec2(0.0, -3.0), vec2(24.0, 18.0));
    pen.flat(&under, mix(RUBY, SOOT, 0.4));
    if pressed {
        pen.flat(&cap, mix(RUBY, SOOT, 0.25));
    } else {
        pen.solid(&cap, CORAL);
    }
}

/// A door across the whole square: striped bars, which sink into the floor.
fn door(ink: &mut Ink, at: Vec2, cell: f32, open: f32) {
    let half = cell * 0.46;
    let foot = at + vec2(-half, cell * 0.4);
    ink.rect(
        foot.x,
        foot.y - cell * 0.62,
        half * 2.0,
        cell * 0.62,
        mix(RUBY, SOOT, 0.72),
    );
    let tall = cell * 0.98 * (1.0 - open);
    if tall < 3.0 {
        return;
    }
    const BARS: usize = 5;
    let wide = half * 2.0 / BARS as f32;
    for k in 0..BARS {
        let x = foot.x + wide * k as f32;
        let colour = if k % 2 == 0 { RUBY } else { WHITE };
        ink.rect(x, foot.y - tall, wide, tall, colour);
        ink.rect(
            x,
            foot.y - tall,
            wide * 0.24,
            tall,
            mix(colour, WHITE, 0.45),
        );
        ink.rect(
            x + wide * 0.76,
            foot.y - tall,
            wide * 0.24,
            tall,
            mix(colour, SOOT, 0.35),
        );
        ink.rect(x, foot.y - tall - 7.0, wide, 8.0, mix(colour, WHITE, 0.3));
    }
}

fn block(ink: &mut Ink, colours: &Palette, at: Vec2, cell: f32, lower: bool) {
    let lamp = Lamp::at(colours.light, at.x);
    let tones = lamp.tones(colours.block);
    let half = cell / 2.0 - 1.0;
    let rise = cell * TALL;
    let corner = at - vec2(half, half + rise);
    // The front shows only where the square below is floor.
    if lower {
        let (left, right) = (at.x - half, at.x + half);
        let (top, foot) = (at.y + half - rise, at.y + half);
        ink.rect(left, top - 8.0, right - left, foot - top + 8.0, tones.shade);
        ink.rect(left, foot - 7.0, right - left, 7.0, tones.deep);
    }
    let size = Vec2::splat(half * 2.0);
    let face = plate(corner, size, cell * 0.06);
    ink.convex(&face, tones.base);
    let inner = plate(corner + size * 0.15, size * 0.7, cell * 0.06);
    ink.crescent(&face, vec2(-0.7, -0.7), 1.0, 4.0, tones.rim);
    ink.convex(&inner, tones.light);
    ink.crescent(&inner, vec2(0.6, 0.8), 0.3, f32::MAX, tones.base);
}

/// A six-sided nut, which turns over a little shadow.
fn nut(pen: &mut Pen, time: f32) {
    pen.flat(
        &pen.oval(vec2(3.0, -20.0), vec2(20.0, 7.0)),
        fade(SOOT, 0.3),
    );
    let lift = 6.0 + 4.0 * (time * 2.6).sin();
    let turn = 0.35 * (time * 1.7).sin();
    let six = |radius: f32| -> Vec<Vec2> {
        (0..6)
            .map(|k| {
                let arm = Vec2::from_angle(turn + TAU * k as f32 / 6.0);
                arm * vec2(radius, radius * 0.94) + vec2(0.0, lift)
            })
            .collect()
    };
    let under: Vec<Vec2> = six(25.0).iter().map(|&at| at - vec2(0.0, 6.0)).collect();
    pen.flat(&under, mix(GOLD, SOOT, 0.5));
    pen.solid(&six(25.0), GOLD);
    pen.flat(
        &pen.oval(vec2(0.0, lift), vec2(10.5, 10.0)),
        mix(GOLD, SOOT, 0.7),
    );
}

/// The robot's place in a room, part of the way from one square to the next.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub pose: Pose,
}

pub fn room(ink: &mut Ink, world: &World, spot: &Spot, doors: &[f32], time: f32) {
    let colours = palette(world.number);
    let plan = Plan::of(&world.room);
    let size = plan.cell / 100.0;
    ground(ink, colours, world, plan, time);

    let row = (spot.y + 0.4).floor() as i32;
    for y in 0..world.room.tall {
        for x in 0..world.room.wide {
            let at = plan.at((x, y));
            if !world.room.is_floor((x, y)) {
                let lower = world.room.is_floor((x, y + 1)) || y + 1 == world.room.tall;
                block(ink, colours, at, plan.cell, lower);
            } else if world.bolts_left().contains(&(x, y)) {
                nut(&mut pen(ink, colours, at, 1.0, size), time + x as f32);
            }
            for (k, _) in world
                .room
                .doors
                .iter()
                .enumerate()
                .filter(|(_, d)| d.at == (x, y))
            {
                door(ink, at, plan.cell, doors.get(k).copied().unwrap_or(0.0));
            }
        }
        if y == row {
            let at = plan.middle(spot.x, spot.y) + vec2(0.0, 30.0 * size);
            // Which way it faces matters only to a robot that turns.
            if world.orders().contains(&Order::Forward) {
                pointer(ink, plan, spot, world.robot.way);
            }
            ink.ellipse(
                at + vec2(4.0, 0.0) * size,
                vec2(38.0, 11.0) * size,
                fade(SOOT, 0.35),
            );
            let way = if spot.pose.way == Way::Left {
                -1.0
            } else {
                1.0
            };
            robot(&mut pen(ink, colours, at, way, size * 0.98), &spot.pose);
        }
    }
}

/// A chevron on the floor in front of the robot, for which way it faces. It stays when the
/// robot turns to us.
fn pointer(ink: &mut Ink, plan: Plan, spot: &Spot, way: Way) {
    let way = match way {
        Way::Up => vec2(0.0, -1.0),
        Way::Right => vec2(1.0, 0.0),
        Way::Down => vec2(0.0, 1.0),
        Way::Left => vec2(-1.0, 0.0),
    };
    let from = plan.middle(spot.x, spot.y) + way * plan.cell * 0.44;
    let side = way.perp();
    let point = |along: f32, across: f32| from + (way * along + side * across) * plan.cell;
    for (grow, colour) in [(0.035, SOOT), (0.0, GLOW)] {
        ink.convex(
            &[
                point(-0.06 - grow, -0.19 - 1.6 * grow),
                point(0.12 + 1.6 * grow, 0.0),
                point(-0.06 - grow, 0.19 + 1.6 * grow),
            ],
            colour,
        );
    }
}
