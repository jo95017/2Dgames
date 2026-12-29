//! The treasure cavern behind everything: glowing rock, crystals, and gold on the floor.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::gems::{Gems, Pose, sparkle};
use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, NIGHT, Tint, Tones, WHITE};
use crate::gem_drop::board::Colour;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::random::{hash, noise, smoothstep};
use crate::shared::stage::{HEIGHT, WIDTH};

const STEP: f32 = 32.0;
const COLUMNS: usize = 43;

pub fn draw(ink: &mut Ink, gems: &Gems, tint: &Tint, time: f32) {
    light(ink, tint, time);
    rock(ink, tint);
    crystals(ink, tint, time);
    hoard(ink, gems, time);
    motes(ink, tint, time);
}

/// The far wall, lit from the middle: one layer of soft colour.
fn light(ink: &mut Ink, tint: &Tint, time: f32) {
    const ROWS: usize = 9;
    let tall = HEIGHT / ROWS as f32;
    let breath = 1.0 + 0.03 * (time * 0.7).sin();
    let colour = |x: f32, y: f32| {
        let off = (vec2(x, y) - vec2(640.0, 300.0)) / vec2(760.0, 520.0);
        let glow = (1.0 - off.length() / breath).max(0.0);
        let floor = smoothstep(420.0, 720.0, y) * 0.35;
        let base = mix(tint.deep, tint.mid, (glow * 1.6 + floor).min(1.0));
        let vein = noise(11, x / 90.0 + y / 160.0) * noise(12, y / 70.0 - x / 210.0);
        let base = mix(base, tint.mid, (vein * 0.5).max(0.0));
        let base = mix(base, tint.glow, glow * glow * 0.75);
        mix(base, mix(tint.glow, WHITE, 0.3), shaft(x, y, time))
    };
    for row in 0..ROWS {
        let top = row as f32 * tall;
        let bottom = top + tall;
        ink.skyline(-STEP, STEP, &[top; COLUMNS], |i| {
            let x = (i as f32 - 1.0) * STEP;
            (bottom, colour(x, top), colour(x, bottom))
        });
    }
}

/// How strongly the light from the cracks in the roof falls on a place.
fn shaft(x: f32, y: f32, time: f32) -> f32 {
    // Where each comes in, how wide it is, and how far it leans on its way down.
    [
        (200.0, 60.0, 130.0),
        (1090.0, 70.0, -110.0),
        (420.0, 40.0, 60.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (from, wide, lean))| {
        let down = y / HEIGHT;
        let off = (x - from - lean * down) / (wide * (1.0 + 1.4 * down));
        let shine = 0.42 + 0.08 * (time * 0.5 + i as f32 * 2.0).sin();
        shine * (1.0 - off * off).max(0.0) * (1.0 - 0.9 * down)
    })
    .fold(0.0, f32::max)
}

/// Teeth of rock from the roof and the floor, in two depths.
fn rock(ink: &mut Ink, tint: &Tint) {
    for (seed, reach, dark) in [(21, 150.0, 0.35), (22, 95.0, 0.8)] {
        const FINE: f32 = 16.0;
        const TEETH: usize = 83;
        let edge = |i: usize| {
            let x = (i as f32 - 1.0) * FINE;
            ((x - WIDTH / 2.0).abs() / 640.0).powf(1.5)
        };
        let tooth = |i: usize, seed: u64| {
            let x = (i as f32 - 1.0) * FINE;
            let sharp = 1.0 - (noise(seed, x / 34.0)).abs().sqrt();
            0.25 + 0.5 * sharp + 0.35 * noise(seed + 50, x / 140.0)
        };
        let shadow = mix(tint.mid, mix(tint.deep, NIGHT, 0.5), dark);
        let rim = mix(shadow, tint.glow, 0.22);
        let roof: Vec<f32> = (0..TEETH)
            .map(|i| 6.0 + reach * (0.2 + edge(i)) * tooth(i, seed))
            .collect();
        ink.skyline(-FINE, FINE, &roof, |_| (-6.0, rim, shadow));
        let floor: Vec<f32> = (0..TEETH)
            .map(|i| HEIGHT - 20.0 - reach * (0.25 + 1.3 * edge(i)) * tooth(i, seed + 7))
            .collect();
        ink.skyline(-FINE, FINE, &floor, |_| (HEIGHT + 6.0, rim, shadow));
    }
}

