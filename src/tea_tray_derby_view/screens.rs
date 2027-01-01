//! The title, the endings and the icon.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::goose::{Spirits, commentator, walker};
use super::kitten::{self, Mood, Paws, Pose, RIM, YOU};
use super::palette::{
    COCOA, CORAL, GOLD, MINT, Mountain, NIGHT, PAPER, RUBY, SKY, SOOT, WHITE, WOOD, mountain, pen,
};
use super::riders::{order, star};
use super::{crowd, props, things};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::nest::Nest;
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::{hash, noise};
use crate::shared::stage::HEIGHT;
use crate::tea_tray_derby::{RUNS, World};

const DAWN: [Color; 6] = [
    hex(0xfffbe0),
    hex(0xffe98a),
    hex(0xffc04c),
    hex(0xff8c5c),
    hex(0xe8568c),
    hex(0x8a3aa8),
];
const DUSK: [Color; 6] = [
    hex(0xfff6d0),
    hex(0xffd478),
    hex(0xf08a70),
    hex(0xa84e98),
    hex(0x5c3498),
    hex(0x2c1c70),
];
const NORTHERN: [Color; 6] = [
    hex(0xf4ffe0),
    hex(0xa0f4b0),
    hex(0x34c49c),
    hex(0x148890),
    hex(0x105070),
    hex(0x0c2a50),
];

fn rings(ink: &mut Ink, at: Vec2, sky: &[Color; 6]) {
    let mut rings = [(0.0, WHITE); 6];
    for (k, colour) in sky.iter().enumerate() {
        rings[k] = (84.0 + 104.0 * k as f32, *colour);
    }
    rings[5].0 = 1_600.0;
    ink.target(at, &rings);
}

/// A peak with its snow in the light on one side and in the shade on the other.
fn peak(ink: &mut Ink, top: Vec2, wide: f32, foot: f32, colours: [Color; 2], seed: i64) {
    let tall = foot - top.y;
    let side = |way: f32, colour: Color, ink: &mut Ink| {
        let jag = |k: i64| 0.1 * (hash(seed as u64, k) - 0.5) * wide;
        let edge = [
            top,
            top + vec2(way * wide * 0.3 + jag(1), tall * 0.34),
            top + vec2(way * wide * 0.62 + jag(2), tall * 0.62),
            top + vec2(way * wide, tall),
        ];
        let inner = [
            vec2(top.x + 0.12 * wide, foot),
            top + vec2(0.1 * wide, tall * 0.5),
            top + vec2(-0.04 * wide, tall * 0.24),
        ];
        for k in 0..3 {
            let a = [top, inner[2], inner[1], inner[0]];
            ink.convex(&[edge[k], edge[k + 1], a[k + 1], a[k]], colour);
        }
    };
    side(1.0, colours[1], ink);
    side(-1.0, colours[0], ink);
}

/// A rope of flags from one side of the picture to the other.
fn garland(ink: &mut Ink, from: Vec2, to: Vec2, sag: f32, colours: &[Color; 3], time: f32) {
    const SPANS: usize = 4;
    let at = |k: usize| {
        let t = k as f32 / SPANS as f32;
        let sway = 2.0 * (time * 1.4 + k as f32).sin();
        from.lerp(to, t) + vec2(0.0, sag * (t * PI).sin() + sway)
    };
    for k in 0..SPANS {
        things::bunting(ink, at(k), at(k + 1), 8.0, colours, k * 4);
    }
}

