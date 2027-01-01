//! The title, the endings and the icon.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::Props;
use super::beetle::{self, State, beetle};
use super::effects::{leaves, star};
use super::folk::{dance, dancer};
use super::lamp::{Cable, Humour, Lamp, cable, chosen, glove, hint, knot, lamp};
use super::palette::{
    CORAL, GOLD, LINEN, MINT, NIGHT, Nest, PAPER, ROSE, SKY, SOOT, WARM, WHITE, pen,
};
use super::villages::{BEAT, Glow};
use crate::fairy_lights::{VILLAGES, World};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

/// The title goes round: a tangle, a good move, a village alight, and then a fuse.
const ROUND: f32 = 10.0;
const TAKEN: f32 = 1.6;
const PLACED: f32 = 2.8;
const BLOWS: f32 = 8.0;

/// A scene's foot, above the menu's keys and the strip for signing.
const FOOT: f32 = 612.0;

fn shadow(ink: &mut Ink, at: Vec2, wide: f32) {
    ink.ellipse(at, vec2(wide, 11.0), fade(SOOT, 0.45));
}

pub fn title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    let now = time % ROUND;
    let alight = (PLACED..BLOWS).contains(&now);
    let (bad, good) = (vec2(936.0, 420.0), vec2(606.0, 436.0));
    let share = match now {
        t if t < BLOWS => ((t - TAKEN) / (PLACED - TAKEN)).clamp(0.0, 1.0),
        t => 1.0 - ((t - BLOWS - 0.9) / 0.8).clamp(0.0, 1.0),
    };
    let share = share * share * (3.0 - 2.0 * share);
    let places = [
        vec2(668.0, 112.0),
        vec2(1_200.0, 104.0),
        vec2(756.0, 470.0),
        bad.lerp(good, share) - vec2(0.0, 150.0 * (share * PI).sin()),
    ];

    let glow = Glow {
        since: alight.then_some((places[3], now - PLACED)),
        time,
    };
    props.villages[3].draw(ink, &glow);

    const WIRES: [(usize, usize); 4] = [(0, 1), (1, 2), (2, 3), (3, 0)];
    for (k, &(a, b)) in WIRES.iter().enumerate() {
        let look = Cable {
            from: places[a],
            to: places[b],
            glow: if alight {
                ((now - PLACED) / 0.15).min(1.0)
            } else if k % 2 == 0 && now < TAKEN {
                1.0
            } else {
                0.0
            },
            since: now - PLACED,
        };
        cable(ink, &look, time, k);
    }
    let crossed = share < 0.3;
    if crossed {
        // Where the second wire meets the fourth.
        let (a, b, c, d) = (places[1], places[2], places[3], places[0]);
        let t = (c - a).perp_dot(d - c) / (b - a).perp_dot(d - c);
        knot(ink, a.lerp(b, t), 17.0);
    }
    for (k, &at) in places.iter().enumerate() {
        let moving = k == 3 && !alight && share > 0.0;
        let humour = match () {
            () if alight => Humour::Delighted,
            () if moving || now > BLOWS => Humour::Dizzy,
            () if k % 2 == 0 => Humour::Asleep,
            () => Humour::Cross,
        };
        let look = Lamp {
            humour,
            glow: if alight {
                ((now - PLACED) / 0.15).min(1.0)
            } else {
                0.0
            },
            nailed: false,
            kind: [0, 1, 3, 2][k],
            time,
            lean: if moving {
                0.15 * (time * 9.0).sin()
            } else {
                0.0
            },
        };
        lamp(&mut pen(ink, WARM, at, 2.3), &look);
    }
    if now < PLACED + 0.5 {
        let come = (1.0 - now / TAKEN).max(0.0);
        let at = places[3] + vec2(6.0, 34.0) + vec2(120.0, 130.0) * come * come;
        glove(ink, at, (TAKEN - 0.15..PLACED).contains(&now));
    }

    let singed = now > BLOWS;
    let wave = (time * 11.0).sin();
    let pose = Pose {
        mood: match now {
            t if t > BLOWS + 0.3 => Mood::Cross,
            t if t > BLOWS => Mood::Shock,
            _ if alight => Mood::Glad,
            t if t > TAKEN => Mood::Keen,
            _ => Mood::Calm,
        },
        look: vec2(0.9, if now > TAKEN { -0.1 } else { 0.2 }),
        time,
        hands: if alight {
            [
                vec2(58.0, 122.0 + 8.0 * wave),
                vec2(-46.0, 118.0 - 8.0 * wave),
            ]
        } else {
            beetle::REST
        },
    };
    let hop = if alight {
        20.0 * (time / BEAT * PI).sin().abs()
    } else {
        0.0
    };
    shadow(ink, vec2(1_136.0, FOOT), 110.0);
    pen(ink, WARM, vec2(1_136.0, FOOT - hop), 1.86).within(
        Vec2::ZERO,
        0.0,
        vec2(-1.0, 1.0),
        |pen| {
            beetle(pen, &pose, if singed { State::Singed } else { State::Well });
        },
    );
    if alight {
        for (k, x) in [500.0, 640.0, 780.0, 920.0].into_iter().enumerate() {
            let t = ((now - PLACED - 0.5 - 0.1 * k as f32) / 0.5).clamp(0.0, 1.0);
            if t > 0.0 {
                dancer(
                    ink,
                    3,
                    k,
                    vec2(x, FOOT + 4.0 - 60.0 * (t * PI).sin()),
                    0.5 + 0.6 * t,
                    now,
                );
            }
        }
    }
    if (BLOWS..BLOWS + 0.45).contains(&now) {
        let t = (now - BLOWS) / 0.45;
        for k in 0..9 {
            let way = Vec2::from_angle(TAU * k as f32 / 9.0 + 0.3);
            star(
                ink,
                vec2(1_120.0, 420.0) + way * (60.0 + 190.0 * t),
                34.0 * (1.0 - t),
                [GOLD, WHITE, CORAL][k % 3],
            );
        }
    }

    for (text, y, colour) in [("FAIRY", 44.0, GOLD), ("LIGHTS", 166.0, WHITE)] {
        let style = Style::new(100.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 500.0);
const SHEET_MIDDLE: f32 = SHEET.x + SHEET_SIZE.x / 2.0;

fn results(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(SHEET_MIDDLE, y), &style, pressed());
    }
}

