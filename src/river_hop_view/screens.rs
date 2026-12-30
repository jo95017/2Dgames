//! The title, the endings and the icon: the river from its bank, with the sun behind it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::effects::heart;
use super::kitten::{Mood, Pose, coat_of, curled, face, kitten};
use super::land::pen;
use super::palette::{
    CORAL, GOLD, LEAF, NIGHT, PAPER, Palette, RUBY, SKY, SOOT, TEAL, WHITE, palette,
};
use super::river::{basket, dash, log, pad, turtle};
use crate::river_hop::{BASKETS, FARM_NAMES, FARMS, Hop, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, pressed, raised};
use crate::shared::random::{hash, noise};
use crate::shared::stage::{HEIGHT, WIDTH};

const SUNRISE: [Color; 6] = [
    hex(0xfffbe0),
    hex(0xffe67e),
    hex(0xffb64a),
    hex(0xff7e5c),
    hex(0xd84a7e),
    hex(0x7c2c8c),
];
const SHORE: f32 = 452.0;

/// Rings of sky, two hills with a farm on them, and the river in the foreground.
fn view(ink: &mut Ink, sky: &[Color; 6], colours: &Palette, night: f32, time: f32) {
    let heart = vec2(900.0, 236.0);
    let mut rings = [(0.0, WHITE); 6];
    for (k, colour) in sky.iter().enumerate() {
        rings[k] = (120.0 + 96.0 * k as f32, *colour);
    }
    rings[5].0 = 1_600.0;
    ink.target(heart, &rings);

    let dark = |colour: Color| mix(colour, hex(0x1a1060), night);
    let hill = |ink: &mut Ink, base: f32, tall: f32, seed: u64, colour: Color| {
        let tops: Vec<f32> = (0..=66)
            .map(|k| base - tall * (0.5 + noise(seed, k as f32 / 11.0)))
            .collect();
        ink.skyline(-20.0, 20.0, &tops, |_| (HEIGHT, colour, colour));
    };
    hill(ink, 410.0, 70.0, 31, dark(hex(0x2a8c84)));
    barn(ink, colours, vec2(610.0, 408.0), night);
    hill(ink, 428.0, 34.0, 33, dark(hex(0x1c7058)));

    // The river, darker towards us, with the sky's light down the middle.
    for band in 0..5 {
        let t = band as f32 / 4.0;
        let y = SHORE + 268.0 * (band as f32 / 5.0).powf(1.4);
        let colour = mix(colours.water[3], colours.water[5], t);
        ink.rect(-20.0, y, WIDTH + 40.0, HEIGHT + 20.0 - y, colour);
    }
    for k in 0..40_i64 {
        let chance = |i: i64| hash(41, k * 4 + i);
        let t = chance(0);
        let spread = (chance(1) - 0.5) * (260.0 + 900.0 * t);
        let at = vec2(
            heart.x + spread + 9.0 * (time * 0.7 + k as f32).sin(),
            SHORE + 6.0 + 180.0 * t,
        );
        let half = (12.0 + 34.0 * t) * (0.7 + 0.3 * (time + 5.0 * chance(2)).sin());
        dash(ink, at, half, 1.4 + 2.2 * t, fade(sky[1], 0.85));
    }
}

fn barn(ink: &mut Ink, colours: &Palette, at: Vec2, night: f32) {
    let mut pen = pen(ink, colours, at, 1.0, 1.0);
    let wall = [
        vec2(-50.0, -12.0),
        vec2(50.0, -12.0),
        vec2(50.0, 52.0),
        vec2(34.0, 78.0),
        vec2(0.0, 94.0),
        vec2(-34.0, 78.0),
        vec2(-50.0, 52.0),
    ];
    pen.solid(&wall, mix(RUBY, hex(0x2a1470), night * 0.6));
    let door = [
        vec2(-19.0, -12.0),
        vec2(19.0, -12.0),
        vec2(19.0, 36.0),
        vec2(-19.0, 36.0),
    ];
    let glow = if night > 0.0 { GOLD } else { hex(0x6a1440) };
    pen.flat(&door, glow);
    pen.ribbon(&[door[0], door[2]], |_| 3.0, WHITE);
    pen.ribbon(&[door[1], door[3]], |_| 3.0, WHITE);
    pen.flat(&pen.oval(vec2(0.0, 62.0), vec2(9.0, 9.0)), glow);
    pen.ribbon(
        &[
            vec2(-58.0, 48.0),
            wall[4 + 1],
            wall[4],
            wall[3],
            vec2(58.0, 48.0),
        ],
        |_| 6.0,
        WHITE,
    );
}

