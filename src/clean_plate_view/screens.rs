//! The title, the two endings and the icon.

use macroquad::prelude::{Color, Vec2, vec2};

use super::effects::star;
use super::foods;
use super::palette::*;
use super::plate::{Pose, plate};
use super::sketch::{Mood, Part, Pen, bar, card, corners, dot, label, oval, pop};
use super::table::checks;
use crate::clean_plate::{Event, Kind};
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::shared::screens::Sheets;
use crate::shared::stage::{HEIGHT, WIDTH};

use super::game::CleanPlate;
use crate::shared::arcade::Act;

/// What was done in a game, for its last screen.
#[derive(Default)]
pub struct Tally {
    caught: u32,
    binned: u32,
    banked: usize,
}

impl Tally {
    pub fn count(&mut self, event: &Event) {
        match event {
            Event::Caught { .. } => self.caught += 1,
            Event::Binned { .. } => self.binned += 1,
            Event::Banked { count, .. } => self.banked = self.banked.max(*count),
            _ => {}
        }
    }
}

/// A pile for a plate that is showing off.
const FEAST: [Kind; 20] = [
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Pea,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Pea,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Carrot,
    Kind::Pea,
    Kind::Broccoli,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Carrot,
    Kind::Broccoli,
    Kind::Carrot,
];

/// A checked cloth over the whole picture, sliding slowly.
fn gingham(ink: &mut Ink, base: Color, thread: Color, slid: f32) {
    const CHECK: f32 = 80.0;
    ink.rect(-12.0, -12.0, WIDTH + 24.0, HEIGHT + 24.0, base);
    let [single, double] = checks(base, thread);
    let columns = (0..9).map(|i| i as f32 * CHECK * 2.0);
    for x in columns.clone() {
        ink.rect(x, -12.0, CHECK, HEIGHT + 24.0, single);
    }
    for i in -1..5 {
        let y = i as f32 * CHECK * 2.0 + slid % (CHECK * 2.0);
        ink.rect(-12.0, y, WIDTH + 24.0, CHECK, single);
        for x in columns.clone() {
            ink.rect(x, y, CHECK, CHECK, double);
        }
    }
}

/// The scalloped mat that the hero sits on.
fn mat(ink: &mut Ink, middle: Vec2, scale: f32, turn: f32) {
    for i in 0..22 {
        let way = Vec2::from_angle(i as f32 / 22.0 * std::f32::consts::TAU + turn);
        ink.circle(middle + way * 236.0 * scale, 30.0 * scale, TEAL);
    }
    ink.circle(middle, 240.0 * scale, TEAL);
    ink.ring(middle, 222.0 * scale, 5.0 * scale, MINT);
}

pub fn title(ink: &mut Ink, time: f32) {
    gingham(ink, hex(0xffe9b0), hex(0xffb84d), time * 24.0);

    // A plate-sized mat behind the hero.
    let hero = vec2(868.0, 372.0 + 8.0 * (time * 1.8).sin());
    mat(ink, vec2(868.0, 372.0), 1.0, time * 0.05);

    parade(ink, time);

    let sway = 0.10 * (time * 1.3).sin();
    let place = Place::new(hero)
        .turned(0.05 * (time * 1.1).sin())
        .scaled(2.75, 2.75 * (1.0 + 0.012 * (time * 3.6).sin()));
    let mood = if time % 5.0 > 3.9 {
        Mood::Joy
    } else {
        Mood::Happy
    };
    let pose = Pose {
        mood,
        look: vec2((time * 0.9).sin(), 0.7),
        pile: &FEAST,
        lean: sway,
        mended: false,
    };
    plate(&mut Pen::with(ink, place), &pose);

    name(ink, time);
}

