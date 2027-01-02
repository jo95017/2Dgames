//! Behind each wall, one great shape in the wall's own light. Nothing here is as bright
//! as a brick.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{NIGHT, Palette, WHITE};
use crate::brick_bounce::{LEFT, RIGHT, TOP, VAULT};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

const MIDDLE: f32 = (LEFT + RIGHT) / 2.0;

pub fn draw(ink: &mut Ink, wall: usize, palette: &Palette, time: f32) {
    sky(ink, palette);
    match wall {
        1 => sunrise(ink, palette, time),
        2 => viaduct(ink, palette),
        3 => cords(ink, palette, time),
        4 => waves(ink, palette, time),
        5 => gate(ink, palette),
        6 => wheels(ink, palette, time),
        7 => city(ink, palette, time),
        8 => shafts(ink, palette, time),
        _ => vault(ink, palette, time),
    }
}

/// The light from top to bottom, over the whole picture and a little past it for shakes.
pub fn sky(ink: &mut Ink, palette: &Palette) {
    ink.convex_blend(
        &[
            vec2(-12.0, -12.0),
            vec2(WIDTH + 12.0, -12.0),
            vec2(WIDTH + 12.0, HEIGHT + 12.0),
            vec2(-12.0, HEIGHT + 12.0),
        ],
        (0.0, palette.top),
        (HEIGHT, palette.low),
    );
}

/// Rays and rings of light round a sun half over the horizon.
fn sunrise(ink: &mut Ink, palette: &Palette, time: f32) {
    let sun = vec2(MIDDLE, 520.0);
    for k in 0..9 {
        let angle = PI + PI * (k as f32 + 0.5) / 9.0 + 0.03 * (time * 0.3 + k as f32).sin();
        let ray = |off: f32| sun + Vec2::from_angle(angle + off) * 640.0;
        ink.convex(&[sun, ray(-0.07), ray(0.07)], fade(palette.motif, 0.1));
    }
    for (radius, alpha) in [(250.0, 0.14), (170.0, 0.2), (96.0, 0.55)] {
        ink.disc_above(sun, Vec2::splat(radius), sun.y, fade(palette.motif, alpha));
    }
    let sea = mix(palette.low, palette.top, 0.55);
    ink.rect(-12.0, sun.y, WIDTH + 24.0, HEIGHT, sea);
    for k in 0..7 {
        let y = sun.y + 12.0 + 26.0 * k as f32;
        let wide = 120.0 + 34.0 * k as f32 + 14.0 * (time * 0.9 + k as f32 * 1.7).sin();
        let x = MIDDLE - wide;
        ink.rect(
            x,
            y,
            wide * 2.0,
            6.0,
            fade(palette.motif, 0.34 - 0.03 * k as f32),
        );
    }
}

/// Two far rows of arches over a river.
fn viaduct(ink: &mut Ink, palette: &Palette) {
    hills(
        ink,
        430.0,
        60.0,
        240.0,
        11,
        mix(palette.low, palette.motif, 0.18),
    );
    for (top, tall, pitch, tone) in [(330.0, 250.0, 118.0, 0.14), (452.0, 200.0, 236.0, 0.42)] {
        let stone = mix(palette.low, palette.top, tone + 0.2);
        ink.rect(-12.0, top, WIDTH + 24.0, 22.0, stone);
        ink.rect(-12.0, top, WIDTH + 24.0, 3.0, fade(palette.motif, 0.35));
        let mut x = MIDDLE - pitch * 6.5;
        while x < WIDTH + pitch {
            let pier = pitch * 0.13;
            ink.rect(x - pier, top + 22.0, pier * 2.0, tall, stone);
            // The curve between two piers, filled in from the deck.
            let radius = pitch / 2.0 - pier;
            let arch: Vec<f32> = (0..=12)
                .map(|k| {
                    let across = (k as f32 / 6.0 - 1.0) * 0.999;
                    top + 22.0 + radius * (1.0 - (1.0 - across * across).sqrt())
                })
                .collect();
            ink.skyline(x + pier, radius / 6.0, &arch, |_| {
                (top + 20.0, stone, stone)
            });
            x += pitch;
        }
    }
    let river = mix(palette.low, palette.top, 0.45);
    ink.rect(-12.0, 636.0, WIDTH + 24.0, 100.0, river);
    for k in 0..12 {
        let x = LEFT + 940.0 * hash(5, k);
        let y = 646.0 + 66.0 * hash(6, k);
        ink.rect(x - 40.0, y, 80.0, 3.0, fade(palette.motif, 0.3));
    }
}

fn hills(ink: &mut Ink, base: f32, rise: f32, wide: f32, seed: u64, colour: Color) {
    let tops: Vec<f32> = (0..=66)
        .map(|k| {
            let x = k as f32 * 20.0 / wide;
            base + rise * (x * 2.3 + seed as f32).sin() * (x * 0.9 + 1.0).cos()
        })
        .collect();
    ink.skyline(-20.0, 20.0, &tops, |_| (HEIGHT + 12.0, colour, colour));
}

