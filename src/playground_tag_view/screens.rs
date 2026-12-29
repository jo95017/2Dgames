//! The title, the endings and the icon.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::{Color, WHITE};

use super::child::{self, Mood, Pose};
use super::effects::{self, shadowed};
use super::front::chalkboard;
use super::palette::{
    BOARD, BOARD_DEEP, CREAM, IT, LINE, LOOKS, STAR, THEME, WOOD, WOOD_DARK, YOU,
};
use super::star;
use crate::playground_tag::maze::Dir;
use crate::playground_tag::names::Names;
use crate::playground_tag::{CHILDREN, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::shared::screens::{SCENE, Sheets};
use crate::shared::stage::{HEIGHT, WIDTH};

/// Where the grass meets the tarmac.
const EDGE: f32 = 330.0;

pub fn title(ink: &mut Ink, letters: &Lettering, names: &Names, time: f32) {
    school(ink, letters, time);

    // One child is it, and chases the others across the playground and round again.
    let order = [3, 1, 0, 4, 2];
    for (i, who) in order.into_iter().enumerate() {
        let it = i == order.len() - 1;
        let spread = [735.0, 865.0, 1000.0, 1135.0, 545.0][i];
        let weave = (time * 0.9 + i as f32 * 1.7).sin();
        let feet = vec2(
            spread + weave * 14.0 + if it { 30.0 * (time * 0.7).sin() } else { 0.0 },
            [556.0, 498.0, 570.0, 512.0, 545.0][i],
        );
        let mood = match i {
            _ if it => Mood::Eager,
            1 => Mood::Scared,
            _ => Mood::Happy,
        };
        let pose = Pose::new(Dir::Right, mood, time + i as f32).running(time * 11.0 + i as f32);
        if it {
            for (size, strength) in [(74.0, 0.2), (56.0, 0.35)] {
                ink.ellipse(feet, vec2(size, size * 0.3), fade(IT, strength));
            }
        }
        child::draw(ink, who, &pose, feet, 2.55);
        dust(ink, feet - vec2(34.0, 0.0), time + i as f32 * 0.37);

        let style = Style::new(15.0, if it { WHITE } else { CREAM })
            .weight(0.2)
            .spread(0.06)
            .centred();
        let half = letters.width(names.of(who), &style) / 2.0 + 9.0;
        let plate = if it { IT } else { BOARD_DEEP };
        ink.rect(
            feet.x - half - 2.0,
            feet.y + 10.0,
            half * 2.0 + 4.0,
            27.0,
            LINE,
        );
        ink.rect(feet.x - half, feet.y + 12.0, half * 2.0, 23.0, plate);
        letters.write(ink, names.of(who), feet + vec2(0.0, 16.0), &style);
        if it {
            burst(
                ink,
                letters,
                feet - vec2(4.0, 158.0 + 6.0 * (time * 6.0).sin().abs()),
                34.0,
            );
        }
    }
    heading(ink, letters, time);
    effects::weather(ink, &LOOKS[0], time);
}

/// The name of the game, hopping a letter at a time.
fn heading(ink: &mut Ink, letters: &Lettering, time: f32) {
    let colours = [
        YOU,
        hex(0xff8f5a),
        hex(0x8fe6ff),
        hex(0xa8e86a),
        hex(0xff9fd0),
    ];
    for (text, size, y) in [("PLAYGROUND", 82.0, 40.0), ("TAG", 128.0, 146.0)] {
        let style = Style::new(size, WHITE).weight(0.22).spread(0.05);
        let gap = size * 0.19;
        let mut x = 72.0;
        for (i, letter) in text.chars().enumerate() {
            let hop = ((time * 2.4 - i as f32 * 0.45).sin() - 0.75).max(0.0) * 40.0;
            let letter = letter.to_string();
            let wide = letters.width(&letter, &style);
            let at = vec2(x + wide / 2.0, y - hop);
            let colour = if text == "TAG" {
                [IT, YOU, IT][i % 3]
            } else {
                colours[i % colours.len()]
            };
            shadowed(ink, letters, &letter, at + vec2(0.0, 6.0), size, LINE);
            shadowed(ink, letters, &letter, at, size, colour);
            x += wide + gap;
        }
    }
}

fn burst(ink: &mut Ink, letters: &Lettering, at: Vec2, size: f32) {
    for (grow, colour) in [(5.0, LINE), (0.0, IT)] {
        let points: Vec<Vec2> = (0..24)
            .map(|i| {
                let far = if i % 2 == 0 { size } else { size * 0.8 };
                at + Vec2::from_angle(i as f32 / 24.0 * TAU) * (far + grow)
            })
            .collect();
        ink.convex(&points, colour);
    }
    let style = Style::new(size * 0.85, WHITE)
        .weight(0.23)
        .spread(0.06)
        .centred();
    letters.write(ink, "IT", at - vec2(0.0, size * 0.425), &style);
}

fn dust(ink: &mut Ink, at: Vec2, time: f32) {
    for k in 0..3 {
        let t = (time * 1.5 + k as f32 / 3.0).fract();
        let puff = at + vec2(-46.0 * t, -10.0 * t);
        ink.circle(puff, 5.0 + 8.0 * t, fade(WHITE, 0.45 * (1.0 - t)));
    }
}

/// The school across the playground, on a bright morning.
fn school(ink: &mut Ink, letters: &Lettering, time: f32) {
    let sky = [
        vec2(-20.0, -20.0),
        vec2(WIDTH + 20.0, -20.0),
        vec2(WIDTH + 20.0, EDGE),
        vec2(-20.0, EDGE),
    ];
    ink.convex_blend(&sky, (0.0, hex(0x4aa9ea)), (EDGE, hex(0xc4ecf8)));
    for i in 0..4 {
        let drift = (hash(81, i) * 1600.0 + time * (6.0 + 5.0 * hash(82, i))) % 1600.0 - 150.0;
        let at = vec2(drift, 50.0 + 130.0 * hash(83, i));
        for (x, y, size) in [(-38.0, 6.0, 22.0), (0.0, -6.0, 32.0), (38.0, 6.0, 24.0)] {
            ink.disc_above(
                at + vec2(x, y),
                Vec2::splat(size),
                at.y + 18.0,
                fade(WHITE, 0.92),
            );
        }
    }

    let brick = hex(0xd9704f);
    let block = |ink: &mut Ink, x: f32, y: f32, wide: f32, high: f32, colour| {
        ink.rect(x - 4.0, y - 4.0, wide + 8.0, high + 8.0, LINE);
        ink.rect(x, y, wide, high, colour);
    };
    block(ink, 770.0, 186.0, 450.0, 150.0, brick);
    let roof = [
        vec2(752.0, 188.0),
        vec2(790.0, 132.0),
        vec2(1200.0, 132.0),
        vec2(1238.0, 188.0),
    ];
    ink.stroke(&roof, 8.0, LINE, true);
    ink.convex(&roof, hex(0x5a4b7a));
    for i in 0..6 {
        let x = 792.0 + 72.0 * i as f32;
        if i == 3 {
            continue;
        }
        block(ink, x, 212.0, 44.0, 52.0, hex(0xaee6f7));
        ink.rect(x + 20.0, 212.0, 4.0, 52.0, WHITE);
        ink.rect(x, 236.0, 44.0, 4.0, WHITE);
    }
    block(ink, 1004.0, 238.0, 54.0, 96.0, hex(0x2f8f86));
    ink.circle(vec2(1048.0, 290.0), 4.0, YOU);

    // The bell in its tower swings.
    block(ink, 992.0, 62.0, 78.0, 76.0, brick);
    let cap = [vec2(980.0, 64.0), vec2(1031.0, 14.0), vec2(1082.0, 64.0)];
    ink.stroke(&cap, 8.0, LINE, true);
    ink.convex(&cap, hex(0x5a4b7a));
    ink.rect(1004.0, 74.0, 54.0, 52.0, hex(0x5c2a35));
    let swing = Vec2::from_angle((time * 3.0).sin() * 0.45 + TAU / 4.0);
    let top = vec2(1031.0, 78.0);
    let bell = |along: f32, across: f32| top + swing * along + swing.perp() * across;
    ink.circle(bell(38.0, 0.0), 6.0, LINE);
    let shape = [
        bell(4.0, -6.0),
        bell(4.0, 6.0),
        bell(24.0, 11.0),
        bell(34.0, 18.0),
        bell(34.0, -18.0),
        bell(24.0, -11.0),
    ];
    ink.stroke(&shape, 5.0, LINE, true);
    ink.convex(&shape, STAR);

    // Grass, a hedge and the playground.
    ink.rect(-20.0, EDGE - 14.0, WIDTH + 40.0, 40.0, hex(0x7ccb5a));
    let look = &LOOKS[0];
    for (grow, colour) in [(4.0, look.hedge_line), (0.0, look.hedge_top)] {
        for i in 0..34 {
            let x = -10.0 + 40.0 * i as f32;
            if (990.0..1075.0).contains(&x) {
                continue;
            }
            let size = 24.0 + 7.0 * hash(84, i);
            ink.disc_above(
                vec2(x, EDGE + 2.0),
                Vec2::splat(size + grow),
                EDGE + 12.0,
                colour,
            );
        }
    }
    let tarmac = [
        vec2(-20.0, EDGE + 12.0),
        vec2(WIDTH + 20.0, EDGE + 12.0),
        vec2(WIDTH + 20.0, HEIGHT + 20.0),
        vec2(-20.0, HEIGHT + 20.0),
    ];
    ink.convex_blend(&tarmac, (EDGE, hex(0xa3acc0)), (SCENE, look.ground_low));
    ink.rect(-20.0, EDGE + 10.0, WIDTH + 40.0, 6.0, look.hedge_line);

    // A game of hopscotch in chalk, seen at a slant.
    let chalk = fade(WHITE, 0.6);
    for i in 0..5 {
        let x = 470.0 + 118.0 * i as f32;
        let corners = [
            vec2(x + 16.0, 392.0),
            vec2(x + 124.0, 392.0),
            vec2(x + 108.0, 444.0),
            vec2(x, 444.0),
        ];
        ink.stroke(&corners, 4.0, chalk, true);
        let style = Style::new(28.0, chalk).weight(0.15).centred();
        letters.write(ink, &(i + 1).to_string(), vec2(x + 62.0, 404.0), &style);
    }
}

/// Sunrays behind a scene, turning slowly.
fn rays(ink: &mut Ink, middle: Vec2, time: f32, low: Color, high: Color) {
    ink.rect(-20.0, -20.0, WIDTH + 40.0, SCENE + 24.0, low);
    for i in 0..12 {
        let turn = time * 0.05 + i as f32 / 12.0 * TAU;
        ink.convex(
            &[
                middle,
                middle + Vec2::from_angle(turn - 0.12) * 1100.0,
                middle + Vec2::from_angle(turn + 0.12) * 1100.0,
            ],
            high,
        );
    }
}

pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names, age: f32) {
    rays(ink, vec2(640.0, 470.0), age, hex(0x3fa9dc), hex(0x55b8e6));
    ink.rect(-20.0, 486.0, WIDTH + 40.0, 160.0, hex(0x7ccb5a));
    ink.rect(-20.0, 486.0, WIDTH + 40.0, 6.0, hex(0x3f8f3f));
    bunting(ink, 16.0, age);

    shadowed(ink, letters, "HOORAY!", vec2(640.0, 74.0), 84.0, YOU);
    shadowed(
        ink,
        letters,
        "SCHOOL IS OUT",
        vec2(640.0, 186.0),
        34.0,
        WHITE,
    );

    // The player stands on the highest step.
    let order = [
        (4, -330.0, 0.0),
        (2, -170.0, 0.0),
        (3, 170.0, 0.0),
        (1, 330.0, 0.0),
        (0, 0.0, 46.0),
    ];
    for (who, x, up) in order {
        let feet = vec2(640.0 + x, 562.0 - up);
        if up > 0.0 {
            ink.rect(feet.x - 84.0, feet.y - 8.0, 168.0, up + 32.0, LINE);
            ink.rect(feet.x - 80.0, feet.y - 4.0, 160.0, up + 24.0, WOOD);
            ink.rect(
                feet.x - 80.0,
                feet.y - 4.0,
                160.0,
                12.0,
                mix(WOOD, WHITE, 0.35),
            );
            star(ink, feet + vec2(0.0, 36.0), 22.0, 0.0, YOU);
        }
        let pose = Pose::new(Dir::Down, Mood::Cheering, age + who as f32 * 0.6);
        child::draw(ink, who, &pose, feet, 3.1);
        let at = vec2(feet.x, 582.0);
        let style = Style::new(15.0, CREAM).weight(0.2).spread(0.06).centred();
        if up == 0.0 {
            shadowed(ink, letters, names.of(who), at, style.size, WHITE);
        }
    }
    confetti(ink, age);
    total(ink, letters, world);
}

pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names, age: f32) {
    rays(ink, vec2(640.0, 470.0), age, hex(0x6a7fb8), hex(0x7489c2));
    ink.rect(-20.0, 486.0, WIDTH + 40.0, 160.0, hex(0x8d97ad));
    ink.rect(-20.0, 486.0, WIDTH + 40.0, 6.0, hex(0x5f6880));

    shadowed(ink, letters, "OUT OF STARS", vec2(640.0, 66.0), 74.0, YOU);
    shadowed(
        ink,
        letters,
        "WELL RUN! HAVE A REST, THEN PLAY AGAIN",
        vec2(640.0, 172.0),
        26.0,
        WHITE,
    );

    // A long bench, with friends on either side.
    let seat = vec2(640.0, 520.0);
    for x in [-190.0, 175.0] {
        ink.rect(seat.x + x - 4.0, seat.y, 23.0, 66.0, LINE);
        ink.rect(seat.x + x, seat.y, 15.0, 62.0, hex(0x5b6478));
    }
    for (y, high) in [(-72.0, 24.0), (-40.0, 24.0)] {
        ink.rect(seat.x - 234.0, seat.y + y - 4.0, 468.0, high + 8.0, LINE);
        ink.rect(seat.x - 230.0, seat.y + y, 460.0, high, WOOD_DARK);
    }
    ink.rect(seat.x - 244.0, seat.y - 6.0, 488.0, 30.0, LINE);
    ink.rect(seat.x - 240.0, seat.y - 2.0, 480.0, 22.0, WOOD);
    ink.rect(
        seat.x - 240.0,
        seat.y - 2.0,
        480.0,
        7.0,
        mix(WOOD, WHITE, 0.35),
    );

    let puffed = Pose::new(Dir::Down, Mood::Puffed, age);
    child::draw(ink, 0, &puffed, seat + vec2(0.0, 34.0), 3.4);
    let kind = Pose::new(Dir::Left, Mood::Happy, age);
    child::draw(ink, 1, &kind, seat + vec2(170.0, 30.0), 3.1);
    super::ground::lolly(ink, seat + vec2(108.0, -52.0), 1.7);
    let kind = Pose::new(Dir::Right, Mood::Happy, age);
    child::draw(ink, 3, &kind, seat + vec2(-170.0, 30.0), 3.1);
    for (who, x) in [(2, -390.0), (4, 390.0)] {
        let facing = if x < 0.0 { Dir::Right } else { Dir::Left };
        let mood = if who == 4 { Mood::Dreamy } else { Mood::Happy };
        child::draw(
            ink,
            who,
            &Pose::new(facing, mood, age),
            vec2(640.0 + x, 566.0),
            3.1,
        );
    }
    for (who, x) in [(2, -390.0), (3, -170.0), (0, 0.0), (1, 170.0), (4, 390.0)] {
        shadowed(
            ink,
            letters,
            names.of(who),
            vec2(640.0 + x, 588.0),
            15.0,
            WHITE,
        );
    }
    total(ink, letters, world);
}

