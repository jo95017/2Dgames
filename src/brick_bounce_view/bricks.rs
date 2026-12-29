//! Glass bricks: bevelled, lit from above, and marked by what they are made of.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{EMBER, HOT, NIGHT, Palette, STEEL, STEEL_DARK, WHITE};
use crate::brick_bounce::{Brick, Kind, Shape};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::random::hash;

/// How a brick is lit just now.
#[derive(Clone, Copy)]
pub struct Light {
    /// Share of its full size, as it arrives.
    pub grown: f32,
    /// 1 when it has just been hit, fading to 0.
    pub flash: f32,
    /// 1 when it is one of the last few, and should be seen.
    pub beacon: f32,
    pub time: f32,
}

/// A box with its corners cut.
fn chip(at: Vec2, half: Vec2, cut: f32) -> [Vec2; 8] {
    let (x, y) = (half.x, half.y);
    [
        vec2(-x + cut, -y),
        vec2(x - cut, -y),
        vec2(x, -y + cut),
        vec2(x, y - cut),
        vec2(x - cut, y),
        vec2(-x + cut, y),
        vec2(-x, y - cut),
        vec2(-x, -y + cut),
    ]
    .map(|corner| at + corner)
}

/// A pane of glass: shadow, dark rim, body, bright upper edge and a slanting gleam.
pub fn pane(ink: &mut Ink, at: Vec2, half: Vec2, glass: Color, lit: f32) {
    let cut = (half.y * 0.32).min(7.0);
    let body = mix(glass, WHITE, lit * 0.7);
    ink.convex(&chip(at + vec2(3.0, 6.0), half, cut), fade(NIGHT, 0.35));
    ink.convex(&chip(at, half, cut), mix(body, NIGHT, 0.5));

    let inner = half - vec2(1.8, 1.8);
    ink.convex_blend(
        &chip(at, inner, cut),
        (at.y - inner.y, mix(body, WHITE, 0.32)),
        (at.y + inner.y, mix(body, NIGHT, 0.2)),
    );

    // The face, a little darker, leaves the lighter edge above it as a bevel.
    let face = half - vec2(6.0, 5.0);
    ink.convex_blend(
        &chip(at + vec2(0.0, 0.8), face, cut * 0.6),
        (at.y - face.y, mix(body, NIGHT, 0.12)),
        (at.y + face.y, mix(body, WHITE, 0.2)),
    );

    let slant = half.y * 0.7;
    let left = at.x - half.x * 0.62;
    let wide = half.x * 0.34;
    ink.convex(
        &[
            vec2(left + slant, at.y - face.y),
            vec2(left + slant + wide, at.y - face.y),
            vec2(left + wide - slant * 0.4, at.y + face.y),
            vec2(left - slant * 0.4, at.y + face.y),
        ],
        fade(WHITE, 0.24),
    );
    ink.rect(
        at.x - half.x + cut,
        at.y - half.y + 2.2,
        half.x * 2.0 - cut * 2.0,
        1.8,
        fade(WHITE, 0.75),
    );
}

/// A round lens, lit the same way.
pub fn lens(ink: &mut Ink, at: Vec2, radius: f32, glass: Color, lit: f32) {
    let body = mix(glass, WHITE, lit * 0.7);
    ink.circle(at + vec2(3.0, 6.0), radius, fade(NIGHT, 0.35));
    ink.circle(at, radius, mix(body, NIGHT, 0.5));
    ink.circle(at, radius - 1.8, mix(body, WHITE, 0.25));
    ink.circle(
        at + vec2(0.0, radius * 0.06),
        radius * 0.8,
        mix(body, NIGHT, 0.14),
    );
    ink.circle(
        at + vec2(0.0, radius * 0.22),
        radius * 0.56,
        mix(body, WHITE, 0.16),
    );
    ink.ellipse(
        at - vec2(radius * 0.26, radius * 0.44),
        vec2(radius * 0.36, radius * 0.2),
        fade(WHITE, 0.7),
    );
}

