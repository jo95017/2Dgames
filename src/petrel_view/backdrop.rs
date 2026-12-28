//! Everything behind the action: sky, sun, clouds, distant land and the open sea.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{AMBER, Palette, TEAL, WHITE_HOT};
use super::{SCENE, View};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::stage::WIDTH;
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::random::{hash, noise, smoothstep};

/// How far each ridge moves for each unit the camera does, furthest first.
const DEPTHS: [f32; 5] = [0.035, 0.08, 0.15, 0.25, 0.4];

const COLUMN: f32 = 8.0;
const COLUMNS: usize = (WIDTH / COLUMN) as usize + 3;

/// Height of the horizon on the picture when the camera is at its lowest.
const HORIZON: f32 = SCENE - 142.0;

pub fn horizon(view: &View) -> f32 {
    HORIZON + view.risen() * 0.22
}

/// Draws the whole backdrop. `flash` is the strength of a lightning flash, 0 to 1.
pub fn draw(ink: &mut Ink, view: &View, palette: &Palette, time: f32, flash: f32) {
    let horizon = horizon(view);

    sky(ink, view, palette, flash);
    clouds(ink, view, palette, time);
    ridge(ink, view, palette, 0, horizon);
    ridge(ink, view, palette, 1, horizon);
    sea(ink, view, palette, time, horizon);
    for layer in 2..DEPTHS.len() {
        ridge(ink, view, palette, layer, horizon);
    }
}

fn sky(ink: &mut Ink, view: &View, palette: &Palette, flash: f32) {
    let sun = sun_place(view, palette);
    let lit = |colour| mix(colour, WHITE_HOT, flash * 0.75);

    let mut rings = [(0.0, palette.sun); super::palette::RINGS + 1];
    rings[0] = (palette.sun_radius, lit(palette.sun));
    let mut radius = palette.sun_radius;
    for (i, colour) in palette.sky.iter().enumerate() {
        radius += 74.0 + 42.0 * i as f32;
        rings[i + 1] = (radius, lit(*colour));
    }
    // The last ring reaches past every corner.
    rings[super::palette::RINGS].0 = 1900.0;
    ink.target(sun, &rings);
}

fn sun_place(view: &View, palette: &Palette) -> Vec2 {
    palette.sun_at + vec2(0.0, view.risen() * 0.12)
}

/// Rows of clouds: small and slow far away, larger and quicker nearer.
fn clouds(ink: &mut Ink, view: &View, palette: &Palette, time: f32) {
    let rows = [
        (0.03, 300.0, 250.0, 0.55, 0.45),
        (0.07, 430.0, 165.0, 0.95, 0.75),
        (0.13, 640.0, 78.0, 1.5, 1.0),
    ];

    for (row, (depth, spacing, height, size, strength)) in rows.into_iter().enumerate() {
        let shift = view.corner.x * depth + time * (3.0 + 4.0 * row as f32);
        let first = (shift / spacing).floor() as i64 - 1;

        for cell in first..first + (WIDTH / spacing) as i64 + 4 {
            let luck = hash(40 + row as u64, cell);
            if luck > palette.cloudy {
                continue;
            }
            let wander = hash(50 + row as u64, cell);
            let at = vec2(
                (cell as f32 + wander * 0.6) * spacing - shift,
                height + (wander - 0.5) * 90.0 + view.risen() * depth * 1.6,
            );
            let sky = palette.sky[2 + row];
            let lit = mix(sky, palette.cloud_lit, strength);
            let shade = mix(sky, palette.cloud_shade, strength);
            cloud(
                ink,
                at,
                size * (0.75 + 0.6 * luck / palette.cloudy),
                cell,
                lit,
                shade,
            );
        }
    }
}

