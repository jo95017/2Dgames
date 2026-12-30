//! The Queen and the goose, who both want the same bun.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{block, cloud, flower, hill, rings, topiary};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::palette::{
    AMBER, CORAL, EMERALD, EYE, GILT, GOLD, GRASS, LINEN, MINT, Nest, PAPER, PINK, ROSE, RUBY,
    SAPPHIRE, SKY, STEEL, TEAL, VIOLET, WHITE, WINE,
};
use crate::tile_palace_view::queen::{Holds, queen};

pub fn back(pen: &mut Pen) {
    let sky = [
        hex(0xfffde0),
        hex(0xfff2a0),
        hex(0xffd878),
        hex(0xffb070),
        hex(0xf88478),
        hex(0xe05c88),
        hex(0xa84498),
        hex(0x6c3498),
        hex(0x482c88),
    ];
    rings(pen, vec2(318.0, 352.0), 60.0, 50.0, &sky);
    cloud(pen, vec2(556.0, 556.0), 1.0, LINEN);
    apples(pen);
    hill(pen, -140.0, 330.0, 260.0, hex(0x9c3c80));
    hill(pen, 260.0, 780.0, 280.0, hex(0x7c3088));
    fountain(pen, vec2(316.0, 196.0));
    hedge(pen);
    topiary(pen, vec2(40.0, 214.0), &[44.0, 30.0, 18.0], EMERALD);
    peacock(pen, vec2(566.0, 232.0));
    // The lawn, mown in stripes.
    for k in 0..7 {
        let x = -260.0 + 160.0 * k as f32;
        let colour = if k % 2 == 0 { GRASS } else { hex(0x1f8450) };
        pen.plain(
            &[
                (x, -10.0),
                (x + 160.0, -10.0),
                (210.0 + (x + 160.0) * 0.36, 206.0),
                (210.0 + x * 0.36, 206.0),
            ],
            colour,
        );
    }
    pen.plain(
        &[(-10.0, 60.0), (-10.0, 206.0), (118.0, 206.0)],
        hex(0x1f8450),
    );
    pen.plain(
        &[(610.0, 60.0), (610.0, 206.0), (420.0, 206.0)],
        hex(0x1f8450),
    );
    pond(pen);
    for (x, y, size, petal, lean) in [
        (20.0, 122.0, 1.0, CORAL, 0.1),
        (48.0, 142.0, 0.8, WHITE, -0.1),
        (584.0, 128.0, 1.1, GOLD, 0.1),
        (556.0, 148.0, 0.8, ROSE, -0.1),
        (586.0, 170.0, 0.7, SKY, 0.0),
    ] {
        flower(pen, vec2(x, y), size, petal, lean);
    }
}

/// The end of a branch, in the corner.
fn apples(pen: &mut Pen) {
    let leaf = hex(0x147a5c);
    pen.rope(
        &[vec2(-10.0, 520.0), vec2(70.0, 556.0), vec2(118.0, 552.0)],
        |t| 15.0 - 9.0 * t,
        WINE,
    );
    for (x, y, size) in [
        (12.0, 588.0, 44.0),
        (62.0, 592.0, 34.0),
        (108.0, 578.0, 27.0),
        (14.0, 536.0, 26.0),
    ] {
        pen.ball(vec2(x, y), vec2(size, size * 0.8), leaf);
    }
    for (x, y) in [(30.0, 556.0), (80.0, 548.0), (112.0, 560.0), (52.0, 580.0)] {
        pen.ball(vec2(x, y), vec2(11.0, 11.0), RUBY);
        pen.line(&[(x, y + 9.0), (x + 4.0, y + 17.0)], 2.4, WINE);
    }
}

