//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::folk::{Cast, Pose};
use super::mosaic::{PITCH, carved, stone};
use super::palette::{GOLD, LEAF, MARBLE, PLAIN, RED, SOOT, TEAL, TERRACOTTA, WHITE, light};
use super::river::{self, GROUND};
use super::tablet::wall;
use crate::legion_bridge::{BRIDGES, RIVERS, STONES, World};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::pictures::Pictures;
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

/// A sheet of marble with a border of mosaic, and its shadow.
fn slab(ink: &mut Ink, pictures: &Pictures, name: &str, corner: Vec2) {
    pictures.put(
        ink,
        name,
        corner + vec2(6.0, 8.0),
        Vec2::ONE,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    pictures.put(ink, name, corner, Vec2::ONE, PLAIN);
}

pub fn title(ink: &mut Ink, letters: &Lettering, pictures: &Pictures, time: f32) {
    let cast = Cast {
        pictures,
        light: light(1),
    };
    river::country(ink, pictures, 1, time);
    // The bridge is built stone by stone, crossed, and begun again.
    const EACH: f32 = 0.8;
    let clock = time % 17.0;
    let stones = ((clock / EACH) as usize).min(STONES);
    let since = clock - stones as f32 * EACH;
    let drop = if stones > 0 && stones < STONES || clock < EACH * 10.3 {
        330.0 * (1.0 - since / 0.24).max(0.0)
    } else {
        0.0
    };
    let deck = ((clock - 8.6) / 0.8).clamp(0.0, 1.0);
    river::bridge(ink, &cast, stones, drop, deck, time);

    let march = ((clock - 9.6) * 130.0).max(0.0);
    for k in 0..4 {
        let x = 1_010.0 + 84.0 * k as f32 - march;
        let pose = Pose {
            way: -1.0,
            walks: march > 0.0,
            ..Pose::standing(if march > 0.0 {
                0.63 * k as f32
            } else {
                time + 0.13 * k as f32
            })
        };
        if x > 440.0 {
            cast.roman(ink, vec2(x, GROUND), pose);
        }
    }
    wall(ink, pictures);

    let corner = vec2(40.0, 24.0);
    slab(ink, pictures, "plaque", corner);
    let middle = corner.x + PITCH * 18.0;
    for (text, y, colour) in [("LEGION", 64.0, TERRACOTTA), ("BRIDGE", 172.0, TEAL)] {
        let style = Style::new(84.0, colour).weight(0.2).spread(0.02).centred();
        carved(
            ink,
            letters,
            text,
            vec2(middle, y),
            &style,
            mix(MARBLE, SOOT, 0.3),
        );
    }
}

fn lines(ink: &mut Ink, letters: &Lettering, middle: f32, lines: &[(&str, f32, f32, Color)]) {
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        carved(
            ink,
            letters,
            text,
            vec2(middle, y),
            &style,
            mix(MARBLE, SOOT, 0.25),
        );
    }
}

/// Rome and its barbarians share one long lunch, on the last bridge.
pub fn won(ink: &mut Ink, letters: &Lettering, pictures: &Pictures, world: &World, age: f32) {
    let cast = Cast {
        pictures,
        light: light(1),
    };
    river::country(ink, pictures, 1, age);
    river::bridge(ink, &cast, STONES, 0.0, 1.0, age);
    let glad = |k: usize| Pose {
        way: if k < 4 { 1.0 } else { -1.0 },
        cheers: true,
        ..Pose::standing(age + 0.37 * k as f32)
    };
    cast.standard(ink, vec2(886.0, GROUND - 3.0), false, age);
    for k in 0..8 {
        let at = vec2(592.0 + 90.0 * k as f32, GROUND);
        if k % 2 == 0 {
            cast.roman(ink, at, glad(k));
        } else {
            cast.barbarian(ink, at, k / 2, glad(k));
        }
    }
    for k in 0..5 {
        cast.lunch(ink, vec2(640.0 + 145.0 * k as f32, GROUND + 7.0), 0.9);
    }
    wall(ink, pictures);
    for k in 0..44 {
        let chance = |i: i64| hash(12, k * 4 + i);
        let fall = (chance(0) + age * (0.08 + 0.06 * chance(1))) % 1.0;
        let x = WIDTH * chance(2) + 18.0 * (age + k as f32).sin();
        let colour = [RED, GOLD, TEAL, WHITE, LEAF][k as usize % 5];
        stone(ink, vec2(x, -20.0 + 650.0 * fall), 12.0, colour);
    }

    slab(ink, pictures, "roll", vec2(36.0, 40.0));
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let middle = 36.0 + PITCH * 19.5;
    lines(
        ink,
        letters,
        middle,
        &[
            ("ALL RIVERS", 96.0, 48.0, TERRACOTTA),
            ("CROSSED", 164.0, 48.0, TERRACOTTA),
            ("LUNCH FOR EVERYONE", 246.0, 22.0, SOOT),
            ("SCORE", 310.0, 18.0, TEAL),
            (&shown.to_string(), 340.0, 56.0, SOOT),
            (
                &format!("LONGEST RUN {}", world.best_run),
                436.0,
                22.0,
                SOOT,
            ),
            (&format!("LUNCHES LEFT {}", world.spares), 476.0, 22.0, SOOT),
        ],
    );
}

/// The barbarians have a picnic, and the arch waits for another day.
pub fn lost(ink: &mut Ink, letters: &Lettering, pictures: &Pictures, world: &World, age: f32) {
    let cast = Cast {
        pictures,
        light: light(world.bridge),
    };
    river::country(ink, pictures, world.bridge, age);
    river::bridge(ink, &cast, world.stones, 0.0, 0.0, age);
    for k in 0..4 {
        let at = vec2(985.0 + 100.0 * k as f32, GROUND);
        let pose = Pose {
            way: if k % 2 == 0 { 1.0 } else { -1.0 },
            cheers: true,
            ..Pose::standing(age + 0.3 * k as f32)
        };
        cast.barbarian(ink, at, k, pose);
        cast.lunch(ink, at + vec2(50.0, 6.0), 0.7);
    }
    wall(ink, pictures);
    slab(ink, pictures, "roll", vec2(36.0, 40.0));
    let middle = 36.0 + PITCH * 19.5;
    let river = format!("THE {} IS NEXT", RIVERS[world.bridge - 1]);
    lines(
        ink,
        letters,
        middle,
        &[
            ("GOOD", 96.0, 50.0, TERRACOTTA),
            ("MARCHING", 164.0, 50.0, TERRACOTTA),
            (
                &format!("BRIDGES {} OF {BRIDGES}", world.bridge - 1),
                254.0,
                22.0,
                SOOT,
            ),
            (&river, 292.0, 22.0, SOOT),
            ("SCORE", 352.0, 18.0, TEAL),
            (&world.score.to_string(), 382.0, 56.0, SOOT),
            (
                &format!("LONGEST RUN {}", world.best_run),
                474.0,
                22.0,
                SOOT,
            ),
        ],
    );
}

/// A soldier before Rome. The real icon is made close up by `tools/legion_bridge_art`, as the
/// game's own pictures are too small for it.
pub fn icon(ink: &mut Ink, pictures: &Pictures) {
    river::country(ink, pictures, 1, 0.0);
    let cast = Cast {
        pictures,
        light: PLAIN,
    };
    river::bridge(ink, &cast, STONES, 0.0, 1.0, 0.0);
    cast.roman(ink, vec2(640.0, GROUND), Pose::standing(0.0));
    wall(ink, pictures);
}
