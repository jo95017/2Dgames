//! What makes each country itself: Rome in front of its sun, the Alps, a moon over lavender,
//! a forest with light through it, a rainbow, and beacons along the Wall.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::land::{FAR, HORIZON, NEAR, Tone, VERGE, WATER, cloud, hills, rays};
use super::palette::{COPPER, GILT, LEATHER, Palette, RED, STRAW, WHITE};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::{Lamp, limb, oval};
use crate::shared::random::{hash, noise, smoothstep};
use crate::shared::stage::WIDTH;

/// What hangs in the sky, behind the land.
pub fn sky(ink: &mut Ink, bridge: usize, colours: &Palette, time: f32) {
    // Each cloud: where, how large and how fast.
    let drift: &[(f32, f32, f32, f32)] = match bridge {
        1 => &[(150.0, 96.0, 1.0, 2.6), (1_120.0, 66.0, 1.2, 3.4)],
        2 => &[(250.0, 60.0, 0.9, 3.0), (1_010.0, 40.0, 0.7, 2.0)],
        3 => &[(330.0, 120.0, 0.8, 1.8), (1_160.0, 74.0, 1.0, 2.4)],
        5 => &[
            (60.0, 84.0, 1.5, 5.0),
            (330.0, 40.0, 0.9, 3.0),
            (1_190.0, 80.0, 1.6, 5.0),
        ],
        _ => &[],
    };
    if bridge == 4 {
        rays(
            ink,
            colours.heart,
            18,
            0.03 * (time * 0.4).sin(),
            fade(colours.sky[0], 0.34),
        );
    }
    if bridge == 3 {
        stars(ink, time, 26);
        moon(ink, colours);
    }
    if bridge == 6 {
        stars(ink, time, 54);
        aurora(ink, time);
    }
    for (k, &(x, y, size, speed)) in drift.iter().enumerate() {
        let across = (x + time * speed + 200.0).rem_euclid(WIDTH + 400.0) - 200.0;
        let lit = mix(colours.sky[0], WHITE, 0.4);
        let shade = mix(colours.sky[3], colours.light.shade, 0.25);
        let (lit, shade) = if bridge == 5 {
            (hex(0xe9f1f2), hex(0x8fa9ba))
        } else {
            (lit, shade)
        };
        cloud(ink, vec2(across, y), size, k as i64, lit, shade);
    }
}

fn stars(ink: &mut Ink, time: f32, count: i64) {
    for k in 0..count {
        let at = vec2(WIDTH * hash(80, k), 215.0 * hash(81, k).powf(1.3));
        let twinkle = 0.6 + 0.4 * (time * 1.7 + k as f32 * 2.1).sin();
        let long = (1.6 + 3.2 * hash(82, k).powi(3)) * twinkle;
        for way in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
            ink.line(at - way * long, at + way * long, 1.3, fade(WHITE, 0.85));
        }
    }
}

/// Hollows on the great moon.
fn moon(ink: &mut Ink, colours: &Palette) {
    let paint = mix(colours.sky[0], colours.sky[1], 0.45);
    for (x, y, radius) in [
        (-44.0, -30.0, 24.0),
        (30.0, -58.0, 13.0),
        (50.0, 4.0, 18.0),
        (-14.0, 34.0, 15.0),
        (-70.0, 22.0, 10.0),
        (16.0, -14.0, 7.0),
    ] {
        let at = colours.heart + vec2(x, y);
        ink.circle(at, radius, paint);
        ink.circle(
            at + vec2(-2.4, 2.4),
            radius * 0.86,
            mix(colours.sky[0], paint, 0.5),
        );
    }
}

/// Three curtains of green light, cut into upright folds.
fn aurora(ink: &mut Ink, time: f32) {
    let curtains = [
        (150.0, 118.0, hex(0x2b8f8a), 0.55),
        (118.0, 96.0, hex(0x35c98f), 0.62),
        (84.0, 62.0, hex(0xb6ffb0), 0.62),
    ];
    for (k, (base, tall, colour, clear)) in curtains.into_iter().enumerate() {
        const STEP: f32 = 20.0;
        let columns = (WIDTH / STEP) as usize + 3;
        let foot = |x: f32| {
            let sway = noise(83 + k as u64, x / 260.0 + time * 0.10);
            base + 46.0 * sway + 16.0 * (x / 120.0 + time * 0.5).sin()
        };
        let tops: Vec<f32> = (0..columns)
            .map(|i| {
                let x = STEP * (i as f32 - 1.0);
                let fold = noise(86 + k as u64, x / 34.0 + time * 0.3);
                foot(x) - tall * (0.8 + 0.35 * fold)
            })
            .collect();
        ink.skyline(-STEP, STEP, &tops, |i| {
            let x = STEP * (i as f32 - 1.0);
            (foot(x), fade(colour, 0.0), fade(colour, clear))
        });
        let edge: Vec<Vec2> = (0..columns)
            .map(|i| {
                let x = STEP * (i as f32 - 1.0);
                vec2(x, foot(x))
            })
            .collect();
        ink.stroke(&edge, 3.0, fade(mix(colour, WHITE, 0.35), 0.8), false);
    }
}

