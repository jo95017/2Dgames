//! The land and everything growing on it.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{self, BARK, CREAM, GOLD, LEAF, ORANGE, Palette, RED, WHITE};
use super::paper::{card, cut, disc};
use crate::castle_cannon::{Land, Wall};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::{hash, noise};
use crate::shared::stage::{HEIGHT, WIDTH};

const EDGE: f32 = 14.0;

/// The top of the water, where there is any.
pub fn water(castle: usize) -> Option<f32> {
    match castle {
        3 => Some(556.0),
        6 => Some(446.0),
        8 => Some(520.0),
        _ => None,
    }
}

/// Sky, sun, clouds and the hills in the distance.
pub fn distance(ink: &mut Ink, castle: usize, wind: i32, time: f32) {
    let papers = palette::of_castle(castle);
    let sky = [
        vec2(-EDGE, -EDGE),
        vec2(WIDTH + EDGE, -EDGE),
        vec2(WIDTH + EDGE, HEIGHT + EDGE),
        vec2(-EDGE, HEIGHT + EDGE),
    ];
    ink.convex_blend(&sky, (0.0, papers.top), (480.0, papers.low));

    let sun = vec2(300.0 + 90.0 * castle as f32, 130.0);
    for (radius, alpha) in [(120.0, 0.16), (88.0, 0.28)] {
        ink.circle(sun, radius, fade(papers.sun, alpha));
    }
    disc(ink, sun, Vec2::splat(56.0), papers.sun);

    let drift = 5.0 + 9.0 * wind as f32;
    for k in 0..5 {
        let chance = |i: i64| hash(castle as u64, k * 8 + i);
        let span = WIDTH + 320.0;
        let x = (chance(0) * span + time * drift * (0.7 + 0.6 * chance(1))).rem_euclid(span);
        let at = vec2(x - 160.0, 60.0 + 190.0 * chance(2));
        cloud(ink, at, 0.6 + 0.6 * chance(3), mix(WHITE, papers.low, 0.25));
    }

    ridge(ink, castle as u64, 400.0, 74.0, 210.0, papers.far);
    if castle == 5 || castle == 8 {
        // The sea lies beyond.
        ink.rect(-EDGE, 452.0, WIDTH + EDGE * 2.0, 300.0, papers.mid);
        for k in 0..12 {
            let x = WIDTH * hash(5, k) + 14.0 * (time + k as f32).sin();
            let y = 466.0 + 130.0 * hash(6, k);
            ink.rect(x, y, 46.0, 3.0, fade(WHITE, 0.35));
        }
    } else {
        ridge(ink, castle as u64 + 40, 470.0, 56.0, 130.0, papers.mid);
    }
}

fn ridge(ink: &mut Ink, seed: u64, y: f32, tall: f32, wide: f32, colour: Color) {
    const STEP: f32 = 16.0;
    let tops: Vec<f32> = (0..84)
        .map(|k| y - tall * noise(seed, k as f32 * STEP / wide))
        .collect();
    let shadow: Vec<f32> = tops.iter().map(|top| top - 6.0).collect();
    ink.skyline(-EDGE, STEP, &shadow, |_| {
        (HEIGHT + EDGE, fade(BARK, 0.12), fade(BARK, 0.12))
    });
    ink.skyline(-EDGE, STEP, &tops, |_| (HEIGHT + EDGE, colour, colour));
}

pub fn cloud(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    for (off, colour) in [(vec2(4.0, 6.0), fade(BARK, 0.1)), (Vec2::ZERO, colour)] {
        for (x, y, r) in [
            (-46.0, 6.0, 24.0),
            (-14.0, -8.0, 34.0),
            (26.0, -2.0, 30.0),
            (54.0, 9.0, 20.0),
        ] {
            let middle = at + off + vec2(x, y) * size;
            ink.disc_above(
                middle,
                Vec2::splat(r * size),
                at.y + off.y + 22.0 * size,
                colour,
            );
        }
    }
}

/// The sides of the hollow in the middle of the land that lies below `level`.
fn hollow(land: &Land, level: f32) -> (f32, f32) {
    let reach = |way: f32| {
        let mut x = 470.0;
        while land.at(x) > level - 8.0 && (200.0..760.0).contains(&x) {
            x += way;
        }
        x
    };
    (reach(-4.0), reach(4.0))
}