/// What was on the picnic cloth until the goose arrived.
fn flung(pen: &mut Pen, time: f32) {
    let turn = time * 2.2;
    pen.within(
        vec2(226.0, 508.0 - 12.0 * time),
        0.5 + turn,
        Vec2::splat(1.15),
        |pen| {
            pen.rope(
                &curve(vec2(-20.0, 14.0), vec2(-52.0, 6.0), vec2(-22.0, -12.0), 5),
                |_| 6.0,
                SAPPHIRE,
            );
            pen.cut(
                &[(18.0, -10.0), (44.0, 16.0), (36.0, 20.0), (16.0, 6.0)],
                SAPPHIRE,
            );
            pen.ball(Vec2::ZERO, vec2(26.0, 21.0), SAPPHIRE);
            pen.dot(vec2(0.0, -1.0), vec2(8.0, 8.0), LINEN);
            pen.ball(vec2(0.0, 23.0), vec2(6.0, 5.0), GOLD);
        },
    );
    for (x, y, size) in [
        (280.0, 540.0, 8.0),
        (296.0, 520.0, 6.0),
        (288.0, 566.0, 5.0),
    ] {
        pen.dot(
            vec2(x + 10.0 * time, y - 30.0 * time),
            vec2(size, size),
            AMBER,
        );
    }
    pen.within(
        vec2(392.0, 548.0 - 10.0 * time),
        -0.5 - turn,
        Vec2::splat(1.2),
        |pen| {
            pen.cut(&[(-32.0, -12.0), (30.0, -12.0), (-32.0, 24.0)], LINEN);
            pen.plain(
                &[(-34.0, -12.0), (32.0, -12.0), (30.0, -20.0), (-34.0, -20.0)],
                GRASS,
            );
            pen.cut(
                &[(-32.0, -20.0), (30.0, -20.0), (30.0, -30.0), (-32.0, -30.0)],
                LINEN,
            );
            pen.dot(vec2(34.0, -18.0), vec2(6.0, 6.0), RUBY);
        },
    );
}

fn hedge(pen: &mut Pen) {
    let leaf = hex(0x147a5c);
    block(pen, -10.0, 196.0, 620.0, 40.0, leaf);
    let tones = pen.lamp.tones(leaf);
    for k in 0..16 {
        let x = 40.0 * k as f32;
        pen.ball(vec2(x, 234.0), vec2(24.0, 13.0), leaf);
        pen.line(&[(x + 2.0, 212.0), (x + 18.0, 214.0)], 7.0, tones.shade);
    }
}

fn fountain(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for way in [-1.0, 1.0] {
            for (reach, high) in [(58.0, 60.0), (38.0, 84.0), (18.0, 104.0)] {
                let jet = curve(
                    vec2(0.0, 116.0),
                    vec2(way * reach, 116.0 + high),
                    vec2(way * reach * 1.25, 30.0),
                    7,
                );
                pen.ribbon(&jet, |t| 3.0 + 4.0 * t, mix(SKY, WHITE, 0.45));
            }
        }
        pen.cut(
            &[(-13.0, 0.0), (-8.0, 112.0), (8.0, 112.0), (13.0, 0.0)],
            PAPER,
        );
        pen.cut(
            &[(-46.0, 74.0), (46.0, 74.0), (18.0, 54.0), (-18.0, 54.0)],
            PAPER,
        );
        pen.cut(
            &[(-96.0, 34.0), (96.0, 34.0), (72.0, 0.0), (-72.0, 0.0)],
            PAPER,
        );
        pen.dot(vec2(0.0, 35.0), vec2(86.0, 6.0), SAPPHIRE);
    });
}

fn peacock(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for k in 0..7 {
            let turn = 0.35 + 0.4 * k as f32;
            let way = Vec2::from_angle(turn);
            pen.form(
                &limb(Vec2::ZERO, way * 66.0, 5.0, 14.0),
                [EMERALD, TEAL][k % 2],
            );
            pen.dot(way * 68.0, vec2(9.0, 9.0), GOLD);
            pen.dot(way * 68.0, vec2(5.4, 5.4), SAPPHIRE);
        }
        pen.form(
            &limb(vec2(0.0, -8.0), vec2(-4.0, 36.0), 16.0, 8.0),
            SAPPHIRE,
        );
        pen.ball(vec2(-6.0, 44.0), vec2(10.0, 9.0), SAPPHIRE);
        pen.cut(&[(-14.0, 46.0), (-27.0, 42.0), (-14.0, 40.0)], GOLD);
        pen.dot(vec2(-8.0, 46.0), vec2(3.2, 3.6), WHITE);
        pen.dot(vec2(-9.0, 46.0), vec2(1.7, 2.0), EYE);
        for x in [-10.0, -4.0, 2.0] {
            pen.line(&[(-5.0, 52.0), (x, 64.0)], 1.6, MINT);
            pen.dot(vec2(x, 65.0), vec2(2.6, 2.6), MINT);
        }
    });
}

