//! The title, the endings and the icon.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::captain::{self, Holds, SCARF, captain, wedge};
use super::cat::{self, saucer};
use super::gauges::PAPER;
use super::horizon;
use super::lands::{LANDS, brush, limelight};
use super::rocket::{parked, rocket, spark};
use crate::moon_cheese::{PATCHES, World};
use crate::shared::ink::{Ink, Print, fade, hex};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::Lamp;
use crate::shared::poster::{GOLD, NIGHT, SOOT, WHITE, panel, pressed, raised};
use crate::shared::random::hash;
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::palette::Nest;

/// What is printed once for the title and the endings.
pub struct Stages {
    title: Print,
    won: Print,
    lost: Print,
}

impl Stages {
    pub fn new() -> Self {
        Self {
            title: horizon::title(),
            won: horizon::won(),
            lost: horizon::lost(),
        }
    }
}

const CORAL: Color = hex(0xff7078);
const SKY: Color = hex(0x9cd4ff);

/// Light on people from the upper left, as on any good poster.
fn footlights() -> Lamp {
    Lamp {
        way: vec2(-0.6, -0.8),
        ..limelight()
    }
}

fn pose(mood: Mood, look: Vec2, time: f32, hands: [Vec2; 2]) -> Pose {
    Pose {
        mood,
        look,
        time,
        hands,
    }
}

pub fn title(ink: &mut Ink, letters: &Lettering, stages: &Stages, time: f32) {
    ink.print(&stages.title);
    let lamp = footlights();
    for k in 0..7 {
        let glint = (time * 0.7 + hash(131, k)).fract();
        let at = vec2(560.0 + 700.0 * hash(132, k), 40.0 + 300.0 * hash(133, k));
        spark(ink, at, 11.0 * (glint * PI).sin(), 0.0, fade(WHITE, 0.85));
    }

    // The Baron passes, and thinks he has not been seen.
    let across = (time * 0.45).sin();
    let at = vec2(604.0 + 22.0 * across, 436.0 + 14.0 * (time * 1.3).sin());
    let plots = pose(Mood::Calm, vec2(0.9, 0.4), time, cat::plotting(time));
    let mut pen = brush(ink, lamp, at, 2.7);
    pen.place.angle = 0.06 * (time * 1.3).cos();
    saucer(&mut pen, &plots, 0.5 + 0.5 * (time * 4.0).sin());

    let mut pen = brush(ink, lamp, vec2(1_100.0, 330.0), 4.6);
    pen.place.angle = -0.2;
    parked(&mut pen);

    let salutes = (time * 0.35).fract() > 0.72;
    let mood = if salutes { Mood::Glad } else { Mood::Calm };
    let look = if salutes {
        vec2(0.2, 0.0)
    } else {
        vec2(0.7, 0.6)
    };
    let hands = [vec2(44.0, 92.0), captain::REST[1]];
    captain(
        &mut brush(ink, lamp, vec2(850.0, 408.0), 2.05),
        &pose(mood, look, time, hands),
        vec2(22.0, 1.0),
        Holds::Flag,
    );

    for (text, y, colour) in [("MOON", 44.0, WHITE), ("CHEESE", 164.0, GOLD)] {
        let style = Style::new(100.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
    let small = Style::new(17.0, PAPER).weight(0.2).spread(0.05);
    raised(
        ink,
        letters,
        "EIGHT WORLDS. ONE MOUSE. NO CRACKERS TO SPARE.",
        vec2(56.0, 292.0),
        &Style {
            size: 13.5,
            ..small
        },
        SOOT,
    );
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 500.0);

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        let at = vec2(SHEET.x + SHEET_SIZE.x / 2.0, y);
        raised(ink, letters, text, at, &style, pressed());
    }
}