/// The course as it comes down out of the distance, from `far` to the foot of the picture.
fn slope(ink: &mut Ink, mountain: &Mountain, far: Vec2, near: [f32; 2]) {
    const ROWS: usize = 14;
    let at = |t: f32, x: f32| {
        // It swings from side to side on its way.
        let bend = 130.0 * (t * 5.2).sin() * (1.0 - t) * t.sqrt() * 2.0;
        vec2(
            far.x + (x - far.x) * t.powf(1.7) + bend,
            far.y + (HEIGHT + 30.0 - far.y) * t,
        )
    };
    let band = |ink: &mut Ink, grow: f32, colour: Color| {
        for k in 0..ROWS {
            let (t, u) = (k as f32 / ROWS as f32, (k + 1) as f32 / ROWS as f32);
            let wide = |t: f32| grow * (0.08 + t);
            let corners = [
                at(t, near[0]) - vec2(wide(t), 0.0),
                at(t, near[1]) + vec2(wide(t), 0.0),
                at(u, near[1]) + vec2(wide(u), 0.0),
                at(u, near[0]) - vec2(wide(u), 0.0),
            ];
            ink.convex(&corners, colour);
            // Meets the one before it.
            ink.hard = true;
            ink.convex(
                &[
                    corners[0] - vec2(0.0, 1.0),
                    corners[1] - vec2(0.0, 1.0),
                    corners[1] + vec2(0.0, 1.0),
                    corners[0] + vec2(0.0, 1.0),
                ],
                colour,
            );
            ink.hard = false;
        }
    };
    band(ink, 330.0, mountain.bands[1]);
    band(ink, 180.0, mountain.bands[0]);
    band(ink, 24.0, mountain.heap[1]);
    band(ink, 0.0, mountain.piste[0]);
}

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    let hill = mountain(1);
    rings(ink, vec2(930.0, 190.0), &DAWN);
    peak(
        ink,
        vec2(330.0, 190.0),
        420.0,
        560.0,
        [hex(0xf8b4c8), hex(0xa858b8)],
        3,
    );
    peak(
        ink,
        vec2(1_190.0, 130.0),
        400.0,
        560.0,
        [hex(0xffc8b8), hex(0xb85cb0)],
        5,
    );
    peak(
        ink,
        vec2(800.0, 96.0),
        520.0,
        600.0,
        [hex(0xfff2e8), hex(0x9488e4)],
        4,
    );
    let crest: Vec<f32> = (0..=66)
        .map(|k| 372.0 - 46.0 * noise(12, k as f32 / 12.0))
        .collect();
    ink.skyline(-20.0, 20.0, &crest, |_| {
        (HEIGHT + 20.0, hill.bands[2], hill.bands[2])
    });
    slope(ink, hill, vec2(800.0, 338.0), [330.0, 1_330.0]);

    for (x, y, prop, size) in [(1_178.0, 374.0, props::STALL, 0.5), (570.0, 392.0, 0, 0.5)] {
        props::draw(&mut pen(ink, hill.light, vec2(x, y), size), 1, prop, time);
    }
    for k in 0..9 {
        let at = vec2(1_160.0 + 15.0 * (k % 2) as f32, 380.0 + 26.0 * k as f32);
        let x = at.x + 11.0 * k as f32;
        fan(ink, hill, vec2(x, at.y), 0.55 + 0.075 * k as f32, k, time);
    }

    // The others, each in its own way, and always gaining.
    let sway = |k: f32| 14.0 * (time * 0.9 + k * 1.9).sin();
    for (who, x, y, size, mood) in [
        (0, 706.0, 396.0, 1.0, Mood::Sleepy),
        (1, 1_050.0, 412.0, 1.2, Mood::Snooty),
        (3, 656.0, 512.0, 1.75, Mood::Glee),
        (2, 1_094.0, 520.0, 1.85, Mood::Gritted),
    ] {
        let at = vec2(
            x + sway(who as f32) * size * 0.6,
            y + 3.0 * (time * 8.0 + who as f32).sin().abs(),
        );
        ink.ellipse(
            at + vec2(5.0, 2.0) * size,
            vec2(23.0, 14.0) * size,
            fade(hill.bands[2], 0.5),
        );
        let mut pen = pen(ink, hill.light, at, size);
        pen.place.angle = -0.05 * (time * 0.9 + who as f32 * 1.9).cos();
        kitten::rider(
            &mut pen,
            who,
            &Pose {
                wind: 0.8,
                ..Pose::still(mood, time)
            },
            RIM,
        );
    }

    // Marmalade, off a ramp and over our heads.
    let bob = 9.0 * (time * 1.5).sin();
    let at = vec2(890.0, 545.0 + bob);
    ink.ellipse(
        vec2(896.0, 612.0),
        vec2(112.0, 20.0) * (1.0 + bob / 90.0),
        fade(hill.bands[2], 0.45),
    );
    let mut flier = pen(ink, hill.light, at, 4.25);
    flier.place.angle = 0.07 + 0.03 * (time * 1.1).sin();
    let pose = Pose {
        paws: Paws::Up,
        wind: 1.0,
        look: vec2(-0.1, -0.2),
        ..Pose::still(Mood::Glee, time)
    };
    kitten::rider(&mut flier, YOU, &pose, SOOT);

    // Somebody's aunt, who was only out for a walk.
    let at = vec2(1_196.0 + 9.0 * (time * 0.8).sin(), 606.0);
    ink.ellipse(
        at + vec2(6.0, 4.0),
        vec2(62.0, 15.0),
        fade(hill.bands[2], 0.45),
    );
    let mut aunt = pen(ink, hill.light, at, 2.7);
    aunt.place.scale.x *= -1.0;
    walker(&mut aunt, time * 2.2, 0.0);

    garland(
        ink,
        vec2(-20.0, 8.0),
        vec2(1_300.0, 4.0),
        26.0,
        &hill.bunting,
        time,
    );
    for (text, y, size, colour) in [
        ("TEA TRAY", 62.0, 86.0, GOLD),
        ("DERBY", 172.0, 122.0, WHITE),
    ] {
        let style = Style::new(size, colour).weight(0.22).spread(0.02);
        raised(ink, letters, text, vec2(52.0, y), &style, SOOT);
    }
}