pub fn title(ink: &mut Ink, letters: &Lettering, time: f32) {
    let colours = palette(1);
    view(ink, &SUNRISE, colours, 0.0, time);

    // Far off, one kitten hops from pad to pad and back.
    const PADS: usize = 4;
    let place = |k: usize| vec2(470.0 + 82.0 * k as f32, 500.0);
    for k in 0..PADS {
        pad(&mut pen(ink, colours, place(k), 1.0, 1.0), k % 2 == 1);
    }
    let beat = time * 1.25;
    let round = beat as usize % (2 * (PADS - 1));
    let step = |n: usize| if n < PADS { n } else { 2 * (PADS - 1) - n };
    let (from, to) = (step(round), step((round + 1) % (2 * (PADS - 1))));
    let t = ((beat.fract() - 0.62) / 0.38).max(0.0);
    let at =
        place(from).lerp(place(to), t) - vec2(0.0, 8.0 + 44.0 * (t * std::f32::consts::PI).sin());
    let pose = Pose {
        faces: Hop::Right,
        hop: (t > 0.0).then_some(t),
        mood: Mood::Calm,
        time,
    };
    let way = if to > from { 1.0 } else { -1.0 };
    kitten(&mut pen(ink, colours, at, way, 0.92), coat_of(1), &pose);

    // Close to, the one who is waiting to go home.
    let bob = 3.0 * (time * 1.3).sin();
    log(
        &mut pen(ink, colours, vec2(985.0, 618.0 + bob), 1.0, 2.3),
        268.0,
        3,
    );
    let pose = Pose::sitting(Mood::Calm, time);
    let at = vec2(925.0, 566.0 + bob);
    ink.ellipse(at + vec2(14.0, -2.0), vec2(108.0, 15.0), fade(SOOT, 0.35));
    kitten(&mut pen(ink, colours, at, 1.0, 4.7), coat_of(0), &pose);
    let at = vec2(1_186.0, 612.0 + 4.0 * (time * 1.5).sin());
    turtle(&mut pen(ink, colours, at, -1.0, 2.7), 0.0, SKY, time);

    for (text, y, colour) in [("RIVER", 44.0, GOLD), ("HOP", 168.0, WHITE)] {
        let style = Style::new(106.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 500.0);
const SHEET_MIDDLE: f32 = SHEET.x + SHEET_SIZE.x / 2.0;

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(SHEET_MIDDLE, y), &style, pressed());
    }
}

const NIGHTFALL: [Color; 6] = [
    hex(0xfffce4),
    hex(0xffe9a2),
    hex(0x8a80e0),
    hex(0x5448b8),
    hex(0x342890),
    hex(0x1c1262),
];

/// Every kitten on the bank by moonlight, glad to be home.
pub fn won(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let colours = palette(FARMS);
    view(ink, &NIGHTFALL, colours, 0.45, age);
    for k in 0..BASKETS {
        let hop = (age * 5.0 + 1.3 * k as f32).sin().max(0.0);
        let front = k % 2 == 0;
        let foot = vec2(636.0 + 136.0 * k as f32, if front { 606.0 } else { 540.0 });
        pad(
            &mut pen(ink, colours, foot + vec2(0.0, 18.0), 1.0, 2.1),
            false,
        );
        let at = foot - vec2(0.0, 26.0 * hop);
        let pose = Pose::sitting(Mood::Glad, age + k as f32);
        kitten(&mut pen(ink, colours, at, 1.0, 2.0), coat_of(k), &pose);
    }
    for k in 0..16_i64 {
        let chance = |i: i64| hash(43, k * 4 + i);
        let rise = (chance(0) + age * (0.07 + 0.06 * chance(1))) % 1.0;
        let at = vec2(
            570.0 + 700.0 * chance(2) + 14.0 * (age + k as f32).sin(),
            620.0 - 640.0 * rise,
        );
        let colour = [CORAL, GOLD, TEAL, WHITE, LEAF][k as usize % 5];
        heart(ink, at, 9.0 + 6.0 * chance(3), colour);
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    sheet(
        ink,
        letters,
        &[
            ("EVERY KITTEN", 96.0, 42.0, CORAL),
            ("IS HOME", 160.0, 42.0, CORAL),
            ("ALL FIVE FARMS CROSSED", 246.0, 20.0, PAPER),
            ("SCORE", 310.0, 18.0, SKY),
            (&shown.to_string(), 340.0, 56.0, PAPER),
            (&format!("LIVES LEFT {}", world.lives), 446.0, 22.0, PAPER),
        ],
    );
}

/// A kitten asleep in its basket: enough hopping for today.
pub fn lost(ink: &mut Ink, letters: &Lettering, world: &World, age: f32) {
    let colours = palette(1);
    view(ink, &SUNRISE, colours, 0.0, age);
    let bob = 2.0 * (age * 1.2).sin();
    let at = vec2(925.0, 566.0 + bob);
    let mut pen = pen(ink, colours, at, 1.0, 4.4);
    basket(&mut pen, false);
    pen.place.at.y -= 40.0;
    curled(&mut pen, coat_of(world.farm - 1), age);
    pen.place.at.y += 40.0;
    basket(&mut pen, true);
    for k in 0..3 {
        let t = (age * 0.3 + k as f32 / 3.0).fract();
        let style = Style::new(18.0 + 26.0 * t, fade(WHITE, (1.0 - t) * 0.95)).weight(0.2);
        let place = vec2(
            1_020.0 + 80.0 * t + 8.0 * (t * 9.0).sin(),
            440.0 - 190.0 * t,
        );
        letters.write(ink, "Z", place, &style);
    }

    let home = world.home.iter().filter(|&&home| home).count() + (world.farm - 1) * BASKETS;
    let kittens = format!("KITTENS HOME {home} OF {}", BASKETS * FARMS);
    sheet(
        ink,
        letters,
        &[
            ("GOOD", 96.0, 50.0, CORAL),
            ("HOPPING", 164.0, 50.0, CORAL),
            (&kittens, 254.0, 22.0, PAPER),
            (FARM_NAMES[world.farm - 1], 292.0, 22.0, PAPER),
            ("SCORE", 352.0, 18.0, SKY),
            (&world.score.to_string(), 382.0, 56.0, PAPER),
        ],
    );
}

/// A kitten's face against the sun, large enough to know at a glance.
pub fn icon(ink: &mut Ink) {
    let colours = palette(1);
    ink.target(
        vec2(640.0, 330.0),
        &[
            (250.0, SUNRISE[1]),
            (330.0, SUNRISE[2]),
            (410.0, colours.water[2]),
            (900.0, colours.water[4]),
        ],
    );
    let mut pen = pen(ink, colours, vec2(640.0, 400.0), 1.0, 11.6);
    face(
        &mut pen,
        coat_of(0),
        vec2(0.0, -2.0),
        &Pose::sitting(Mood::Calm, 1.0),
    );
}
