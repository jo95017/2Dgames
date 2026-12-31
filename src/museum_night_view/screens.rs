//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::cabinet::Exhibit;
use super::carved::{carved, wide};
use super::gauges::torch;
use super::guard::{Doing, Guard, beam, cap};
use super::kit::{BRASS, Brush, CREAM, DARK, GOLD, SCARLET, WARM};
use super::scenery::{Night, SPARE, column, framed, moonbeam, sconce, wall, window};
use super::sleepers::{Sleeper, goose};
use crate::museum_night::{DINOSAURS, HALLS, Phase, WIDTH, World};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{NIGHT, panel, pressed, raised};
use crate::shared::random::hash;

/// Where everybody on the title and the endings stands.
const FLOOR: f32 = 606.0;

pub struct Stages {
    title: Print,
    won: Print,
    lost: Print,
}

impl Stages {
    pub fn new(render_scale: f32) -> Self {
        let night = [hex(0x141858), hex(0x1c2c80), hex(0x2c4cb4), hex(0x4470d8)];
        let dawn = [hex(0x4c2878), hex(0x8c3c80), hex(0xd8646c), hex(0xf8a060)];
        let blue = hex(0x5468bc);
        Self {
            title: Print::new(render_scale, |ink| {
                let sky = Night {
                    moon: vec2(800.0, 236.0),
                    radius: 178.0,
                    rings: night,
                    face: hex(0xffeeb8),
                    day: false,
                };
                hall(
                    ink,
                    hex(0x20287c),
                    blue,
                    &sky,
                    &[(-20.0, 118.0), (800.0, 222.0), (1_212.0, 126.0)],
                    &[1_068.0],
                );
                for (x, half, slant) in [(800.0, 190.0, -260.0), (1_212.0, 100.0, -210.0)] {
                    moonbeam(ink, x, half, 60.0, slant, 0.08);
                }
                boards(ink, hex(0x3c4ca8), hex(0x2c2c78));
            }),
            won: Print::new(render_scale, |ink| {
                let sky = Night {
                    moon: vec2(900.0, 560.0),
                    radius: 170.0,
                    rings: dawn,
                    face: hex(0xffe48c),
                    day: true,
                };
                hall(
                    ink,
                    hex(0x482468),
                    hex(0x9464a8),
                    &sky,
                    &[(250.0, 150.0), (900.0, 300.0)],
                    &[482.0, 1_236.0],
                );
                boards(ink, hex(0x9c4c80), hex(0x642c68));
            }),
            lost: Print::new(render_scale, |ink| {
                let sky = Night {
                    moon: vec2(1_010.0, 250.0),
                    radius: 104.0,
                    rings: [hex(0x3c58b8), hex(0x5c88d8), hex(0x90b8e8), hex(0xf0d8a8)],
                    face: hex(0xfff0a0),
                    day: true,
                };
                hall(
                    ink,
                    hex(0x34387c),
                    hex(0x7888c8),
                    &sky,
                    &[(250.0, 150.0), (900.0, 300.0)],
                    &[482.0, 1_236.0],
                );
                for (half, strength) in [(230.0, 0.1), (140.0, 0.12)] {
                    ink.convex(
                        &[
                            vec2(1_010.0 - half, 90.0),
                            vec2(1_010.0 + half, 90.0),
                            vec2(860.0 + half * 1.4, FLOOR + 14.0),
                            vec2(860.0 - half * 1.4, FLOOR + 14.0),
                        ],
                        fade(WARM, strength),
                    );
                }
                boards(ink, hex(0x6070b8), hex(0x444c98));
            }),
        }
    }
}

fn hall(
    ink: &mut Ink,
    paint: Color,
    stone: Color,
    sky: &Night,
    windows: &[(f32, f32)],
    columns: &[f32],
) {
    wall(ink, paint);
    for &(x, half) in windows {
        window(
            ink,
            x,
            half,
            if half > 200.0 { 26.0 } else { 74.0 },
            560.0,
            sky,
            stone,
        );
    }
    for &x in columns {
        column(ink, x, 25.0, 20.0, stone, mix(BRASS, stone, 0.15));
        sconce(ink, x, 300.0);
    }
}

