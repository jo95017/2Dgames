//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::folk::{Cast, Gait, Pose};
use super::land::{Atlas, GROUND};
use super::palette::{CORAL, GOLD, LEAF, NIGHT, PAPER, RED, SKY, SOOT, TEAL, WHITE, palette};
use super::romans::{self, Kind};
use super::tablet::wall;
use super::{barbarians, bridge};
use crate::legion_bridge::{BRIDGES, RIVERS, STONES, World};
use crate::shared::ink::Ink;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::{Light, Pen};
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

/// The panel of results at the ends, and its middle.
const ROLL: Vec2 = vec2(36.0, 40.0);
const ROLL_SIZE: Vec2 = vec2(507.0, 500.0);
const ROLL_MIDDLE: f32 = ROLL.x + ROLL_SIZE.x / 2.0;

pub fn title(ink: &mut Ink, letters: &Lettering, atlas: &Atlas, time: f32) {
    let colours = palette(1);
    let cast = Cast::of(colours);
    atlas.draw(ink, 1, time);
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
    bridge::draw(ink, colours, stones, drop, deck, time);

    let march = ((clock - 9.6) * 190.0).max(0.0);
    for k in (0..3).rev() {
        let x = -90.0 - 78.0 * k as f32 + march;
        let pose = Pose {
            walks: march > 0.0,
            ..Pose::standing(if march > 0.0 {
                -(78.0 * k as f32) / 112.0
            } else {
                time + 0.13 * k as f32
            })
        };
        let kind = if k == 2 { Kind::Eagle } else { Kind::Legionary };
        cast.roman(ink, vec2(x, GROUND), pose, kind);
    }
    wall(ink, 1);

    // Close to, a hero with the sun on his shield, and somebody who wants his lunch.
    let near = |ink: &mut Ink, x: f32, size: f32, draw: &dyn Fn(&mut Pen)| {
        draw(&mut cast.pen(ink, vec2(x, 640.0), -1.0, size));
    };
    let pose = Pose {
        way: -1.0,
        ..Pose::standing(time)
    };
    near(ink, 1_200.0, 2.2, &|pen| {
        barbarians::draw(pen, &pose, &Gait::still(), 0);
    });
    near(ink, 1_010.0, 2.45, &|pen| {
        romans::draw(pen, &pose, &Gait::still(), Kind::Legionary);
    });
    cast.lunch(ink, vec2(1_190.0, 628.0), 2.1);

    for (text, y, colour) in [("LEGION", 44.0, GOLD), ("BRIDGE", 166.0, WHITE)] {
        let style = Style::new(104.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

fn lines(ink: &mut Ink, letters: &Lettering, middle: f32, lines: &[(&str, f32, f32, Color)]) {
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(middle, y), &style, pressed());
    }
}

/// Rome and its barbarians share one long lunch, on the last bridge.
pub fn won(ink: &mut Ink, letters: &Lettering, atlas: &Atlas, world: &World, age: f32) {
    let colours = palette(1);
    let cast = Cast::of(colours);
    atlas.draw(ink, 1, age);
    bridge::draw(ink, colours, STONES, 0.0, 1.0, age);
    let glad = |k: usize| Pose {
        way: if k < 3 { 1.0 } else { -1.0 },
        cheers: true,
        ..Pose::standing(age + 0.37 * k as f32)
    };
    for k in 0..6 {
        let at = vec2(612.0 + 122.0 * k as f32, GROUND);
        if k % 2 == 0 {
            let kind = if k == 2 { Kind::Eagle } else { Kind::Legionary };
            cast.roman(ink, at, glad(k), kind);
        } else {
            cast.barbarian(ink, at, k / 2, glad(k));
        }
    }
    for k in 0..3 {
        cast.lunch(ink, vec2(672.0 + 244.0 * k as f32, GROUND + 7.0), 0.9);
    }
    wall(ink, 1);
    for k in 0..22 {
        let chance = |i: i64| hash(12, k * 4 + i);
        let fall = (chance(0) + age * (0.08 + 0.06 * chance(1))) % 1.0;
        let x = WIDTH * chance(2) + 18.0 * (age + k as f32).sin();
        let colour = [RED, GOLD, TEAL, WHITE, LEAF][k as usize % 5];
        chip(ink, vec2(x, -20.0 + 650.0 * fall), 12.0, colour);
    }

    panel(ink, ROLL, ROLL_SIZE, NIGHT);
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    lines(
        ink,
        letters,
        ROLL_MIDDLE,
        &[
            ("ALL RIVERS", 96.0, 48.0, CORAL),
            ("CROSSED", 164.0, 48.0, CORAL),
            ("LUNCH FOR EVERYONE", 246.0, 22.0, PAPER),
            ("SCORE", 310.0, 18.0, SKY),
            (&shown.to_string(), 340.0, 56.0, PAPER),
            (
                &format!("LONGEST RUN {}", world.best_run),
                436.0,
                22.0,
                PAPER,
            ),
            (
                &format!("LUNCHES LEFT {}", world.spares),
                476.0,
                22.0,
                PAPER,
            ),
        ],
    );
}

/// The barbarians have a picnic, and the arch waits for another day.
pub fn lost(ink: &mut Ink, letters: &Lettering, atlas: &Atlas, world: &World, age: f32) {
    let colours = palette(world.bridge);
    let cast = Cast::of(colours);
    atlas.draw(ink, world.bridge, age);
    bridge::draw(ink, colours, world.stones, 0.0, 0.0, age);
    for k in 0..3 {
        let at = vec2(990.0 + 116.0 * k as f32, GROUND);
        let pose = Pose {
            way: if k % 2 == 0 { 1.0 } else { -1.0 },
            cheers: true,
            ..Pose::standing(age + 0.3 * k as f32)
        };
        cast.barbarian(ink, at, k, pose);
        cast.lunch(ink, at + vec2(58.0, 12.0), 0.85);
    }
    wall(ink, world.bridge);
    panel(ink, ROLL, ROLL_SIZE, NIGHT);
    let river = format!("THE {} IS NEXT", RIVERS[world.bridge - 1]);
    lines(
        ink,
        letters,
        ROLL_MIDDLE,
        &[
            ("GOOD", 96.0, 50.0, CORAL),
            ("MARCHING", 164.0, 50.0, CORAL),
            (
                &format!("BRIDGES {} OF {BRIDGES}", world.bridge - 1),
                254.0,
                22.0,
                PAPER,
            ),
            (&river, 292.0, 22.0, PAPER),
            ("SCORE", 352.0, 18.0, SKY),
            (&world.score.to_string(), 382.0, 56.0, PAPER),
            (
                &format!("LONGEST RUN {}", world.best_run),
                474.0,
                22.0,
                PAPER,
            ),
        ],
    );
}

/// A soldier's head and shield against the sun, large enough to know at a glance.
pub fn icon(ink: &mut Ink) {
    let colours = palette(1);
    ink.target(
        vec2(690.0, 330.0),
        &[
            (230.0, colours.sky[0]),
            (330.0, colours.sky[2]),
            (430.0, colours.sky[3]),
            (900.0, colours.sky[5]),
        ],
    );
    let light = Light {
        at: vec2(1_200.0, 200.0),
        ..colours.light
    };
    let mut pen = Cast {
        light,
        ..Cast::of(colours)
    }
    .pen(ink, vec2(618.0, 880.0), 1.0, 4.15);
    romans::draw(
        &mut pen,
        &Pose::standing(0.4),
        &Gait::still(),
        Kind::Legionary,
    );
}