/// A flat-bottomed heap of discs, each with a lit disc set into it.
fn cloud(ink: &mut Ink, at: Vec2, size: f32, seed: i64, lit: Color, shade: Color) {
    let puffs: [(f32, f32); 6] = std::array::from_fn(|i| {
        let along = i as f32 / 5.0;
        let tall = 1.0 - (along * 2.0 - 1.0).powi(2) * 0.72;
        let radius = (13.0 + 21.0 * tall + 9.0 * hash(60, seed * 7 + i as i64)) * size;
        ((along - 0.5) * 142.0 * size, radius)
    });

    for (x, radius) in puffs {
        let centre = at + vec2(x, -radius * 0.25);
        ink.disc_above(centre, Vec2::splat(radius), at.y, shade);
    }
    for (x, radius) in puffs {
        let centre = at + vec2(x + radius * 0.10, -radius * 0.42);
        ink.disc_above(centre, Vec2::splat(radius * 0.8), at.y - 7.0 * size, lit);
    }
}

/// The stage whose scenery stands at a place in a ridge: the one the camera will be in
/// when that place is in the middle of the picture.
fn stage_at(along: f32, depth: f32) -> Stage {
    Stage::at((along - WIDTH / 2.0) / depth + WIDTH / 2.0)
}

fn ridge(ink: &mut Ink, view: &View, palette: &Palette, layer: usize, horizon: f32) {
    let depth = DEPTHS[layer];
    let near = layer as f32 / (DEPTHS.len() - 1) as f32;
    let foot = horizon + 2.0 + 70.0 * near * near + view.risen() * depth * 0.5;
    let shift = view.corner.x * depth;
    let start = (shift / COLUMN).floor();
    let left = start * COLUMN - shift;

    let height = |i: f32| ridge_height((start + i) * COLUMN, layer, depth);
    let tops: Vec<f32> = (0..COLUMNS).map(|i| foot - height(i as f32)).collect();
    let shaded: Vec<f32> = (0..COLUMNS)
        .map(|i| {
            let behind = foot - height(i as f32 - 3.0) + 11.0 + 10.0 * near;
            behind.max(tops[i] + 1.0).min(foot)
        })
        .collect();

    // Distance fades the land into the air, most of all at its foot.
    let body = mix(palette.ridge_far, palette.ridge_near, near);
    let air = mix(palette.sky[1], palette.ridge_far, 0.45 + 0.4 * near);
    let lit = mix(body, palette.sky[0], 0.30 - 0.08 * near);
    let foot_colour = mix(air, body, 0.25 + 0.55 * near);
    let hidden = |i: usize, colour| {
        if foot - tops[i] < 0.6 {
            fade(colour, 0.0)
        } else {
            colour
        }
    };

    ink.skyline(left, COLUMN, &tops, |i| {
        (foot, hidden(i, lit), hidden(i, foot_colour))
    });
    ink.skyline(left, COLUMN, &shaded, |i| {
        (foot, hidden(i, body), hidden(i, foot_colour))
    });

    if (1..=3).contains(&layer) {
        works(
            ink,
            shift,
            depth,
            layer,
            foot,
            mix(body, palette.sky[5], 0.35),
            palette,
        );
    }
}

/// Height of a ridge above its foot, easing from one stage's scenery to the next.
fn ridge_height(along: f32, layer: usize, depth: f32) -> f32 {
    const EASE: f32 = 130.0;
    let (before, after) = (stage_at(along - EASE, depth), stage_at(along + EASE, depth));

    let height = scenery_height(before, along, layer, depth);
    if before == after {
        return height;
    }
    let border = (after.start() - WIDTH / 2.0) * depth + WIDTH / 2.0;
    let share = smoothstep(border - EASE, border + EASE, along);
    height + (scenery_height(after, along, layer, depth) - height) * share
}

fn scenery_height(stage: Stage, along: f32, layer: usize, depth: f32) -> f32 {
    let seed = 70 + layer as u64;
    let peaks = |width: f32| 1.0 - noise(seed, along / width).abs();
    let detail = noise(seed + 10, along / 34.0) * 0.05 + noise(seed + 20, along / 15.0) * 0.025;
    let nearness = 1.0 - depth;

    let height = match stage {
        // Only far islands: nearer ones would crowd the water.
        Stage::Sea if layer > 2 => 0.0,
        Stage::Sea => {
            (noise(seed, along / 210.0) * 1.7 - 0.75).max(0.0) * 46.0 + detail * 30.0 - 2.0
        }
        Stage::Shelf => {
            // Flat-topped islands with steep sides.
            let mesa = ((noise(seed, along / 190.0) + 0.1) * 4.5).clamp(0.0, 1.0);
            mesa * (62.0 + 34.0 * noise(seed + 1, along / 260.0) + detail * 90.0)
        }
        Stage::Caldera => {
            let sharp = peaks(230.0).powi(2) * 0.75 + peaks(88.0) * 0.25;
            (40.0 + sharp * 250.0 + detail * 260.0) * nearness
        }
        Stage::Harbour => 14.0 + (noise(seed, along / 300.0) + 1.0) * 14.0,
        Stage::Storm => {
            // Swells, round on top and creased between.
            let swell = noise(seed, along / 150.0).abs().sqrt();
            26.0 + swell * 66.0 * nearness
        }
    };
    height.max(0.0)
}