/// The land between the horizon and the banks, which keeps still.
pub fn land(ink: &mut Ink, bridge: usize, colours: &Palette) {
    match bridge {
        1 => rome(ink, colours),
        2 => alps(ink, colours),
        3 => provence(ink, colours),
        4 => forest(ink, colours),
        5 => britain(ink, colours),
        _ => wall(ink, colours),
    }
}

/// Opens the river between the hills on its two sides.
fn valley(x: f32, wide: f32) -> f32 {
    let off = (x - (NEAR + FAR) / 2.0).abs();
    smoothstep(wide, wide + 120.0, off)
}

fn rome(ink: &mut Ink, colours: &Palette) {
    let light = colours.light.at;
    // An aqueduct on the skyline, with the sun through its arches.
    let far = mix(colours.land[0], colours.sky[3], 0.25);
    arcade(
        ink,
        (510.0, 960.0),
        HORIZON - 34.0,
        HORIZON + 4.0,
        34.0,
        far,
    );
    hills(
        ink,
        light,
        HORIZON + 8.0,
        |x| 12.0 + valley(x, 90.0) * (34.0 + 22.0 * noise(90, x / 170.0)),
        Tone::new(colours, 0),
    );
    temple(ink, colours, vec2(232.0, 216.0), 0.8);
    hills(
        ink,
        light,
        VERGE + 4.0,
        |x| {
            let hill = 58.0 * (1.0 - ((x - 210.0) / 230.0).powi(2)).max(0.0);
            valley(x, 150.0) * (22.0 + 10.0 * noise(91, x / 90.0)) + hill
        },
        Tone::new(colours, 1),
    );
    colosseum(ink, colours);
    for (x, size) in [(38.0, 1.08), (560.0, 0.62), (1_262.0, 1.1)] {
        umbrella_pine(ink, colours, vec2(x, VERGE + 2.0), size);
    }
    for (x, size) in [(596.0, 0.44), (938.0, 0.8), (964.0, 0.6)] {
        cypress(ink, colours, vec2(x, VERGE + 2.0), size);
    }
}

/// A row of arches along the top of the land, open to the sky behind them.
fn arcade(ink: &mut Ink, ends: (f32, f32), top: f32, foot: f32, pitch: f32, colour: Color) {
    ink.rect(ends.0, top, ends.1 - ends.0, 7.0, colour);
    let mut x = ends.0;
    while x < ends.1 {
        // Each pier spreads to meet the next in an arch.
        let half = pitch / 2.0;
        for side in [-1.0, 1.0] {
            let mut pier = vec![vec2(x, top + 5.0), vec2(x, foot)];
            pier.push(vec2(x + side * pitch * 0.13, foot));
            let place = |turn: f32| {
                let rim = Vec2::from_angle(turn) * half * 0.74;
                vec2(x + side * (half - rim.x), top + 8.0 + half * 0.74 - rim.y)
            };
            for k in 0..4 {
                let (a, b) = (k as f32 / 4.0 * PI / 2.0, (k + 1) as f32 / 4.0 * PI / 2.0);
                ink.convex(
                    &[
                        vec2(x, top + 6.0),
                        vec2(place(b).x, top + 6.0),
                        place(b),
                        place(a),
                        vec2(x, place(a).y),
                    ],
                    colour,
                );
            }
            pier[0].y = top + 6.0;
            pier.push(vec2(x + side * pitch * 0.13, top + 6.0));
            ink.convex(&pier, colour);
        }
        x += pitch;
    }
}

/// A temple with its columns lit from one side.
fn temple(ink: &mut Ink, colours: &Palette, at: Vec2, size: f32) {
    let lamp = Lamp::at(colours.light, at.x);
    let marble = mix(colours.stone, colours.land[0], 0.30);
    let tones = lamp.tones(marble);
    let place = |x: f32, y: f32| at + vec2(x, y) * size;
    ink.convex(
        &[
            place(-72.0, 6.0),
            place(72.0, 6.0),
            place(78.0, 16.0),
            place(-78.0, 16.0),
        ],
        tones.shade,
    );
    ink.convex(
        &[
            place(-66.0, -48.0),
            place(66.0, -48.0),
            place(66.0, 6.0),
            place(-66.0, 6.0),
        ],
        tones.deep,
    );
    for k in 0..5 {
        let x = -60.0 + 30.0 * k as f32;
        let column = [
            place(x - 6.0, -48.0),
            place(x + 6.0, -48.0),
            place(x + 7.0, 6.0),
            place(x - 7.0, 6.0),
        ];
        lamp.small(ink, &column, marble);
    }
    ink.convex(
        &[
            place(-72.0, -58.0),
            place(72.0, -58.0),
            place(70.0, -47.0),
            place(-70.0, -47.0),
        ],
        tones.light,
    );
    let gable = [place(-76.0, -58.0), place(0.0, -88.0), place(76.0, -58.0)];
    ink.convex(&gable, tones.shade);
    ink.line(place(0.0, -88.0), place(78.0, -57.0), 5.0 * size, tones.rim);
    ink.line(
        place(0.0, -88.0),
        place(-78.0, -57.0),
        5.0 * size,
        tones.base,
    );
}