fn fan(ink: &mut Ink, hill: &Mountain, at: Vec2, size: f32, k: usize, time: f32) {
    crowd::fan(
        &mut pen(ink, hill.light, at, size),
        k % crowd::KINDS,
        k * 5 + 1,
        0.5,
        time,
    );
    ink.ellipse(
        at + vec2(0.0, 5.0 * size),
        vec2(19.0, 9.0) * size,
        hill.heap[0],
    );
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 530.0);
const SHEET_MIDDLE: f32 = SHEET.x + SHEET_SIZE.x / 2.0;

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(SHEET_MIDDLE, y), &style, pressed());
    }
}

/// A slow firework: it climbs, opens, and fades.
fn firework(ink: &mut Ink, at: Vec2, age: f32, colour: Color) {
    if !(0.0..2.4).contains(&age) {
        return;
    }
    if age < 0.6 {
        let y = at.y + 260.0 * (1.0 - age / 0.6);
        ink.line(vec2(at.x, y), vec2(at.x, y + 34.0), 4.0, fade(colour, 0.9));
        return;
    }
    let t = (age - 0.6) / 1.8;
    let open = 1.0 - (1.0 - t).powi(3);
    for k in 0..14 {
        let way = Vec2::from_angle(k as f32 / 14.0 * TAU + at.x);
        let long = if k % 2 == 0 { 104.0 } else { 70.0 };
        let fall = vec2(0.0, 34.0 * t * t);
        let (from, to) = (
            at + way * long * open * 0.55 + fall,
            at + way * long * open + fall,
        );
        ink.line(
            from,
            to,
            5.0 * (1.0 - t) + 1.0,
            fade(colour, (1.0 - t * t).min(1.0)),
        );
        ink.circle(to, 5.0 * (1.0 - 0.6 * t), fade(WHITE, 1.0 - t * t));
    }
}

