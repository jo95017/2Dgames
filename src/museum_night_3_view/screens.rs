//! The title, both endings and the icon.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::bonny::{Bonny, Doing, Mood, in_bits};
use super::carve::Joint;
use super::paint::{
    CREAM, GAY, GOLD, INK, LEAF, NIGHT, PINK, Slim, TEAL, flags, flower, inked, rays, star, stars,
    still,
};
use super::rooms::Watcher;
use super::skeleton::{Gaze, HOME, Skeleton};
use super::{sleepers, watchers};
use crate::museum_night::{Armour, Bumper, HALL_NAMES, HALLS, PARTS, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;

/// The walls behind the title and the endings.
pub struct Stages {
    title: Slim,
    won: Slim,
}

const WALL: Color = hex(0x2a0a4a);

fn floor(ink: &mut Ink, top: f32, one: Color, two: Color) {
    ink.rect(-30.0, top - 4.0, 1_340.0, 200.0, INK);
    ink.rect(-30.0, top, 1_340.0, 50.0, one);
    ink.hard = true;
    for k in 0..44 {
        let x = 30.0 * k as f32 - 10.0;
        ink.convex(
            &[
                vec2(x, top + 40.0),
                vec2(x + 26.0, top + 40.0),
                vec2(x + 13.0, top + 13.0),
            ],
            two,
        );
        let dot = vec2(x + 28.0, top + 20.0);
        ink.convex(
            &[
                dot - vec2(0.0, 5.0),
                dot + vec2(4.0, 0.0),
                dot + vec2(0.0, 5.0),
                dot - vec2(4.0, 0.0),
            ],
            CREAM,
        );
    }
    ink.hard = false;
    ink.rect(-30.0, top - 1.0, 1_340.0, 6.0, CREAM);
}

/// Painted flowers and leaves that grow in from a corner.
fn garland(ink: &mut Ink, at: Vec2, way: f32, up: f32) {
    let place = |x: f32, y: f32| at + vec2(x * way, y * up);
    for (x, y, turn, long) in [
        (10.0, 80.0, 0.5, 90.0),
        (60.0, 40.0, 0.2, 110.0),
        (20.0, 150.0, 1.2, 90.0),
        (150.0, 20.0, 0.3, 90.0),
        (90.0, 90.0, 0.8, 80.0),
    ] {
        let along = Vec2::from_angle(turn) * vec2(way, up);
        let from = place(x, y);
        let side = along.perp() * long * 0.2;
        let (middle, tip) = (from + along * long * 0.5, from + along * long);
        ink.convex(&[from, middle + side, tip], mix(LEAF, INK, 0.15));
        ink.convex(&[from, middle - side, tip], mix(LEAF, INK, 0.45));
    }
    for (x, y, r, paint) in [
        (30.0, 30.0, 58.0, PINK),
        (118.0, 24.0, 38.0, GOLD),
        (28.0, 116.0, 40.0, hex(0xff7a28)),
        (92.0, 78.0, 28.0, TEAL),
        (186.0, 14.0, 24.0, PINK),
        (16.0, 182.0, 24.0, GOLD),
    ] {
        let at = place(x, y);
        flower(ink, at, r * 1.08, 11, 0.2, mix(paint, INK, 0.4));
        ink.hard = true;
        flower(ink, at, r, 11, 0.2, paint);
        flower(ink, at, r * 0.62, 9, 0.5, mix(paint, CREAM, 0.45));
        ink.hard = false;
        ink.circle(at, r * 0.24, INK);
        ink.circle(at, r * 0.16, CREAM);
    }
}

impl Stages {
    pub fn new() -> Self {
        let title = still(|ink| {
            ink.rect(-30.0, -30.0, 1_340.0, 780.0, WALL);
            let at = vec2(800.0, 330.0);
            let hot = [
                hex(0x4c1068),
                hex(0x7c1470),
                hex(0xb01c64),
                hex(0xe03c4c),
                hex(0xff7a30),
            ];
            for (k, paint) in hot.into_iter().enumerate() {
                ink.circle(at, 640.0 - 108.0 * k as f32, mix(paint, WALL, 0.24));
            }
            rays(ink, at, 1_000.0, 20, 0.08, fade(WALL, 0.24));
            ink.circle(at, 150.0, hex(0xffcf70));
            stars(
                ink,
                vec2(0.0, 0.0),
                vec2(520.0, 560.0),
                46,
                3,
                mix(CREAM, WALL, 0.3),
            );
            floor(ink, 590.0, hex(0xa01c58), GOLD);
            garland(ink, vec2(1_290.0, -8.0), -1.0, 1.0);
        });
        let won = still(|ink| {
            ink.rect(-30.0, -30.0, 1_340.0, 780.0, WALL);
            let at = vec2(640.0, 420.0);
            for (k, paint) in [hex(0x5c1270), hex(0x981a6c), hex(0xd83454), hex(0xff8038)]
                .into_iter()
                .enumerate()
            {
                ink.circle(at, 660.0 - 135.0 * k as f32, mix(paint, WALL, 0.22));
            }
            floor(ink, 584.0, hex(0x0c7c74), GOLD);
            ink.rect(-30.0, 372.0, 1_340.0, 14.0, INK);
            ink.rect(-30.0, 374.0, 1_340.0, 5.0, CREAM);
            ink.rect(-30.0, 379.0, 1_340.0, 5.0, hex(0x0c7c74));
            garland(ink, vec2(-10.0, -8.0), 1.0, 1.0);
            garland(ink, vec2(1_290.0, -8.0), -1.0, 1.0);
        });
        Self { title, won }
    }
}

fn large(size: f32, colour: Color) -> Style {
    Style::new(size, colour).weight(0.19).spread(0.06).light()
}

/// Letters with a thick dark edge, and a hot one round that.
fn poster(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: Style, hot: Color) {
    let deep = Style {
        colour: hot,
        ..style
    };
    letters.write(ink, text, at + vec2(0.1, 0.13) * style.size, &deep);
    inked(ink, letters, text, at, &style, INK);
}

pub fn title(ink: &mut Ink, letters: &Lettering, stages: &Stages, all: &[Skeleton], time: f32) {
    stages.title.show(ink, Vec2::ZERO, 1.0);
    // The largest exhibit has noticed the smallest.
    let king = &all[HALLS - 1];
    let at = vec2(1_104.0, 592.0);
    let mut pose = [0.0; 12];
    let slow = (time * 1.1).sin();
    pose[Joint::Neck as usize] = 0.05 + 0.03 * slow;
    pose[Joint::Skull as usize] = 0.05 + 0.02 * (time * 1.1 - 0.6).sin();
    pose[Joint::Jaw as usize] = 0.05 + 0.04 * slow;
    pose[Joint::Hand as usize] = 0.12 * (time * 2.3).sin();
    pose[Joint::Tail as usize] = 0.04 * slow;
    king.draw(ink, at, 1.06, &pose, |_| Some(HOME), true);
    let bonny = vec2(604.0, 596.0);
    king.draw_eye(ink, at, 1.06, &pose, Gaze::At(bonny - vec2(0.0, 150.0)));
    let looks = king.eye_at(at, 1.06, &pose);
    let small = Bonny {
        doing: Doing::Waiting(time % 60.0),
        mood: Mood::Bright,
        facing: 1.0,
        looks: if (time % 7.0) > 5.0 {
            vec2(640.0, 900.0)
        } else {
            looks
        },
        time,
        squash: 1.0,
        lit: true,
    };
    small.draw(ink, bonny, 4.0);
    let peeks = 0.5 + 0.5 * (time * 0.8).sin();
    sleepers::goose_at(
        ink,
        vec2(1_236.0 - 10.0 * peeks, 598.0),
        2.7,
        -1.0,
        time,
        false,
    );

    poster(
        ink,
        letters,
        "MUSEUM",
        vec2(54.0, 54.0),
        large(100.0, CREAM),
        PINK,
    );
    poster(
        ink,
        letters,
        "NIGHT",
        vec2(54.0, 176.0),
        large(118.0, GOLD),
        PINK,
    );
    let line = Style::new(22.0, CREAM).weight(0.2).spread(0.06);
    let line = line.light();
    letters.write(ink, "EVERYTHING HERE IS AWAKE.", vec2(56.0, 320.0), &line);
    letters.write(
        ink,
        "SO IS BONNY.",
        vec2(56.0, 350.0),
        &Style {
            colour: TEAL,
            ..line
        },
    );
}

pub fn won(
    ink: &mut Ink,
    letters: &Lettering,
    stages: &Stages,
    all: &[Skeleton],
    world: &World,
    age: f32,
) {
    stages.won.show(ink, Vec2::ZERO, 1.0);
    rays(
        ink,
        vec2(640.0, 420.0),
        900.0,
        18,
        age * 0.08,
        fade(GOLD, 0.09),
    );
    // Paper petals fall on everybody.
    for k in 0..36_i64 {
        let fall = (hash(4, k) + age * (0.1 + 0.07 * hash(5, k))) % 1.0;
        let at = vec2(
            1_280.0 * hash(3, k) + 26.0 * (age * 2.0 + k as f32).sin(),
            640.0 * fall - 10.0,
        );
        let turn = Vec2::from_angle(age * 3.0 + k as f32) * 7.0;
        let side = turn.perp() * 0.6 * (age * 4.0 + k as f32).cos();
        ink.convex(
            &[at - turn, at + side, at + turn, at - side],
            GAY[k as usize % GAY.len()],
        );
    }
    for (k, skeleton) in all.iter().enumerate() {
        let (row, column) = (k / 4, k % 4);
        // Both rows leave room in the middle for the smallest.
        let x = [170.0, 440.0, 840.0, 1_110.0][column]
            + if row == 0 {
                0.0
            } else {
                [-10.0, -40.0, 40.0, 10.0][column]
            };
        let at = vec2(x, if row == 0 { 374.0 } else { 584.0 });
        let way = if column < 2 { -1.0 } else { 1.0 };
        skeleton.draw_dancing(ink, at, way, age * 5.0 + k as f32 * 0.8);
    }
    let hop = 16.0 * (age * 5.0).sin().abs();
    let bonny = Bonny {
        doing: Doing::Cheering,
        mood: Mood::Glad,
        facing: if (age * 0.8).fract() < 0.5 { 1.0 } else { -1.0 },
        looks: Vec2::ZERO,
        time: age,
        squash: 1.0,
        lit: true,
    };
    ink.ellipse(vec2(640.0, 586.0), vec2(80.0, 12.0), fade(INK, 0.5));
    bonny.draw(ink, vec2(640.0, 586.0 - hop), 4.0);
    flags(ink, vec2(210.0, 6.0), vec2(1_070.0, 6.0), 14.0, 36.0, age);
    poster(
        ink,
        letters,
        "THE BONES ARE HOME!",
        vec2(640.0, 76.0),
        large(66.0, CREAM).centred(),
        PINK,
    );
    let line = Style::new(23.0, GOLD)
        .weight(0.2)
        .spread(0.05)
        .centred()
        .light();
    let text = format!("ALL {HALLS} DINOSAURS, AND {} POINTS", world.score);
    inked(ink, letters, &text, vec2(640.0, 166.0), &line, INK);
}

pub struct Lost<'a> {
    pub world: &'a World,
    pub by: Bumper,
    pub wall: &'a Slim,
    pub seen: &'a [Watcher],
    pub colour: Color,
}

