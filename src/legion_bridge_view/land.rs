//! The six countries: a sky with one big idea in it, land in a few clean steps, and the two
//! banks with a Roman road along them.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::landmarks;
use super::palette::{Palette, WHITE, palette};
use crate::legion_bridge::BRIDGES;
use crate::shared::ink::{Ink, Print, fade, mix};
use crate::shared::model::Lamp;
use crate::shared::options::RENDER_SCALE;
use crate::shared::random::{hash, noise};
use crate::shared::stage::WIDTH;

pub const HORIZON: f32 = 264.0;
/// The road: its far edge, where feet go, and its near edge.
pub const ROAD: f32 = 281.0;
/// Where whatever stands behind the road meets the ground.
pub const VERGE: f32 = ROAD - 1.0;
pub const GROUND: f32 = 299.0;
pub const LIP: f32 = 320.0;
/// Where the river's sides are.
pub const NEAR: f32 = 490.0;
pub const FAR: f32 = 950.0;
pub const WATER: f32 = 432.0;
/// The bottom of the scene, where the wall begins.
pub const FLOOR: f32 = 484.0;

/// The land of every country, which keeps still and so is drawn only once.
pub struct Atlas {
    lands: Vec<Print>,
}

impl Atlas {
    pub fn new() -> Self {
        let lands = (1..=BRIDGES)
            .map(|bridge| Print::new(RENDER_SCALE, |ink| land(ink, bridge)))
            .collect();
        Self { lands }
    }

    /// The country at a bridge, with its sky, its weather and its water moving.
    pub fn draw(&self, ink: &mut Ink, bridge: usize, time: f32) {
        let colours = palette(bridge);
        sky(ink, colours);
        landmarks::sky(ink, bridge, colours, time);
        ink.print(&self.lands[bridge.clamp(1, BRIDGES) - 1]);
        glints(ink, colours, time);
        landmarks::moving(ink, bridge, colours, time);
    }
}

fn sky(ink: &mut Ink, colours: &Palette) {
    let mut rings = [(0.0, WHITE); super::palette::RINGS];
    for (i, colour) in colours.sky.iter().enumerate() {
        rings[i] = (colours.first + colours.step * i as f32, *colour);
    }
    // The last reaches past every corner.
    rings[super::palette::RINGS - 1].0 = 1_500.0;
    ink.target(colours.heart, &rings);
}

fn land(ink: &mut Ink, bridge: usize) {
    let colours = palette(bridge);
    water(ink, colours);
    landmarks::land(ink, bridge, colours);
    for side in [-1.0, 1.0] {
        bank(ink, colours, side);
    }
}

fn water(ink: &mut Ink, colours: &Palette) {
    const BANDS: usize = 6;
    let depth = FLOOR - HORIZON;
    let edge = |i: usize| HORIZON + depth * (i as f32 / BANDS as f32).powf(1.5);
    let [far, near] = colours.water;
    for i in 0..BANDS {
        let t = i as f32 / (BANDS - 1) as f32;
        let (top, bottom) = (edge(i), edge(i + 1) + 1.0);
        ink.rect(-20.0, top, WIDTH + 40.0, bottom - top, mix(far, near, t));
    }
}

/// Dashes of light that lie thickest under the sun, and drift.
fn glints(ink: &mut Ink, colours: &Palette, time: f32) {
    let middle = colours.light.at.x.clamp(NEAR + 180.0, FAR - 130.0);
    for row in 0..11 {
        let t = (row as f32 + 0.5) / 11.0;
        let y = HORIZON + (FLOOR - HORIZON) * t.powf(1.35);
        // The banks stand in the way of the water near them.
        let open = if y < WATER {
            (NEAR + 40.0, FAR - 40.0)
        } else {
            (-10.0, WIDTH + 10.0)
        };
        for k in 0..7_i64 {
            let seed = row * 16 + k;
            let twinkle = (time * (0.9 + hash(61, seed)) + 6.0 * hash(62, seed)).sin();
            let spread = (30.0 + 210.0 * t) * (hash(63, seed) - 0.5) * 2.0;
            let x = middle + spread + 8.0 * (time * 0.6 + seed as f32).sin();
            let half = (7.0 + 24.0 * t) * (0.35 + hash(64, seed)) * (0.7 + 0.3 * twinkle);
            if x - half < open.0 || x + half > open.1 {
                continue;
            }
            let under = 1.0 - (spread.abs() / (30.0 + 210.0 * t)) * 0.6;
            dash(
                ink,
                vec2(x, y),
                half,
                1.0 + 2.4 * t,
                fade(colours.glint, under),
            );
        }
    }
    // Calm lines along the foot of each bank.
    for k in 0..9_i64 {
        let x = WIDTH * hash(65, k) + 14.0 * (time * 0.5 + k as f32).sin();
        let y = WATER + 13.0 + 34.0 * hash(66, k);
        let colour = fade(mix(colours.water[0], colours.water[1], 0.35), 0.7);
        dash(ink, vec2(x, y), 26.0 + 34.0 * hash(67, k), 1.8, colour);
    }
}