/// Two great cords plaited across the court, with sparks running down them.
fn cords(ink: &mut Ink, palette: &Palette, time: f32) {
    let place = |t: f32, way: f32| {
        vec2(
            LEFT - 20.0 + 980.0 * t,
            340.0 + way * 190.0 * (t * TAU * 1.5 + 0.4).sin(),
        )
    };
    for (way, colour) in [(1.0, palette.motif), (-1.0, palette.neon)] {
        let cord: Vec<Vec2> = (0..=60).map(|k| place(k as f32 / 60.0, way)).collect();
        ink.stroke(&cord, 54.0, fade(colour, 0.08), false);
        ink.stroke(&cord, 26.0, fade(colour, 0.12), false);
        ink.stroke(&cord, 5.0, fade(colour, 0.3), false);
        for k in 0..3 {
            let t = (time * 0.09 + k as f32 / 3.0 + if way > 0.0 { 0.0 } else { 0.16 }) % 1.0;
            ink.circle(place(t, way), 13.0, fade(colour, 0.2));
            ink.circle(place(t, way), 5.0, fade(mix(colour, WHITE, 0.5), 0.7));
        }
    }
}

/// Swells, one behind another.
fn waves(ink: &mut Ink, palette: &Palette, time: f32) {
    for k in 0..5_u8 {
        let k = f32::from(k);
        let level = 290.0 + 84.0 * k;
        let tops: Vec<f32> = (0..=48)
            .map(|i| {
                let x = i as f32 * 28.0;
                let roll = x / (150.0 + 18.0 * k) + time * (0.3 + 0.06 * k) + k * 1.9;
                level + 22.0 * roll.sin() + 7.0 * (roll * 2.3).sin()
            })
            .collect();
        let water = mix(palette.low, palette.motif, 0.34 - 0.09 * k);
        let deep = mix(water, palette.top, 0.55);
        ink.skyline(-20.0, 28.0, &tops, |i| (tops[i] + 150.0, water, deep));
        let crest: Vec<Vec2> = tops
            .iter()
            .enumerate()
            .map(|(i, &y)| vec2(i as f32 * 28.0 - 20.0, y))
            .collect();
        ink.stroke(&crest, 3.0, fade(palette.motif, 0.4), false);
    }
}

/// A door within a door within a door.
fn gate(ink: &mut Ink, palette: &Palette) {
    for k in 0..5_u8 {
        let k = f32::from(k);
        let wide = 430.0 - 82.0 * k;
        let top = 70.0 + 66.0 * k;
        let radius = wide * 0.86;
        let mut door = vec![vec2(MIDDLE - wide, HEIGHT + 12.0)];
        door.extend((0..=24).map(|i| {
            let turn = Vec2::from_angle(PI + PI * i as f32 / 24.0);
            vec2(MIDDLE, top + radius) + turn * vec2(wide, radius)
        }));
        door.push(vec2(MIDDLE + wide, HEIGHT + 12.0));
        let tone = if k == 4.0 { 0.42 } else { 0.05 + 0.07 * k };
        ink.convex(
            &door,
            mix(mix(palette.top, palette.low, 0.5), palette.motif, tone),
        );
        ink.stroke(&door, 3.0, fade(palette.motif, 0.32), false);
    }
}

/// A toothed wheel with spokes.
fn wheel(ink: &mut Ink, at: Vec2, radius: f32, teeth: usize, turn: f32, colour: Color) {
    let rim: Vec<Vec2> = (0..teeth * 4)
        .map(|k| {
            let angle = turn + TAU * k as f32 / (teeth * 4) as f32;
            let far = if k % 4 < 2 { radius } else { radius * 0.89 };
            at + Vec2::from_angle(angle) * far
        })
        .collect();
    ink.stroke(&rim, radius * 0.16, colour, true);
    ink.ring(at, radius * 0.28, radius * 0.12, colour);
    for k in 0..5 {
        let way = Vec2::from_angle(turn + TAU * k as f32 / 5.0);
        ink.line(
            at + way * radius * 0.32,
            at + way * radius * 0.84,
            radius * 0.09,
            colour,
        );
    }
}

fn wheels(ink: &mut Ink, palette: &Palette, time: f32) {
    let brass = |t: f32| mix(mix(palette.top, palette.low, 0.5), palette.motif, t);
    let turn = time * 0.12;
    wheel(ink, vec2(432.0, 262.0), 236.0, 24, -turn, brass(0.16));
    wheel(ink, vec2(848.0, 262.0), 236.0, 24, turn, brass(0.2));
    wheel(ink, vec2(640.0, 560.0), 150.0, 16, -turn * 1.5, brass(0.26));
    wheel(ink, vec2(290.0, 600.0), 110.0, 12, turn * 2.0, brass(0.13));
    wheel(ink, vec2(1000.0, 590.0), 120.0, 13, turn * 1.9, brass(0.13));
}