fn total(ink: &mut Ink, letters: &Lettering, world: &World) {
    let sheets = Sheets {
        letters,
        theme: THEME,
    };
    sheets.total(ink, vec2(480.0, 238.0), 320.0, world.score);
}

/// Flags on a string across the top.
pub fn bunting(ink: &mut Ink, top: f32, time: f32) {
    let colours = [IT, YOU, hex(0x3f8df0), hex(0x57c86a), hex(0xff8fc8)];
    let hang = |t: f32| {
        let span = (t * 4.0).fract();
        vec2(
            -10.0 + t * (WIDTH + 20.0),
            top + 34.0 * 4.0 * span * (1.0 - span) - 20.0,
        )
    };
    let string: Vec<Vec2> = (0..=48).map(|i| hang(i as f32 / 48.0)).collect();
    ink.stroke(&string, 3.0, LINE, false);
    for i in 0..32 {
        let at = hang((i as f32 + 0.5) / 32.0);
        let sway = (time * 2.5 + i as f32).sin() * 4.0;
        let flag = [
            at + vec2(-14.0, 0.0),
            at + vec2(14.0, 0.0),
            at + vec2(sway, 30.0),
        ];
        ink.stroke(&flag, 4.0, LINE, true);
        ink.convex(&flag, colours[i % colours.len()]);
    }
}