/// A thin pointed dash.
fn dash(ink: &mut Ink, at: Vec2, half: f32, thick: f32, colour: Color) {
    let points = [
        at - vec2(half, 0.0),
        at - vec2(half * 0.3, thick),
        at + vec2(half * 0.4, -thick),
        at + vec2(half, 0.0),
        at + vec2(half * 0.2, thick * 0.8),
    ];
    ink.hard = true;
    ink.convex(&points, colour);
    ink.hard = false;
}

/// One bank: a cliff of cut blocks, turf over its edge, and the road. `side` is -1 for the
/// near bank, where the legion waits.
fn bank(ink: &mut Ink, colours: &Palette, side: f32) {
    let edge = if side < 0.0 { NEAR } else { FAR };
    let end = if side < 0.0 { -30.0 } else { WIDTH + 30.0 };
    let lamp = Lamp::at(colours.light, edge + side * 160.0);
    let rock = lamp.tones(colours.rock);

    // The side that faces the river, which has the sun or has not.
    let sunny = (colours.light.at.x - edge) * side < 0.0;
    let back = edge - side * 40.0;
    let face = [
        vec2(edge, LIP),
        vec2(back, ROAD),
        vec2(back, WATER - 14.0),
        vec2(edge, WATER + 8.0),
    ];
    ink.convex(&face, if sunny { rock.light } else { rock.deep });
    let foot = [
        vec2(edge, WATER - 22.0),
        vec2(back, WATER - 40.0),
        vec2(back, WATER - 14.0),
        vec2(edge, WATER + 8.0),
    ];
    ink.convex(&foot, if sunny { rock.base } else { rock.deep });

    let low = edge.min(end);
    ink.rect(low, LIP, (end - edge).abs(), WATER + 8.0 - LIP, rock.deep);
    // Two courses of great blocks, wider away from the river.
    for row in 0..2_i64 {
        let (top, bottom) = [(LIP + 2.0, 377.0), (379.5, WATER + 6.0)][row as usize];
        let mut x = edge;
        let mut k = 0;
        while (end - x) * side > 0.0 {
            let seed = row * 40 + k + if side < 0.0 { 0 } else { 20 };
            let wide = if row == 0 { 120.0 } else { 160.0 } + 60.0 * hash(71, seed);
            let next = x + side * wide;
            let slip = |i: i64| 5.0 * (hash(72, seed * 8 + i) - 0.5);
            let (a, b) = (x + side * 1.2, next - side * 1.2);
            let block = [
                vec2(a, top + 3.0),
                vec2(a + side * 7.0, top),
                vec2(b - side * 6.0, top + slip(1).abs()),
                vec2(b, top + 5.0),
                vec2(b + slip(2) * 0.4, bottom - 6.0),
                vec2(b - side * 9.0, bottom),
                vec2(a + side * 5.0, bottom),
                vec2(a, bottom - 7.0),
            ];
            let stone = mix(colours.rock, colours.land[2], 0.35 * hash(73, seed));
            lamp.block(ink, &block, 0.86, stone);
            x = next;
            k += 1;
        }
    }
    // The wet foot of the wall.
    ink.rect(
        low,
        WATER + 4.0,
        (end - edge).abs(),
        5.0,
        fade(colours.glint, 0.55),
    );

    // Turf hangs over the edge in long scallops, darker behind the road than before it.
    let turf = lamp.tones(colours.turf);
    let from = low;
    let columns = ((end - edge).abs() / 20.0) as usize;
    let tops = vec![LIP - 6.0; columns + 1];
    let drop = |i: usize| {
        let x = i as f32;
        LIP + 9.0 + 7.0 * (x * 1.1).sin().abs() + 3.0 * noise(74, x)
    };
    ink.skyline(from, 20.0, &tops, |i| (drop(i) + 3.5, turf.deep, turf.deep));
    ink.skyline(from, 20.0, &tops, |i| (drop(i), turf.base, turf.base));
    let road = [
        vec2(end, ROAD - 5.0),
        vec2(back, ROAD - 5.0),
        vec2(edge, LIP - 3.0),
        vec2(end, LIP - 3.0),
    ];
    ink.convex(&road, turf.light);
    paving(ink, colours, edge, end);
}