/// The Colosseum, turned in upright strips that go from sunlight into shadow.
fn colosseum(ink: &mut Ink, colours: &Palette) {
    const STRIPS: usize = 13;
    let lamp = Lamp::at(colours.light, 1_100.0);
    let marble = mix(colours.stone, colours.land[0], 0.22);
    let tones = lamp.tones(marble);
    let (middle, half, foot) = (1_112.0, 152.0, VERGE);
    let across = |i: f32| middle - half * (i / STRIPS as f32 * PI).cos();
    let storeys = [(0.0, 44.0), (44.0, 86.0), (86.0, 124.0), (124.0, 156.0)];
    for i in 0..STRIPS {
        let (a, b) = (across(i as f32), across(i as f32 + 1.0));
        let turn = (i as f32 + 0.5) / STRIPS as f32;
        let paint = match turn {
            t if t < 0.12 => tones.rim,
            t if t < 0.36 => tones.light,
            t if t < 0.56 => tones.base,
            t if t < 0.82 => tones.shade,
            _ => tones.deep,
        };
        // The outer wall still stands on one side only.
        let tall = if i < 7 { 4 } else { 3 };
        let top = storeys[tall - 1].1 - if i == 7 { 12.0 } else { 0.0 };
        ink.rect(a - 0.5, foot - top, b - a + 1.0, top, paint);
        for (k, (low, high)) in storeys.into_iter().enumerate().take(tall) {
            let (y, long) = (foot - high, high - low);
            let (centre, wide) = ((a + b) / 2.0, (b - a) * 0.29);
            if k == 3 {
                ink.rect(centre - wide * 0.5, y + 12.0, wide, 9.0, tones.deep);
                continue;
            }
            let hole: Vec<Vec2> = (0..=5)
                .map(|n| {
                    let rim = Vec2::from_angle(n as f32 / 5.0 * PI);
                    vec2(
                        centre + rim.x * wide,
                        y + 14.0 + wide.min(9.0) - rim.y * wide.min(9.0),
                    )
                })
                .chain([vec2(centre - wide, y + long), vec2(centre + wide, y + long)])
                .collect();
            ink.convex(&hole, tones.deep);
            // The far side of each arch catches the sun.
            let inside = colours.sky[4];
            if (2..10).contains(&i) {
                ink.rect(
                    centre + wide * 0.45,
                    y + 20.0,
                    wide * 0.55,
                    long - 20.0,
                    inside,
                );
            }
        }
    }
    // A ledge over each storey, all in one piece.
    for (k, (_, high)) in storeys.into_iter().enumerate() {
        let end = across(if k == 3 { 7.0 } else { STRIPS as f32 });
        let start = across(0.0);
        ink.rect(
            start - 2.0,
            foot - high,
            end - start + 4.0,
            4.0,
            tones.light,
        );
    }
}

fn umbrella_pine(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32) {
    let lamp = Lamp::at(colours.light, foot.x);
    let place = |x: f32, y: f32| foot + vec2(x, -y) * size;
    let bark = mix(LEATHER, colours.land[2], 0.4);
    lamp.small(
        ink,
        &limb(place(0.0, 0.0), place(5.0, 92.0), 6.0 * size, 3.5 * size),
        bark,
    );
    for (x, y) in [(-34.0, 122.0), (36.0, 126.0)] {
        ink.line(
            place(4.0, 76.0),
            place(x, y),
            5.0 * size,
            lamp.tones(bark).base,
        );
    }
    let leaf = mix(hex(0x2c7a58), colours.land[2], 0.3);
    for (x, y, wide, tall) in [
        (-40.0, 124.0, 42.0, 17.0),
        (42.0, 128.0, 44.0, 18.0),
        (2.0, 142.0, 56.0, 24.0),
    ] {
        lamp.small(ink, &oval(place(x, y), vec2(wide, tall) * size), leaf);
    }
}

fn cypress(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32) {
    let lamp = Lamp::at(colours.light, foot.x);
    let leaf = mix(hex(0x1f6e58), colours.land[2], 0.35);
    let points = [
        (0.0, 150.0),
        (9.0, 118.0),
        (16.0, 72.0),
        (17.0, 34.0),
        (11.0, 6.0),
        (-11.0, 6.0),
        (-17.0, 34.0),
        (-16.0, 72.0),
        (-9.0, 118.0),
    ]
    .map(|(x, y)| foot + vec2(x, -y) * size);
    lamp.small(ink, &points, leaf);
}

