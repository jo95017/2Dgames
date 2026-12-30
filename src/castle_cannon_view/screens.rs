//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};

use super::fort::{self, Mood, carton, ogre, paint};
use super::gun::{bang, cannon, cart, face, pumpkin};
use super::palette::{self, BARK, CREAM, GOLD, LEAF, ORANGE, RED, WHITE};
use super::paper::{card, disc, words};
use super::scenery::{self, bunting, cloud, tree};
use crate::castle_cannon::{BOX_TALL, BOX_WIDE, CASTLES, LAND_NAMES, Pumpkin, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::{hash, noise};
use crate::shared::stage::{HEIGHT, WIDTH};

const EDGE: f32 = 14.0;

/// Low ground across the whole picture.
fn field(ink: &mut Ink, y: f32, castle: usize) {
    let papers = palette::of_castle(castle);
    let tops: Vec<f32> = (0..84)
        .map(|k| y - 10.0 * noise(21, k as f32 / 9.0))
        .collect();
    for (off, colour) in [
        (-7.0, fade(BARK, 0.16)),
        (0.0, papers.edge),
        (14.0, papers.ground),
    ] {
        let raised: Vec<f32> = tops.iter().map(|top| top + off).collect();
        ink.skyline(-EDGE, 16.0, &raised, |_| (HEIGHT + EDGE, colour, colour));
    }
}

/// Seconds from one shot on the title to the next.
const VOLLEY: f32 = 3.4;
const TITLE_GUN: Vec2 = vec2(520.0, 536.0);

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    scenery::distance(ink, 1, 1, time);
    tree(ink, vec2(716.0, 580.0), 1.0, LEAF);
    tree(ink, vec2(664.0, 584.0), 0.8, mix(LEAF, GOLD, 0.3));

    // A castle that loses a box to each shot, and has it back by the next.
    let beat = time % VOLLEY;
    let base = 584.0;
    let landed = beat - 1.7;
    let heights = [2usize, 4, 3, 2];
    for (column, &boxes) in heights.iter().enumerate() {
        for row in 0..boxes {
            let struck = (column, row) == (1, 3);
            let mut at = vec2(
                960.0 + BOX_WIDE * column as f32,
                base - (row as f32 + 0.5) * BOX_TALL,
            );
            let mut angle = 0.0;
            if struck && landed > 0.0 {
                at += vec2(170.0 * landed, -190.0 * landed + 420.0 * landed * landed);
                angle = landed * 5.0;
            }
            carton(ink, at, angle, paint(column, row));
        }
    }
    let flag = vec2(960.0 + BOX_WIDE * 2.5, base - 3.0 * BOX_TALL - 56.0);
    fort::flag(ink, flag, base - 3.0 * BOX_TALL, 32.0, time);
    let mood = if (0.0..1.5).contains(&landed) {
        Mood::Cross
    } else {
        Mood::Smug
    };
    ogre(ink, vec2(1_190.0, 590.0), 1.1, mood, time);
    field(ink, 584.0, 1);

    let kick = (1.0 - beat * 3.0).max(0.0);
    cannon(ink, TITLE_GUN, 52.0, kick, 1.25);
    let mouth = TITLE_GUN + Vec2::from_angle(-52.0_f32.to_radians()) * 74.0;
    if beat < 0.16 {
        bang(ink, mouth, 40.0 + 170.0 * beat);
    }
    if beat < 1.7 {
        let t = beat / 1.7;
        let to = vec2(1_004.0, base - 3.5 * BOX_TALL);
        let at = mouth.lerp(to, t) - vec2(0.0, 4.0 * 210.0 * t * (1.0 - t));
        pumpkin(ink, at, 19.0, t * 9.0, Pumpkin::Plain);
    }
    cart(ink, vec2(636.0, 594.0), 1.0, &[Pumpkin::Plain; 9], 0.0);

    for (word, y, first) in [("CASTLE", 52.0, 0), ("CANNON", 184.0, 6)] {
        for (k, letter) in word.chars().enumerate() {
            let turn = first + k;
            let lean = 0.05 * (turn as f32 * 2.3).sin() + 0.02 * (time * 1.6 + turn as f32).sin();
            let at = vec2(106.0 + 96.0 * k as f32, y + 58.0);
            let paper = [ORANGE, GOLD, RED, LEAF][(turn + first / 6) % 4];
            card(ink, at, vec2(43.0, 56.0), lean, paper);
            let style = Style::new(68.0, WHITE).weight(0.2).centred();
            words(
                ink,
                letters,
                &letter.to_string(),
                at - vec2(0.0, 34.0),
                &style,
                BARK,
            );
        }
    }
}