/// Treats come down on the right and are binned; vegetables look on from the left.
fn parade(ink: &mut Ink, time: f32) {
    let lanes = [
        (1132.0, Kind::Chocolate, 0.0),
        (1216.0, Kind::IceCream, 1.7),
        (1172.0, Kind::Doughnut, 3.3),
    ];
    for (x, kind, late) in lanes {
        let beat = (time + late) % 5.0;
        let meet = vec2(x, 250.0);
        if beat < 2.0 {
            let y = -60.0 + (meet.y + 60.0) * beat / 2.0;
            let turn = if kind == Kind::Doughnut {
                -time * 2.5
            } else {
                0.12 * (time * 6.0).sin()
            };
            let place = Place::new(vec2(x, y)).turned(turn).scaled(1.15, 1.15);
            foods::food(
                &mut Pen::with(ink, place),
                kind,
                Mood::Cheeky,
                vec2(-0.5, -1.0),
                0.0,
            );
            let up = 660.0 - (660.0 - meet.y) * beat / 2.0;
            let place = Place::new(vec2(x, up)).scaled(1.5, 1.5);
            foods::bin(&mut Pen::with(ink, place), 1.0, Mood::Happy);
        } else if beat < 3.0 {
            let t = beat - 2.0;
            let gulp = 1.0 + 0.5 * (-t * 9.0).exp();
            let place = Place::new(meet + vec2(0.0, 420.0 * t * t - 150.0 * t))
                .turned(0.25 * (t * 26.0).sin())
                .scaled(2.0 * gulp, 2.0 / gulp);
            foods::bin(
                &mut Pen::with(ink, place),
                (1.0 - t * 14.0).max(0.0),
                Mood::Joy,
            );
            for i in 0..if t < 0.7 { 6 } else { 0 } {
                let way = Vec2::from_angle(i as f32 * 1.047) * (40.0 + 80.0 * t);
                star(&mut Pen::new(ink, meet + way), 12.0 * (1.0 - t));
            }
        }
    }
}

/// The game's name in fat round letters, each hopping in its turn.
fn name(ink: &mut Ink, time: f32) {
    let words = [("CLEAN", 74.0, 184.0, WHITE), ("PLATE", 96.0, 318.0, SUN)];
    let mut count = 0.0;
    for (word, left, foot, colour) in words {
        let mut x = left;
        for letter in word.chars() {
            let hop = 7.0 * (time * 2.6 - count * 0.55).sin();
            let tilt = 0.05 * (time * 1.7 + count * 2.1).sin();
            let place = Place::new(vec2(x, foot + hop))
                .turned(tilt)
                .scaled(1.12, 1.12);
            let strokes = strokes(letter);
            let mut pen = Pen::with(ink, place);
            for (drop, width, colour) in [(-6.0, 41.0, INK), (0.0, 41.0, INK), (0.0, 25.0, colour)]
            {
                let mut pen = pen.within(vec2(0.0, drop), 1.0, 0.0);
                for stroke in &strokes {
                    // Straight strokes meet at sharp corners, which bars round off.
                    if stroke.len() > 4 {
                        pen.curve(stroke, width, colour);
                        continue;
                    }
                    for ends in stroke.windows(2) {
                        pen.parts(&[Part::Bar(ends[0], ends[1], width, colour)]);
                    }
                }
            }
            x += 94.0;
            count += 1.0;
        }
    }
}

/// The strokes of one of the name's letters, in a box 56 wide and 100 tall, with y up.
fn strokes(letter: char) -> Vec<Vec<Vec2>> {
    let arc = |middle: Vec2, radii: Vec2, from: f32, to: f32| -> Vec<Vec2> {
        (0..=18)
            .map(|i| middle + Vec2::from_angle(from + (to - from) * i as f32 / 18.0) * radii)
            .collect()
    };
    let line = |points: &[(f32, f32)]| points.iter().map(|&point| point.into()).collect();
    let spine = line(&[(5.0, 10.0), (5.0, 88.0)]);
    match letter {
        'C' => vec![arc(vec2(30.0, 49.0), vec2(26.0, 39.0), 0.85, 5.43)],
        'L' => vec![spine, line(&[(5.0, 10.0), (50.0, 10.0)])],
        'E' => vec![
            spine,
            line(&[(5.0, 88.0), (49.0, 88.0)]),
            line(&[(5.0, 49.0), (42.0, 49.0)]),
            line(&[(5.0, 10.0), (49.0, 10.0)]),
        ],
        'A' => vec![
            line(&[(2.0, 10.0), (28.0, 88.0), (54.0, 10.0)]),
            line(&[(13.0, 33.0), (43.0, 33.0)]),
            // The strokes are so fat that only a pinhole would be left; this fills it.
            line(&[(28.0, 62.0), (28.0, 40.0)]),
        ],
        'N' => vec![line(&[
            (5.0, 10.0),
            (5.0, 88.0),
            (51.0, 10.0),
            (51.0, 88.0),
        ])],
        'P' => vec![
            spine,
            line(&[(5.0, 88.0), (28.0, 88.0)]),
            arc(vec2(28.0, 65.0), vec2(23.0, 23.0), 1.571, -1.571),
            line(&[(28.0, 42.0), (5.0, 42.0)]),
        ],
        _ => vec![
            line(&[(1.0, 88.0), (55.0, 88.0)]),
            line(&[(28.0, 88.0), (28.0, 10.0)]),
        ],
    }
}