fn alps(ink: &mut Ink, colours: &Palette) {
    // Each peak: its summit, how far it spreads, and which way its ridge wanders.
    let peaks = [
        (vec2(610.0, 150.0), 150.0, 150.0, -1.0, 0.5),
        (vec2(900.0, 132.0), 170.0, 190.0, 1.0, 0.45),
        (vec2(395.0, 84.0), 215.0, 235.0, -1.0, 0.2),
        (vec2(1_215.0, 96.0), 230.0, 200.0, 1.0, 0.2),
        (vec2(120.0, 26.0), 300.0, 290.0, -1.0, 0.0),
        (vec2(1_050.0, 14.0), 300.0, 290.0, 1.0, 0.0),
    ];
    for (k, (summit, left, right, way, haze)) in peaks.into_iter().enumerate() {
        peak(ink, colours, summit, (left, right), way, haze, k as i64);
    }
    hills(
        ink,
        colours.light.at,
        VERGE + 2.0,
        |x| valley(x, 110.0) * (34.0 + 12.0 * noise(92, x / 120.0)),
        Tone::new(colours, 1),
    );
    for k in 0..26_i64 {
        let x = 20.0 + 50.0 * k as f32 + 22.0 * hash(93, k);
        let off = (x - 725.0).abs();
        if off < 190.0 {
            continue;
        }
        let size = 0.40 + 0.26 * hash(94, k);
        spruce(ink, colours, vec2(x, VERGE + 2.0), size, colours.land[2]);
    }
}

/// A mountain in flat faces: snow above and rock below, one side in the sun.
fn peak(
    ink: &mut Ink,
    colours: &Palette,
    summit: Vec2,
    spread: (f32, f32),
    way: f32,
    haze: f32,
    seed: i64,
) {
    const LEVELS: usize = 6;
    let lamp = Lamp::at(colours.light, summit.x);
    let foot = VERGE;
    let chance = |i: usize| hash(95, seed * 32 + i as i64) - 0.5;
    let level = |i: usize| summit.y + (foot - summit.y) * (i as f32 / LEVELS as f32).powf(1.15);
    let share = |i: usize| (i as f32 / LEVELS as f32).powf(1.05);
    let edge = |i: usize, side: usize| {
        let (sign, wide) = [(-1.0, spread.0), (1.0, spread.1)][side];
        let jag = if i == 0 || i == LEVELS {
            0.0
        } else {
            26.0 * chance(i + side * 8)
        };
        vec2(
            summit.x + sign * wide * share(i) + jag,
            level(i) + jag * 0.3,
        )
    };
    let ridge = |i: usize| {
        let zig = if i % 2 == 1 { 24.0 } else { -14.0 };
        let on = if i == 0 {
            0.0
        } else {
            way * (zig + 14.0 * i as f32)
        };
        vec2(summit.x + on, level(i) + 6.0 * chance(i + 16))
    };
    let snow = mix(hex(0xfff0ea), colours.sky[1], 0.2);
    for side in 0..2 {
        let sunny = (side == 1) == (lamp.way.x > 0.0);
        for i in 0..LEVELS {
            let (a, b, c, d) = (ridge(i), edge(i, side), edge(i + 1, side), ridge(i + 1));
            for (k, triangle) in [[a, b, c], [a, c, d]].into_iter().enumerate() {
                // The snow line is ragged: some faces keep theirs lower down.
                let white = i as f32 + 1.6 * chance(20 + i * 2 + k + side) < 3.3;
                let tones = lamp.tones(if white { snow } else { colours.rock });
                let paint = match (sunny, white, (i + k) % 3) {
                    (true, true, 0) => hex(0xffb9ae),
                    (true, true, 1) => tones.rim,
                    (true, true, _) => hex(0xffe3d2),
                    (true, false, 0) => mix(tones.light, hex(0xf0a08c), 0.45),
                    (true, false, 1) => mix(tones.base, hex(0xf0a08c), 0.35),
                    (true, false, _) => tones.base,
                    (false, true, 0) => mix(tones.shade, colours.sky[5], 0.15),
                    (false, true, _) => tones.shade,
                    (false, false, 0) => tones.deep,
                    (false, false, _) => tones.shade,
                };
                let air = haze + 0.22 * share(i);
                // A little too large, so that no sky shows between the faces.
                let middle = (a + b + c + d) / 4.0;
                let face = triangle.map(|at| at + (at - middle).normalize_or_zero() * 0.8);
                ink.convex(&face, mix(paint, colours.sky[3], air.min(0.8)));
            }
        }
    }
}