fn pond(pen: &mut Pen) {
    pen.dot(vec2(82.0, 46.0), vec2(150.0, 56.0), PAPER);
    pen.dot(vec2(82.0, 42.0), vec2(138.0, 48.0), SAPPHIRE);
    for (x, y, long) in [(20.0, 68.0, 50.0), (110.0, 24.0, 60.0), (150.0, 58.0, 34.0)] {
        pen.line(&[(x, y), (x + long, y)], 3.4, SKY);
    }
    for (x, y, size) in [(30.0, 26.0, 24.0), (74.0, 12.0, 17.0)] {
        pen.ball(vec2(x, y), vec2(size, size * 0.42), MINT);
    }
    for k in 0..5 {
        let way = Vec2::from_angle(0.35 + 0.61 * k as f32);
        pen.form(
            &limb(vec2(30.0, 30.0), vec2(30.0, 30.0) + way * 17.0, 4.0, 6.5),
            PINK,
        );
    }
}

pub fn front(pen: &mut Pen, time: f32) {
    let rage = (time * 6.0).sin().max(0.0);
    flung(pen, time);
    frog(pen, vec2(120.0, 44.0), time);
    picnic(pen);
    goose(pen, vec2(176.0 + 26.0 * rage, 92.0), time);
    goslings(pen, time);

    let back_off = 12.0 * rage;
    let hop = 10.0 * (time * 12.0).sin().abs() * (time * 3.0).min(1.0);
    let pose = Pose {
        mood: match (time > 0.25, rage > 0.4) {
            (true, true) => Mood::Shock,
            (true, false) => Mood::Laugh,
            _ => Mood::Cross,
        },
        look: vec2(0.8, 0.2),
        time,
        hands: [vec2(66.0, 122.0 - 14.0 * rage), vec2(-50.0, 128.0)],
    };
    let at = vec2(452.0 + back_off, 84.0 + hop);
    pen.within(at, 0.03, vec2(-1.3, 1.3), |pen| {
        pen.within(pose.hands[0], -1.1 - 0.35 * rage, Vec2::ONE, parasol);
        queen(pen, &pose, RUBY, Holds::Nothing);
        pen.within(pose.hands[1] + vec2(-4.0, 10.0), 0.0, Vec2::ONE, bun);
    });
    for (k, (x, y)) in [
        (300.0, 470.0),
        (262.0, 446.0),
        (352.0, 404.0),
        (166.0, 440.0),
        (330.0, 300.0),
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as f32;
        let fall = 26.0 * time;
        let at = vec2(x + 12.0 * (time * 2.0 + k).sin() - 12.0 * k.sin(), y - fall);
        feather(pen, at, 0.6 + k * 1.3 + time * (1.2 - 0.3 * k));
    }
}

fn feather(pen: &mut Pen, at: Vec2, turn: f32) {
    pen.within(at, turn, Vec2::ONE, |pen| {
        pen.cut(
            &[
                (-18.0, 0.0),
                (-6.0, 7.0),
                (16.0, 3.0),
                (20.0, 0.0),
                (10.0, -6.0),
                (-8.0, -5.0),
            ],
            WHITE,
        );
        pen.line(&[(-26.0, 0.0), (16.0, 0.0)], 1.8, STEEL);
    });
}

fn bun(pen: &mut Pen) {
    pen.ball(Vec2::ZERO, vec2(17.0, 12.0), hex(0xe08a3c));
    pen.dot(vec2(-1.0, 6.0), vec2(12.0, 5.0), ROSE);
    pen.ball(vec2(0.0, 13.0), vec2(5.0, 5.0), RUBY);
}

/// Shut, and used as a sword. Its handle is at the origin and it points up.
fn parasol(pen: &mut Pen) {
    pen.line(&[(0.0, -22.0), (0.0, 20.0)], 4.4, AMBER);
    pen.line(&[(0.0, 88.0), (0.0, 104.0)], 3.4, GILT);
    pen.plain(
        &[(-3.0, 10.0), (-13.0, 26.0), (-1.0, 92.0), (0.0, 20.0)],
        ROSE,
    );
    pen.plain(&[(0.0, 12.0), (0.0, 92.0), (13.0, 26.0), (3.0, 10.0)], WINE);
    pen.plain(&[(-5.0, 18.0), (0.0, 92.0), (5.0, 18.0)], CORAL);
    for x in [-9.0, 0.0, 9.0] {
        pen.ball(vec2(x, 20.0), vec2(6.0, 4.0), LINEN);
    }
}