/// The ogre joins in: everyone has pumpkin pie.
pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    scenery::distance(ink, 2, 1, age);
    bunting(ink, vec2(-10.0, 22.0), vec2(640.0, 22.0), age);
    bunting(ink, vec2(640.0, 22.0), vec2(1_290.0, 22.0), age + 1.0);
    field(ink, 560.0, 1);

    ogre(ink, vec2(1_010.0, 560.0), 2.3, Mood::Merry, age);
    // A table, with a pie as big as the ogre's head.
    card(
        ink,
        vec2(820.0, 538.0),
        vec2(170.0, 12.0),
        0.0,
        hex(0xb5743c),
    );
    for x in [690.0, 950.0] {
        card(ink, vec2(x, 580.0), vec2(9.0, 34.0), 0.0, hex(0x8a5a34));
    }
    disc(ink, vec2(800.0, 510.0), vec2(96.0, 26.0), hex(0xd9a04e));
    ink.ellipse(vec2(800.0, 500.0), vec2(84.0, 18.0), ORANGE);
    for k in 0..3 {
        let steam: Vec<Vec2> = (0..8)
            .map(|i| {
                let y = i as f32 * 9.0;
                let x = 7.0 * (age * 2.6 + i as f32 * 0.8 + k as f32).sin();
                vec2(766.0 + 34.0 * k as f32 + x, 478.0 - y)
            })
            .collect();
        ink.ribbon(&steam, |i| (5.0, fade(WHITE, 0.7 * (1.0 - i as f32 / 8.0))));
    }
    for (x, kind) in [
        (610.0, Pumpkin::Splitting),
        (1_190.0, Pumpkin::Bouncing),
        (560.0, Pumpkin::Plain),
    ] {
        let hop = 16.0 * (age * 4.0 + x).sin().abs();
        pumpkin(ink, vec2(x, 566.0 - hop), 24.0, 0.0, kind);
        face(ink, vec2(x, 566.0 - hop), 24.0);
    }
    for k in 0..40 {
        let chance = |i: i64| hash(8, k * 4 + i);
        let fall = (chance(0) + age * (0.08 + 0.07 * chance(1))) % 1.0;
        let at = vec2(
            WIDTH * chance(2) + 20.0 * (age + k as f32).sin(),
            -20.0 + 640.0 * fall,
        );
        let colour = [ORANGE, GOLD, RED, LEAF, WHITE][k as usize % 5];
        card(ink, at, vec2(7.0, 4.0), age * 3.0 + k as f32, colour);
    }

    let middle = 300.0;
    let line = |ink: &mut Ink, text: &str, y: f32, size: f32, colour| {
        let style = Style::new(size, colour).weight(0.2).spread(0.04).centred();
        words(ink, letters, text, vec2(middle, y), &style, BARK);
    };
    line(ink, "PIE FOR", 96.0, 62.0, WHITE);
    line(ink, "EVERYONE!", 180.0, 62.0, GOLD);
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    line(ink, "SCORE", 302.0, 22.0, WHITE);
    line(ink, &shown.to_string(), 336.0, 60.0, GOLD);
    line(
        ink,
        &format!("CARTS LEFT {}", world.carts),
        432.0,
        22.0,
        WHITE,
    );
}

/// The castle that was too much still stands, and its ogre is pleased with it.
pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    scenery::distance(ink, world.castle, world.wind, age);
    for (column, boxes) in [3usize, 5, 4, 5, 3].into_iter().enumerate() {
        for row in 0..boxes {
            let at = vec2(
                820.0 + BOX_WIDE * column as f32,
                566.0 - (row as f32 + 0.5) * BOX_TALL,
            );
            carton(ink, at, 0.0, paint(column, row));
        }
    }
    let foot = 566.0 - 4.0 * BOX_TALL;
    fort::flag(
        ink,
        vec2(820.0 + BOX_WIDE * 2.5, foot - 60.0),
        foot,
        34.0,
        age,
    );
    ogre(ink, vec2(1_130.0, 574.0), 1.7, Mood::Merry, age);
    field(ink, 566.0, world.castle);
    cannon(ink, vec2(150.0, 524.0), 12.0, 0.0, 1.1);
    cart(ink, vec2(290.0, 574.0), 1.1, &[], 0.0);

    let line = |ink: &mut Ink, text: &str, y: f32, size: f32, colour| {
        let style = Style::new(size, colour).weight(0.2).spread(0.04).centred();
        words(ink, letters, text, vec2(420.0, y), &style, BARK);
    };
    line(ink, "GOOD SHOOTING", 74.0, 58.0, GOLD);
    line(
        ink,
        &format!("CASTLES DOWN {} OF {CASTLES}", world.castle - 1),
        172.0,
        24.0,
        WHITE,
    );
    let next = format!("NEXT TIME: {}", LAND_NAMES[world.castle - 1]);
    line(ink, &next, 214.0, 24.0, WHITE);
    line(ink, "SCORE", 288.0, 20.0, WHITE);
    line(ink, &world.score.to_string(), 318.0, 56.0, GOLD);
}

/// A pumpkin leaving the cannon.
pub fn icon(ink: &mut Ink) {
    let papers = palette::of_castle(1);
    ink.convex_blend(
        &[
            vec2(0.0, 0.0),
            vec2(WIDTH, 0.0),
            vec2(WIDTH, HEIGHT),
            vec2(0.0, HEIGHT),
        ],
        (0.0, papers.top),
        (HEIGHT, papers.low),
    );
    cloud(ink, vec2(430.0, 130.0), 1.6, CREAM);
    ink.disc_above(vec2(560.0, 1_010.0), vec2(620.0, 440.0), 800.0, papers.edge);
    ink.disc_above(
        vec2(560.0, 1_040.0),
        vec2(620.0, 440.0),
        800.0,
        papers.ground,
    );
    cannon(ink, vec2(440.0, 530.0), 42.0, 0.0, 3.1);
    let at = vec2(770.0, 240.0);
    bang(ink, vec2(610.0, 385.0), 120.0);
    pumpkin(ink, at, 168.0, 0.0, Pumpkin::Plain);
    face(ink, at, 168.0);
}