/// A tree of three or four skirts, each with a lit side and a dark one.
fn spruce(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32, colour: Color) {
    let lamp = Lamp::at(colours.light, foot.x);
    let tones = lamp.tones(colour);
    let lit = if lamp.way.x < 0.0 { -1.0 } else { 1.0 };
    let place = |x: f32, y: f32| foot + vec2(x, -y) * size;
    // Those far off are small and hazy.
    ink.hard = size < 1.0;
    ink.rect(
        foot.x - 4.0 * size,
        foot.y - 24.0 * size,
        8.0 * size,
        24.0 * size,
        tones.deep,
    );
    for k in 0..4 {
        let low = 16.0 + 34.0 * k as f32;
        let half = 42.0 - 8.5 * k as f32;
        let top = place(0.0, low + 68.0 - 4.0 * k as f32);
        let skirt = [
            place(-half, low),
            top,
            place(half, low),
            place(0.0, low - 9.0),
        ];
        ink.convex(&skirt, tones.shade);
        // There are some sixty of these trees.
        ink.hard = true;
        let bright = [
            top,
            place(half * lit, low),
            place(half * 0.18 * lit, low - 7.0),
        ];
        ink.convex(&bright, tones.base);
        let rim = [
            top,
            place(half * lit, low),
            place(half * 0.66 * lit, low - 1.0),
        ];
        ink.convex(&rim, mix(tones.light, tones.rim, 0.3));
        ink.hard = size < 1.0;
    }
    ink.hard = false;
}

fn provence(ink: &mut Ink, colours: &Palette) {
    let light = colours.light.at;
    hills(
        ink,
        light,
        HORIZON + 6.0,
        |x| 8.0 + valley(x, 40.0) * (48.0 + 30.0 * noise(96, x / 210.0)),
        Tone::new(colours, 0),
    );
    // The Pont du Gard: two great rows of arches and a small one.
    let stone = mix(colours.stone, colours.land[1], 0.46);
    let tones = Lamp::at(colours.light, 1_140.0).tones(stone);
    arcade(ink, (906.0, WIDTH + 30.0), 210.0, VERGE, 74.0, tones.base);
    arcade(ink, (906.0, WIDTH + 30.0), 152.0, 212.0, 74.0, tones.light);
    arcade(ink, (882.0, WIDTH + 30.0), 126.0, 154.0, 24.6, tones.light);
    for y in [126.0, 152.0, 210.0] {
        ink.rect(868.0, y - 2.0, WIDTH - 850.0, 3.5, tones.rim);
        ink.rect(868.0, y + 6.0, WIDTH - 850.0, 3.0, tones.shade);
    }
    // Rows of lavender that run to one place on the skyline.
    let ground = |x: f32| 48.0 * smoothstep(-160.0, 60.0, 470.0 - x) * (1.0 - 0.3 * x / 500.0);
    hills(ink, light, VERGE + 4.0, ground, Tone::new(colours, 1));
    let meet = vec2(300.0, VERGE - 52.0);
    for k in 0..10 {
        let x = |k: f32| -260.0 + 74.0 * k;
        let k = k as f32;
        let row = [
            meet + vec2(k - 6.0, 0.0),
            vec2(x(k), VERGE + 2.0),
            vec2(x(k) + 42.0, VERGE + 2.0),
        ];
        ink.convex(&row, hex(0xb983f0));
        let lit = [row[0], vec2(x(k) + 28.0, VERGE + 2.0), row[2]];
        ink.convex(&lit, hex(0xe0b4ff));
    }
    hills(
        ink,
        light,
        VERGE + 4.0,
        |x| 30.0 * smoothstep(850.0, 1_010.0, x),
        Tone::new(colours, 1),
    );
    for (x, size) in [
        (46.0, 1.16),
        (92.0, 0.86),
        (536.0, 0.78),
        (566.0, 0.56),
        (892.0, 0.7),
        (1_010.0, 0.96),
        (1_242.0, 1.2),
    ] {
        cypress(ink, colours, vec2(x, VERGE + 2.0), size);
    }
}