/// He has the last wedge of the moon, and the Baron has a cold supper ahead of him.
pub fn won(ink: &mut Ink, letters: &Lettering, stages: &Stages, world: &World, age: f32) {
    ink.print(&stages.won);
    let lamp = footlights();
    let hop = 20.0 * (age * 5.5).sin().abs();
    let at = vec2(790.0, 560.0 - hop);
    ink.ellipse(vec2(790.0, 566.0), vec2(96.0, 11.0), fade(SOOT, 0.4));
    let wave = 5.0 * (age * 5.5).sin();
    let glad = pose(
        Mood::Glad,
        vec2(0.2, 0.3),
        age,
        [vec2(30.0, 158.0 + wave), vec2(-24.0, 158.0 + wave)],
    );
    let mut pen = brush(ink, lamp, at, 2.0);
    captain(&mut pen, &glad, vec2(16.0, 0.0), Holds::Nothing);
    pen.within(
        vec2(2.0, 162.0 + wave),
        0.03 * wave,
        Vec2::splat(1.15),
        |pen| {
            // A dark edge, since there is gold behind it.
            let edge = [
                (-54.0, 21.0),
                (26.0, 50.0),
                (52.0, 23.0),
                (50.0, -8.0),
                (-53.0, -5.0),
                (-54.0, 21.0),
                (26.0, 50.0),
            ];
            pen.line(&edge, 6.0, SOOT);
            wedge(pen);
        },
    );

    let float = vec2(1_110.0, 420.0 + 10.0 * (age * 1.6).sin());
    let sulks = pose(
        if age % 5.0 < 3.4 {
            Mood::Shock
        } else {
            Mood::Wince
        },
        vec2(-0.9, 0.7),
        age,
        [vec2(42.0, 8.0), vec2(-44.0, 10.0)],
    );
    saucer(&mut brush(ink, lamp, float, 2.7), &sulks, 0.0);

    for k in 0..40_i64 {
        let chance = |i: i64| hash(171, k * 5 + i);
        let fall = (chance(0) + age * (0.1 + 0.09 * chance(1))).fract();
        let sway = 18.0 * (age * 2.0 + 6.0 * chance(4)).sin();
        let at = vec2(556.0 + 720.0 * chance(2) + sway, -20.0 + 650.0 * fall);
        let colour = [GOLD, SCARF, hex(0x58e8d0), WHITE][k as usize % 4];
        spark(ink, at, 6.0 + 7.0 * chance(3), age * 2.0 + k as f32, colour);
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let rockets = match world.rockets {
        1 => "1 ROCKET LEFT".to_string(),
        left => format!("{left} ROCKETS LEFT"),
    };
    sheet(
        ink,
        letters,
        &[
            ("THE MOON", 96.0, 46.0, GOLD),
            ("IS SPOTLESS", 164.0, 46.0, GOLD),
            ("THE BARON IS SPEECHLESS", 246.0, 19.0, PAPER),
            ("SCORE", 310.0, 18.0, SKY),
            (&shown.to_string(), 340.0, 56.0, WHITE),
            (&rockets, 446.0, 22.0, PAPER),
        ],
    );
}

/// Out of rockets, but not out of tea.
pub fn lost(ink: &mut Ink, letters: &Lettering, stages: &Stages, world: &World, age: f32) {
    ink.print(&stages.lost);
    let lamp = LANDS[0].lamp();
    let down = 1.0 - (1.0 - (age / 1.6).min(1.0)).powi(2);
    let at = vec2(770.0, 110.0 + 346.0 * down);
    ink.ellipse(vec2(776.0, 566.0), vec2(80.0 * down, 9.0), fade(SOOT, 0.4));
    captain::parachute(&mut brush(ink, lamp, at, 1.5), age, 1.0);

    let gloats = pose(Mood::Laugh, vec2(-0.8, -0.2), age, cat::plotting(age * 1.6));
    let float = vec2(1_100.0, 400.0 + 12.0 * (age * 1.8).sin());
    let mut pen = brush(ink, lamp, float, 2.7);
    pen.place.angle = 0.06 * (age * 8.0).sin();
    saucer(&mut pen, &gloats, 0.5 + 0.5 * (age * 7.0).sin());

    let patches = format!("PATCHES CLEARED {} OF {PATCHES}", world.patch - 1);
    sheet(
        ink,
        letters,
        &[
            ("OUT OF", 96.0, 48.0, CORAL),
            ("ROCKETS", 164.0, 48.0, CORAL),
            (&patches, 250.0, 20.0, PAPER),
            ("THERE IS ALWAYS TIME FOR TEA", 290.0, 17.0, PAPER),
            ("SCORE", 352.0, 18.0, SKY),
            (&world.score.to_string(), 382.0, 56.0, WHITE),
        ],
    );
}

/// The rocket and its captain against the biggest cheese there is.
pub fn icon(ink: &mut Ink) {
    let land = &LANDS[0];
    let lamp = footlights();
    ink.rect(280.0, 0.0, 720.0, 720.0, land.sky[4]);
    let sun = vec2(640.0, 380.0);
    for (reach, paint) in [
        (470.0, land.sky[3]),
        (390.0, land.sky[2]),
        (320.0, hex(0x4458e0)),
    ] {
        ink.circle(sun, reach, paint);
    }
    let tones = lamp.tones(land.flesh);
    let moon = crate::shared::model::oval(sun, Vec2::splat(258.0));
    ink.convex(&moon, tones.base);
    ink.crescent(&moon, -lamp.way, 0.42, f32::MAX, tones.shade);
    ink.crescent(&moon, lamp.way, 0.24, f32::MAX, tones.light);
    ink.crescent(&moon, lamp.way, 0.3, 9.0, tones.rim);
    for (x, y, r) in [
        (480.0, 330.0, 46.0),
        (800.0, 300.0, 36.0),
        (520.0, 500.0, 34.0),
        (810.0, 480.0, 50.0),
        (600.0, 190.0, 26.0),
    ] {
        let hole = crate::shared::model::oval(vec2(x, y), Vec2::splat(r));
        ink.convex(&hole, hex(0x8c4414));
        ink.crescent(&hole, -lamp.way, 0.45, f32::MAX, land.mark);
        ink.crescent(&hole, -lamp.way, 0.3, 5.0, tones.rim);
    }
    let mut pen = brush(ink, lamp, vec2(650.0, 372.0), 9.4);
    pen.place.angle = -0.42;
    let keen = pose(Mood::Glad, vec2(0.5, 0.4), 1.13, captain::REST);
    rocket(&mut pen, &keen, 1.0);
}