/// The harbour's distant buildings, with their windows lit.
fn works(
    ink: &mut Ink,
    shift: f32,
    depth: f32,
    layer: usize,
    foot: f32,
    colour: Color,
    palette: &Palette,
) {
    let size = 0.55 + 0.25 * layer as f32;
    let spacing = 58.0 * size;
    let first = (shift / spacing).floor() as i64 - 2;
    let count = (WIDTH / spacing) as i64 + 4;

    for cell in first..first + count {
        let along = cell as f32 * spacing;
        if stage_at(along, depth) != Stage::Harbour {
            continue;
        }

        let seed = 90 + layer as u64;
        let (kind, tall) = (hash(seed, cell), hash(seed + 5, cell));
        let x = along - shift;
        let width = spacing * (0.7 + 0.4 * hash(seed + 7, cell));
        let mut top = foot - (46.0 + 74.0 * tall) * size;

        if kind < 0.24 {
            // A chimney with a plume bent by the wind.
            top -= 62.0 * size;
            let slim = width * 0.3;
            ink.convex(
                &[
                    vec2(x + slim * 0.2, top),
                    vec2(x + slim * 0.8, top),
                    vec2(x + slim, foot),
                    vec2(x, foot),
                ],
                colour,
            );
            ink.rect(
                x + slim * 0.15,
                top + 10.0 * size,
                slim * 0.72,
                5.0 * size,
                palette.sky[0],
            );
            let plume: [Vec2; 7] = std::array::from_fn(|i| {
                let t = i as f32;
                vec2(
                    x + slim * 0.5 - t * 17.0 * size,
                    top - (t * 2.2).powf(1.35) * size,
                )
            });
            let smoke = mix(palette.cloud_shade, palette.sky[2], 0.3);
            ink.ribbon(&plume, |i| {
                (
                    (5.0 + i as f32 * 4.0) * size,
                    fade(smoke, 0.75 - 0.11 * i as f32),
                )
            });
        } else if kind < 0.44 {
            // A round tank.
            let middle = x + width * 0.5;
            let top = foot - 40.0 * size;
            ink.rect(x, top, width, foot - top, colour);
            ink.disc_above(
                vec2(middle, top),
                vec2(width * 0.5, 13.0 * size),
                top,
                colour,
            );
        } else {
            ink.rect(x, top, width, foot - top, colour);
            windows(ink, vec2(x, top), width, size, seed, cell);
        }
    }
}

fn windows(ink: &mut Ink, corner: Vec2, width: f32, size: f32, seed: u64, cell: i64) {
    for row in 0..4 {
        for column in 0..3 {
            let luck = hash(seed + 11, cell * 31 + row * 7 + column);
            if luck < 0.55 {
                continue;
            }
            let colour = if luck > 0.92 { TEAL } else { AMBER };
            ink.rect(
                corner.x + width * (0.16 + 0.26 * column as f32),
                corner.y + (9.0 + 13.0 * row as f32) * size,
                width * 0.14,
                5.0 * size,
                fade(colour, 0.85),
            );
        }
    }
}