fn forest(ink: &mut Ink, colours: &Palette) {
    // Three ranks of trees, each darker and larger than the one behind.
    for (rank, (pitch, size, colour, open)) in [
        (38.0, 0.86, mix(colours.land[0], colours.sky[3], 0.25), 60.0),
        (
            56.0,
            1.22,
            mix(colours.land[0], colours.land[1], 0.55),
            150.0,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut x = -20.0;
        let mut k = rank as i64 * 50;
        while x < WIDTH + 40.0 {
            if (x - 720.0).abs() > open {
                let tall = size * (0.8 + 0.5 * hash(97, k)) * (0.8 + 0.3 * valley(x, 60.0));
                let foot = vec2(x, HORIZON + 6.0 + 8.0 * rank as f32);
                spruce(ink, colours, foot, tall, colour);
            }
            x += pitch * (0.75 + 0.5 * hash(98, k));
            k += 1;
        }
    }
    hills(
        ink,
        colours.light.at,
        VERGE + 3.0,
        |x| valley(x, 120.0) * (16.0 + 5.0 * noise(99, x / 80.0)),
        Tone::new(colours, 1),
    );
    fort(ink, colours);
    for (x, size) in [
        (20.0, 1.7),
        (104.0, 1.25),
        (556.0, 0.86),
        (590.0, 0.58),
        (884.0, 0.8),
        (1_258.0, 1.75),
    ] {
        spruce(ink, colours, vec2(x, VERGE + 3.0), size, colours.land[2]);
    }
}

/// A stockade of split logs with a watchtower at each end.
fn fort(ink: &mut Ink, colours: &Palette) {
    let lamp = Lamp::at(colours.light, 1_080.0);
    let timber = mix(hex(0xc9803e), colours.land[1], 0.16);
    let roof = mix(COPPER, colours.land[2], 0.12);
    for k in 0..15 {
        let x = 948.0 + 17.0 * k as f32;
        let top = 214.0 + 3.0 * (k % 3) as f32;
        let log = [
            vec2(x, VERGE + 2.0),
            vec2(x, top + 12.0),
            vec2(x + 8.0, top),
            vec2(x + 16.0, top + 12.0),
            vec2(x + 16.0, VERGE + 2.0),
        ];
        lamp.small(ink, &log, timber);
    }
    let rail = lamp.tones(timber).deep;
    ink.rect(948.0, 238.0, 256.0, 6.0, rail);
    for x in [972.0, 1_178.0] {
        for side in [-1.0, 1.0] {
            let post = limb(
                vec2(x + 31.0 * side, VERGE),
                vec2(x + 26.0 * side, 128.0),
                5.5,
                5.0,
            );
            lamp.small(ink, &post, timber);
        }
        for y in [160.0, 215.0] {
            ink.line(vec2(x - 28.0, y + 42.0), vec2(x + 28.0, y), 5.0, rail);
        }
        let floor = [
            vec2(x - 40.0, 128.0),
            vec2(x + 40.0, 128.0),
            vec2(x + 36.0, 158.0),
            vec2(x - 36.0, 158.0),
        ];
        lamp.solid(ink, &floor, timber);
        ink.rect(x - 24.0, 100.0, 48.0, 28.0, rail);
        for side in [-1.0, 0.0, 1.0] {
            ink.rect(
                x + 27.0 * side - 3.0,
                98.0,
                6.0,
                32.0,
                lamp.tones(timber).light,
            );
        }
        let hat = [vec2(x - 48.0, 102.0), vec2(x, 58.0), vec2(x + 48.0, 102.0)];
        lamp.solid(ink, &hat, roof);
    }
}

fn britain(ink: &mut Ink, colours: &Palette) {
    let light = colours.light.at;
    hills(
        ink,
        light,
        HORIZON + 6.0,
        |x| 10.0 + valley(x, 60.0) * (30.0 + 18.0 * noise(100, x / 190.0)),
        Tone::new(colours, 0),
    );
    for k in 0..11_i64 {
        let x = 20.0 + 126.0 * k as f32;
        if (x - 720.0).abs() > 150.0 {
            let size = 0.62 + 0.3 * hash(101, k);
            let colour = mix(colours.land[1], colours.land[0], 0.45);
            oak(ink, colours, vec2(x, HORIZON + 6.0), size, colour);
        }
    }
    hills(
        ink,
        light,
        VERGE + 4.0,
        |x| valley(x, 130.0) * (24.0 + 9.0 * noise(102, x / 100.0)),
        Tone::new(colours, 1),
    );
    for (x, size) in [(150.0, 0.96), (1_216.0, 1.02), (1_040.0, 1.34)] {
        roundhouse(ink, colours, vec2(x, VERGE + 2.0), size);
    }
    for (x, size) in [(22.0, 1.14), (556.0, 0.7), (894.0, 0.74)] {
        oak(ink, colours, vec2(x, VERGE + 4.0), size, colours.land[2]);
    }
}

fn oak(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32, colour: Color) {
    let lamp = Lamp::at(colours.light, foot.x);
    let trunk = [
        vec2(-7.0, 0.0),
        vec2(-4.0, -50.0),
        vec2(4.0, -50.0),
        vec2(8.0, 0.0),
    ];
    lamp.small(
        ink,
        &trunk.map(|at| foot + at * size),
        mix(LEATHER, colour, 0.4),
    );
    for (x, y, radius) in [(-27.0, 62.0, 26.0), (27.0, 60.0, 27.0), (0.0, 84.0, 34.0)] {
        lamp.small(
            ink,
            &oval(foot + vec2(x, -y) * size, Vec2::splat(radius * size)),
            colour,
        );
    }
}

/// A great cone of thatch over a low wall.
fn roundhouse(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32) {
    let lamp = Lamp::at(colours.light, foot.x);
    let place = |x: f32, y: f32| foot + vec2(x, -y) * size;
    let daub = mix(hex(0xf2dfb8), colours.land[0], 0.12);
    lamp.solid(
        ink,
        &[
            place(-66.0, 42.0),
            place(66.0, 42.0),
            place(66.0, 0.0),
            place(-66.0, 0.0),
        ],
        daub,
    );
    let dark = lamp.tones(LEATHER).deep;
    ink.convex(
        &[
            place(-15.0, 38.0),
            place(15.0, 38.0),
            place(16.0, 0.0),
            place(-16.0, 0.0),
        ],
        dark,
    );
    // The thatch turns from the sun in six faces.
    let tones = lamp.tones(mix(STRAW, colours.land[1], 0.18));
    let paints = [
        tones.deep,
        tones.shade,
        tones.shade,
        tones.base,
        tones.light,
        tones.rim,
    ];
    let top = place(2.0, 132.0);
    let rim = |i: usize| {
        let turn = PI * i as f32 / 6.0;
        place(-88.0 * turn.cos(), 36.0 - 13.0 * turn.sin())
    };
    for (i, paint) in paints.into_iter().enumerate() {
        let i = if lamp.way.x > 0.0 { i } else { 5 - i };
        ink.convex(&[top, rim(i), rim(i + 1)], paint);
    }
    lamp.small(
        ink,
        &oval(place(2.0, 128.0), vec2(9.0, 8.0) * size),
        LEATHER,
    );
}

fn wall(ink: &mut Ink, colours: &Palette) {
    let light = colours.light.at;
    hills(
        ink,
        light,
        HORIZON + 6.0,
        |x| 16.0 + valley(x, 40.0) * (44.0 + 34.0 * noise(103, x / 200.0)),
        Tone::new(colours, 0),
    );
    // The Wall rides over the crags, and is lost in the river's valley.
    let crag = |x: f32| {
        valley(x, 90.0)
            * (44.0 + 20.0 * noise(104, x / 130.0) + 26.0 * smoothstep(900.0, 1_080.0, x))
    };
    let lamp = |x: f32| Lamp::at(colours.light, x);
    let stone = mix(colours.stone, colours.land[1], 0.44);
    let mut x = -20.0;
    while x < WIDTH + 20.0 {
        let (low, next) = (crag(x), crag(x + 20.0));
        if low > 20.0 && next > 20.0 {
            let tones = lamp(x).tones(stone);
            let near = 1.0 - ((x - light.x).abs() / 330.0).min(1.0);
            let paint = mix(tones.shade, tones.light, near);
            let foot = VERGE;
            let top = |high: f32| foot - high - 30.0;
            ink.convex(
                &[
                    vec2(x, top(low)),
                    vec2(x + 20.4, top(next)),
                    vec2(x + 20.4, foot),
                    vec2(x, foot),
                ],
                paint,
            );
            // Teeth along the top.
            let y = (top(low) + top(next)) / 2.0;
            ink.rect(x + 3.0, y - 9.0, 11.0, 12.0, paint);
            ink.line(
                vec2(x, top(low) + 5.0),
                vec2(x + 20.4, top(next) + 5.0),
                2.2,
                tones.deep,
            );
        }
        x += 20.0;
    }
    hills(ink, light, VERGE + 3.0, crag, Tone::new(colours, 1));
    for (at, size) in BEACONS {
        tower(ink, colours, vec2(at.x, at.y), size);
    }
    hills(
        ink,
        light,
        VERGE + 4.0,
        |x| valley(x, 160.0) * (17.0 + 8.0 * noise(105, x / 60.0)),
        Tone {
            lit: hex(0xb765b8),
            body: hex(0x6a3f8c),
            foot: hex(0x4a3078),
        },
    );
}

/// The foot of each beacon's tower, and its size: the nearest first.
const BEACONS: [(Vec2, f32); 4] = [
    (vec2(1_064.0, 268.0), 1.0),
    (vec2(196.0, 262.0), 0.62),
    (vec2(554.0, 262.0), 0.34),
    (vec2(880.0, 262.0), 0.40),
];

fn tower(ink: &mut Ink, colours: &Palette, foot: Vec2, size: f32) {
    let stone = mix(colours.stone, colours.land[1], 0.36);
    // Its own fire lights it from above.
    let tones = Lamp::at(colours.light, foot.x + 60.0).tones(stone);
    let place = |x: f32, y: f32| foot + vec2(x, -y) * size;
    let block = |ink: &mut Ink, a: (f32, f32), b: (f32, f32), colour: Color| {
        ink.convex(
            &[
                place(a.0, a.1),
                place(b.0, a.1),
                place(b.0, b.1),
                place(a.0, b.1),
            ],
            colour,
        );
    };
    block(ink, (-36.0, 104.0), (36.0, -14.0), tones.shade);
    block(ink, (-36.0, 104.0), (-14.0, -14.0), tones.base);
    block(ink, (22.0, 104.0), (36.0, -14.0), tones.deep);
    block(ink, (-42.0, 112.0), (42.0, 98.0), tones.light);
    for k in 0..4 {
        let x = -42.0 + 23.0 * k as f32;
        block(ink, (x, 126.0), (x + 15.0, 111.0), tones.light);
        block(ink, (x, 126.0), (x + 15.0, 122.0), tones.rim);
    }
    for y in [74.0, 36.0] {
        block(ink, (-6.0, y), (6.0, y - 20.0), tones.deep);
        block(ink, (-4.0, y - 2.0), (4.0, y - 18.0), GILT);
    }
}

/// Fire, smoke, flags and rain, in front of the land.
pub fn moving(ink: &mut Ink, bridge: usize, colours: &Palette, time: f32) {
    match bridge {
        1 => flag(ink, vec2(1_018.0, 131.0), 1.0, time),
        4 => {
            flag(ink, vec2(972.0, 60.0), 0.8, time);
            flag(ink, vec2(1_178.0, 60.0), 0.8, time + 1.0);
        }
        5 => {
            for (x, y) in [(1_042.0, 112.0), (152.0, 162.0)] {
                smoke(ink, vec2(x, y), time);
            }
            rain(ink, colours, time);
        }
        6 => {
            for (at, size) in BEACONS {
                flame(ink, at - vec2(0.0, 112.0 * size), size, time + at.x);
            }
        }
        _ => {}
    }
}

/// A long pennant on a staff.
fn flag(ink: &mut Ink, foot: Vec2, size: f32, time: f32) {
    ink.line(foot, foot - vec2(0.0, 46.0 * size), 2.4, hex(0x5a3040));
    let wave = |t: f32| {
        let blown = 5.0 * (time * 5.0 - t * 5.0).sin() * t;
        foot + vec2(58.0 * t, -38.0 + blown) * size
    };
    let points: Vec<Vec2> = (0..=8).map(|i| wave(i as f32 / 8.0)).collect();
    ink.ribbon(&points, |i| {
        let fold = (time * 5.0 - i as f32 * 0.62).cos();
        let paint = if fold > 0.0 {
            RED
        } else {
            mix(RED, hex(0x6a1c40), 0.5)
        };
        (15.0 * size * (1.0 - i as f32 / 10.0), paint)
    });
}

fn smoke(ink: &mut Ink, from: Vec2, time: f32) {
    let points: Vec<Vec2> = (0..=9)
        .map(|i| {
            let t = i as f32 / 9.0;
            let sway = 12.0 * (time * 1.1 - t * 5.0).sin() * t;
            from + vec2(sway + 34.0 * t * t, -96.0 * t)
        })
        .collect();
    ink.ribbon(&points, |i| {
        (
            5.0 + 2.6 * i as f32,
            fade(hex(0xf2f5f4), 0.75 - 0.08 * i as f32),
        )
    });
}

fn rain(ink: &mut Ink, colours: &Palette, time: f32) {
    for k in 0..64_i64 {
        let near = 0.55 + hash(106, k) * 0.7;
        let y = (hash(107, k) * WATER + time * 620.0 * near) % (WATER + 60.0) - 40.0;
        let x = (hash(108, k) * (WIDTH + 200.0) - y * 0.22).rem_euclid(WIDTH + 60.0) - 20.0;
        let long = 30.0 * near;
        let colour = fade(colours.glint, 0.42);
        ink.line(
            vec2(x, y),
            vec2(x - long * 0.22, y + long),
            1.7 * near,
            colour,
        );
    }
}

/// Three tongues of fire inside one another, and sparks.
fn flame(ink: &mut Ink, foot: Vec2, size: f32, time: f32) {
    let glow = 1.0 + 0.05 * (time * 9.0).sin();
    for (radius, clear) in [(88.0, 0.12), (56.0, 0.18)] {
        let at = foot - vec2(0.0, 34.0 * size);
        ink.circle(at, radius * size * glow, fade(hex(0xffa040), clear));
    }
    for (wide, tall, colour) in [
        (27.0, 84.0, hex(0xf2542d)),
        (19.0, 60.0, hex(0xffa02e)),
        (11.0, 38.0, hex(0xfff0a8)),
    ] {
        let lick = |k: f32| 7.0 * (time * (8.0 + k) + k * 2.0).sin() * size;
        let points = [
            foot + vec2(-wide * 0.7, 0.0) * size,
            foot + vec2(-wide, -tall * 0.28) * size,
            foot + vec2(-wide * 0.5, -tall * 0.68) * size + vec2(lick(1.0) * 0.5, 0.0),
            foot + vec2(0.0, -tall) * size + vec2(lick(0.0), lick(3.0) * 0.6),
            foot + vec2(wide * 0.6, -tall * 0.6) * size + vec2(lick(2.0) * 0.5, 0.0),
            foot + vec2(wide, -tall * 0.25) * size,
            foot + vec2(wide * 0.7, 0.0) * size,
        ];
        ink.convex(&points, colour);
    }
    for k in 0..5_i64 {
        let life = (time * 0.7 + hash(109, k)).fract();
        let x = 26.0 * (hash(110, k) - 0.5) + 14.0 * (life * 7.0 + k as f32).sin();
        let at = foot + vec2(x, -60.0 - 80.0 * life) * size;
        ink.circle(at, 2.4 * size * (1.0 - life), hex(0xffd070));
    }
}
