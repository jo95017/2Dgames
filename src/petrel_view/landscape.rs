//! The land and water the aircraft flies over, cut like layers of coloured paper.

use macroquad::math::{Vec2, vec2};

use super::palette::{AMBER, INK, Palette, TEAL, WHITE_HOT};
use super::{SCENE, View};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::stage::WIDTH;
use crate::storm_petrel::course::{Course, Stage};
use crate::storm_petrel::random::{hash, noise};

const COLUMN: f32 = 10.0;
const COLUMNS: usize = (WIDTH / COLUMN) as usize + 3;

pub fn draw(ink: &mut Ink, view: &View, palette: &Palette, course: &Course, time: f32) {
    let start = (view.corner.x / COLUMN).floor() * COLUMN;
    let left = start - view.corner.x;
    let xs: Vec<f32> = (0..COLUMNS).map(|i| start + i as f32 * COLUMN).collect();

    water(ink, view, palette, course, &xs, left, time);
    ground(ink, view, palette, course, &xs, left);
}

fn ground(ink: &mut Ink, view: &View, palette: &Palette, course: &Course, xs: &[f32], left: f32) {
    let highest = xs
        .iter()
        .map(|&x| course.ground(x))
        .fold(f32::MIN, f32::max);
    if highest <= -30.0 {
        return;
    }

    // Under the sea the shore drops steeply away, so the water is seen against its side.
    let line = |x: f32| {
        let height = course.ground(x);
        let height = if height < 0.0 { height * 5.0 } else { height };
        view.place(vec2(x, height)).y
    };
    let layer = |drop: f32, rough: f32, seed: u64| -> Vec<f32> {
        xs.iter()
            .map(|&x| {
                let smooth = (line(x - 40.0) + line(x) * 2.0 + line(x + 40.0)) / 4.0;
                let wave = noise(seed, x / 130.0) + 0.5 * noise(seed + 1, x / 41.0);
                (smooth + drop * (1.0 + rough * wave))
                    .max(line(x))
                    .min(SCENE + 4.0)
            })
            .collect()
    };

    let tops: Vec<f32> = xs.iter().map(|&x| line(x).min(SCENE + 4.0)).collect();
    let deep = SCENE + 6.0;
    let middle = mix(palette.land, palette.land_deep, 0.5);
    let harbour = Stage::at(xs[COLUMNS / 2]) == Stage::Harbour;
    let rough = if harbour { 0.0 } else { 0.55 };

    ink.skyline(left, COLUMN, &tops, |_| {
        (deep, palette.land_lit, palette.land_lit)
    });
    ink.skyline(left, COLUMN, &layer(9.0, rough * 0.5, 300), |_| {
        (deep, palette.land, palette.land)
    });
    ink.skyline(left, COLUMN, &layer(44.0, rough, 303), |_| {
        (deep, middle, middle)
    });
    ink.skyline(left, COLUMN, &layer(98.0, rough, 306), |_| {
        (deep, palette.land_deep, palette.land_deep)
    });

    if Stage::at(xs[COLUMNS / 2]) == Stage::Caldera {
        // A vein of molten rock glows through the lower layers.
        let vein: Vec<Vec2> = layer(150.0, rough, 309)
            .iter()
            .enumerate()
            .map(|(i, &y)| vec2(left + i as f32 * COLUMN, y))
            .collect();
        ink.ribbon(&vein, |i| {
            let pulse = noise(312, xs[i] / 90.0);
            ((4.0 + 5.0 * pulse).max(0.0), hex(0xff8a2e))
        });
    }
}

