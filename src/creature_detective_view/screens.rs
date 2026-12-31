//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::desk::fit;
use super::detective::{Droop, Feel, droop, figure, wren};
use super::game::Props;
use super::office::{GOLD, NIGHT, desk, glass, lamp, night, window};
use super::pictures::kit::{CREAM, DARK, Temper, iris};
use super::wall::{framed, gaze};
use crate::creature_detective::{CASES, World, facts};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::hash;

fn animal(species: &str) -> usize {
    let mut all = facts::animals().iter();
    all.position(|animal| animal.species == species)
        .unwrap_or(0)
}

/// The great window, which is the wall.
pub fn outside(ink: &mut Ink, props: &Props) {
    let print = props.nights.get_or_init(|| {
        Print::new(1.5, |ink| {
            night(
                ink,
                vec2(-20.0, -20.0),
                vec2(1_320.0, 640.0),
                vec2(830.0, 236.0),
                206.0,
            );
            window(ink, vec2(8.0, 8.0), vec2(1_264.0, 560.0), (5, 2));
        })
    });
    ink.print(print);
}

struct Photo(&'static str, Vec2, f32, f32);

/// Portraits that hang about the window.
fn photos(
    ink: &mut Ink,
    props: &Props,
    photos: &[Photo],
    temper: Temper,
    watched: Vec2,
    time: f32,
) {
    for Photo(species, at, wide, tilt) in photos {
        let sway = 0.02 * (time * 1.3 + at.x).sin();
        framed(
            ink,
            &props.album,
            animal(species),
            *at,
            *wide,
            tilt + sway,
            &gaze(temper, watched, time),
        );
        let pin = *at - vec2(0.0, wide / 2.0 + 4.0);
        ink.circle(pin + vec2(2.0, 3.0), 7.0, fade(DARK, 0.5));
        ink.circle(pin, 7.0, hex(0xf03058));
        ink.circle(pin - vec2(2.0, 2.4), 2.2, CREAM);
    }
}

pub fn title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    outside(ink, props);
    // Somebody strolls across the roofs, and is followed by every eye in the room.
    let watched = vec2(
        640.0 + 560.0 * (time * 0.5).sin(),
        300.0 + 90.0 * (time * 0.9).cos(),
    );
    photos(
        ink,
        props,
        &[
            Photo("lion", vec2(1_166.0, 124.0), 168.0, 0.05),
            Photo("barn owl", vec2(1_140.0, 330.0), 168.0, -0.07),
            Photo("common frog", vec2(516.0, 330.0), 150.0, 0.06),
        ],
        Temper::Itself,
        watched,
        time,
    );
    let thinks = time % 9.0 > 6.4;
    let dog = Droop {
        feel: if thinks { Feel::Sure } else { Feel::Calm },
        hat: true,
        towards: watched,
        time,
    };
    droop(ink, vec2(830.0, 566.0), 1.42, &dog);
    desk(ink, -20.0, 562.0);
    lamp(ink, vec2(1_122.0, 578.0), 1.0);
    let feel = if thinks { Feel::Yes } else { Feel::Calm };
    wren(ink, vec2(1_010.0, 580.0), 1.5, feel, watched, time);
    glass(ink, vec2(600.0, 570.0), 22.0, true);
    for (text, y, colour) in [("CREATURE", 40.0, CREAM), ("DETECTIVE", 142.0, GOLD)] {
        let style = Style::new(86.0, colour).weight(0.215).narrow(0.9);
        raised(ink, letters, text, vec2(54.0, y), &style, DARK);
    }
    let style = Style::new(15.5, CREAM)
        .weight(0.19)
        .spread(0.05)
        .narrow(0.92);
    letters.write(
        ink,
        "SOMEBODY ON THAT WALL DID IT.",
        vec2(56.0, 250.0),
        &style,
    );
    let ask = match props.badge.name() {
        Some(name) => format!("ASK A GOOD QUESTION, DETECTIVE {name}."),
        None => "ASK A GOOD QUESTION.".to_owned(),
    };
    fit(ink, letters, &ask, vec2(56.0, 276.0), &style, 380.0);
}

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, vec2(36.0, 40.0), vec2(507.0, 510.0), NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour)
            .weight(0.19)
            .spread(0.03)
            .narrow(0.94)
            .centred();
        let wide = letters.width(text, &style);
        let style = style.narrow(0.94 * (455.0 / wide).min(1.0));
        raised(ink, letters, text, vec2(289.5, y), &style, pressed());
    }
}

/// The walls that everybody hangs on at both ends.
const CROWD: [Photo; 6] = [
    Photo("African bush elephant", vec2(660.0, 112.0), 140.0, 0.05),
    Photo("giant panda", vec2(822.0, 104.0), 140.0, -0.04),
    Photo("scarlet macaw", vec2(986.0, 110.0), 140.0, 0.03),
    Photo("European hedgehog", vec2(1_150.0, 118.0), 140.0, -0.06),
    Photo("red kangaroo", vec2(1_194.0, 290.0), 140.0, 0.05),
    Photo("garden snail", vec2(630.0, 288.0), 140.0, -0.05),
];

