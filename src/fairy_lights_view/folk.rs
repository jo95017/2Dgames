//! The very small people, who come out to dance when their village is lit.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, EMERALD, GILT, GOLD, LEAF, LILAC, LINEN, MINT, MOUTH, Nest, PAPER, ROSE, RUBY,
    SAPPHIRE, SKY, SOOT, TEAL, VIOLET, WARM, WHITE, WOOD, pen,
};
use super::plants::dome;
use super::villages::BEAT;
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::model::{Pen, joint, limb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mouse,
    Frog,
    Hedgehog,
    Ladybird,
    Shrew,
}

/// Who lives in each village.
pub const PEOPLE: [[Kind; 2]; 8] = [
    [Kind::Mouse, Kind::Ladybird],
    [Kind::Shrew, Kind::Mouse],
    [Kind::Hedgehog, Kind::Mouse],
    [Kind::Ladybird, Kind::Frog],
    [Kind::Shrew, Kind::Ladybird],
    [Kind::Frog, Kind::Hedgehog],
    [Kind::Frog, Kind::Shrew],
    [Kind::Hedgehog, Kind::Shrew],
];

const COATS: [Color; 7] = [RUBY, TEAL, AMBER, VIOLET, EMERALD, SAPPHIRE, ROSE];

/// Somebody about 95 tall, with their feet on the origin.
pub fn person(pen: &mut Pen, kind: Kind, coat: Color, pose: &Pose, step: f32) {
    let fur = match kind {
        Kind::Mouse => hex(0xb8b4d8),
        Kind::Frog => LEAF,
        Kind::Hedgehog => hex(0xf4c894),
        Kind::Ladybird => hex(0x4a3a74),
        Kind::Shrew => hex(0xc8744c),
    };
    if kind == Kind::Mouse || kind == Kind::Shrew {
        let tail = [
            vec2(-14.0, 14.0),
            vec2(-34.0, 8.0),
            vec2(-44.0, 22.0 + 6.0 * step),
            vec2(-52.0, 40.0),
        ];
        pen.rope(&tail, |t| 5.0 - 2.5 * t, mix(fur, CORAL, 0.5));
    }
    for (x, lift) in [(-9.0, step), (10.0, -step)] {
        let foot = vec2(x + 3.0, 4.0 + 7.0 * lift.max(0.0));
        pen.form(&limb(vec2(x, 22.0), foot, 5.0, 4.0), fur);
        pen.ball(foot + vec2(3.0, 0.0), vec2(8.5, 4.5), mix(coat, SOOT, 0.45));
    }
    if kind == Kind::Hedgehog {
        for k in 0..11 {
            let turn = 1.15 + 0.29 * k as f32;
            let way = Vec2::from_angle(turn);
            let side = way.perp() * 8.0;
            let root = vec2(-3.0, 44.0) + way * vec2(14.0, 24.0);
            pen.plain(
                &[
                    (root + side).into(),
                    (root + way * 21.0).into(),
                    (root - side).into(),
                ],
                if k % 2 == 0 {
                    WOOD
                } else {
                    mix(WOOD, SOOT, 0.35)
                },
            );
        }
    }
    if kind == Kind::Ladybird {
        pen.bold(&pen.oval(vec2(-7.0, 38.0), vec2(24.0, 27.0)), RUBY);
        for (x, y) in [(-22.0, 48.0), (-25.0, 32.0), (-14.0, 21.0)] {
            pen.dot(vec2(x, y), vec2(4.6, 4.6), SOOT);
        }
    }
    sleeve(pen, vec2(11.0, 48.0), pose.hands[0], 1.0, coat, fur);
    pen.bold(
        &[
            vec2(-10.0, 58.0),
            vec2(11.0, 58.0),
            vec2(21.0, 20.0),
            vec2(14.0, 13.0),
            vec2(-14.0, 13.0),
            vec2(-20.0, 20.0),
        ],
        coat,
    );
    for y in [46.0, 34.0, 22.0] {
        pen.dot(vec2(5.0, y), vec2(2.3, 2.3), GOLD);
    }
    sleeve(pen, vec2(-11.0, 48.0), pose.hands[1], -1.0, coat, fur);
    pen.within(vec2(2.0, 70.0), 0.08 * step, Vec2::ONE, |pen| {
        head(pen, kind, fur, pose)
    });
}

fn sleeve(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32, coat: Color, fur: Color) {
    let elbow = joint(shoulder, hand, 16.0, 16.0, -bend);
    pen.form(&limb(shoulder, elbow, 6.0, 5.4), coat);
    pen.form(&limb(elbow, hand, 5.4, 5.0), coat);
    pen.ball(hand, vec2(6.0, 6.0), fur);
}

