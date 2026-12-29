//! The sky, the planet above and the moon base below.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::*;
use crate::moon_guard::GROUND;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::{hash, noise};
use crate::shared::stage::{HEIGHT, WIDTH};

const STARS: i64 = 90;

/// The sky's colour at a height.
pub fn sky_at(world: &World, y: f32) -> Color {
    mix(world.sky, world.low, (y / GROUND).clamp(0.0, 1.0).powi(2))
}

pub fn sky(ink: &mut Ink, world: &World, time: f32) {
    // Three bands, because the light gathers near the horizon.
    let edges = [-20.0, GROUND * 0.45, GROUND * 0.75, HEIGHT + 20.0];
    for pair in edges.windows(2) {
        let (top, bottom) = (pair[0], pair[1]);
        let corners = [
            vec2(-20.0, top),
            vec2(WIDTH + 20.0, top),
            vec2(WIDTH + 20.0, bottom + 1.0),
            vec2(-20.0, bottom + 1.0),
        ];
        ink.convex_blend(
            &corners,
            (top, sky_at(world, top)),
            (bottom, sky_at(world, bottom)),
        );
    }

    for i in 0..STARS {
        let near = hash(3, i);
        let y = (hash(2, i) * 620.0 + time * (2.0 + 7.0 * near)) % 620.0;
        let x = hash(1, i) * WIDTH;
        let twinkle = 0.75 + 0.25 * (time * (1.0 + near * 2.0) + i as f32).sin();
        let size = 1.6 + 2.2 * near * near;
        let bright = (0.3 + 0.6 * near) * twinkle;
        ink.rect(x, y, size, size, mix(sky_at(world, y), PALE, bright));
    }
}

/// The big world in the sky. `kind` picks its markings.
pub fn planet(ink: &mut Ink, world: &World, at: Vec2, radius: f32, kind: usize, time: f32) {
    // It stays dim, so that the invaders in front of it are easy to see.
    let sky = sky_at(world, at.y);
    let lit = mix(world.planet, sky, 0.5);
    let dark = mix(world.shade, sky, 0.62);

    if kind % 3 == 1 {
        let far = mix(lit, sky, 0.35);
        ring(ink, at, radius, [far, far]);
    }
    ink.circle(at, radius + 5.0, mix(lit, sky, 0.6));
    ink.circle(at, radius, lit);

    // Bands of cloud, or seas, held inside the edge.
    let bands = if kind.is_multiple_of(3) { 5 } else { 3 };
    for i in 0..bands {
        let v = -0.72 + 1.5 * i as f32 / bands as f32 + 0.05 * hash(41, i);
        let thick = radius * (0.07 + 0.09 * hash(42, i));
        let points: Vec<Vec2> = (0..=16)
            .map(|k| {
                let u = k as f32 / 8.0 - 1.0;
                let wave = 0.03 * noise(43 + i as u64, u * 2.5 + time * 0.03);
                let y = v + wave + 0.10 * u * u * v;
                at + vec2(u * 0.97 * (1.0 - y * y).max(0.0).sqrt(), y) * radius
            })
            .collect();
        let colour = mix(lit, dark, 0.35 + 0.25 * hash(44, i));
        ink.ribbon(&points, |k| {
            let u = k as f32 / 8.0 - 1.0;
            (thick * (1.0 - u * u).max(0.02).sqrt(), colour)
        });
    }
    crescent(ink, at, radius, dark);
    if kind % 3 == 1 {
        let far = mix(lit, sky, 0.35);
        ring(ink, at, radius, [far, mix(lit, PALE, 0.18)]);
    }
}

/// The night side: the part of a disc outside another shifted up and to the left.
fn crescent(ink: &mut Ink, at: Vec2, radius: f32, colour: Color) {
    let count = 28;
    let tilt = Vec2::from_angle(0.6);
    let edge = |t: f32, bulge: f32| {
        let turn = (t - 0.5) * std::f32::consts::PI;
        tilt.rotate(vec2(turn.cos() * bulge, turn.sin())) * (radius + 0.5)
    };
    for i in 0..count {
        let (a, b) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
        let b = b + 0.004;
        let quad = [
            at + edge(a, 1.0),
            at + edge(b, 1.0),
            at + edge(b, 0.45),
            at + edge(a, 0.45),
        ];
        ink.convex(&quad, colour);
    }
}

/// A tilted ring round the planet, its colour changing from the ends to the middle: the
/// far side if they are the same, and otherwise the near.
fn ring(ink: &mut Ink, at: Vec2, radius: f32, colours: [Color; 2]) {
    let from = if colours[0] == colours[1] {
        std::f32::consts::PI
    } else {
        0.0
    };
    let across = |i: usize| i as f32 / 30.0 * std::f32::consts::PI;
    let points: Vec<Vec2> = (0..=30)
        .map(|i| {
            let turn = from + across(i);
            let flat = vec2(turn.cos() * 1.75, turn.sin() * 0.34) * radius;
            at + Vec2::from_angle(-0.32).rotate(flat)
        })
        .collect();
    ink.ribbon(&points, |i| {
        let near = across(i).sin();
        let width = radius * (0.05 + 0.07 * near);
        (width, mix(colours[0], colours[1], near.powf(0.6)))
    });
}