fn confetti(ink: &mut Ink, age: f32) {
    let colours = [IT, YOU, hex(0x8fe6ff), hex(0xa8e86a), hex(0xff9fd0)];
    for i in 0..90 {
        let fall = 90.0 + 90.0 * hash(91, i);
        let y = (hash(92, i) * 700.0 + age * fall) % 700.0 - 40.0;
        let x = hash(93, i) * WIDTH + (age * 2.0 + i as f32).sin() * 18.0;
        if y < SCENE - 8.0 {
            let turn = age * (2.0 + 3.0 * hash(94, i)) + i as f32;
            effects::leaf(
                ink,
                vec2(x, y),
                7.0,
                turn,
                colours[i as usize % colours.len()],
            );
        }
    }
}

pub fn icon(ink: &mut Ink, letters: &Lettering) {
    let look = &LOOKS[0];
    ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, look.ground);
    for i in 0..CHILDREN {
        let radius = 150.0 + 85.0 * i as f32;
        ink.ring(vec2(640.0, 420.0), radius, 9.0, fade(WHITE, 0.4));
    }
    let run = |stride: f32, mood| Pose::new(Dir::Right, mood, 0.4).running(stride);
    ink.ellipse(vec2(500.0, 640.0), vec2(150.0, 46.0), fade(IT, 0.55));
    child::draw(ink, 1, &run(1.2, Mood::Eager), vec2(490.0, 640.0), 7.6);
    child::draw(ink, 0, &run(4.4, Mood::Scared), vec2(800.0, 610.0), 8.4);
    burst(ink, letters, vec2(420.0, 135.0), 92.0);
}

/// A plain playground behind the names.
pub fn backdrop(ink: &mut Ink) {
    ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, hex(0x4f8f8a));
    for i in 0..9 {
        let x = -120.0 + 170.0 * i as f32;
        ink.convex(
            &[
                vec2(x, -20.0),
                vec2(x + 80.0, -20.0),
                vec2(x + 20.0, HEIGHT + 20.0),
                vec2(x - 60.0, HEIGHT + 20.0),
            ],
            hex(0x589a92),
        );
    }
    chalkboard(ink, vec2(60.0, 44.0), vec2(1160.0, 632.0));
    ink.rect(60.0, 556.0, 1160.0, 120.0, mix(BOARD, LINE, 0.25));
}