pub fn lost(ink: &mut Ink, letters: &Lettering, all: &[Skeleton], lost: &Lost, age: f32) {
    let world = lost.world;
    lost.wall.show(ink, Vec2::ZERO, 1.0);
    ink.rect(-30.0, -30.0, 1_340.0, 780.0, fade(INK, 0.42));
    let pile = vec2(400.0, 584.0);
    // The last of the lantern light.
    let glow = 1.0 + 0.03 * (age * 9.0).sin();
    for (radius, strength) in [(330.0, 0.13), (230.0, 0.16), (130.0, 0.2)] {
        ink.circle(pile - vec2(0.0, 40.0), radius * glow, fade(GOLD, strength));
    }
    watchers::draw(
        ink,
        lost.seen,
        lost.colour,
        pile,
        watchers::Mood::Watching,
        age,
    );
    floor(ink, 584.0, hex(0x5c2478), hex(0xd8487c));
    in_bits(ink, pile, 0.0, (age * 0.9).min(1.45), 9.0, 3.6, age);
    if lost.by == Bumper::Goose {
        sleepers::goose_at(ink, vec2(860.0, 588.0), 4.6, -1.0, age, false);
    } else {
        // It never noticed.
        let mut it = Armour::new(vec2(860.0, 586.0), 0.0, 1_280.0, 1.0);
        it.facing = -1.0;
        it.snoring = 1.0;
        sleepers::armour(ink, letters, &it, 4.0, age);
    }

    poster(
        ink,
        letters,
        "LIGHTS OUT!",
        vec2(640.0, 40.0),
        large(84.0, CREAM).centred(),
        PINK,
    );
    let line = Style::new(23.0, CREAM).weight(0.2).spread(0.05).centred();
    ink.rect(180.0, 146.0, 920.0, 96.0, fade(NIGHT, 0.92));
    ink.rect(180.0, 146.0, 920.0, 4.0, PINK);
    letters.write(
        ink,
        "BONNY WILL PULL HERSELF TOGETHER.",
        vec2(640.0, 164.0),
        &line,
    );
    let found = world.bones.iter().filter(|bone| bone.found).count();
    let text = format!(
        "{}: {found} OF {} BONES. {} POINTS",
        HALL_NAMES[world.hall - 1],
        PARTS.len(),
        world.score
    );
    letters.write(
        ink,
        &text,
        vec2(640.0, 202.0),
        &Style {
            colour: GOLD,
            ..line
        },
    );

    // The one that she was building waits for her.
    let kind = &all[world.hall - 1];
    ink.rect(1_046.0, 474.0, 200.0, 110.0, INK);
    ink.rect(1_050.0, 478.0, 192.0, 102.0, NIGHT);
    ink.rect(1_050.0, 478.0, 192.0, 4.0, GOLD);
    kind.draw_small(ink, vec2(1_146.0, 570.0), 1.45, |which| {
        world.bones[which].found
    });
}

/// In the square from 280 to 1000 across.
pub fn icon(ink: &mut Ink) {
    ink.rect(-10.0, -10.0, 1_300.0, 740.0, hex(0x4c1070));
    let at = vec2(640.0, 372.0);
    rays(ink, at, 800.0, 16, 0.1, hex(0x7c1878));
    flower(ink, at, 356.0, 16, 0.0, hex(0xe8541c));
    flower(ink, at, 330.0, 16, PI / 16.0, GOLD);
    ink.circle(at, 236.0, INK);
    ink.circle(at, 224.0, hex(0x8c1c74));
    ink.circle(at, 176.0, hex(0xc02c68));
    for k in 0..16 {
        let way = Vec2::from_angle(k as f32 / 16.0 * TAU);
        star(ink, at + way * 230.0, 17.0, 8, 0.0, CREAM);
    }
    let bonny = Bonny {
        doing: Doing::Waiting(0.6),
        mood: Mood::Bright,
        facing: 1.0,
        looks: vec2(900.0, 200.0),
        time: 1.0,
        squash: 1.0,
        lit: false,
    };
    bonny.draw(ink, vec2(604.0, 690.0), 11.6);
}
