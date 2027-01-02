//! The prize: a finished skeleton on a stage of its own, with its name and one fact.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::cabinet::{Exhibit, FLOOR};
use super::effects::outlined;
use super::guard::{Doing, Guard};
use super::kit::{BRASS, CREAM, DARK, GOLD, WARM};
use super::scenery::SPARE;
use crate::museum_night::{DINOSAURS, HEIGHT, PARTS, Phase, WIDTH, World};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

/// Seconds for the curtains to shut, and as long again to open.
pub const CURTAIN: f32 = 0.2;
/// When the first part flies in, how long after each comes the next, and how long one takes.
const FIRST: f32 = 0.32;
const NEXT: f32 = 0.115;
const FLIGHT: f32 = 0.26;
const VELVET: Color = hex(0xa81c44);

/// When a part clicks into its place.
pub fn clicks_at(k: usize) -> f32 {
    FIRST + NEXT * k as f32 + FLIGHT
}

/// When the skeleton is whole, and is given its name.
pub fn whole_at() -> f32 {
    clicks_at(PARTS.len() - 1) + 0.05
}

/// The parts come in from the feet up, and the skull is last.
const ORDER: [usize; 7] = [5, 4, 2, 6, 3, 1, 0];

/// The stage, which is the same for all of them.
pub fn stage(render_scale: f32) -> Print {
    Print::new(render_scale, |ink| {
        let (left, right) = (-SPARE, WIDTH + SPARE);
        ink.rect(
            left,
            -SPARE,
            right - left,
            HEIGHT + SPARE * 2.0,
            hex(0x1c1860),
        );
        for (reach, paint) in [(560.0, 0x242478), (420.0, 0x303494), (290.0, 0x3c48b0)] {
            ink.ellipse(
                vec2(640.0, 360.0),
                vec2(reach * 1.25, reach * 0.8),
                hex(paint),
            );
        }
        // Three lamps from the roof.
        for (x, to) in [(250.0, 420.0), (640.0, 640.0), (1_030.0, 860.0)] {
            for (half, strength) in [(210.0, 0.07), (130.0, 0.08)] {
                ink.convex(
                    &[
                        vec2(x - 16.0, -SPARE),
                        vec2(x + 16.0, -SPARE),
                        vec2(to + half, FLOOR + 10.0),
                        vec2(to - half, FLOOR + 10.0),
                    ],
                    fade(WARM, strength),
                );
            }
        }
        // The plinth.
        ink.rect(left, FLOOR + 6.0, right - left, HEIGHT, hex(0x14104c));
        ink.ellipse(vec2(640.0, FLOOR + 6.0), vec2(590.0, 13.0), fade(DARK, 0.4));
        ink.rect(40.0, FLOOR - 2.0, 1_200.0, 22.0, hex(0x6c3c98));
        ink.rect(40.0, FLOOR - 2.0, 1_200.0, 5.0, CREAM);
        ink.rect(40.0, FLOOR + 15.0, 1_200.0, 5.0, hex(0x3c2068));
        ink.rect(56.0, FLOOR + 20.0, 1_168.0, 10.0, BRASS);
        ink.rect(56.0, FLOOR + 20.0, 1_168.0, 3.0, mix(BRASS, CREAM, 0.6));
        // A brass plate for the words.
        let (y, high) = (FLOOR + 38.0, 108.0);
        ink.rect(110.0, y, 1_060.0, high, mix(BRASS, DARK, 0.5));
        ink.rect(110.0, y, 1_060.0, high - 4.0, hex(0xffd070));
        ink.rect(116.0, y + 6.0, 1_048.0, high - 16.0, mix(BRASS, DARK, 0.35));
        ink.rect(118.0, y + 8.0, 1_044.0, high - 20.0, hex(0xffe4a8));
        for (x, y) in [
            (128.0, y + 18.0),
            (1_152.0, y + 18.0),
            (128.0, y + 78.0),
            (1_152.0, y + 78.0),
        ] {
            ink.circle(vec2(x, y), 4.0, mix(BRASS, DARK, 0.3));
            ink.circle(vec2(x - 0.8, y - 0.8), 2.4, CREAM);
        }
        // A pelmet, and curtains tied back.
        for (x, way) in [(left, 1.0), (right, -1.0)] {
            folds(ink, x, 112.0 * way, FLOOR + 20.0);
        }
        for k in 0..12 {
            let x = -10.0 + 108.0 * k as f32;
            ink.disc_above(
                vec2(x + 54.0, 0.0),
                vec2(60.0, 34.0),
                HEIGHT,
                mix(VELVET, DARK, 0.25),
            );
            ink.ellipse(vec2(x + 46.0, 0.0), vec2(42.0, 26.0), VELVET);
        }
        ink.rect(left, -SPARE, right - left, SPARE + 7.0, GOLD);
    })
}