/// The floor in front, in wide tiles.
fn boards(ink: &mut Ink, light: Color, dark: Color) {
    let (top, low) = (FLOOR - 22.0, 744.0);
    ink.rect(-SPARE, top - 3.0, WIDTH + SPARE * 2.0, low - top, DARK);
    ink.hard = true;
    for (row, (a, b)) in [
        (top, top + 13.0),
        (top + 13.0, top + 38.0),
        (top + 38.0, low),
    ]
    .into_iter()
    .enumerate()
    {
        for k in -9..9_i32 {
            let at = |k: i32, y: f32| vec2(760.0 + k as f32 * 100.0 * (1.0 + (y - top) * 0.012), y);
            let paint = if (k + row as i32).rem_euclid(2) == 0 {
                light
            } else {
                dark
            };
            ink.convex(&[at(k, a), at(k + 1, a), at(k + 1, b), at(k, b)], paint);
        }
    }
    ink.hard = false;
    ink.rect(-SPARE, top - 1.0, WIDTH + SPARE * 2.0, 4.0, CREAM);
}

fn shadow(ink: &mut Ink, x: f32, half: f32) {
    ink.ellipse(vec2(x, FLOOR), vec2(half, half * 0.12), fade(DARK, 0.4));
}

pub fn title(ink: &mut Ink, letters: &Lettering, stages: &Stages, exhibits: &[Exhibit], time: f32) {
    ink.print(&stages.title);

    // The last dinosaur leans over to see what is going on.
    let nod = 3.0 * (time * 0.9).sin();
    shadow(ink, 1_160.0, 210.0);
    let rex = &exhibits[HALLS - 1];
    rex.draw_at(ink, vec2(1_212.0, FLOOR + nod * 0.3), -1.27 / rex.scale);

    let sleeper = Sleeper {
        time,
        stride: None,
        which: 0,
    };
    shadow(ink, 1_208.0, 52.0);
    sleeper.draw(ink, vec2(1_208.0, FLOOR + 6.0), vec2(-1.62, 1.62), 0.0);

    // The guard is quite sure that there is something behind them. There is.
    let at = vec2(640.0, FLOOR + 6.0);
    shadow(ink, at.x, 78.0);
    let turns = (time * 0.32).fract();
    let mut guard = Guard::new(Doing::Stand, time);
    guard.look = if turns > 0.62 {
        vec2(0.9, 1.0)
    } else {
        vec2(-0.4, 0.1)
    };
    let size = 2.75;
    let (x, y) = guard.torch_at();
    let way = Vec2::from_angle(-0.34 + 0.05 * (time * 1.1).sin());
    beam(ink, at + vec2(x, -y) * size, way, 330.0);
    guard.draw(ink, at, Vec2::splat(size), 0.0);

    for k in 0..12 {
        // Dust in the moonlight.
        let t = (time * 0.05 + hash(81, k)).fract();
        let at = vec2(
            540.0 + 640.0 * hash(82, k) - 60.0 * t,
            80.0 + 480.0 * ((hash(83, k) + t) % 1.0),
        );
        ink.circle(
            at,
            1.3 + 1.6 * hash(84, k),
            fade(CREAM, 0.6 * (t * std::f32::consts::PI).sin()),
        );
    }

    // Both words are as wide as each other, like lines cut in stone.
    let (first, second) = (81.0, 81.0 * wide("MUSEUM", 1.0) / wide("NIGHT", 1.0));
    carved(ink, "MUSEUM", vec2(54.0, 44.0), first, CREAM);
    carved(ink, "NIGHT", vec2(54.0, 143.0), second, GOLD);
    let small = Style::new(15.0, CREAM).weight(0.2).spread(0.05);
    for (k, line) in ["EIGHT DINOSAURS ARE IN BITS.", "THE MUSEUM OPENS AT NINE."]
        .into_iter()
        .enumerate()
    {
        letters.write(ink, line, vec2(56.0, 284.0 + 27.0 * k as f32), &small);
    }
}