/// Bunting along the top of the picture.
fn bunting(ink: &mut Ink, time: f32) {
    let sag = |x: f32| 26.0 + 44.0 * (x / 213.4 * std::f32::consts::PI).sin().abs();
    let cord: Vec<Vec2> = (0..=48)
        .map(|i| vec2(i as f32 * 27.0, sag(i as f32 * 27.0)))
        .collect();
    ink.stroke(&cord, 5.0, INK, false);
    for i in 0..19 {
        let x = 24.0 + i as f32 * 68.5;
        let flag = [vec2(0.0, -40.0), vec2(20.0, -2.0), vec2(-20.0, -2.0)];
        let turn = 0.12 * (time * 2.0 + i as f32).sin();
        let mut pen = Pen::with(ink, Place::new(vec2(x, sag(x))).turned(turn));
        pen.figure(&[Part::Slab(&flag, 2.0, SWEETS[i % SWEETS.len()])]);
    }
}

pub fn won(ink: &mut Ink, letters: &Lettering, tally: &Tally, score: u32, age: f32) {
    gingham(ink, hex(0xffdbe8), hex(0xff9dc4), age * 16.0);
    bunting(ink, age);

    // Confetti that never lands.
    for i in 0..60 {
        let speed = 70.0 + 80.0 * hash(1, i);
        let y = (hash(2, i) * 700.0 + age * speed) % 700.0 - 30.0;
        let x = hash(3, i) * WIDTH + 22.0 * (age * 2.0 + i as f32).sin();
        let turn = age * (2.0 + 3.0 * hash(4, i)) + i as f32;
        let mut pen = Pen::with(ink, Place::new(vec2(x, y)).turned(turn));
        let colour = SWEETS[i as usize % SWEETS.len()];
        pen.figure_with(&[bar((-6.0, 0.0), (6.0, 0.0), 7.0, colour)], 2.0);
    }

    // Friends dance on either side: the treats are sorry, and have come to the party.
    let friends = [
        (622.0, Kind::Broccoli),
        (738.0, Kind::Chocolate),
        (1072.0, Kind::IceCream),
        (1184.0, Kind::Carrot),
    ];
    for (i, (x, kind)) in friends.into_iter().enumerate() {
        let beat = age * 6.0 + i as f32 * 1.4;
        let hop = 30.0 * beat.sin().abs();
        let squash = 0.1 * (beat * 2.0).cos();
        let at = vec2(x, 520.0 - hop);
        ink.ellipse(vec2(x, 572.0), vec2(44.0, 11.0), fade(INK, 0.18));
        let place = Place::new(at)
            .turned(0.16 * beat.cos())
            .scaled(1.6 * (1.0 + squash), 1.6 * (1.0 - squash));
        foods::food(&mut Pen::with(ink, place), kind, Mood::Joy, Vec2::ZERO, 0.0);
    }

    let hero = vec2(905.0, 372.0 - 14.0 * (age * 6.0).sin().abs());
    let place = Place::new(hero)
        .turned(0.07 * (age * 3.0).sin())
        .scaled(2.15, 2.15);
    let mut pen = Pen::with(ink, place);
    let pose = Pose {
        mood: Mood::Joy,
        ..Pose::default()
    };
    plate(&mut pen, &pose);
    crown(&mut pen.within(vec2(0.0, 50.0), 1.0, 0.0));
    for i in 0..5 {
        let turn = 0.5 + i as f32 * 0.55;
        let twinkle = 13.0 + 6.0 * (age * 7.0 + i as f32 * 2.0).sin();
        let at = vec2(905.0, 350.0) + Vec2::from_angle(-turn) * vec2(215.0, 190.0);
        star(&mut Pen::new(ink, at), twinkle);
    }

    result(ink, letters, "CLEAN PLATE!", LEAF, tally, score, age);
}