/// The ground itself, with any water in its hollows.
pub fn ground(ink: &mut Ink, castle: usize, land: &Land, time: f32) {
    let papers = palette::of_castle(castle);
    if let Some(level) = water(castle) {
        let blue = mix(hex(0x2f8fd0), papers.low, 0.15);
        let (from, to) = hollow(land, level);
        ink.rect(from, level, to - from, HEIGHT - level, blue);
        for k in 0..9 {
            let x = from + (to - from) * (0.12 + 0.7 * hash(9, k));
            let x = x + 8.0 * (time * 1.3 + k as f32 * 2.0).sin();
            let y = level + 7.0 + 26.0 * hash(10, k);
            ink.rect(x, y, 26.0, 3.0, fade(WHITE, 0.5));
        }
    }

    let (left, grain, heights) = land.skyline();
    let raised: Vec<f32> = heights.iter().map(|y| y - 7.0).collect();
    ink.skyline(left, grain, &raised, |_| {
        (HEIGHT + EDGE, fade(BARK, 0.16), fade(BARK, 0.16))
    });
    ink.skyline(left, grain, heights, |_| {
        (HEIGHT + EDGE, papers.edge, papers.edge)
    });
    let band = if castle == 7 { 26.0 } else { 13.0 };
    let under: Vec<f32> = heights
        .iter()
        .enumerate()
        .map(|(k, y)| y + band + 5.0 * noise(3, k as f32 / 2.0))
        .collect();
    ink.skyline(left, grain, &under, |_| {
        (HEIGHT + EDGE, papers.ground, papers.deep)
    });
    growing(ink, castle, land, papers, time);
}

/// Flowers, reeds, trees or rocks, set where nothing happens to them.
fn growing(ink: &mut Ink, castle: usize, land: &Land, papers: &Palette, time: f32) {
    let level = water(castle).unwrap_or(f32::INFINITY);
    for k in 0..26 {
        let chance = |i: i64| hash(castle as u64 + 70, k * 8 + i);
        let x = 14.0 + 48.6 * k as f32 + 30.0 * chance(0);
        let at = vec2(x, land.at(x));
        let near_gun = (60.0..190.0).contains(&x);
        if at.y > level || near_gun {
            continue;
        }
        let sway = 0.08 * (time * 1.5 + k as f32).sin();
        let big = k % 5 == 2 && x < 640.0;
        match castle {
            1 | 3 if big => tree(ink, at, 0.9 + 0.4 * chance(1), LEAF),
            1 => daisy(ink, at, 11.0 + 8.0 * chance(1), sway),
            2 if big => haystack(ink, at),
            2 => stalks(ink, at, sway, GOLD),
            3 => stalks(ink, at, sway, LEAF),
            4 => stalks(ink, at, sway, hex(0xe7a6ee)),
            5 if big => tree(ink, at, 0.8, LEAF),
            5 => daisy(ink, at, 10.0, sway),
            6 if big => cactus(ink, at),
            6 => rock(ink, at, 8.0 + 10.0 * chance(1), papers.mid),
            7 if big => pine(ink, at, 1.0 + 0.4 * chance(1)),
            7 => rock(ink, at, 7.0 + 8.0 * chance(1), papers.mid),
            _ if big => pine(ink, at, 0.9),
            _ => stalks(ink, at, sway, papers.edge),
        }
    }
}

fn daisy(ink: &mut Ink, at: Vec2, tall: f32, sway: f32) {
    let head = at + vec2(sway * tall * 2.0, -tall);
    ink.line(at, head, 2.4, LEAF);
    for k in 0..6 {
        ink.circle(
            head + Vec2::from_angle(TAU * k as f32 / 6.0) * 4.6,
            3.2,
            WHITE,
        );
    }
    ink.circle(head, 3.2, GOLD);
}

fn stalks(ink: &mut Ink, at: Vec2, sway: f32, colour: Color) {
    for k in -1..=1 {
        let lean = k as f32 * 6.0 + sway * 40.0;
        let tip = at + vec2(lean, -20.0 + 4.0 * (k as f32).abs());
        ink.convex(&[at + vec2(-2.5, 2.0), tip, at + vec2(2.5, 2.0)], colour);
    }
}