/// The panel of results at the ends.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(460.0, 500.0);

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        let at = vec2(SHEET.x + SHEET_SIZE.x / 2.0, y);
        raised(ink, letters, text, at, &style, pressed());
    }
}

const SKY: Color = hex(0x9cd4ff);

pub fn won(
    ink: &mut Ink,
    letters: &Lettering,
    stages: &Stages,
    exhibits: &[Exhibit],
    world: &World,
    age: f32,
) {
    ink.print(&stages.won);
    // All eight, on the wall where they belong.
    for (k, exhibit) in exhibits.iter().enumerate() {
        let (x, y) = (
            524.0 + 186.0 * (k % 4) as f32,
            34.0 + 118.0 * (k / 4) as f32,
        );
        let shows = ((age - 0.1 * k as f32) / 0.2).clamp(0.0, 1.0);
        let up = 1.0 - shows;
        framed(
            ink,
            x,
            y - 180.0 * up * up,
            172.0,
            104.0,
            GOLD,
            hex(0x242880),
        );
        exhibit.draw_small(ink, vec2(x + 86.0, y + 44.0 - 180.0 * up * up), |_| true);
        let style = Style::new(9.5, CREAM)
            .weight(0.2)
            .spread(0.06)
            .light()
            .centred();
        let name = DINOSAURS[k].name;
        letters.write(
            ink,
            name,
            vec2(x + 86.0, y + 78.0 - 180.0 * up * up),
            &style,
        );
    }
    let hop = 26.0 * (age * 5.0).sin().abs();
    shadow(ink, 870.0, 86.0 - hop);
    Guard::new(Doing::Cheer, age).draw(ink, vec2(870.0, FLOOR + 4.0 - hop), Vec2::splat(2.95), 0.0);
    for (x, which, way) in [(640.0, 0, 1.0), (1_100.0, 1, -1.0)] {
        // Woken up at last, and rather pleased.
        shadow(ink, x, 52.0);
        let sleeper = Sleeper {
            time: age * 1.4,
            stride: Some(age * 0.9 + 0.3 * which as f32),
            which,
        };
        sleeper.draw(ink, vec2(x, FLOOR + 4.0), vec2(1.62 * way, 1.62), 0.0);
    }
    shadow(ink, 1_208.0, 50.0);
    goose(
        ink,
        vec2(1_208.0, FLOOR + 6.0),
        vec2(-1.7, 1.7),
        age * 0.4,
        0.5 + 0.5 * (age * 7.0).sin(),
        0.0,
    );
    let mut hat = Brush::new(ink, vec2(1_152.0, 515.0), vec2(-1.1, 1.1));
    hat.place.angle = 0.1;
    hat.within((0.0, 0.0), 0.0, vec2(0.7, 0.7), cap);
    for k in 0..46_i64 {
        let t = (age * (0.1 + 0.1 * hash(91, k)) + hash(92, k)).fract();
        let at = vec2(
            520.0 + 760.0 * hash(93, k) + 26.0 * (age * 2.0 + k as f32).sin(),
            -20.0 + 640.0 * t,
        );
        let paint = [GOLD, SCARLET, hex(0x30d8c0), CREAM][k as usize % 4];
        crate::shared::poster::chip(ink, at, 10.0, paint);
    }

    let score = world.score.to_string();
    let left = match world.torches {
        1 => "1 TORCH STILL ALIGHT".to_owned(),
        count => format!("{count} TORCHES STILL ALIGHT"),
    };
    sheet(
        ink,
        letters,
        &[
            ("ALL EIGHT", 96.0, 46.0, GOLD),
            ("ARE BUILT!", 160.0, 46.0, GOLD),
            ("THE DOORS ARE OPEN.", 244.0, 20.0, CREAM),
            ("NOBODY WILL EVER KNOW.", 278.0, 20.0, CREAM),
            ("SCORE", 336.0, 18.0, SKY),
            (&score, 366.0, 56.0, CREAM),
            (&left, 462.0, 18.0, CREAM),
        ],
    );
}