fn crown(pen: &mut Pen) {
    let band = corners(-27.0, 0.0, 27.0, 9.0);
    let spike = |x: f32, tall: f32| [vec2(x - 11.0, 6.0), vec2(x + 11.0, 6.0), vec2(x, tall)];
    let (left, middle, right) = (spike(-20.0, 27.0), spike(0.0, 34.0), spike(20.0, 27.0));
    pen.figure(&[
        Part::Slab(&left, 1.5, SUN),
        Part::Slab(&middle, 1.5, SUN),
        Part::Slab(&right, 1.5, SUN),
        Part::Slab(&band, 2.0, SUN),
        dot(-20.0, 30.0, 4.0, TOMATO),
        dot(0.0, 37.0, 4.0, TOMATO),
        dot(20.0, 30.0, 4.0, TOMATO),
    ]);
    pen.parts(&[
        dot(-15.0, 5.0, 3.0, SKY),
        dot(0.0, 5.0, 3.0, LEAF),
        dot(15.0, 5.0, 3.0, SKY),
    ]);
}

/// Washing up: a bandaged plate in a bowl of bubbles, not at all downhearted.
pub fn lost(ink: &mut Ink, letters: &Lettering, tally: &Tally, score: u32, age: f32) {
    gingham(ink, hex(0xdff3fb), hex(0xa9dcf2), 0.0);
    ink.rect(-12.0, 520.0, WIDTH + 24.0, 220.0, hex(0xf2c890));
    ink.rect(-12.0, 520.0, WIDTH + 24.0, 6.0, INK);

    let middle = vec2(900.0, 440.0);
    // A tap, still running.
    let mut pen = Pen::new(ink, middle);
    pen.figure(&[
        bar((214.0, 20.0), (214.0, 236.0), 28.0, STEEL),
        bar((130.0, 236.0), (214.0, 236.0), 28.0, STEEL),
        bar((130.0, 206.0), (130.0, 236.0), 28.0, STEEL),
        bar((190.0, 268.0), (238.0, 268.0), 15.0, TOMATO),
    ]);
    pen.parts(&[
        bar((208.0, 30.0), (208.0, 230.0), 7.0, STEEL_LIT),
        bar((130.0, 188.0), (130.0, 20.0), 13.0, fade(SKY, 0.75)),
        bar((127.0, 186.0), (127.0, 20.0), 4.0, WHITE),
    ]);

    // Bubbles rise behind the plate, clear of its face.
    for i in 0..9 {
        let life = (age * 0.35 + hash(5, i)) % 1.0;
        let x = 720.0 + 330.0 * hash(6, i) + 16.0 * (age * 2.0 + i as f32).sin();
        let size = (9.0 + 13.0 * hash(7, i)) * pop(life * 5.0);
        let mut pen = Pen::new(ink, vec2(x, 430.0 - 350.0 * life));
        let clear = 1.0 - life;
        pen.parts(&[
            dot(0.0, 0.0, size + 2.5, fade(DEEP, 0.8 * clear)),
            dot(0.0, 0.0, size, fade(hex(0xe4f6ff), clear)),
            oval(
                -size * 0.35,
                size * 0.4,
                size * 0.3,
                size * 0.2,
                fade(WHITE, clear),
            ),
        ]);
    }

    let bob = 6.0 * (age * 1.7).sin();
    let place = Place::new(middle + vec2(-28.0, -112.0 + bob))
        .turned(0.10 * (age * 1.2).sin())
        .scaled(2.0, 2.0);
    let mood = if age % 4.0 > 2.8 {
        Mood::Joy
    } else {
        Mood::Worried
    };
    let pose = Pose {
        mood,
        look: vec2(-0.6, 0.2),
        mended: true,
        ..Pose::default()
    };
    plate(&mut Pen::with(ink, place), &pose);

    // The bowl, with suds heaped along its rim.
    let bowl = [
        vec2(-130.0, -128.0),
        vec2(130.0, -128.0),
        vec2(176.0, 0.0),
        vec2(-176.0, 0.0),
    ];
    let mut pen = Pen::new(ink, middle);
    let suds: Vec<Part> = (0..13)
        .map(|i| {
            let x = -168.0 + 28.0 * i as f32;
            let y = 14.0 + 5.0 * (age * 2.0 + i as f32 * 1.9).sin();
            dot(x, y, 21.0 + 9.0 * hash(8, i), WHITE)
        })
        .collect();
    pen.figure(&suds);
    pen.figure(&[Part::Slab(&bowl, 12.0, TOMATO)]);
    pen.parts(&[
        bar((-172.0, 2.0), (172.0, 2.0), 12.0, mix(TOMATO, WHITE, 0.35)),
        bar(
            (-146.0, -30.0),
            (-124.0, -102.0),
            12.0,
            mix(TOMATO, WHITE, 0.3),
        ),
    ]);
    result(ink, letters, "ALL CRACKED!", DEEP, tally, score, age);
}

