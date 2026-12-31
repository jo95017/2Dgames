//! Captain Crumb: goggles, a scarf that is always in a wind, and no fear of anything but cats.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve, joint, limb};
use crate::shared::poster::{GOLD, SOOT, WHITE};
use crate::tile_palace_view::face::{Mood, Pose, eye, mouth};
use crate::tile_palace_view::palette::Nest;

const FUR: Color = hex(0xb8b4d0);
const MUZZLE: Color = hex(0xf0e8f4);
const PINK: Color = hex(0xff94a8);
const LEATHER: Color = hex(0xa8562c);
pub const SCARF: Color = hex(0xf02848);
const JACKET: Color = hex(0x14a0a0);
const BREECHES: Color = hex(0xf4dcb0);
const BOOT: Color = hex(0x8c3c30);
const GLASS: Color = hex(0x8ce8ff);

/// What is in the hand in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    Nothing,
    Flag,
    Cup,
}

/// Hands on hips, or near enough.
pub const REST: [Vec2; 2] = [vec2(26.0, 52.0), vec2(-27.0, 54.0)];

/// The head alone, with the middle of the skull at the origin. It is about 90 wide with ears.
pub fn head(pen: &mut Pen, pose: &Pose) {
    let twitch = 0.07 * (pose.time * 2.3).sin();
    let droop = match pose.mood {
        Mood::Shock => -0.25,
        Mood::Wince => 0.5,
        _ => 0.0,
    };
    for (at, side) in [(vec2(-25.0, 25.0), 1.0), (vec2(27.0, 25.0), -1.0)] {
        pen.within(at, side * (droop + twitch), Vec2::ONE, |pen| {
            pen.ball(Vec2::ZERO, vec2(19.0, 20.0), FUR);
            pen.dot(vec2(1.0, -1.0), vec2(12.0, 13.0), PINK);
        });
    }
    pen.ball(Vec2::ZERO, vec2(29.0, 26.0), FUR);
    // A flying helmet, with the ears let through.
    let mut cap: Vec<Vec2> = (0..=10)
        .map(|k| {
            let turn = 0.32 + (PI - 0.1) * k as f32 / 10.0;
            Vec2::from_angle(turn) * vec2(30.5, 29.0)
        })
        .collect();
    cap.extend([vec2(-24.0, -8.0), vec2(-14.0, 9.0), vec2(4.0, 14.0)]);
    pen.form(&cap, LEATHER);
    pen.line(
        &[(-22.0, -4.0), (-13.0, -20.0), (-2.0, -25.0)],
        3.2,
        LEATHER,
    );

    // The muzzle, and a nose that got here first.
    pen.dot(vec2(11.0, -11.0), vec2(19.0, 12.5), MUZZLE);
    pen.dot(vec2(-8.0, -9.0), vec2(6.5, 4.6), PINK);
    let wide = match pose.mood {
        Mood::Glad | Mood::Laugh => 10.0,
        Mood::Shock => 7.0,
        _ => 8.0,
    };
    mouth(pen, vec2(11.0, -13.5), wide, pose, hex(0x7c2848));
    if matches!(pose.mood, Mood::Calm | Mood::Keen) {
        pen.plain(
            &[(9.0, -15.5), (15.0, -15.5), (14.6, -21.5), (9.4, -21.5)],
            WHITE,
        );
        pen.line(&[(12.0, -15.5), (12.0, -21.5)], 0.9, SOOT);
    }
    for (x, y) in [(33.0, -5.0), (34.0, -13.0), (-22.0, -14.0), (-21.0, -20.0)] {
        let from = if x > 0.0 { 19.0 } else { -4.0 };
        pen.line(&[(from, -11.0), (x * 1.18, y)], 1.0, WHITE);
    }
    for (x, wide) in [(-2.0, 8.8), (18.0, 7.6)] {
        eye(pen, vec2(x, 3.0), vec2(wide, 10.0), pose, FUR);
    }
    pen.ball(vec2(25.0, -5.5), vec2(6.0, 5.0), PINK);
    pen.dot(vec2(23.5, -3.8), vec2(1.8, 1.4), WHITE);

    // Goggles, pushed up.
    pen.line(&[(-28.0, 9.0), (-14.0, 18.0), (26.0, 18.0)], 4.2, SOOT);
    for (x, size) in [(-4.0, 10.0), (17.0, 9.0)] {
        pen.ball(vec2(x, 20.0), vec2(size, size * 0.86), GOLD);
        pen.dot(vec2(x, 20.0), vec2(size * 0.7, size * 0.58), hex(0x2468b8));
        pen.plain(
            &[
                (x - 5.0, 19.0),
                (x - 1.0, 24.4),
                (x + 2.6, 24.0),
                (x - 2.0, 17.4),
            ],
            GLASS,
        );
    }
}