/// The sea from the horizon to the bottom of the scene, in bands, with glints.
fn sea(ink: &mut Ink, view: &View, palette: &Palette, time: f32, horizon: f32) {
    const BANDS: usize = 6;
    let depth = SCENE - horizon;
    let edge = |i: usize| horizon + depth * (i as f32 / BANDS as f32).powf(1.6);

    for i in 0..BANDS {
        let t = i as f32 / (BANDS - 1) as f32;
        let (top, bottom) = (edge(i), edge(i + 1) + 1.0);
        ink.rect(
            -4.0,
            top,
            WIDTH + 8.0,
            bottom - top,
            mix(palette.sea_far, palette.sea_near, t * 0.85),
        );
    }
    ink.rect(-4.0, horizon, WIDTH + 8.0, 1.5, fade(palette.foam, 0.6));

    let sun = sun_place(view, palette);
    for row in 0..11 {
        let t = (row as f32 + 0.6) / 11.0;
        let y = horizon + depth * t.powf(1.6);
        let parallax = 0.04 + 0.62 * t * t;
        let spacing = 64.0 + 210.0 * t;
        let shift = view.corner.x * parallax + time * 9.0 * (0.3 + t);
        let first = (shift / spacing).floor() as i64;

        for cell in first..first + (WIDTH / spacing) as i64 + 2 {
            let luck = hash(120 + row, cell);
            let x = (cell as f32 + luck * 0.7) * spacing - shift;
            // Glints gather under the sun and thin out away from it.
            let under = 1.0 - ((x - sun.x).abs() / (90.0 + 190.0 * t)).min(1.0);
            let strength = 0.2 + 0.8 * under;
            let twinkle = 0.65 + 0.35 * (time * 2.3 + luck * 40.0).sin();
            let half = (9.0 + 34.0 * t) * (0.5 + luck) * twinkle * (0.7 + 0.6 * under);
            let colour = mix(palette.sea_far, palette.foam, 0.35 + 0.65 * under);
            lens(ink, vec2(x, y), half, 1.1 + 2.2 * t, fade(colour, strength));
        }
    }
}

/// A thin pointed dash.
fn lens(ink: &mut Ink, at: Vec2, half: f32, thick: f32, colour: Color) {
    ink.convex(
        &[
            at - vec2(half, 0.0),
            at - vec2(half * 0.3, thick),
            at + vec2(half * 0.4, -thick),
            at + vec2(half, 0.0),
            at + vec2(half * 0.3, thick * 0.7),
            at - vec2(half * 0.4, -thick * 0.7),
        ],
        colour,
    );
}

/// Rain, and now and then a bolt of lightning, in front of everything.
pub fn weather(ink: &mut Ink, view: &View, palette: &Palette, time: f32, speed: f32) {
    if palette.rain < 0.02 {
        return;
    }

    let slant = 0.25 + speed / 900.0;
    let colour = fade(palette.foam, 0.34 * palette.rain);
    for i in 0..110 {
        let (a, b) = (hash(200, i), hash(201, i));
        let near = 0.5 + hash(202, i);
        let y = (b * SCENE + time * 980.0 * near) % (SCENE + 80.0) - 40.0;
        let drift = view.corner.x * 0.9 * near + (y + 40.0) * slant;
        let x = (a * 1500.0 - drift).rem_euclid(WIDTH + 200.0) - 60.0;
        let length = 26.0 * near;
        ink.line(
            vec2(x, y),
            vec2(x - length * slant, y + length),
            1.5 * near,
            colour,
        );
    }
}

/// A jagged fork from the clouds to the sea.
pub fn lightning(ink: &mut Ink, view: &View, strike: i64, strength: f32) {
    let top = vec2(WIDTH * (0.15 + 0.7 * hash(210, strike)), -10.0);
    let bottom = horizon(view);
    let bolt: Vec<Vec2> = (0..=9)
        .map(|i| {
            let t = i as f32 / 9.0;
            let jag = (hash(211, strike * 16 + i) - 0.5) * 92.0;
            vec2(top.x + jag - 60.0 * t, top.y + (bottom - top.y) * t)
        })
        .collect();

    ink.stroke(&bolt, 11.0, fade(hex(0xbfe6f2), 0.35 * strength), false);
    ink.ribbon(&bolt, |i| (5.5 - 0.5 * i as f32, fade(WHITE_HOT, strength)));
    let branch: Vec<Vec2> = bolt[3..7]
        .iter()
        .enumerate()
        .map(|(i, at)| *at + vec2(i as f32 * 34.0, i as f32 * 8.0))
        .collect();
    ink.ribbon(&branch, |i| (3.5 - i as f32, fade(WHITE_HOT, strength)));
}