/// The card on the left of both endings: what was caught, binned and banked.
fn result(
    ink: &mut Ink,
    letters: &Lettering,
    heading: &str,
    colour: Color,
    tally: &Tally,
    score: u32,
    age: f32,
) {
    let (corner, size) = (vec2(54.0, 104.0), vec2(470.0, 468.0));
    card(ink, corner, size, CREAM);
    let middle = corner.x + size.x / 2.0;
    let mut pen = Pen::new(ink, vec2(middle, corner.y + 42.0));
    let half = size.x / 2.0 + 6.0;
    pen.figure(&[Part::Slab(&corners(-half, -26.0, half, 26.0), 8.0, colour)]);
    let style = Style::new(36.0, WHITE).weight(0.21).spread(0.03).centred();
    label(
        ink,
        letters,
        heading,
        vec2(middle, corner.y + 24.0),
        &style,
        3.5,
    );

    let rows = [
        (Some(Kind::Carrot), tally.caught),
        (None, tally.binned),
        (Some(Kind::Broccoli), tally.banked as u32),
    ];
    for (i, (kind, count)) in rows.into_iter().enumerate() {
        let grow = pop((age - 0.3 - 0.35 * i as f32) * 2.2);
        if age < 0.3 + 0.35 * i as f32 {
            continue;
        }
        let y = corner.y + 134.0 + 82.0 * i as f32;
        let at = vec2(corner.x + 96.0, y);
        match (i, kind) {
            (2, _) => {
                let place = Place::new(at + vec2(0.0, 4.0)).scaled(0.76 * grow, 0.76 * grow);
                foods::lunchbox(&mut Pen::with(ink, place), 0.5, Mood::Joy);
            }
            (_, Some(_)) => {
                for (off, kind) in [(-30.0, Kind::Broccoli), (30.0, Kind::Carrot)] {
                    let place = Place::new(at + vec2(off, 2.0)).scaled(0.76 * grow, 0.76 * grow);
                    foods::food(
                        &mut Pen::with(ink, place),
                        kind,
                        Mood::Happy,
                        Vec2::ZERO,
                        0.0,
                    );
                }
            }
            (_, None) => {
                for off in [-20.0, 20.0] {
                    let place = Place::new(at + vec2(off, 3.0)).scaled(1.35 * grow, 1.35 * grow);
                    foods::bin(&mut Pen::with(ink, place), 0.3, Mood::Joy);
                }
            }
        }
        let words = ["CAUGHT", "BINNED", "BEST PILE"][i];
        let style = Style::new(21.0, mix(INK, CREAM, 0.2))
            .weight(0.19)
            .spread(0.05);
        letters.write(ink, words, vec2(corner.x + 180.0, y - 10.0), &style);
        let style = Style::new(34.0, INK).weight(0.2).right();
        let at = vec2(corner.x + size.x - 28.0, y - 17.0);
        letters.write(ink, &count.to_string(), at, &style);
    }

    let sheets = Sheets {
        letters,
        theme: CleanPlate::THEME,
    };
    let foot = vec2(corner.x + 50.0, corner.y + size.y - 96.0);
    sheets.total(ink, foot, size.x - 100.0, score);
}

/// The plate from the title, close up and large on its mat, to be clear when small.
pub fn icon(ink: &mut Ink) {
    gingham(ink, hex(0xffe9b0), hex(0xffb84d), 20.0);
    let middle = vec2(WIDTH / 2.0, HEIGHT / 2.0);
    mat(ink, middle, 1.3, 0.0);
    let place = Place::new(middle + vec2(0.0, 60.0)).scaled(4.2, 4.2);
    let pose = Pose {
        look: vec2(0.4, 0.7),
        pile: &FEAST,
        ..Pose::default()
    };
    plate(&mut Pen::with(ink, place), &pose);
}