fn haystack(ink: &mut Ink, at: Vec2) {
    disc(ink, at - vec2(0.0, 18.0), vec2(26.0, 24.0), GOLD);
    ink.ring(at - vec2(0.0, 18.0), 14.0, 3.0, hex(0xd99a22));
    ink.ring(at - vec2(0.0, 18.0), 6.0, 3.0, hex(0xd99a22));
}

pub fn tree(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    card(
        ink,
        at - vec2(0.0, 20.0) * size,
        vec2(5.0, 22.0) * size,
        0.0,
        hex(0x8a5a34),
    );
    disc(
        ink,
        at - vec2(0.0, 62.0) * size,
        vec2(32.0, 34.0) * size,
        colour,
    );
    ink.circle(
        at - vec2(8.0, 70.0) * size,
        15.0 * size,
        mix(colour, GOLD, 0.3),
    );
}

fn pine(ink: &mut Ink, at: Vec2, size: f32) {
    let green = hex(0x2f6b56);
    card(
        ink,
        at - vec2(0.0, 6.0),
        vec2(4.0, 10.0) * size,
        0.0,
        hex(0x6b4630),
    );
    for k in 0..3 {
        let y = at.y - (14.0 + 20.0 * k as f32) * size;
        let half = (26.0 - 6.0 * k as f32) * size;
        cut(
            ink,
            &[
                vec2(at.x - half, y),
                vec2(at.x, y - 32.0 * size),
                vec2(at.x + half, y),
            ],
            mix(green, WHITE, 0.12 * k as f32),
        );
    }
}

fn cactus(ink: &mut Ink, at: Vec2) {
    let green = hex(0x4a8f55);
    card(ink, at - vec2(0.0, 28.0), vec2(8.0, 30.0), 0.0, green);
    for (side, y) in [(-1.0, 26.0), (1.0, 36.0)] {
        let arm = at + vec2(14.0 * side, -y);
        card(ink, arm, vec2(9.0, 5.0), 0.0, green);
        card(
            ink,
            arm + vec2(7.0 * side, -9.0),
            vec2(5.0, 12.0),
            0.0,
            green,
        );
    }
}

fn rock(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    cut(
        ink,
        &[
            at + vec2(-size * 1.3, 3.0),
            at + vec2(-size * 0.7, -size),
            at + vec2(size * 0.4, -size * 1.2),
            at + vec2(size * 1.3, 3.0),
        ],
        colour,
    );
}

/// A stone wall, as high as it must be.
pub fn wall(ink: &mut Ink, wall: &Wall, land: &Land) {
    let stone = hex(0x9a94a0);
    let base = land.at(wall.x) + 26.0;
    let half = vec2(wall.half, (base - wall.top) / 2.0);
    card(ink, vec2(wall.x, wall.top + half.y), half, 0.0, stone);
    let rows = ((base - wall.top) / 20.0) as usize;
    for row in 0..rows {
        let y = wall.top + 20.0 * row as f32;
        let dark = fade(BARK, 0.3);
        ink.rect(wall.x - wall.half, y + 18.0, wall.half * 2.0, 2.5, dark);
        let split = if row % 2 == 0 { -4.0 } else { 6.0 };
        ink.rect(wall.x + split, y, 2.5, 18.0, dark);
    }
    card(
        ink,
        vec2(wall.x, wall.top + 4.0),
        vec2(wall.half + 5.0, 6.0),
        0.0,
        mix(stone, WHITE, 0.35),
    );
}

/// A row of bunting between two places.
pub fn bunting(ink: &mut Ink, from: Vec2, to: Vec2, time: f32) {
    let place = |t: f32| from.lerp(to, t) + vec2(0.0, 26.0 * (t * PI).sin());
    let line: Vec<Vec2> = (0..=16).map(|k| place(k as f32 / 16.0)).collect();
    ink.stroke(&line, 2.5, BARK, false);
    for k in 0..12 {
        let at = place((k as f32 + 0.5) / 12.0);
        let lean = 3.0 * (time * 2.0 + k as f32).sin();
        let colour = [RED, GOLD, CREAM, ORANGE][k % 4];
        cut(
            ink,
            &[
                at - vec2(11.0, 0.0),
                at + vec2(11.0, 0.0),
                at + vec2(lean, 24.0),
            ],
            colour,
        );
    }
}