/// Large, and in the right.
fn goose(pen: &mut Pen, at: Vec2, time: f32) {
    let beat = 0.34 * (time * 12.0).sin();
    let lunge = (time * 6.0).sin().max(0.0);
    pen.within(at, 0.0, Vec2::splat(1.12), |pen| {
        let down = hex(0xf6f2ff);
        for (x, foot) in [(-14.0, -22.0), (24.0, 34.0)] {
            pen.rope(&[vec2(x, 34.0), vec2(foot, 2.0)], |_| 9.0, AMBER);
            pen.cut(
                &[(foot - 12.0, -6.0), (foot, 7.0), (foot + 28.0, -6.0)],
                AMBER,
            );
        }
        wing(pen, vec2(-4.0, 116.0), 0.35 + beat, mix(down, VIOLET, 0.35));
        pen.solid(
            &[
                vec2(-92.0, 92.0),
                vec2(-62.0, 66.0),
                vec2(-24.0, 34.0),
                vec2(22.0, 30.0),
                vec2(56.0, 52.0),
                vec2(66.0, 88.0),
                vec2(50.0, 122.0),
                vec2(10.0, 130.0),
                vec2(-44.0, 116.0),
            ],
            down,
        );
        pen.cut(
            &[
                (-60.0, 104.0),
                (-108.0, 122.0),
                (-100.0, 96.0),
                (-66.0, 74.0),
            ],
            down,
        );
        let head = vec2(116.0 + 16.0 * lunge, 262.0 - 20.0 * lunge);
        let neck = curve(vec2(36.0, 96.0), vec2(64.0 - 20.0 * lunge, 226.0), head, 9);
        pen.rope(&neck, |t| 52.0 - 26.0 * t.sqrt(), down);
        wing(pen, vec2(-14.0, 108.0), 0.95 + beat, down);
        pen.within(head, 0.1 - 0.35 * lunge, Vec2::splat(1.15), |pen| {
            let gape = 5.0 + 11.0 * lunge;
            pen.cut(&[(12.0, 6.0), (54.0, 6.0 + gape), (16.0, -5.0)], AMBER);
            pen.cut(&[(12.0, -2.0), (48.0, -6.0 - gape), (12.0, -12.0)], AMBER);
            pen.plain(
                &[
                    (16.0, 0.0),
                    (42.0, 2.0 + gape * 0.5),
                    (38.0, -4.0 - gape * 0.6),
                ],
                WINE,
            );
            pen.plain(&[(16.0, -3.0), (36.0, -1.0), (34.0, -6.0)], CORAL);
            pen.solid(&pen.oval(vec2(0.0, 0.0), vec2(24.0, 20.0)), down);
            pen.dot(vec2(7.0, 5.0), vec2(8.0, 8.4), WHITE);
            pen.dot(vec2(10.0, 4.6), vec2(3.8, 4.6), EYE);
            pen.line(&[(-6.0, 17.0), (17.0, 9.0)], 5.0, EYE);
            for x in [-12.0, -4.0, 4.0] {
                pen.cut(&[(x - 3.0, 16.0), (x - 9.0, 33.0), (x + 4.0, 17.0)], down);
            }
        });
    });
}

fn wing(pen: &mut Pen, at: Vec2, lift: f32, colour: Color) {
    pen.within(at, lift, Vec2::ONE, |pen| {
        for k in 0..6 {
            let k = k as f32;
            let turn = FEATHER - 0.18 * k;
            let tip = Vec2::from_angle(turn) * (142.0 - 12.0 * k);
            pen.form(&limb(vec2(0.0, 0.0), tip, 12.0, 11.0), colour);
        }
        pen.ball(vec2(-18.0, 16.0), vec2(42.0, 24.0), colour);
    });
}

/// Which way the longest feather of a wing at rest points: back, and a little up.
const FEATHER: f32 = 2.9;