/// A shard with three lit faces, standing on `foot`.
pub fn shard(ink: &mut Ink, foot: Vec2, tall: f32, wide: f32, lean: f32, tones: &Tones) {
    let way = Vec2::from_angle(lean - std::f32::consts::FRAC_PI_2);
    let side = way.perp() * wide;
    let at = |across: f32, up: f32| foot + side * across + way * tall * up;
    let tip = at(0.1, 1.0);
    ink.convex(
        &[
            at(-1.12, -0.03),
            at(-1.1, 0.72),
            at(0.1, 1.05),
            at(1.12, 0.66),
            at(1.12, -0.03),
        ],
        mix(tones[0], NIGHT, 0.3),
    );
    let faces = [
        (
            vec![at(-1.0, 0.0), at(-1.0, 0.7), at(-0.35, 0.74), at(-0.3, 0.0)],
            tones[3],
        ),
        (
            vec![at(-0.3, 0.0), at(-0.35, 0.74), at(0.5, 0.68), at(0.45, 0.0)],
            tones[2],
        ),
        (
            vec![at(0.45, 0.0), at(0.5, 0.68), at(1.0, 0.64), at(1.0, 0.0)],
            tones[1],
        ),
        (vec![at(-1.0, 0.7), tip, at(-0.35, 0.74)], tones[4]),
        (vec![at(-0.35, 0.74), tip, at(0.5, 0.68)], tones[3]),
        (vec![at(0.5, 0.68), tip, at(1.0, 0.64)], tones[2]),
    ];
    for (face, colour) in faces {
        ink.convex(&face, colour);
    }
}

/// Clusters in the lower corners.
fn crystals(ink: &mut Ink, tint: &Tint, time: f32) {
    // Foot, height, width and lean.
    const SHARDS: [(f32, f32, f32, f32, f32); 10] = [
        (30.0, 700.0, 190.0, 24.0, -0.12),
        (120.0, 715.0, 130.0, 18.0, 0.22),
        (250.0, 726.0, 84.0, 14.0, 0.35),
        (74.0, 722.0, 116.0, 21.0, -0.02),
        (190.0, 730.0, 88.0, 16.0, 0.02),
        (1252.0, 704.0, 200.0, 25.0, 0.14),
        (1160.0, 716.0, 138.0, 19.0, -0.2),
        (1030.0, 728.0, 84.0, 14.0, -0.34),
        (1206.0, 722.0, 120.0, 21.0, 0.03),
        (1096.0, 730.0, 92.0, 16.0, -0.04),
    ];
    for (i, (x, y, tall, wide, lean)) in SHARDS.into_iter().enumerate() {
        shard(ink, vec2(x, y), tall, wide, lean, &tint.crystal);
        let shine = (time * 0.9 + i as f32 * 1.9).sin().max(0.0).powi(12);
        let tip = vec2(x, y) + Vec2::from_angle(lean - std::f32::consts::FRAC_PI_2) * tall * 0.86;
        sparkle(ink, tip, 20.0 * shine, WHITE);
    }
}

/// Gold along the floor, with coins and a few lost gems.
fn hoard(ink: &mut Ink, gems: &Gems, time: f32) {
    let top = |x: f32| {
        let away = ((x - 640.0).abs() / 640.0).powi(2);
        694.0 - 40.0 * away - 7.0 * noise(31, x / 60.0)
    };
    let heights: Vec<f32> = (0..COLUMNS).map(|i| top((i as f32 - 1.0) * STEP)).collect();
    ink.skyline(-STEP, STEP, &heights, |_| (HEIGHT + 6.0, GOLD, GOLD_DARK));

    for i in 0..54 {
        let x = (i as f32 + 0.5 * hash(32, i)) * 24.0;
        let y = top(x) + 3.0 + 26.0 * hash(33, i);
        coin(ink, vec2(x, y), 6.5 + 4.0 * hash(34, i), hash(35, i));
        let shine = (time * 1.3 + 40.0 * hash(36, i)).sin().max(0.0).powi(30);
        if shine > 0.05 {
            sparkle(ink, vec2(x, y - 3.0), 13.0 * shine, WHITE);
        }
    }
    let lost = [
        (308.0, 0.3, Colour::Ruby),
        (965.0, -0.4, Colour::Emerald),
        (1130.0, 0.2, Colour::Topaz),
        (58.0, -0.2, Colour::Sapphire),
    ];
    for (x, turn, colour) in lost {
        let pose = Pose::new(vec2(x, top(x) + 6.0), 15.0).turned(turn);
        gems.gem(ink, colour, &pose, time + x);
    }
}

fn coin(ink: &mut Ink, at: Vec2, size: f32, tilt: f32) {
    let flat = vec2(size, size * (0.4 + 0.35 * tilt));
    ink.ellipse(at + vec2(0.0, 2.5), flat, GOLD_DEEP);
    ink.ellipse(at, flat, mix(GOLD, GOLD_PALE, tilt));
}

/// Dust that drifts up through the light.
fn motes(ink: &mut Ink, tint: &Tint, time: f32) {
    let light: Color = mix(tint.glow, WHITE, 0.6);
    for i in 0..26 {
        let rise = 14.0 + 16.0 * hash(41, i);
        let y = HEIGHT - (hash(42, i) * HEIGHT + time * rise) % HEIGHT;
        let x = hash(43, i) * WIDTH + 24.0 * (time * 0.4 + i as f32).sin();
        let shine = 0.25 + 0.35 * (time * 1.7 + i as f32 * 1.3).sin().max(0.0);
        let size = 1.5 + 2.2 * hash(44, i);
        let points = [
            vec2(x - size, y),
            vec2(x, y - size),
            vec2(x + size, y),
            vec2(x, y + size),
        ];
        ink.convex(&points, fade(light, shine));
    }
}