/// A string of lamps along a curve, with the firefly in each of them glad or asleep.
fn string(ink: &mut Ink, places: &[Vec2], size: f32, lit: bool, time: f32) {
    for (k, pair) in places.windows(2).enumerate() {
        let look = Cable {
            from: pair[0],
            to: pair[1],
            glow: if lit { 1.0 } else { 0.0 },
            since: 9.0,
        };
        cable(ink, &look, time, k);
    }
    for (k, &at) in places.iter().enumerate() {
        let look = Lamp {
            humour: if lit {
                Humour::Delighted
            } else {
                Humour::Asleep
            },
            glow: if lit { 1.0 } else { 0.0 },
            nailed: false,
            kind: k,
            time,
            lean: 0.07 * (time * 2.0 + k as f32).sin(),
        };
        lamp(&mut pen(ink, WARM, at, size), &look);
    }
}

/// Every lamp in the garden is lit, and the electrician is carried shoulder high.
pub fn won(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    let glow = Glow {
        since: Some((vec2(905.0, 400.0), 2.0 + age)),
        time: age,
    };
    props.villages[2].draw(ink, &glow);
    let places: Vec<Vec2> = (0..6)
        .map(|k| {
            let t = k as f32 / 5.0;
            vec2(
                590.0 + 650.0 * t,
                62.0 + 118.0 * (t * PI).sin() + 4.0 * (age * 2.0 + k as f32).sin(),
            )
        })
        .collect();
    string(ink, &places, 1.7, true, age);

    let hop = 12.0 * (age / BEAT * PI).sin().abs();
    let wave = (age * 9.0).sin();
    for x in [780.0, 1_030.0] {
        shadow(ink, vec2(x, FOOT), 84.0);
    }
    let pose = Pose {
        mood: if age % 3.0 < 2.0 {
            Mood::Glad
        } else {
            Mood::Laugh
        },
        look: Vec2::ZERO,
        time: age,
        hands: [
            vec2(60.0, 124.0 + 8.0 * wave),
            vec2(-48.0, 120.0 - 8.0 * wave),
        ],
    };
    // Four of them hold up a plank, and he stands on it.
    for (k, x) in [600.0, 770.0, 850.0, 960.0, 1_040.0, 1_210.0]
        .into_iter()
        .enumerate()
    {
        let size = if k == 0 || k == 5 { 1.45 } else { 1.25 };
        dancer(ink, [0, 2, 3, 1, 5, 7][k], k, vec2(x, FOOT), size, age);
    }
    let top = 478.0 - hop;
    let mut plank = pen(ink, WARM, vec2(905.0, top), 1.0);
    plank.cut(
        &[(-150.0, 6.0), (150.0, 6.0), (142.0, -16.0), (-142.0, -16.0)],
        SKY,
    );
    pen(ink, WARM, vec2(905.0, top), 1.45).within(Vec2::ZERO, 0.03 * wave, Vec2::ONE, |pen| {
        beetle(pen, &pose, State::Well);
    });

    for k in 0..40_i64 {
        let chance = |i: i64| hash(71, k * 5 + i);
        let fall = (chance(0) + age * (0.11 + 0.09 * chance(1))).fract();
        let sway = 22.0 * (age * 2.0 + 6.0 * chance(4)).sin();
        let at = vec2(556.0 + 720.0 * chance(2) + sway, -20.0 + 640.0 * fall);
        chip(
            ink,
            at,
            9.0 + 8.0 * chance(3),
            [GOLD, CORAL, MINT, ROSE, WHITE][k as usize % 5],
        );
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    results(
        ink,
        letters,
        &[
            ("THE WHOLE", 92.0, 42.0, GOLD),
            ("GARDEN GLOWS", 156.0, 42.0, GOLD),
            ("EIGHT VILLAGES, NO BUMPS", 236.0, 19.0, PAPER),
            ("IN THE NIGHT", 268.0, 19.0, PAPER),
            ("SCORE", 332.0, 18.0, SKY),
            (&shown.to_string(), 362.0, 60.0, WHITE),
        ],
    );
    leaves(ink, 1.0 - age / 0.45);
}

/// The fuses are gone. The fireflies have got out, and light the place by themselves.
pub fn lost(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    let glow = Glow {
        since: None,
        time: age,
    };
    props.villages[5].draw(ink, &glow);

    // The lamps in a heap, with nobody in them but one who has slept through it all.
    shadow(ink, vec2(700.0, FOOT), 150.0);
    for (k, (x, y)) in [
        (610.0, 580.0),
        (680.0, 584.0),
        (752.0, 578.0),
        (812.0, 586.0),
        (646.0, 530.0),
        (722.0, 528.0),
    ]
    .into_iter()
    .enumerate()
    {
        let at = vec2(x, y);
        if k == 5 {
            let look = Lamp {
                humour: Humour::Asleep,
                glow: 0.0,
                nailed: false,
                kind: 3,
                time: age,
                lean: 0.2,
            };
            lamp(&mut pen(ink, WARM, at, 1.5), &look);
        } else {
            empty(ink, at, 1.5, 0.7 * (k as f32 - 1.5));
        }
    }

    shadow(ink, vec2(1_010.0, FOOT), 92.0);
    let pose = Pose {
        mood: if age % 5.0 < 3.4 {
            Mood::Cross
        } else {
            Mood::Calm
        },
        look: vec2(0.5 * (age * 1.3).sin(), 0.8),
        time: age,
        hands: beetle::REST,
    };
    pen(ink, WARM, vec2(1_010.0, FOOT), 1.75).within(Vec2::ZERO, 0.0, vec2(-1.0, 1.0), |pen| {
        beetle(pen, &pose, State::Singed);
    });
    for k in 0..3 {
        let t = (age * 0.3 + k as f32 / 3.0).fract();
        let at = vec2(1_000.0 + 16.0 * (t * 9.0).sin(), 268.0 - 150.0 * t);
        ink.circle(at, 12.0 + 20.0 * t, fade(hex(0x8c84b4), 0.7 * (1.0 - t)));
    }
    // Round and round his head, and very pleased with themselves.
    for k in 0..9 {
        let turn = age * (0.8 + 0.05 * k as f32) + TAU * k as f32 / 9.0;
        let wide = 150.0 + 26.0 * (k % 3) as f32;
        let at = vec2(930.0, 190.0)
            + vec2(
                turn.cos() * (wide + 130.0),
                turn.sin() * 76.0 + 30.0 * (k % 3) as f32,
            );
        free(ink, at, -turn.sin().signum(), age + k as f32);
    }

    let villages = match world.number - 1 {
        1 => "1 VILLAGE IS ALIGHT".to_string(),
        lit => format!("{lit} OF {VILLAGES} VILLAGES ALIGHT"),
    };
    results(
        ink,
        letters,
        &[
            ("NO MORE", 92.0, 50.0, CORAL),
            ("FUSES", 160.0, 50.0, CORAL),
            (&villages, 246.0, 20.0, PAPER),
            ("THE FIREFLIES HAVE GONE DANCING", 284.0, 15.5, PAPER),
            ("SCORE", 344.0, 18.0, SKY),
            (&world.score.to_string(), 374.0, 58.0, WHITE),
        ],
    );
    leaves(ink, 1.0 - age / 0.45);
}

/// A lamp whose firefly has gone out.
fn empty(ink: &mut Ink, at: Vec2, size: f32, lean: f32) {
    pen(ink, WARM, at, size).within(Vec2::ZERO, lean, Vec2::ONE, |pen| {
        pen.cut(
            &[(-9.0, 17.0), (9.0, 17.0), (7.0, 28.0), (-7.0, 28.0)],
            mix(CORAL, NIGHT, 0.4),
        );
        pen.dot(Vec2::ZERO, Vec2::splat(23.6), SOOT);
        pen.dot(Vec2::ZERO, Vec2::splat(21.6), hex(0x8c96dc));
        pen.dot(Vec2::ZERO, Vec2::splat(19.4), hex(0x2c3276));
        pen.plain(
            &[(-15.0, 2.0), (-10.0, 13.0), (-3.0, 15.0), (-11.0, -2.0)],
            hex(0x6c78c8),
        );
    });
}

/// A firefly out of its lamp, on the wing.
fn free(ink: &mut Ink, at: Vec2, way: f32, time: f32) {
    ink.circle(at, 30.0, fade(GOLD, 0.2));
    let pose = Pose {
        mood: Mood::Glad,
        look: Vec2::ZERO,
        time,
        hands: [Vec2::ZERO; 2],
    };
    pen(ink, WARM, at, 1.25).within(Vec2::ZERO, 0.0, vec2(way, 1.0), |pen| {
        let beat = 0.5 * (time * 40.0).sin();
        for lift in [1.9, 2.5] {
            pen.within(vec2(-3.0, 6.0), lift + beat, Vec2::ONE, |pen| {
                pen.dot(vec2(13.0, 0.0), vec2(14.0, 5.0), fade(WHITE, 0.75));
            });
        }
        pen.ball(vec2(-12.0, -4.0), vec2(13.0, 9.0), GOLD);
        pen.ball(vec2(4.0, 2.0), vec2(10.5, 10.0), LINEN);
        for x in [1.0, 8.0] {
            crate::shared::face::eye(pen, vec2(x, 3.5), vec2(3.2, 3.4), &pose, LINEN);
        }
        crate::shared::face::mouth(pen, vec2(5.0, -2.0), 4.0, &pose, super::palette::MOUTH);
        for x in [3.0, 9.0] {
            pen.line(&[(x, 11.0), (x + 4.0, 18.0)], 1.8, SOOT);
        }
    });
}

/// One lamp, as large as can be, on two crossing wires that have come right.
pub fn icon(ink: &mut Ink) {
    ink.rect(0.0, 0.0, WIDTH, 720.0, NIGHT);
    let middle = vec2(640.0, 372.0);
    for (radius, colour) in [
        (470.0, hex(0x3c2488)),
        (380.0, hex(0x6c2c98)),
        (300.0, hex(0xb83c8c)),
    ] {
        ink.circle(middle, radius, colour);
    }
    for (from, to) in [(vec2(250.0, 150.0), middle), (middle, vec2(1_040.0, 190.0))] {
        ink.line(from, to, 74.0, fade(hex(0xf6962c), 0.4));
        ink.line(from, to, 40.0, GOLD);
        ink.line(from, to, 17.0, hex(0xfff6c8));
    }
    let look = Lamp {
        humour: Humour::Delighted,
        glow: 1.0,
        nailed: false,
        kind: 0,
        time: 0.16,
        lean: 0.0,
    };
    lamp(&mut pen(ink, WARM, middle, 10.5), &look);
}

/// Every village in turn, a second each: by night, and then alight with its people out.
/// Last comes a row of lamps in every humour.
pub fn sheet(ink: &mut Ink, props: &Props, time: f32) {
    let number = time as usize % (VILLAGES + 1);
    if number == VILLAGES {
        humours(ink, props, time);
        return;
    }
    let lit = time.fract() > 0.5;
    let village = &props.villages[number];
    let glow = Glow {
        since: lit.then_some((vec2(WIDTH / 2.0, 300.0), 3.0)),
        time,
    };
    village.draw(ink, &glow);
    if lit {
        dance(ink, number, &village.doors, FOOT + 16.0, 3.0);
    }
}

fn humours(ink: &mut Ink, props: &Props, time: f32) {
    props.villages[2].draw(ink, &Glow { since: None, time });
    let kinds = [
        Humour::Asleep,
        Humour::Cross,
        Humour::Delighted,
        Humour::Dizzy,
    ];
    for (k, &humour) in kinds.iter().chain(&kinds[..3]).enumerate() {
        let look = Lamp {
            humour,
            glow: f32::from(u8::from(humour == Humour::Delighted)),
            nailed: k >= kinds.len(),
            kind: k,
            time,
            lean: 0.0,
        };
        let x = 110.0 + 176.0 * k as f32;
        lamp(&mut pen(ink, WARM, vec2(x, 130.0), 3.4), &look);
        lamp(&mut pen(ink, WARM, vec2(x, 290.0), 1.0), &look);
        if k == 1 {
            chosen(ink, vec2(x, 290.0), time);
        }
        if k == 0 {
            let to = vec2(x + 420.0, 480.0);
            hint(ink, vec2(x, 480.0), to, time);
            lamp(&mut pen(ink, WARM, vec2(x, 480.0), 1.0), &look);
        }
    }
}