fn frog(pen: &mut Pen, at: Vec2, time: f32) {
    let up = 34.0 * (time * 3.4).sin().abs();
    pen.within(at + vec2(0.0, up), 0.0, Vec2::ONE, |pen| {
        for way in [-1.0, 1.0] {
            pen.ball(vec2(way * 19.0, 3.0), vec2(12.0, 7.0), GRASS);
        }
        pen.ball(vec2(0.0, 11.0), vec2(21.0, 15.0), MINT);
        for x in [-9.0, 9.0] {
            pen.ball(vec2(x, 25.0), vec2(7.6, 7.6), MINT);
            pen.dot(vec2(x, 26.0), vec2(4.8, 4.8), WHITE);
            pen.dot(vec2(x + 1.0, 26.0), vec2(2.4, 2.8), EYE);
        }
        pen.line(&[(-11.0, 12.0), (0.0, 7.0), (11.0, 12.0)], 2.2, EMERALD);
    });
}

/// It was going so well.
fn picnic(pen: &mut Pen) {
    pen.within(vec2(330.0, 26.0), 0.0, Vec2::ONE, |pen| {
        for row in 0..3 {
            for column in 0..5 {
                let edge = |c: i32, r: i32| {
                    let (c, r) = (c as f32, r as f32);
                    (-92.0 + 36.0 * c + 10.0 * r, -34.0 + 26.0 * r)
                };
                let square = [
                    edge(column, row),
                    edge(column + 1, row),
                    edge(column + 1, row + 1),
                    edge(column, row + 1),
                ];
                pen.plain(
                    &square,
                    if (row + column) % 2 == 0 {
                        CORAL
                    } else {
                        WHITE
                    },
                );
            }
        }
        pen.within(vec2(-40.0, 16.0), 0.9, Vec2::ONE, |pen| {
            pen.cut(
                &[(-16.0, 0.0), (-20.0, 26.0), (20.0, 26.0), (16.0, 0.0)],
                SAPPHIRE,
            );
            let handle = curve(vec2(19.0, 22.0), vec2(40.0, 14.0), vec2(18.0, 6.0), 6);
            pen.ribbon(&handle, |_| 4.0, SAPPHIRE);
        });
        pen.ball(vec2(28.0, 8.0), vec2(34.0, 9.0), SKY);
        pen.cut(
            &[(2.0, 10.0), (2.0, 34.0), (46.0, 34.0), (54.0, 10.0)],
            PAPER,
        );
        pen.cut(
            &[(0.0, 32.0), (6.0, 44.0), (42.0, 42.0), (48.0, 32.0)],
            ROSE,
        );
        pen.line(&[(2.0, 22.0), (50.0, 22.0)], 4.0, RUBY);
        pen.ball(vec2(24.0, 49.0), vec2(6.0, 6.0), RUBY);
    });
}

/// They have come to watch.
fn goslings(pen: &mut Pen, time: f32) {
    for (k, x) in [462.0, 512.0, 562.0].into_iter().enumerate() {
        let hop =
            14.0 * (time * 9.0 + k as f32 * 1.4).sin().abs() - 14.0 * (k as f32 * 1.4).sin().abs();
        let y = 26.0 + if time > 0.0 { hop.max(0.0) } else { 0.0 };
        pen.within(vec2(x, y), 0.0, vec2(-1.15, 1.15), |pen| {
            for foot in [-5.0, 6.0] {
                pen.line(&[(foot, 4.0), (foot, -8.0), (foot + 6.0, -8.0)], 3.0, AMBER);
            }
            pen.ball(vec2(0.0, 10.0), vec2(18.0, 14.0), GOLD);
            pen.cut(&[(-14.0, 14.0), (-26.0, 22.0), (-14.0, 6.0)], GOLD);
            pen.ball(vec2(12.0, 28.0), vec2(11.0, 10.5), GOLD);
            pen.cut(&[(21.0, 31.0), (32.0, 27.0), (20.0, 24.0)], AMBER);
            pen.dot(vec2(14.0, 31.0), vec2(2.4, 3.0), EYE);
            pen.dot(vec2(-3.0, 10.0), vec2(8.0, 6.0), mix(GOLD, AMBER, 0.6));
        });
    }
}