/// Two ends of silk from the back of the neck.
pub fn scarf(pen: &mut Pen, from: Vec2, long: f32, wide: f32, time: f32) {
    for (k, lift) in [(0.0, 0.16), (1.0, -0.1)] {
        let points: Vec<Vec2> = (0..=9)
            .map(|j| {
                let t = j as f32 / 9.0;
                let wave = (time * 9.0 - t * 6.0 + k * 1.7).sin() * 0.11 * t;
                from + vec2(-long * t * (1.0 - 0.15 * k), long * (lift * t + wave))
            })
            .collect();
        let paint = if k > 0.0 {
            SCARF
        } else {
            mix(SCARF, SOOT, 0.3)
        };
        pen.rope(&points, |t| wide * (0.75 + 0.45 * t), paint);
    }
}

/// All of him, about 160 tall, standing on the origin and facing to the right. `step` is where
/// his front foot is.
pub fn captain(pen: &mut Pen, pose: &Pose, step: Vec2, holds: Holds) {
    let time = pose.time;
    let tail = [
        vec2(-14.0, 44.0),
        vec2(-34.0, 26.0),
        vec2(-52.0, 30.0 + 4.0 * (time * 2.0).sin()),
        vec2(-62.0, 48.0 + 7.0 * (time * 2.0 - 0.6).sin()),
        vec2(-54.0, 62.0 + 7.0 * (time * 2.0 - 1.0).sin()),
    ];
    pen.rope(&tail, |t| 5.5 - 3.6 * t, PINK);
    arm(pen, vec2(15.0, 78.0), pose.hands[0], 1.0);
    held(pen, pose.hands[0], holds, time);

    for (hip, foot, bend) in [
        (vec2(-9.0, 44.0), vec2(-13.0, 0.0), 1.0),
        (vec2(9.0, 44.0), step, 1.0),
    ] {
        let ankle = foot + vec2(0.0, 7.0);
        let knee = joint(hip, ankle, 21.0, 20.0, bend);
        pen.form(&limb(hip, knee, 12.0, 9.5), BREECHES);
        pen.form(&limb(knee, ankle, 9.0, 6.5), BOOT);
        pen.ball(knee.lerp(ankle, 0.25), vec2(9.6, 4.4), GOLD);
        pen.form(
            &[
                foot + vec2(-8.0, 11.0),
                foot + vec2(6.0, 11.0),
                foot + vec2(19.0, 6.0),
                foot + vec2(20.0, 0.0),
                foot + vec2(-8.0, 0.0),
            ],
            BOOT,
        );
    }
    scarf(pen, vec2(-12.0, 90.0), 92.0, 13.0, time);
    pen.bold(
        &[
            vec2(-19.0, 88.0),
            vec2(17.0, 89.0),
            vec2(24.0, 70.0),
            vec2(20.0, 40.0),
            vec2(-20.0, 40.0),
            vec2(-26.0, 66.0),
        ],
        JACKET,
    );
    pen.cut(
        &[(2.0, 88.0), (17.0, 88.0), (20.0, 74.0), (9.0, 66.0)],
        WHITE,
    );
    for y in [66.0, 57.0] {
        for x in [1.0, 15.0] {
            pen.ball(vec2(x, y), vec2(2.8, 2.8), GOLD);
        }
    }
    pen.cut(
        &[(-21.0, 48.0), (21.0, 48.0), (20.5, 40.0), (-20.5, 40.0)],
        LEATHER,
    );
    pen.cut(
        &[(3.0, 49.5), (14.0, 49.5), (14.0, 38.5), (3.0, 38.5)],
        GOLD,
    );
    pen.ball(vec2(1.0, 89.0), vec2(22.0, 8.5), SCARF);
    let tilt = match pose.mood {
        Mood::Calm => 0.09,
        Mood::Laugh => 0.14 + 0.05 * (time * 9.0).sin(),
        _ => 0.0,
    };
    pen.within(vec2(4.0, 115.0), tilt, Vec2::ONE, |pen| head(pen, pose));
    arm(pen, vec2(-17.0, 78.0), pose.hands[1], -1.0);
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32) {
    let elbow = joint(shoulder, hand, 24.0, 23.0, bend);
    pen.form(&limb(shoulder, elbow, 10.5, 8.5), JACKET);
    pen.form(&limb(elbow, hand, 8.5, 7.0), JACKET);
    pen.ball(elbow.lerp(hand, 0.72), vec2(9.0, 8.0), GOLD);
    pen.ball(hand, vec2(9.0, 8.4), LEATHER);
}