pub fn draw(ink: &mut Ink, brick: &Brick, palette: &Palette, light: &Light) {
    if light.grown <= 0.02 {
        return;
    }
    let half = brick.half * light.grown;
    let at = brick.at;
    let glass = palette.glass[usize::from(brick.colour % 4)];
    let round = brick.shape == Shape::Round;

    if light.beacon > 0.0 {
        let swell = 5.0 + 3.0 * (light.time * 6.0).sin();
        halo(ink, brick, half, swell, fade(palette.neon, 0.3));
        halo(ink, brick, half, swell + 6.0, fade(palette.neon, 0.16));
    }

    match brick.kind {
        Kind::Solid => steel(ink, at, half),
        Kind::Core => core(ink, brick, palette, light),
        Kind::Burst => {
            let throb = 0.5 + 0.5 * (light.time * 5.0 + brick.id as f32).sin();
            let lit = light
                .flash
                .max(if brick.fuse.is_some() { 1.0 } else { 0.0 });
            halo(ink, brick, half, 3.0 + 3.0 * throb, fade(HOT, 0.3));
            if round {
                lens(ink, at, half.x, HOT, lit);
            } else {
                pane(ink, at, half, HOT, lit);
            }
            star(ink, at, half.y * (0.72 + 0.14 * throb), light.time);
        }
        Kind::Tough => {
            if round {
                lens(ink, at, half.x, glass, light.flash);
                ink.ring(at, half.x - 5.0, 3.0, fade(NIGHT, 0.6));
                ink.ring(at, half.x - 5.0, 1.4, mix(glass, WHITE, 0.6));
            } else {
                pane(ink, at, half, glass, light.flash);
                frame(ink, at, half, glass);
            }
            cracks(ink, brick, half);
        }
        Kind::Glass if round => lens(ink, at, half.x, glass, light.flash),
        Kind::Glass => pane(ink, at, half, glass, light.flash),
    }

    if brick.lock > 0 {
        locked(ink, at, half.x);
    }
}

/// A soft light around a brick.
fn halo(ink: &mut Ink, brick: &Brick, half: Vec2, by: f32, colour: Color) {
    match brick.shape {
        Shape::Round => ink.circle(brick.at, half.x + by, colour),
        Shape::Box => ink.convex(&chip(brick.at, half + by, 6.0 + by * 0.5), colour),
    }
}

/// Metal bands and rivets around glass that takes more than one hit.
fn frame(ink: &mut Ink, at: Vec2, half: Vec2, glass: Color) {
    let metal = mix(glass, WHITE, 0.55);
    for side in [-1.0, 1.0] {
        let x = at.x + side * (half.x - 8.0);
        ink.rect(
            x - 4.5,
            at.y - half.y,
            9.0,
            half.y * 2.0,
            mix(glass, NIGHT, 0.55),
        );
        ink.rect(x - 3.0, at.y - half.y + 1.0, 4.0, half.y * 2.0 - 2.0, metal);
        for down in [-0.5, 0.5] {
            ink.circle(vec2(x, at.y + half.y * down), 2.2, NIGHT);
        }
    }
}

/// Cracks spread as the hits run out.
fn cracks(ink: &mut Ink, brick: &Brick, half: Vec2) {
    // More than nine cracks would hide the brick.
    let taken = brick.full.saturating_sub(brick.hits).min(3);
    for crack in 0..i64::from(taken) * 3 {
        let chance = |k: i64| hash(brick.id as u64, crack * 8 + k);
        let mut points = [brick.at + vec2((chance(0) - 0.5) * half.x * 0.5, 0.0); 4];
        let angle = (crack as f32 + chance(1)) * 2.2;
        for k in 1..4 {
            let bend = angle + (chance(k as i64 + 1) - 0.5) * 1.3;
            let step = Vec2::from_angle(bend) * half * vec2(0.3, 0.34);
            let next = points[k - 1] + step;
            points[k] = brick.at + (next - brick.at).clamp(-half * 0.9, half * 0.9);
        }
        ink.stroke(&points, 3.6, fade(NIGHT, 0.55), false);
        ink.stroke(&points, 1.6, WHITE, false);
    }
}

