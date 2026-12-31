//! The farm from above: grass, tracks with ruts, the river's banks and the hedge at home.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kitten::{coat_of, curled};
use super::palette::{LIME, Palette, SOOT, WHITE, palette};
use super::river::{self, basket};
use crate::river_hop::{BASKETS, FARMS, HOME, MIDDLE, START, basket_x};
use crate::shared::ink::{Ink, Place, Print, fade, mix};
use crate::shared::model::{Lamp, Pen, oval};
use crate::shared::options::RENDER_SCALE;
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

/// How far apart the rows are.
pub const ROW: f32 = 60.0;
/// The bottom of the farm, where the panel begins.
pub const FLOOR: f32 = 660.0;
pub const RIVER_TOP: f32 = 60.0;
pub const RIVER_FOOT: f32 = 300.0;

/// The middle of a row.
pub fn row_y(row: f32) -> f32 {
    FLOOR - ROW / 2.0 - ROW * row
}

pub fn pen<'a>(ink: &'a mut Ink, colours: &Palette, at: Vec2, way: f32, size: f32) -> Pen<'a> {
    Pen {
        ink,
        lamp: Lamp::at(colours.light, at.x),
        place: Place::new(at).scaled(way * size, size),
    }
}

/// The ground of every farm, which keeps still and so is drawn only once.
pub struct Atlas {
    lands: Vec<Print>,
}

impl Atlas {
    pub fn new() -> Self {
        let lands = (1..=FARMS)
            .map(|farm| Print::new(RENDER_SCALE, |ink| land(ink, farm)))
            .collect();
        Self { lands }
    }

    pub fn draw(&self, ink: &mut Ink, farm: usize, time: f32) {
        river::water(ink, palette(farm), time);
        ink.print(&self.lands[farm.clamp(1, FARMS) - 1]);
    }
}

/// A band of ground right across, with a wavering edge above and below.
fn band(ink: &mut Ink, top: f32, bottom: f32, wave: f32, seed: u64, colour: Color) {
    let tops: Vec<f32> = (0..=42)
        .map(|k| top + wave * (hash(seed, k) - 0.5))
        .collect();
    ink.skyline(-20.0, 32.0, &tops, |k| {
        let low = bottom + wave * (hash(seed + 1, k as i64) - 0.5);
        (low, colour, colour)
    });
}

fn land(ink: &mut Ink, farm: usize) {
    let colours = palette(farm);
    let [track, rut] = colours.track;
    let [grass, tuft] = colours.grass;

    // The tracks, each with its two ruts and a verge between it and the next.
    ink.rect(-20.0, 330.0, WIDTH + 40.0, 300.0, track);
    for row in START + 1..MIDDLE {
        let y = row_y(row as f32);
        if row % 2 == 0 {
            let paler = mix(track, WHITE, 0.09);
            ink.rect(-20.0, y - ROW / 2.0, WIDTH + 40.0, ROW, paler);
        }
        for off in [6.0, 21.0] {
            band(ink, y + off - 3.5, y + off + 3.5, 2.4, 80 + row as u64, rut);
        }
        if row + 1 < MIDDLE {
            for k in 0..9_i64 {
                let x = WIDTH * (k as f32 + 0.7 * hash(81, k + 20 * row as i64)) / 9.0;
                tufts(ink, vec2(x, y - ROW / 2.0 + 4.0), 0.8, tuft);
            }
        }
    }

    // Grass to start from, and in the middle, with the river's near bank along it.
    let edge = mix(tuft, SOOT, 0.35);
    band(ink, 599.0, 700.0, 9.0, 84, tuft);
    band(ink, 604.0, 700.0, 9.0, 84, grass);
    band(ink, RIVER_FOOT - 7.0, 366.0, 7.0, 86, edge);
    band(ink, RIVER_FOOT + 1.0, 362.0, 9.0, 88, grass);
    for (row, seed) in [(START, 90), (MIDDLE, 91)] {
        let y = row_y(row as f32);
        for k in 0..18_i64 {
            let chance = |i: i64| hash(seed, k * 4 + i);
            let at = vec2(
                WIDTH * (k as f32 + chance(0)) / 18.0,
                y - 17.0 + 38.0 * chance(1),
            );
            if chance(2) < 0.52 {
                flower(ink, colours, at, 0.8 + 0.4 * chance(3));
            } else {
                tufts(ink, at, 1.1, tuft);
            }
        }
    }
    far_bank(ink, colours, farm);
}

fn tufts(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    ink.hard = true;
    for (x, lean) in [(-5.0, -4.0), (0.0, 0.0), (5.0, 4.0)] {
        let blade = [
            at + vec2(x - 2.6, 0.0) * size,
            at + vec2(x + 2.6, 0.0) * size,
            at + vec2(x + lean, -12.0) * size,
        ];
        ink.convex(&blade, colour);
    }
    ink.hard = false;
}