pub fn lost(
    ink: &mut Ink,
    letters: &Lettering,
    stages: &Stages,
    exhibits: &[Exhibit],
    world: &World,
    age: f32,
) {
    ink.print(&stages.lost);
    // The bones as far as they went, which a cloth would have hidden.
    let x = 1_010.0;
    framed(ink, x - 100.0, 70.0, 200.0, 118.0, GOLD, hex(0x242880));
    exhibits[world.hall - 1].draw_small(ink, vec2(x, 120.0), |which| world.bones[which].found);
    let style = Style::new(12.0, CREAM).weight(0.2).spread(0.06).centred();
    letters.write(ink, "NOT QUITE READY", vec2(x, 156.0), &style);

    shadow(ink, 1_000.0, 60.0);
    let sleeper = Sleeper {
        time: age,
        stride: None,
        which: 0,
    };
    sleeper.draw(ink, vec2(1_010.0, FLOOR + 4.0), vec2(-2.05, 2.05), 0.0);
    // Fast asleep on duty, and without a cap.
    shadow(ink, 800.0, 90.0);
    let mut guard = Guard::new(Doing::Asleep, age);
    guard.hat = false;
    guard.draw(ink, vec2(800.0, FLOOR + 4.0), Vec2::splat(2.9), 0.0);
    for k in 0..3 {
        let t = (age * 0.4 + k as f32 / 3.0).fract();
        let at = vec2(862.0 + 50.0 * t, 330.0 - 110.0 * t);
        let style = Style::new(16.0 + 26.0 * t, fade(CREAM, (1.0 - t).min(t * 5.0))).weight(0.24);
        letters.write(ink, "Z", at, &style);
    }
    // It knows where the cap is.
    let strut = 0.5 * age;
    shadow(ink, 1_170.0, 60.0);
    goose(
        ink,
        vec2(1_170.0, FLOOR + 6.0),
        vec2(-2.1, 2.1),
        strut,
        0.0,
        0.0,
    );
    let mut hat = Brush::new(ink, vec2(1_112.0, 508.0), vec2(-1.4, 1.4));
    hat.place.angle = 0.06 * (age * 5.0).sin();
    cap(&mut hat);

    let score = world.score.to_string();
    let hall = format!("AS FAR AS HALL {} OF {HALLS}", world.hall);
    let says = match world.phase {
        Phase::Over if world.hall == HALLS => "ONE DINOSAUR SHORT.",
        _ => "THE GOOSE IS IN CHARGE.",
    };
    sheet(
        ink,
        letters,
        &[
            ("OUT OF", 96.0, 50.0, GOLD),
            ("TORCHES", 164.0, 50.0, GOLD),
            (says, 256.0, 20.0, CREAM),
            ("SCORE", 326.0, 18.0, SKY),
            (&score, 356.0, 56.0, CREAM),
            (&hall, 446.0, 18.0, CREAM),
        ],
    );
    for k in 0..3 {
        torch(ink, vec2(222.0 + 44.0 * k as f32, 499.0), 0.9, false);
    }
}

pub fn icon(ink: &mut Ink, exhibits: &[Exhibit]) {
    ink.rect(260.0, -SPARE, 760.0, 768.0, hex(0x1c2478));
    for (radius, paint) in [(470.0, 0x2438a0), (370.0, 0x3454c8), (270.0, 0xffeeb8)] {
        ink.circle(vec2(720.0, 280.0), radius, hex(paint));
    }
    ink.circle(vec2(742.0, 298.0), 240.0, hex(0xffe49c));
    // Somebody large, just behind.
    let rex = &exhibits[HALLS - 1];
    rex.draw_at(ink, vec2(1_400.0, 846.0), -2.2 / rex.scale);
    let mut guard = Guard::new(Doing::Stand, 0.3);
    guard.look = vec2(0.9, 0.9);
    let (at, size) = (vec2(446.0, 730.0), 4.5);
    let (x, y) = guard.torch_at();
    beam(ink, at + vec2(x, -y) * size, Vec2::from_angle(-0.3), 460.0);
    guard.draw(ink, at, Vec2::splat(size), 6.0);
}