/// The road's paving from one end to another, over a bank or a bridge.
pub fn paving(ink: &mut Ink, colours: &Palette, from: f32, to: f32) {
    let left = from.min(to);
    let wide = (to - from).abs();
    ink.rect(left, ROAD - 1.0, wide, LIP - ROAD - 4.0, colours.road);
    let joint = mix(colours.road, colours.shadow, 0.55);
    ink.rect(left, LIP - 7.5, wide, 3.5, joint);
    // Joints that lean to the middle of the picture.
    ink.hard = true;
    let mut x = (left / 78.0).ceil() * 78.0;
    while x < left + wide {
        let lean = (WIDTH / 2.0 - x) * 0.05;
        ink.line(
            vec2(x + lean, ROAD),
            vec2(x, LIP - 7.0),
            1.3,
            fade(joint, 0.6),
        );
        x += 78.0;
    }
    ink.hard = false;
}

/// A flat-bottomed cloud with a lit top.
pub fn cloud(ink: &mut Ink, at: Vec2, size: f32, seed: i64, lit: Color, shade: Color) {
    let puffs: [(f32, f32); 4] = std::array::from_fn(|i| {
        let along = i as f32 / 3.0;
        let tall = 1.0 - (along * 2.0 - 0.9).powi(2) * 0.75;
        let radius = (11.0 + 24.0 * tall + 9.0 * hash(60, seed * 7 + i as i64)) * size;
        ((along - 0.5) * 150.0 * size, radius)
    });
    for (colour, up, share) in [(shade, 0.25, 1.0), (lit, 0.42, 0.84)] {
        for (x, radius) in puffs {
            let floor = at.y - 8.0 * size * (1.0 - share) / 0.16;
            let middle = at + vec2(x, -radius * up);
            ink.disc_above(middle, vec2(radius * 1.25, radius) * share, floor, colour);
        }
    }
}

/// A range of hills as one clean shape, with a lit edge where it leans to the sun.
pub fn hills(ink: &mut Ink, light: Vec2, foot: f32, height: impl Fn(f32) -> f32, paint: Tone) {
    const STEP: f32 = 20.0;
    let columns = (WIDTH / STEP) as usize + 4;
    let x = |i: usize| -24.0 + STEP * i as f32;
    let tops: Vec<f32> = (0..columns).map(|i| foot - height(x(i))).collect();
    let body: Vec<f32> = (0..columns)
        .map(|i| {
            let slope = (height(x(i) + STEP) - height(x(i) - STEP)) / (2.0 * STEP);
            let side = ((light.x - x(i)) / 200.0).clamp(-1.0, 1.0);
            let faces = (0.35 - slope * side * 1.7).clamp(0.12, 1.0);
            (tops[i] + 20.0 * faces).min(foot)
        })
        .collect();
    let hidden = |i: usize, colour| {
        if foot - tops[i] < 0.5 {
            fade(colour, 0.0)
        } else {
            colour
        }
    };
    ink.skyline(-24.0, STEP, &tops, |i| {
        (foot, hidden(i, paint.lit), hidden(i, paint.lit))
    });
    ink.skyline(-24.0, STEP, &body, |i| {
        (foot, hidden(i, paint.body), hidden(i, paint.foot))
    });
}

/// The colours of a range of hills: its edge, itself, and its foot in the haze.
#[derive(Debug, Clone, Copy)]
pub struct Tone {
    pub lit: Color,
    pub body: Color,
    pub foot: Color,
}

impl Tone {
    pub fn new(colours: &Palette, step: usize) -> Self {
        let body = colours.land[step];
        Self {
            lit: mix(body, colours.light.sun, 0.45 - 0.08 * step as f32),
            body,
            foot: mix(body, colours.sky[1], 0.3 - 0.1 * step as f32),
        }
    }
}

/// Long spokes of light from one place.
pub fn rays(ink: &mut Ink, at: Vec2, count: usize, turn: f32, colour: Color) {
    let wide = TAU / count as f32 / 2.0;
    for k in 0..count {
        let angle = turn + TAU * k as f32 / count as f32;
        let spoke = |angle: f32| at + Vec2::from_angle(angle) * 1_300.0;
        if (angle.rem_euclid(TAU) - PI * 1.5).abs() > PI * 0.95 {
            continue;
        }
        ink.convex(&[at, spoke(angle), spoke(angle + wide)], colour);
    }
}