/// Velvet from an edge of the picture, this wide.
fn folds(ink: &mut Ink, x: f32, wide: f32, low: f32) {
    let count = 5;
    for k in 0..count {
        let at = |k: usize| x + wide * k as f32 / count as f32;
        let (a, b) = (at(k), at(k + 1));
        let foot = low - 5.0 * (k % 2) as f32;
        ink.convex(
            &[
                vec2(a, -SPARE),
                vec2(b, -SPARE),
                vec2(b, foot),
                vec2(a, foot),
            ],
            VELVET,
        );
        let share = |t: f32| a + (b - a) * t;
        ink.convex(
            &[
                vec2(share(0.55), -SPARE),
                vec2(b, -SPARE),
                vec2(b, foot),
                vec2(share(0.62), foot),
            ],
            mix(VELVET, DARK, 0.42),
        );
        ink.convex(
            &[
                vec2(share(0.12), -SPARE),
                vec2(share(0.26), -SPARE),
                vec2(share(0.24), foot),
                vec2(share(0.14), foot),
            ],
            mix(VELVET, CREAM, 0.26),
        );
    }
    ink.convex(
        &[
            vec2(x, low - 8.0),
            vec2(x + wide, low - 8.0),
            vec2(x + wide, low),
            vec2(x, low),
        ],
        GOLD,
    );
}

/// The curtains between a hall and a skeleton. `shut` is from 0 to 1.
pub fn curtains(ink: &mut Ink, shut: f32) {
    if shut <= 0.0 {
        return;
    }
    let wide = (WIDTH / 2.0 + SPARE) * shut;
    folds(ink, -SPARE, wide, HEIGHT + SPARE);
    folds(ink, WIDTH + SPARE, -wide, HEIGHT + SPARE);
}

/// Where a part is, `age` seconds after the page opened.
fn flight(k: usize, age: f32) -> Option<(Vec2, f32)> {
    let t = (age - FIRST - NEXT * k as f32) / FLIGHT;
    if t <= 0.0 {
        return None;
    }
    if t >= 1.0 {
        // It settles with a little jolt.
        let after = (t - 1.0) * FLIGHT;
        let jolt = 5.0 * (1.0 - after / 0.12).max(0.0);
        return Some((vec2(0.0, jolt), 0.0));
    }
    let left = (1.0 - t).powi(2);
    let from = [
        vec2(-760.0, 200.0),
        vec2(760.0, 240.0),
        vec2(0.0, -620.0),
        vec2(-900.0, -160.0),
        vec2(300.0, -640.0),
        vec2(700.0, -420.0),
        vec2(820.0, -300.0),
    ][k];
    Some((
        from * left,
        1.5 * left * if k.is_multiple_of(2) { 1.0 } else { -1.0 },
    ))
}

pub fn draw(ink: &mut Ink, letters: &Lettering, stage: &Print, exhibit: &Exhibit, world: &World) {
    // The last one stays built while the game is won.
    let won = world.phase == Phase::Won;
    let age = world.phase_time + if won { 60.0 } else { 0.0 };
    ink.print(stage);

    let whole = age > whole_at();
    let mut guard = Guard::new(if whole { Doing::Salute } else { Doing::Stand }, age);
    guard.torch = !whole;
    let size = exhibit.high / 100.0;
    guard.draw(ink, exhibit.guard, Vec2::splat(size), 2.0);

    exhibit.draw_great(ink, |which| {
        let k = ORDER.iter().position(|&part| part == which)?;
        flight(k, age)
    });

    let dinosaur = &DINOSAURS[world.hall - 1];
    // A guard who reaches up to the words has them moved along.
    let (x, tall) = if exhibit.high > FLOOR - 130.0 {
        (
            (exhibit.guard.x + exhibit.high * 0.43 + WIDTH - 100.0) / 2.0,
            58.0,
        )
    } else {
        (640.0, 66.0)
    };
    if !whole {
        let says = "IT IS A...";
        outlined(
            ink,
            letters,
            says,
            vec2(x, 82.0),
            34.0,
            fade(CREAM, ((age - 0.4) / 0.2).clamp(0.0, 1.0)),
        );
        return;
    }
    let grow = ((age - whole_at()) / 0.14).min(1.0);
    let settle = 1.0 + 0.3 * (1.0 - ((age - whole_at()) / 0.3).min(1.0));
    let name = dinosaur.name.to_uppercase();
    let at = vec2(x, 84.0);
    outlined(ink, letters, &name, at, tall * grow * settle, GOLD);

    let shows = ((age - whole_at() - 0.15) / 0.2).clamp(0.0, 1.0);
    let ink_colour = fade(hex(0x2c1048), shows);
    let mut size = 24.0;
    let mut style = Style::new(size, ink_colour)
        .weight(0.17)
        .spread(0.05)
        .centred();
    let mut lines = letters.lines(dinosaur.fact, &style, 960.0);
    while lines.len() > 2 && size > 15.0 {
        size -= 1.0;
        style.size = size;
        lines = letters.lines(dinosaur.fact, &style, 960.0);
    }
    let pitch = size * 1.6;
    let top = FLOOR + 38.0 + 52.0 - (pitch * (lines.len() - 1) as f32 + size) / 2.0;
    for (k, line) in lines.iter().enumerate() {
        letters.write(ink, line, vec2(640.0, top + pitch * k as f32), &style);
    }
    // Which way is on, once a key would go there.
    if !won && age > 2.6 && (age * 1.6).fract() < 0.72 {
        let style = Style::new(14.0, GOLD).weight(0.2).spread(0.06).centred();
        for (k, word) in ["SPACE:", "GO ON"].into_iter().enumerate() {
            letters.write(ink, word, vec2(1_225.0, 630.0 + 25.0 * k as f32), &style);
        }
    }
}