/// The charge inside a bursting brick.
fn star(ink: &mut Ink, at: Vec2, size: f32, time: f32) {
    let points = |size: f32, turn: f32| -> [Vec2; 4] {
        [0.0, 1.0, 2.0, 3.0]
            .map(|k| at + Vec2::from_angle(turn + k * std::f32::consts::FRAC_PI_2) * size)
    };
    ink.convex(&points(size, time * 1.4), EMBER);
    ink.convex(
        &points(size, time * 1.4 + std::f32::consts::FRAC_PI_4),
        EMBER,
    );
    ink.circle(at, size * 0.45, WHITE);
}

/// A plate that never breaks: plain metal, with a slot-headed bolt at each end.
fn steel(ink: &mut Ink, at: Vec2, half: Vec2) {
    let cut = (half.y * 0.4).min(6.0);
    ink.convex(&chip(at + vec2(3.0, 6.0), half, cut), fade(NIGHT, 0.4));
    ink.convex(&chip(at, half, cut), NIGHT);
    let inner = half - 2.0;
    ink.convex_blend(
        &chip(at, inner, cut),
        (at.y - inner.y, STEEL),
        (at.y + inner.y, STEEL_DARK),
    );
    let face = half - vec2(5.0, 4.5);
    ink.convex(&chip(at, face, cut * 0.5), STEEL_DARK);
    // Stripes across the face, as on a barrier.
    let mut x = at.x - face.x + 6.0;
    while x < at.x + face.x - 14.0 {
        ink.convex(
            &[
                vec2(x + 6.0, at.y - face.y),
                vec2(x + 12.0, at.y - face.y),
                vec2(x + 6.0, at.y + face.y),
                vec2(x, at.y + face.y),
            ],
            mix(STEEL_DARK, STEEL, 0.55),
        );
        x += 15.0;
    }
}

/// A clasp over a stud that is still locked.
fn locked(ink: &mut Ink, at: Vec2, radius: f32) {
    ink.circle(at, radius + 1.0, fade(NIGHT, 0.62));
    ink.ring(at, radius - 1.0, 3.6, STEEL);
    ink.line(
        at - vec2(radius * 0.62, 0.0),
        at + vec2(radius * 0.62, 0.0),
        radius * 0.3,
        STEEL,
    );
    ink.circle(at, radius * 0.24, NIGHT);
}

/// The heart of the vault: a jewel in a dial, whose lamps go out one for each hit.
fn core(ink: &mut Ink, brick: &Brick, palette: &Palette, light: &Light) {
    let (at, radius) = (brick.at, brick.half.x * light.grown);
    let gold = palette.neon;
    ink.circle(at + vec2(4.0, 8.0), radius, fade(NIGHT, 0.4));
    ink.circle(at, radius, mix(gold, NIGHT, 0.55));
    ink.circle(at, radius - 3.0, mix(gold, WHITE, light.flash * 0.6));
    ink.circle(at, radius - 9.0, mix(gold, NIGHT, 0.7));

    let full = usize::from(brick.full.max(1));
    for k in 0..full {
        let angle = k as f32 / full as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let lamp = at + Vec2::from_angle(angle) * (radius - 16.0);
        let on = k < usize::from(brick.hits);
        ink.circle(lamp, 4.6, if on { WHITE } else { fade(NIGHT, 0.8) });
    }

    let gem = radius * 0.46 * (1.0 + 0.05 * (light.time * 4.0).sin());
    let corner = |k: usize, size: f32| {
        at + Vec2::from_angle(light.time * 0.5 + k as f32 * std::f32::consts::FRAC_PI_3) * size
    };
    for k in 0..6 {
        let shade = [0.55, 0.2, -0.15, -0.35, -0.1, 0.35][k];
        let red = palette.glass[0];
        let facet = if shade > 0.0 {
            mix(red, WHITE, shade)
        } else {
            mix(red, NIGHT, -shade)
        };
        ink.convex(&[at, corner(k, gem), corner(k + 1, gem)], facet);
    }
    let table: Vec<Vec2> = (0..6).map(|k| corner(k, gem * 0.5)).collect();
    ink.convex(
        &table,
        mix(palette.glass[0], WHITE, 0.45 + light.flash * 0.5),
    );
    if brick.lock == 0 {
        cracks(ink, brick, brick.half * 0.8);
    }
}