/// Everyone on the steps, with the great cup, and the sky full of fireworks.
pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let hill = mountain(RUNS);
    rings(ink, vec2(905.0, 250.0), &NORTHERN);
    for k in 0..7_i64 {
        let chance = |n: i64| hash(51, k * 4 + n);
        let at = vec2(
            580.0 + 108.0 * ((k * 3) % 7) as f32,
            90.0 + 130.0 * chance(0),
        );
        let colour = [CORAL, GOLD, MINT, SKY, hex(0xff9cf0)][k as usize % 5];
        firework(
            ink,
            at,
            (age + 0.5 - 0.55 * k as f32).rem_euclid(3.9),
            colour,
        );
    }
    peak(
        ink,
        vec2(640.0, 250.0),
        360.0,
        640.0,
        [hex(0x9cf0dc), hex(0x1c7c84)],
        8,
    );
    peak(
        ink,
        vec2(1_210.0, 220.0),
        380.0,
        640.0,
        [hex(0x9cf0dc), hex(0x1c7c84)],
        9,
    );
    let crest: Vec<f32> = (0..=66)
        .map(|k| 498.0 - 22.0 * noise(22, k as f32 / 9.0))
        .collect();
    ink.skyline(-20.0, 20.0, &crest, |_| {
        (HEIGHT + 20.0, hill.piste[0], hill.piste[0])
    });
    for k in 0..11 {
        let at = vec2(584.0 + 66.0 * k as f32, 506.0 + 7.0 * (k % 3) as f32);
        fan(ink, hill, at, 0.9, k, age);
    }

    // The steps. The winner of the derby stands highest, whoever won the last run.
    let others: Vec<usize> = order(world).into_iter().filter(|&who| who != YOU).collect();
    let places = [
        (905.0, 128.0, YOU),
        (752.0, 84.0, others[0]),
        (1_058.0, 62.0, others[1]),
        (632.0, 0.0, others[2]),
        (1_178.0, 0.0, others[3]),
    ];
    for (k, &(x, tall, who)) in places.iter().enumerate().rev() {
        let foot = 604.0;
        if tall > 0.0 {
            let step = [
                vec2(x - 74.0, foot - tall),
                vec2(x + 74.0, foot - tall),
                vec2(x + 74.0, foot + 20.0),
                vec2(x - 74.0, foot + 20.0),
            ];
            ink.convex(&step, [RUBY, hex(0x7a4cd0), hex(0x2660d8)][k.min(2)]);
            ink.rect(x - 78.0, foot - tall - 4.0, 156.0, 12.0, GOLD);
            let number = Style::new(if k == 0 { 48.0 } else { 27.0 }, PAPER)
                .weight(0.22)
                .centred();
            letters.write(
                ink,
                &(k + 1).to_string(),
                vec2(x, foot - tall + if k == 0 { 54.0 } else { 32.0 }),
                &number,
            );
        }
        let hop = (age * 5.0 + 1.3 * k as f32).sin().max(0.0);
        let size = if who == YOU { 3.1 } else { 2.0 };
        let at = vec2(x, foot - tall - 10.0 - 16.0 * hop);
        let mood = match who {
            0 => Mood::Sleepy,
            _ => Mood::Merry,
        };
        kitten::rider(
            &mut pen(ink, hill.light, at, size),
            who,
            &Pose::still(mood, age + k as f32),
            RIM,
        );
    }
    let cup = vec2(905.0 + 104.0, 486.0);
    props::draw(&mut pen(ink, hill.light, cup, 0.66), RUNS, 2, age);
    for k in 0..26_i64 {
        let chance = |i: i64| hash(43, k * 4 + i);
        let fall = (chance(0) + age * (0.1 + 0.08 * chance(1))) % 1.0;
        let at = vec2(
            560.0 + 720.0 * chance(2) + 18.0 * (age + k as f32).sin(),
            640.0 * fall - 10.0,
        );
        chip(ink, at, 11.0, [CORAL, GOLD, MINT, WHITE][k as usize % 4]);
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    sheet(
        ink,
        letters,
        &[
            ("DERBY", 78.0, 50.0, GOLD),
            ("CHAMPION", 142.0, 50.0, GOLD),
            ("EIGHT MOUNTAINS,", 222.0, 19.0, PAPER),
            ("ONE TEA TRAY", 250.0, 19.0, PAPER),
            ("SCORE", 306.0, 18.0, SKY),
            (&shown.to_string(), 336.0, 56.0, PAPER),
            (&format!("TRAYS LEFT {}", world.trays), 418.0, 20.0, PAPER),
        ],
    );
    goose_says(ink, hill, Spirits::Wild, age);
    let words = Style::new(17.0, MINT).weight(0.2).spread(0.02);
    for (k, line) in ["I AM NOT CRYING.", "GEESE JUST DO THIS"]
        .into_iter()
        .enumerate()
    {
        letters.write(ink, line, vec2(204.0, 484.0 + 27.0 * k as f32), &words);
    }
}