fn held(pen: &mut Pen, hand: Vec2, holds: Holds, time: f32) {
    match holds {
        Holds::Nothing => {}
        Holds::Flag => {
            pen.rope(
                &[hand - vec2(0.0, 74.0), hand + vec2(0.0, 92.0)],
                |_| 5.0,
                GOLD,
            );
            let top = hand + vec2(2.0, 88.0);
            let wave = |t: f32| 5.0 * (time * 5.0 - t * 5.0).sin() * t;
            for (k, paint) in [JACKET, WHITE, JACKET].into_iter().enumerate() {
                let y = -14.0 * k as f32;
                let points: Vec<Vec2> = (0..=5)
                    .map(|j| {
                        let t = j as f32 / 5.0;
                        top + vec2(74.0 * t, y - 7.0 + wave(t))
                    })
                    .collect();
                pen.ribbon(&points, |_| 14.8, paint);
            }
            let crest = top + vec2(34.0, -21.0 + wave(0.5));
            pen.plain(
                &[
                    (crest.x - 15.0, crest.y - 9.0),
                    (crest.x + 15.0, crest.y - 9.0),
                    (crest.x + 12.0, crest.y + 10.0),
                ],
                GOLD,
            );
            pen.dot(crest + vec2(5.0, -3.0), vec2(3.0, 3.0), LEATHER);
        }
        Holds::Cup => {
            let at = hand + vec2(6.0, 8.0);
            pen.form(
                &[
                    at + vec2(-10.0, 9.0),
                    at + vec2(12.0, 9.0),
                    at + vec2(7.0, -7.0),
                    at + vec2(-5.0, -7.0),
                ],
                WHITE,
            );
            pen.ribbon(
                &curve(
                    at + vec2(11.0, 6.0),
                    at + vec2(22.0, 1.0),
                    at + vec2(8.0, -3.0),
                    5,
                ),
                |_| 2.6,
                WHITE,
            );
            for x in [-3.0, 5.0] {
                let steam: Vec<Vec2> = (0..5)
                    .map(|k| {
                        at + vec2(
                            x + 3.0 * (time * 4.0 + k as f32).sin(),
                            14.0 + 5.0 * k as f32,
                        )
                    })
                    .collect();
                pen.ribbon(&steam, |t| 2.4 * (1.0 - t), WHITE);
            }
        }
    }
}