/// Two rows of towers against a low sun, with windows that come and go.
fn city(ink: &mut Ink, palette: &Palette, time: f32) {
    let sun = vec2(MIDDLE + 150.0, 500.0);
    for (radius, alpha) in [(210.0, 0.12), (150.0, 0.2), (100.0, 0.4)] {
        ink.circle(sun, radius, fade(palette.motif, alpha));
    }
    for (row, tone, base) in [(0_u64, 0.35, 420.0), (1, 0.72, 540.0)] {
        let wall = mix(palette.low, palette.top, tone);
        let mut x = LEFT - 30.0;
        let mut k = 0;
        while x < RIGHT + 20.0 {
            let wide = 46.0 + 50.0 * hash(row + 40, k);
            let top = base - 110.0 * hash(row + 50, k);
            ink.rect(x, top, wide + 1.0, HEIGHT - top + 12.0, wall);
            ink.rect(x, top, 3.0, HEIGHT - top + 12.0, fade(palette.motif, 0.12));
            for i in 0..14 {
                let lit = hash(row + 60, k * 32 + i);
                if lit > 0.62 {
                    let at = vec2(
                        x + 9.0 + (i % 3) as f32 * (wide - 24.0) / 2.6,
                        top + 14.0 + (i / 3) as f32 * 26.0,
                    );
                    let glow = 0.4 + 0.2 * (time * 0.6 + lit * 90.0).sin();
                    ink.rect(at.x, at.y, 7.0, 11.0, fade(palette.glass[0], glow));
                }
            }
            x += wide;
            k += 1;
        }
    }
}

/// Floors, cables, and weights that go the other way from the cages.
fn shafts(ink: &mut Ink, palette: &Palette, time: f32) {
    let wall = mix(palette.top, palette.low, 0.5);
    for shaft in 0..7 {
        let x = MIDDLE + (shaft as f32 - 3.0) * 128.0;
        ink.convex_blend(
            &[
                vec2(x - 50.0, TOP),
                vec2(x + 50.0, TOP),
                vec2(x + 50.0, HEIGHT + 12.0),
                vec2(x - 50.0, HEIGHT + 12.0),
            ],
            (TOP, mix(wall, NIGHT, 0.34)),
            (HEIGHT, mix(wall, palette.motif, 0.1)),
        );
        for side in [-1.0, 1.0] {
            let rail = x + side * 46.0;
            ink.line(
                vec2(rail, TOP),
                vec2(rail, HEIGHT + 12.0),
                2.4,
                fade(palette.motif, 0.35),
            );
        }
        let turn = (time / 6.5 + shaft as f32 / 3.5) * TAU;
        let y = 560.0 - 46.0 * turn.sin();
        for side in [-6.0, 6.0] {
            let cable = x + side;
            let ends = [vec2(cable, TOP), vec2(cable, y - 26.0)];
            ink.line(ends[0], ends[1], 2.0, fade(NIGHT, 0.5));
        }
        ink.rect(
            x - 24.0,
            y - 26.0,
            48.0,
            52.0,
            mix(wall, palette.motif, 0.28),
        );
        ink.rect(x - 24.0, y - 26.0, 48.0, 3.0, fade(palette.motif, 0.5));
    }
}

/// The wall round the great door: a steel face, spokes and rings of rivets.
fn vault(ink: &mut Ink, palette: &Palette, time: f32) {
    let steel = |t: f32| mix(mix(palette.top, palette.low, 0.4), palette.motif, t);
    for k in 0..16 {
        let way = Vec2::from_angle(TAU * k as f32 / 16.0 + 0.1);
        let side = way.perp() * 26.0;
        ink.convex(
            &[
                VAULT,
                VAULT + way * 640.0 + side,
                VAULT + way * 640.0 - side,
            ],
            steel(0.07),
        );
    }
    door(ink, VAULT, 1.0, steel(0.1), steel(0.3), time * 0.1);
}

/// The door's own rings, which the studs run round.
pub fn door(ink: &mut Ink, at: Vec2, size: f32, face: Color, edge: Color, turn: f32) {
    ink.circle(at, 222.0 * size, mix(face, NIGHT, 0.35));
    ink.circle(at, 214.0 * size, face);
    ink.ring(at, 218.0 * size, 5.0 * size, edge);
    for (radius, width) in [(190.0, 46.0), (116.0, 46.0)] {
        ink.ring(at, radius * size, width * size, mix(face, NIGHT, 0.3));
        ink.ring(at, (radius + 24.0) * size, 2.4 * size, edge);
        ink.ring(at, (radius - 24.0) * size, 2.4 * size, edge);
    }
    for k in 0..24 {
        let way = Vec2::from_angle(turn + TAU * k as f32 / 24.0);
        ink.circle(at + way * 153.0 * size, 4.0 * size, edge);
    }
}