/// Far hills, then the ground, with the base standing on it. `lit` is how many of the
/// base's windows are alight, from 0 to 1, and `ground` is where it stands.
pub fn moon(ink: &mut Ink, world: &World, ground: f32, lit: f32, time: f32) {
    let far = mix(world.hills, world.low, 0.45);
    for (seed, height, size, colour) in [
        (61, ground - 64.0, 46.0, far),
        (62, ground - 32.0, 30.0, mix(world.hills, NIGHT, 0.12)),
    ] {
        let tops: Vec<f32> = (0..=65)
            .map(|i| {
                let x = i as f32 * 20.0;
                height - size * noise(seed, x / 170.0) - size * 0.35 * noise(seed + 7, x / 46.0)
            })
            .collect();
        let low = mix(colour, world.ground, 0.25);
        ink.skyline(-10.0, 20.0, &tops, |_| (ground + 6.0, colour, low));
    }

    base(ink, world, ground, lit, time);

    let tops: Vec<f32> = (0..=65)
        .map(|i| ground - 1.5 * noise(71, i as f32 * 0.7))
        .collect();
    let top = mix(world.ground, WHITE, 0.12);
    let low = mix(world.ground, NIGHT, 0.45);
    ink.skyline(-10.0, 20.0, &tops, |_| (HEIGHT + 10.0, top, low));
    for i in 0..13 {
        let at = vec2(
            40.0 + 100.0 * i as f32 + 60.0 * hash(81, i),
            ground + 12.0 + 12.0 * hash(82, i),
        );
        let wide = 14.0 + 22.0 * hash(83, i);
        ink.ellipse(at, vec2(wide, wide * 0.24), mix(world.ground, NIGHT, 0.32));
        ink.ellipse(
            at + vec2(0.0, wide * 0.09),
            vec2(wide * 0.86, wide * 0.15),
            mix(world.ground, NIGHT, 0.12),
        );
    }
}

/// Domes joined by passages, and a dish that turns to listen.
fn base(ink: &mut Ink, world: &World, ground: f32, lit: f32, time: f32) {
    let wall = mix(mix(world.hills, PALE, 0.22), NIGHT, 0.30);
    let shade = mix(wall, NIGHT, 0.35);
    let rim = mix(wall, PALE, 0.35);

    for (from, to) in [(150.0, 330.0), (560.0, 730.0), (950.0, 1130.0)] {
        ink.rect(from, ground - 15.0, to - from, 17.0, shade);
        ink.rect(from, ground - 15.0, to - from, 3.0, rim);
    }

    let domes = [
        (150.0, 50.0),
        (240.0, 30.0),
        (330.0, 40.0),
        (560.0, 34.0),
        (645.0, 58.0),
        (730.0, 34.0),
        (950.0, 42.0),
        (1040.0, 30.0),
        (1130.0, 52.0),
    ];
    for (i, (x, radius)) in domes.into_iter().enumerate() {
        let foot = vec2(x, ground + 1.0);
        ink.disc_above(foot, vec2(radius, radius), ground + 1.0, rim);
        ink.disc_above(
            foot + vec2(1.5, 3.0),
            vec2(radius - 3.0, radius - 3.0),
            ground + 1.0,
            wall,
        );
        let half = radius * 0.62;
        ink.disc_above(
            foot + vec2(radius * 0.32, 0.0),
            vec2(half, radius * 0.82),
            ground + 1.0,
            shade,
        );
        let windows = (radius / 13.0) as i32;
        for k in 0..windows {
            let across = (k as f32 - (windows - 1) as f32 / 2.0) * 13.0;
            let on = hash(91, i as i64 * 10 + i64::from(k)) < lit;
            let glow = if on {
                mix(GOLD, WHITE, 0.2)
            } else {
                mix(shade, NIGHT, 0.4)
            };
            ink.rect(x + across - 3.5, ground - 22.0, 7.0, 8.0, glow);
        }
        if radius > 45.0 {
            let top = vec2(x, ground - radius);
            ink.line(top + vec2(0.0, 2.0), top - vec2(0.0, 18.0), 2.4, rim);
            let blink = if (time * 0.8 + i as f32 * 0.3).fract() < 0.5 {
                RED
            } else {
                mix(RED, NIGHT, 0.6)
            };
            ink.rect(top.x - 2.5, top.y - 23.0, 5.0, 5.0, blink);
        }
    }

    let foot = vec2(840.0, ground);
    let turn = 0.5 * (time * 0.25).sin();
    ink.line(foot, foot - vec2(0.0, 30.0), 5.0, shade);
    let way = Vec2::from_angle(-1.1 + turn);
    let dish: Vec<Vec2> = (0..=8)
        .map(|i| {
            let u = i as f32 / 4.0 - 1.0;
            foot - vec2(0.0, 34.0) + way.perp() * u * 21.0 + way * (u * u * 11.0 - 4.0)
        })
        .collect();
    ink.convex(&dish, wall);
    ink.stroke(&dish, 2.5, rim, false);
    ink.line(
        foot - vec2(0.0, 34.0),
        foot - vec2(0.0, 34.0) + way * 16.0,
        2.0,
        rim,
    );
}

/// The planet's place for each wave: always up at one side, never the same.
pub fn planet_spot(wave: usize) -> (Vec2, f32) {
    let left = wave.is_multiple_of(2);
    let x = 170.0 + 90.0 * hash(51, wave as i64);
    (
        vec2(
            if left { x } else { WIDTH - x },
            250.0 + 90.0 * hash(52, wave as i64),
        ),
        150.0 + 60.0 * hash(53, wave as i64),
    )
}

/// A soft light on the horizon, for the ends of a game.
pub fn horizon_light(ink: &mut Ink, colour: Color, strength: f32) {
    let corners = [
        vec2(-20.0, 420.0),
        vec2(WIDTH + 20.0, 420.0),
        vec2(WIDTH + 20.0, GROUND),
        vec2(-20.0, GROUND),
    ];
    ink.convex_blend(
        &corners,
        (420.0, fade(colour, 0.0)),
        (GROUND, fade(colour, strength)),
    );
}

/// Dust on the base, for a fallen one.
pub const SMOKE: Color = hex(0x7d7488);