/// The biggest crumb in the sky, standing on the origin.
pub fn wedge(pen: &mut Pen) {
    let (rind, cheese, top) = (hex(0xe8841c), hex(0xffc430), hex(0xffe678));
    pen.bold(
        &[
            vec2(-52.0, 14.0),
            vec2(48.0, 6.0),
            vec2(48.0, -8.0),
            vec2(-52.0, -4.0),
        ],
        rind,
    );
    pen.bold(
        &[
            vec2(-52.0, 22.0),
            vec2(50.0, 24.0),
            vec2(50.0, 0.0),
            vec2(-52.0, 0.0),
        ],
        cheese,
    );
    pen.bold(
        &[vec2(-54.0, 21.0), vec2(26.0, 50.0), vec2(52.0, 23.0)],
        top,
    );
    for (x, y, r) in [
        (-28.0, 10.0, 5.0),
        (0.0, 13.0, 7.5),
        (28.0, 9.0, 6.0),
        (18.0, 34.0, 6.0),
        (-8.0, 28.0, 4.5),
    ] {
        pen.dot(vec2(x, y), vec2(r, r * 0.8), hex(0xc06c14));
        pen.dot(
            vec2(x + r * 0.2, y - r * 0.24),
            vec2(r * 0.72, r * 0.5),
            hex(0xe89c28),
        );
    }
}

/// He comes down on a parachute made of the best tablecloth. The origin is at his middle.
pub fn parachute(pen: &mut Pen, time: f32, open: f32) {
    let sway = 0.14 * (time * 2.4).sin();
    let mood = if open < 0.6 { Mood::Shock } else { Mood::Calm };
    pen.within(Vec2::ZERO, sway, Vec2::ONE, |pen| {
        let wide = 118.0 * (0.25 + 0.75 * open);
        let top = vec2(0.0, 105.0 + 62.0 * open);
        const GORES: usize = 6;
        let foot = |k: usize| {
            let t = k as f32 / GORES as f32 * 2.0 - 1.0;
            vec2(t * wide, 108.0 - 16.0 * t * t)
        };
        for k in [0, 2, 4, 6] {
            let hand = vec2(if k < 3 { -16.0 } else { 18.0 }, 46.0);
            let from = foot(k);
            pen.line(&[(from.x, from.y), (hand.x, hand.y)], 1.8, WHITE);
        }
        // Each gore bellies out from the crown.
        let dome = |k: usize| {
            let t = k as f32 / GORES as f32 * 2.0 - 1.0;
            curve(
                foot(k),
                vec2(t * wide * 1.02, top.y * 0.98),
                top + vec2(0.0, 8.0),
                6,
            )
        };
        for k in 0..GORES {
            let mut gore = dome(k);
            let mut back = dome(k + 1);
            back.reverse();
            gore.extend(back.into_iter().skip(1));
            let sag = (foot(k) + foot(k + 1)) / 2.0 + vec2(0.0, 7.0);
            gore.push(sag);
            let paint = if k % 2 == 0 { SCARF } else { WHITE };
            let shade = mix(paint, hex(0x7c2060), 0.09 * k as f32);
            pen.flat(&gore, shade);
        }
        let pose = Pose {
            mood,
            look: vec2(0.4, -0.6),
            time,
            hands: [vec2(30.0, 118.0), vec2(-30.0, 118.0)],
        };
        let holds = if open < 1.0 {
            Holds::Nothing
        } else {
            Holds::Cup
        };
        let hands = if open < 1.0 {
            pose.hands
        } else {
            [vec2(38.0, 74.0), vec2(-30.0, 118.0)]
        };
        let swing = 6.0 * (time * 5.0).sin();
        pen.within(vec2(0.0, -72.0), 0.0, Vec2::ONE, |pen| {
            captain(pen, &Pose { hands, ..pose }, vec2(16.0 + swing, 4.0), holds);
        });
    });
}