/// The commentator, at the foot of the sheet.
fn goose_says(ink: &mut Ink, hill: &Mountain, spirits: Spirits, age: f32) {
    let talk = if age < 2.5 {
        (age * 17.0).sin().abs()
    } else {
        0.15
    };
    commentator(
        &mut pen(ink, hill.light, vec2(124.0, 556.0), 1.22),
        spirits,
        talk,
        age,
    );
}

/// Cross, damp, wrapped up warm, and wearing what is left of the last tray.
pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let hill = mountain(5);
    rings(ink, vec2(960.0, 330.0), &DUSK);
    peak(
        ink,
        vec2(660.0, 190.0),
        380.0,
        600.0,
        [hex(0xf8b0a8), hex(0x7c4098)],
        13,
    );
    peak(
        ink,
        vec2(1_230.0, 150.0),
        420.0,
        600.0,
        [hex(0xf8b0a8), hex(0x7c4098)],
        14,
    );
    let crest: Vec<f32> = (0..=66)
        .map(|k| 486.0 - 30.0 * noise(31, k as f32 / 12.0))
        .collect();
    ink.skyline(-20.0, 20.0, &crest, |_| {
        (HEIGHT + 20.0, hill.heap[0], hill.heap[0])
    });
    props::draw(
        &mut pen(ink, hill.light, vec2(1_120.0, 520.0), 1.7),
        5,
        props::STALL,
        age,
    );
    fan(ink, hill, vec2(634.0, 528.0), 1.4, 4, age * 0.4);

    let at = vec2(860.0, 584.0);
    ink.ellipse(
        at + vec2(16.0, 6.0),
        vec2(150.0, 26.0),
        fade(hill.bands[2], 0.4),
    );
    let mut figure = pen(ink, hill.light, at, 4.9);
    let pose = Pose {
        look: vec2(0.5, -0.4),
        ..Pose::still(Mood::Cross, age)
    };
    kitten::kitten(&mut figure, YOU, &pose, SOOT);
    // A blanket, tucked in all round.
    let wrap = [
        vec2(-22.0, -2.0),
        vec2(-23.0, 10.0),
        vec2(-13.0, 21.0),
        vec2(0.0, 13.0),
        vec2(13.0, 21.0),
        vec2(23.0, 10.0),
        vec2(22.0, -2.0),
    ];
    figure.solid(
        &[wrap[0], wrap[1], wrap[2], wrap[3], vec2(0.0, -3.0)],
        hex(0x2660d8),
    );
    figure.solid(
        &[wrap[6], wrap[5], wrap[4], wrap[3], vec2(0.0, -3.0)],
        hex(0x2660d8),
    );
    for side in [-1.0, 1.0] {
        for x in [7.0, 14.5] {
            figure.ribbon(&[vec2(x * side, 17.0), vec2(x * side, -2.0)], |_| 1.8, GOLD);
        }
    }
    // Cocoa, which helps.
    figure.cut(&[(-7.0, 1.0), (7.0, 1.0), (7.6, 13.0), (-7.6, 13.0)], RUBY);
    figure.dot(vec2(0.0, 13.0), vec2(7.6, 1.9), COCOA);
    for side in [-1.0, 1.0] {
        figure.ball(vec2(8.0 * side, 6.0), vec2(4.4, 4.0), hex(0xfff0d2));
    }
    for k in 0..3 {
        let t = (age * 0.3 + k as f32 / 3.0).fract();
        let puff = vec2(4.0 * (t * 7.0 + k as f32 * 2.0).sin(), 16.0 + 13.0 * t);
        figure.dot(
            puff,
            Vec2::splat(1.4 + 2.0 * t),
            fade(WHITE, 0.8 * (1.0 - t)),
        );
    }
    // The tray has kept the shape of whatever it hit.
    figure.within(vec2(1.0, 62.0), 0.1, Vec2::ONE, |pen| {
        kitten::tray(pen, YOU);
        pen.plain(
            &[(-12.0, 9.6), (-5.0, 2.0), (-9.0, -4.0), (-17.0, 6.0)],
            mix(RUBY, SOOT, 0.5),
        );
        pen.plain(
            &[(8.0, 11.8), (12.0, 4.0), (19.0, 7.4)],
            mix(hill.heap[1], hill.bands[1], 0.4),
        );
    });
    for (x, turn) in [(742.0, 0.3), (1_000.0, -0.2)] {
        let mut pen = pen(ink, hill.light, vec2(x, 590.0), 1.9);
        pen.place.angle = turn;
        kitten::tray(&mut pen, YOU);
        pen.line(
            &[(-6.0, 10.0), (-1.0, 3.0), (-5.0, -2.0), (2.0, -10.0)],
            2.0,
            mix(WOOD, SOOT, 0.7),
        );
    }
    for k in 0..3 {
        let turn = age * 1.6 + TAU * k as f32 / 3.0;
        let place = at + vec2(turn.cos() * 128.0, -340.0 + 16.0 * turn.sin());
        star(&mut pen(ink, hill.light, place, 1.0), Vec2::ZERO, 11.0, age);
    }

    let run = format!("RUN {} OF {RUNS}", world.number);
    sheet(
        ink,
        letters,
        &[
            ("OUT OF", 78.0, 50.0, CORAL),
            ("TEA TRAYS", 142.0, 50.0, CORAL),
            (&run, 222.0, 19.0, PAPER),
            (mountain(world.number).name, 250.0, 19.0, PAPER),
            ("SCORE", 306.0, 18.0, SKY),
            (&world.score.to_string(), 336.0, 56.0, PAPER),
        ],
    );
    goose_says(ink, hill, Spirits::Aghast, age);
    let words = Style::new(17.0, GOLD).weight(0.2).spread(0.02);
    for (k, line) in ["THE COCOA IS ON ME.", "I SPILT IT"]
        .into_iter()
        .enumerate()
    {
        letters.write(ink, line, vec2(204.0, 484.0 + 27.0 * k as f32), &words);
    }
}

/// Marmalade coming straight at us, large enough to know at a glance.
pub fn icon(ink: &mut Ink) {
    let hill = mountain(1);
    ink.target(
        vec2(640.0, 300.0),
        &[
            (190.0, DAWN[1]),
            (280.0, DAWN[2]),
            (372.0, DAWN[3]),
            (460.0, DAWN[4]),
            (900.0, DAWN[5]),
        ],
    );
    ink.convex(
        &[
            vec2(200.0, 560.0),
            vec2(1_080.0, 470.0),
            vec2(1_080.0, 760.0),
            vec2(200.0, 760.0),
        ],
        hill.bands[0],
    );
    ink.convex(
        &[
            vec2(200.0, 640.0),
            vec2(1_080.0, 560.0),
            vec2(1_080.0, 760.0),
            vec2(200.0, 760.0),
        ],
        hill.piste[0],
    );
    let mut pen = pen(ink, hill.light, vec2(640.0, 572.0), 7.9);
    pen.place.angle = 0.08;
    let pose = Pose {
        paws: Paws::Up,
        ..Pose::still(Mood::Glee, 1.0)
    };
    kitten::rider(&mut pen, YOU, &pose, SOOT);
}