fn water(
    ink: &mut Ink,
    view: &View,
    palette: &Palette,
    course: &Course,
    xs: &[f32],
    left: f32,
    time: f32,
) {
    let level = view.place(Vec2::ZERO).y;
    if level > SCENE + 12.0 || xs.iter().all(|&x| !course.is_water(x)) {
        return;
    }

    let rough = 1.0 + 1.6 * palette.rain;
    let deep = SCENE + 6.0;
    let face = mix(palette.sea_near, palette.sea_far, 0.26);
    let rows = [
        (0.0, 4.5, 78.0, 1.0, face),
        (
            13.0,
            3.5,
            104.0,
            0.8,
            mix(palette.sea_near, palette.sea_far, 0.10),
        ),
        (31.0, 3.0, 140.0, 0.6, mix(palette.sea_near, INK, 0.18)),
    ];

    for (drop, height, length, pace, colour) in rows {
        let crest = |x: f32| {
            let phase = (x + time * 46.0 * pace + drop * 9.0) / length;
            // Round troughs and pointed crests.
            height * rough * (1.0 - (phase * std::f32::consts::PI).sin().abs() * 1.6)
        };
        let tops: Vec<f32> = xs.iter().map(|&x| level + drop - crest(x)).collect();
        ink.skyline(left, COLUMN, &tops, |_| (deep, colour, colour));

        if drop == 0.0 {
            let foam: Vec<Vec2> = tops
                .iter()
                .enumerate()
                .map(|(i, &y)| vec2(left + i as f32 * COLUMN, y))
                .collect();
            ink.ribbon(&foam, |i| {
                let peak = ((level - foam[i].y) / (4.5 * rough)).clamp(0.0, 1.0);
                (1.0 + 2.6 * peak, fade(palette.foam, 0.35 + 0.65 * peak))
            });
        }
    }
}

/// Small things that stand on the land: trees, rocks and harbour lamps. Draw them before
/// the enemy, which they must never hide.
pub fn plants(ink: &mut Ink, view: &View, palette: &Palette, course: &Course) {
    const SPACING: f32 = 58.0;
    let first = (view.corner.x / SPACING).floor() as i64 - 1;

    for cell in first..first + (WIDTH / SPACING) as i64 + 3 {
        let luck = hash(330, cell);
        let x = (cell as f32 + 0.7 * hash(331, cell)) * SPACING;
        let height = course.ground(x);
        if height < 14.0 {
            continue;
        }
        let foot = view.place(vec2(x, height)).y + 4.0;
        let across = x - view.corner.x;

        match Stage::at(x) {
            Stage::Shelf if luck < 0.6 => {
                tree(ink, vec2(across, foot), 0.6 + luck, palette);
            }
            Stage::Caldera if luck < 0.5 => {
                let size = 9.0 + 26.0 * luck;
                let face = mix(palette.land, palette.land_deep, 0.3);
                ink.convex(
                    &[
                        vec2(across - size, foot),
                        vec2(across - size * 0.45, foot - size * 1.1),
                        vec2(across + size * 0.1, foot - size * 1.5),
                        vec2(across + size * 0.9, foot),
                    ],
                    face,
                );
                ink.convex(
                    &[
                        vec2(across - size, foot),
                        vec2(across - size * 0.45, foot - size * 1.1),
                        vec2(across - size * 0.2, foot),
                    ],
                    palette.land_lit,
                );
            }
            Stage::Harbour if luck < 0.4 => {
                ink.rect(across - 1.5, foot - 40.0, 3.0, 40.0, INK);
                ink.rect(across - 1.5, foot - 42.0, 15.0, 3.0, INK);
                let lamp = if luck < 0.12 { TEAL } else { AMBER };
                ink.circle(vec2(across + 12.0, foot - 37.0), 13.0, fade(lamp, 0.22));
                ink.circle(
                    vec2(across + 12.0, foot - 37.0),
                    3.4,
                    mix(lamp, WHITE_HOT, 0.4),
                );
            }
            Stage::Harbour if luck > 0.72 => {
                let colours = [hex(0xc2476a), hex(0x3f7fa8), hex(0x7d4bab)];
                let count = 1 + (luck * 97.0) as usize % 3;
                for (i, colour) in colours.iter().cycle().skip(count).take(count).enumerate() {
                    let y = foot - 17.0 * (i + 1) as f32;
                    ink.rect(across - 23.0, y, 46.0, 16.0, *colour);
                    ink.rect(across - 23.0, y + 11.0, 46.0, 5.0, fade(INK, 0.35));
                }
            }
            _ => {}
        }
    }
}

/// An umbrella pine: a leaning trunk and a flat crown.
fn tree(ink: &mut Ink, foot: Vec2, size: f32, palette: &Palette) {
    let leaf = mix(palette.ridge_near, INK, 0.35);
    let top = foot + vec2(6.0, -30.0) * size;
    ink.line(foot, top, 3.0 * size, mix(palette.land_deep, INK, 0.4));
    ink.disc_above(top, vec2(19.0, 13.0) * size, top.y, leaf);
    ink.disc_above(
        top + vec2(4.0, -3.0) * size,
        vec2(12.0, 7.5) * size,
        top.y - 3.0 * size,
        mix(leaf, palette.land_lit, 0.35),
    );
}