fn flower(ink: &mut Ink, colours: &Palette, at: Vec2, size: f32) {
    ink.hard = true;
    for k in 0..5 {
        let turn = Vec2::from_angle(k as f32 * 1.2566 + at.x);
        let across = turn.perp() * 3.6;
        let petal = [
            turn * 2.0,
            turn * 6.0 + across,
            turn * 9.0,
            turn * 6.0 - across,
        ]
        .map(|point| at + point * vec2(1.0, 0.86) * size);
        ink.convex(&petal, colours.bloom);
    }
    let heart = mix(colours.bloom, colours.track[1], 0.75);
    let middle = [
        vec2(-3.0, 0.0),
        vec2(0.0, -2.6),
        vec2(3.0, 0.0),
        vec2(0.0, 2.6),
    ];
    ink.convex(&middle.map(|point| at + point * size), heart);
    ink.hard = false;
}

/// The hedge, with a gap for each basket.
fn far_bank(ink: &mut Ink, colours: &Palette, farm: usize) {
    let [grass, tuft] = colours.grass;
    // Its shadow lies on the water.
    ink.rect(-20.0, 50.0, WIDTH + 40.0, 24.0, fade(SOOT, 0.4));
    band(ink, -20.0, 64.0, 5.0, 95, mix(tuft, SOOT, 0.4));
    band(ink, -20.0, 57.0, 5.0, 97, grass);
    let lamp = Lamp::at(colours.light, 0.0);
    for gap in 0..=BASKETS {
        let middle = basket_x(gap) - 128.0;
        for (k, (x, y, radius)) in [
            (-52.0, 14.0, 27.0),
            (52.0, 14.0, 27.0),
            (0.0, 6.0, 38.0),
            (-28.0, 30.0, 25.0),
            (29.0, 31.0, 25.0),
        ]
        .into_iter()
        .enumerate()
        {
            let at = vec2(middle + x, y);
            let bush = oval(at, vec2(radius, radius * 0.94));
            lamp.small(ink, &bush, colours.hedge);
            for n in 0..2_i64 {
                let seed = (gap * 32 + k * 4) as i64 + n;
                let off = Vec2::from_angle(6.3 * hash(98, seed)) * radius * 0.6;
                let size = 0.5 + 0.35 * hash(99, seed);
                if farm == 4 {
                    // Snow lies along the top.
                    let cap = at + vec2(off.x, -radius * 0.55 - 0.1 * off.y);
                    ink.convex(&oval(cap, vec2(12.0, 6.0)), WHITE);
                } else {
                    flower(ink, colours, at + off, size);
                }
            }
        }
        for x in [-30.0, 0.0, 30.0] {
            let blade = if farm == 4 {
                grass
            } else {
                mix(grass, LIME, 0.35)
            };
            tufts(ink, vec2(middle + x, 60.0), 1.0, blade);
        }
    }
}

/// Every basket, and whoever is asleep in one.
pub fn baskets(ink: &mut Ink, colours: &Palette, sleepers: &[Option<usize>], time: f32) {
    let y = row_y(HOME as f32) + 20.0;
    for (k, sleeper) in sleepers.iter().enumerate() {
        let at = vec2(basket_x(k), y);
        let mut pen = pen(ink, colours, at, 1.0, 1.0);
        basket(&mut pen, false);
        if let Some(turn) = sleeper {
            pen.place.at.y -= 9.0;
            curled(&mut pen, coat_of(*turn), time + k as f32);
            pen.place.at.y += 9.0;
        }
        basket(&mut pen, true);
    }
}

/// Petals, leaves, snow or fireflies on the wind.
pub fn weather(ink: &mut Ink, farm: usize, time: f32) {
    let colour = palette(farm).drift;
    for k in 0..26_i64 {
        let chance = |i: i64| hash(100, k * 4 + i);
        let speed = 14.0 + 22.0 * chance(2);
        if farm == FARMS {
            // Fireflies wander, and come and go.
            let at = vec2(
                WIDTH * chance(0) + 40.0 * (time * 0.4 + 7.0 * chance(1)).sin(),
                300.0 + 350.0 * chance(1) + 22.0 * (time * 0.7 + 9.0 * chance(0)).sin(),
            );
            let glow = (time * (0.9 + chance(2)) + 6.0 * chance(3)).sin().max(0.0);
            if glow <= 0.0 {
                continue;
            }
            ink.circle(at, 8.0, fade(colour, 0.3 * glow));
            ink.circle(at, 3.0, fade(colour, glow));
            continue;
        }
        let x = (WIDTH * chance(0) + time * speed * 0.7) % (WIDTH + 40.0) - 20.0;
        let y = (FLOOR * chance(1) + time * speed) % (FLOOR + 20.0) - 10.0;
        let size = 3.0 + 2.6 * chance(3);
        if farm == 4 {
            ink.convex(&oval(vec2(x, y), vec2(size, size)), fade(colour, 0.9));
        } else {
            let turn = Vec2::from_angle(time * (0.6 + chance(2)) + k as f32);
            let petal = [
                vec2(-1.7, 0.0),
                vec2(0.0, -0.8),
                vec2(1.7, 0.0),
                vec2(0.0, 0.8),
            ]
            .map(|at| vec2(x, y) + turn.rotate(at * size));
            ink.convex(&petal, colour);
        }
    }
}