fn head(pen: &mut Pen, kind: Kind, fur: Color, pose: &Pose) {
    let pink = mix(CORAL, ROSE, 0.5);
    match kind {
        Kind::Mouse => {
            for x in [-17.0, 15.0] {
                pen.ball(vec2(x, 17.0), vec2(13.0, 13.0), fur);
                pen.dot(vec2(x, 16.0), vec2(8.0, 8.0), pink);
            }
        }
        Kind::Ladybird => {
            for x in [-8.0, 12.0] {
                pen.line(&[(x, 14.0), (x * 1.9, 31.0)], 2.4, fur);
                pen.ball(vec2(x * 1.9, 32.0), vec2(4.2, 4.2), GILT);
            }
        }
        Kind::Shrew => {
            for x in [-16.0, 9.0] {
                pen.ball(vec2(x, 13.0), vec2(6.5, 7.5), fur);
            }
        }
        Kind::Frog => {
            for x in [-10.0, 12.0] {
                pen.ball(vec2(x, 13.0), vec2(10.0, 10.0), fur);
            }
        }
        Kind::Hedgehog => {
            for k in 0..8 {
                let way = Vec2::from_angle(0.75 + 0.36 * k as f32);
                let side = way.perp() * 7.0;
                let root = way * 15.0 + vec2(-3.0, 1.0);
                pen.plain(
                    &[
                        (root + side).into(),
                        (root + way * 18.0).into(),
                        (root - side).into(),
                    ],
                    if k % 2 == 0 {
                        WOOD
                    } else {
                        mix(WOOD, SOOT, 0.35)
                    },
                );
            }
        }
    }
    let wide = if kind == Kind::Frog {
        vec2(23.0, 15.0)
    } else {
        vec2(19.0, 17.0)
    };
    pen.bold(&pen.oval(Vec2::ZERO, wide), fur);
    let (eyes, size) = match kind {
        Kind::Frog => ([vec2(-10.0, 14.0), vec2(12.0, 14.0)], 6.4),
        _ => ([vec2(-4.0, 4.0), vec2(10.0, 4.0)], 5.6),
    };
    for at in eyes {
        if matches!(kind, Kind::Ladybird) {
            pen.dot(at, vec2(7.0, 7.0), PAPER);
        }
        eye(pen, at, Vec2::splat(size), pose, fur);
    }
    for x in [-10.0, 15.0] {
        pen.dot(vec2(x, -4.0), vec2(3.6, 2.6), pink);
    }
    let lips = if kind == Kind::Frog {
        (vec2(2.0, -2.0), 11.0)
    } else {
        (vec2(4.0, -6.0), 6.0)
    };
    mouth(pen, lips.0, lips.1, pose, MOUTH);
    match kind {
        Kind::Shrew => {
            pen.form(&limb(vec2(10.0, -1.0), vec2(27.0, 3.0), 6.0, 2.6), fur);
            pen.ball(vec2(29.0, 3.6), vec2(4.0, 3.6), MOUTH);
        }
        Kind::Mouse | Kind::Hedgehog => pen.ball(
            vec2(5.0, -1.0),
            vec2(4.0, 3.2),
            if kind == Kind::Mouse { pink } else { SOOT },
        ),
        _ => {}
    }
}

/// A flower worn as a hat, or a paper crown, for whoever likes to dress up.
fn finery(pen: &mut Pen, which: usize, colour: Color) {
    pen.within(vec2(0.0, 84.0), 0.1, Vec2::ONE, |pen| match which % 3 {
        0 => {
            pen.bold(&dome(Vec2::ZERO, vec2(14.0, 15.0)), colour);
            pen.line(&[(0.0, 13.0), (4.0, 22.0)], 3.0, LEAF);
        }
        1 => {
            pen.cut(&[(-12.0, 0.0), (12.0, 0.0), (1.0, 25.0)], colour);
            pen.ball(vec2(1.0, 26.0), vec2(4.4, 4.4), WHITE);
        }
        _ => {}
    });
}

/// How many come out.
const DANCERS: usize = 7;

/// When the first door opens, and how long it takes to run to a place in the dance.
const OPENS: f32 = 0.95;
const RUN: f32 = 0.7;

/// The whole village dances along the front, `age` seconds after the light came.
pub fn dance(ink: &mut Ink, village: usize, doors: &[Vec2], foot: f32, age: f32) {
    for k in 0..DANCERS {
        let since = age - OPENS - 0.09 * k as f32;
        if since < 0.0 {
            continue;
        }
        let place = vec2(300.0 + 140.0 * k as f32, foot);
        let door = doors.get(k % doors.len().max(1)).copied().unwrap_or(place);
        let share = (since / RUN).min(1.0);
        let at = door.lerp(place, share) - vec2(0.0, 70.0 * (share * PI).sin());
        let arrived = since > RUN;
        dancer(
            ink,
            village,
            k,
            at,
            0.5 + 0.55 * share,
            if arrived { age } else { 0.0 },
        );
    }
}

/// One of them, in step with the rest.
pub fn dancer(ink: &mut Ink, village: usize, k: usize, at: Vec2, size: f32, age: f32) {
    let beat = age / BEAT + if k.is_multiple_of(2) { 0.0 } else { 1.0 };
    let hop = (beat * PI).sin().abs() * 15.0;
    let sway = (beat * PI).sin();
    // Every fourth beat they turn round.
    let way = if ((beat / 4.0) as usize + k).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let pose = Pose {
        mood: if k % 3 == 2 { Mood::Laugh } else { Mood::Glad },
        look: Vec2::ZERO,
        time: age,
        hands: [
            vec2(27.0 + 4.0 * sway, 70.0 + 16.0 * sway),
            vec2(-27.0 + 4.0 * sway, 70.0 - 16.0 * sway),
        ],
    };
    let coat = COATS[(k + village) % COATS.len()];
    let kind = PEOPLE[village][k % 2];
    pen(ink, WARM, at - vec2(0.0, hop * size), size).within(
        Vec2::ZERO,
        0.0,
        vec2(way, 1.0),
        |pen| {
            person(pen, kind, coat, &pose, sway);
            if kind != Kind::Frog && kind != Kind::Ladybird {
                finery(pen, k, [GOLD, MINT, SKY, LILAC, LINEN][(k + village) % 5]);
            }
        },
    );
}