pub fn won(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    outside(ink, props);
    photos(ink, props, &CROWD, Temper::Glad, vec2(900.0, 400.0), age);
    let dog = Droop {
        feel: Feel::Glad,
        hat: true,
        towards: vec2(640.0, 300.0),
        time: age,
    };
    droop(ink, vec2(900.0, 566.0), 1.25, &dog);
    desk(ink, -20.0, 562.0);
    wren(
        ink,
        vec2(1_110.0, 582.0),
        1.6,
        Feel::Glad,
        vec2(900.0, 300.0),
        age,
    );
    for (k, x) in [610.0, 654.0, 698.0].into_iter().enumerate() {
        glass(ink, vec2(x, 574.0), 15.0, (k as u32) < world.glasses);
    }
    for k in 0..50_i64 {
        let chance = |i: i64| hash(71, k * 5 + i);
        let fall = (chance(0) + age * (0.12 + 0.1 * chance(1))).fract();
        let sway = 20.0 * (age * 2.0 + 6.0 * chance(4)).sin();
        let at = vec2(556.0 + 720.0 * chance(2) + sway, -20.0 + 640.0 * fall);
        let colour = [GOLD, hex(0xff6470), hex(0x6cf0a0), hex(0x84c4ff), CREAM][k as usize % 5];
        chip(ink, at, 9.0 + 9.0 * chance(3), colour);
    }
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let glasses = match world.glasses {
        1 => "ONE GLASS STILL IN ONE PIECE".to_owned(),
        left => format!("{left} GLASSES STILL IN ONE PIECE"),
    };
    let truth = match props.badge.name() {
        Some(name) => format!("IT WAS ALL DETECTIVE {name}"),
        None => "MISS WREN KNOWS THE TRUTH".to_owned(),
    };
    sheet(
        ink,
        letters,
        &[
            ("ALL EIGHT", 92.0, 50.0, GOLD),
            ("CASES CLOSED", 160.0, 50.0, GOLD),
            ("MR DROOP TOOK THE CREDIT", 246.0, 20.0, CREAM),
            (&truth, 280.0, 20.0, CREAM),
            ("SCORE", 334.0, 18.0, hex(0x84c4ff)),
            (&shown.to_string(), 364.0, 56.0, CREAM),
            (&glasses, 460.0, 20.0, CREAM),
        ],
    );
}

/// The animals think it the funniest thing they ever saw.
pub fn lost(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    outside(ink, props);
    photos(
        ink,
        props,
        &CROWD,
        Temper::Glad,
        vec2(900.0, 400.0),
        age * 2.0,
    );
    let watched = vec2(800.0 + 200.0 * (age * 0.8).sin(), 420.0);
    let dog = Droop {
        feel: Feel::Stumped,
        hat: true,
        towards: watched,
        time: age,
    };
    droop(ink, vec2(900.0, 566.0), 1.25, &dog);
    desk(ink, -20.0, 562.0);
    for (k, x) in [610.0, 654.0, 698.0].into_iter().enumerate() {
        glass(ink, vec2(x, 574.0 + 4.0 * (k % 2) as f32), 15.0, false);
    }
    wren(
        ink,
        vec2(1_110.0, 582.0),
        1.6,
        Feel::Calm,
        vec2(900.0, 300.0),
        age,
    );
    let cases = format!("CASES CLOSED: {} OF {CASES}", world.number - 1);
    let more = match props.badge.name() {
        Some(name) => format!("NEXT TIME, DETECTIVE {name}"),
        None => "MISS WREN HAS ORDERED MORE".to_owned(),
    };
    sheet(
        ink,
        letters,
        &[
            ("NOT A GLASS", 92.0, 50.0, hex(0xff8c9c)),
            ("LEFT", 160.0, 50.0, hex(0xff8c9c)),
            (&cases, 246.0, 21.0, CREAM),
            ("THE SUSPECTS HAVE GONE HOME", 282.0, 19.0, CREAM),
            ("SCORE", 340.0, 18.0, hex(0x84c4ff)),
            (&world.score.to_string(), 370.0, 56.0, CREAM),
            (&more, 466.0, 19.0, CREAM),
        ],
    );
}

/// His face in front of the moon, and one eye much too large.
pub fn icon(ink: &mut Ink) {
    let (corner, size) = (vec2(280.0, 0.0), vec2(720.0, 720.0));
    night(ink, corner, size, vec2(640.0, 300.0), 318.0);
    let dog = Droop {
        feel: Feel::Calm,
        hat: true,
        towards: vec2(640.0, 1_000.0),
        time: 1.0,
    };
    droop(ink, vec2(628.0, 838.0), 2.72, &dog);
    // The glass is held up to it.
    let at = vec2(736.0, 350.0);
    let fur = hex(0xb8683c);
    ink.line(at + vec2(80.0, 90.0), at + vec2(196.0, 222.0), 56.0, DARK);
    ink.line(
        at + vec2(80.0, 90.0),
        at + vec2(192.0, 218.0),
        40.0,
        hex(0xd81c4c),
    );
    ink.circle(at, 134.0, DARK);
    ink.circle(at, 126.0, GOLD);
    ink.circle(at, 106.0, mix(fur, hex(0x78c8f0), 0.25));
    let look = iris(hex(0x9c5c28), fur).droop(0.14).frown(-0.1);
    let stare = gaze(Temper::Itself, at + vec2(-60.0, 60.0), 1.0);
    figure(ink, at, Vec2::ONE, &stare, |p| {
        p.eye((0.0, 0.0), 84.0, 84.0, look)
    });
    let gleam = [
        vec2(-92.0, -20.0),
        vec2(-40.0, -84.0),
        vec2(-22.0, -76.0),
        vec2(-80.0, 4.0),
    ];
    ink.convex(&gleam.map(|point| at + point), fade(CREAM, 0.7));
}
