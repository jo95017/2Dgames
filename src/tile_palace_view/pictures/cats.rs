//! The Queen and her cats, whose throne it is.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{Cat, Sits, candle, cat, chequers, rings, star};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::palette::{
    AMBER, CORAL, EMERALD, GILT, GOLD, MINT, Nest, PAPER, PINK, ROSE, RUBY, SAPPHIRE, SKY, SOOT,
    STEEL, TEAL, VIOLET, WINE,
};
use crate::tile_palace_view::queen::{Holds, crown, queen};

const GINGER: Cat = Cat {
    sits: Sits::Up,
    coat: hex(0xf48a2c),
    marks: Some(hex(0xb84a20)),
    eyes: MINT,
    awake: true,
};
const SNOW: Cat = Cat {
    sits: Sits::Low,
    coat: hex(0xfaf6ff),
    marks: None,
    eyes: SKY,
    awake: true,
};
const COAL: Cat = Cat {
    sits: Sits::Up,
    coat: hex(0x443c74),
    marks: None,
    eyes: GOLD,
    awake: true,
};
const SMOKE: Cat = Cat {
    sits: Sits::Low,
    coat: hex(0x8fa4d0),
    marks: Some(hex(0x5a68a4)),
    eyes: AMBER,
    awake: false,
};
const SIAM: Cat = Cat {
    sits: Sits::Hangs,
    coat: hex(0xf6dcb4),
    marks: Some(hex(0x7a4034)),
    eyes: hex(0x5cb8ff),
    awake: true,
};
const COCOA: Cat = Cat {
    sits: Sits::Low,
    coat: hex(0xb0643a),
    marks: Some(hex(0x6c3030)),
    eyes: MINT,
    awake: true,
};

pub fn back(pen: &mut Pen) {
    let rays = [
        hex(0xffe08c),
        hex(0xffb458),
        hex(0xf47a58),
        hex(0xd8486c),
        hex(0xa83084),
        hex(0x782890),
        hex(0x50248c),
        hex(0x381c74),
    ];
    rings(pen, vec2(300.0, 330.0), 110.0, 46.0, &rays);
    for k in 0..12 {
        let turn = TAU * (k as f32 + 0.5) / 12.0;
        let (a, b) = (Vec2::from_angle(turn), Vec2::from_angle(turn + 0.16));
        let middle = vec2(300.0, 330.0);
        pen.flat(
            &[
                middle + a * 150.0,
                middle + b * 150.0,
                middle + b * 460.0,
                middle + a * 460.0,
            ],
            mix(GOLD, CORAL, 0.25 + 0.05 * (k % 3) as f32),
        );
    }
    chequers(pen, 150.0, [hex(0x2a1c74), hex(0x3c8ac0)]);
    curtain(pen, 0.0, 1.0, EMERALD);
    curtain(pen, 600.0, -1.0, SAPPHIRE);
    column(pen, vec2(150.0, 140.0));
    column(pen, vec2(450.0, 140.0));
    throne(pen);
    // A carpet down the steps.
    pen.plain(
        &[
            (232.0, 134.0),
            (368.0, 134.0),
            (446.0, -10.0),
            (154.0, -10.0),
        ],
        RUBY,
    );
    for (from, to) in [
        ((240.0, 134.0), (170.0, -10.0)),
        ((360.0, 134.0), (430.0, -10.0)),
    ] {
        pen.line(&[from, to], 8.0, GILT);
    }
}

fn curtain(pen: &mut Pen, x: f32, way: f32, colour: Color) {
    for k in 0..4 {
        let k = k as f32 * 1.3;
        let fold = curve(
            vec2(x + way * (8.0 + 27.0 * k), 610.0),
            vec2(x + way * (18.0 + 34.0 * k), 420.0),
            vec2(x + way * (6.0 + 9.0 * k), 236.0),
            7,
        );
        pen.rope(&fold, |t| 52.0 - 34.0 * t, colour);
        let tail = curve(
            vec2(x + way * (6.0 + 9.0 * k), 236.0),
            vec2(x + way * (10.0 + 16.0 * k), 180.0),
            vec2(x + way * (8.0 + 15.0 * k), 120.0),
            6,
        );
        pen.rope(&tail, |t| 18.0 + 15.0 * t, colour);
    }
    let tie = [vec2(x - way * 8.0, 230.0), vec2(x + way * 58.0, 242.0)];
    pen.rope(&tie, |_| 15.0, GILT);
}

fn column(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        let marble = hex(0xf4c8c0);
        pen.cut(
            &[(-20.0, 0.0), (-17.0, 330.0), (17.0, 330.0), (20.0, 0.0)],
            marble,
        );
        for x in [-7.0, 6.0] {
            pen.line(
                &[(x, 14.0), (x * 0.9, 320.0)],
                3.0,
                pen.lamp.tones(marble).shade,
            );
        }
        pen.cut(
            &[(-29.0, 0.0), (-27.0, 16.0), (27.0, 16.0), (29.0, 0.0)],
            GILT,
        );
        pen.cut(
            &[(-20.0, 322.0), (-31.0, 350.0), (31.0, 350.0), (20.0, 322.0)],
            GILT,
        );
    });
}

fn throne(pen: &mut Pen) {
    pen.within(vec2(300.0, 120.0), 0.0, Vec2::ONE, |pen| {
        let mut shell = vec![vec2(104.0, 0.0), vec2(-104.0, 0.0), vec2(-116.0, 200.0)];
        shell.extend((1..8).map(|k| {
            let turn = PI - PI * k as f32 / 8.0;
            vec2(0.0, 220.0) + Vec2::from_angle(turn) * vec2(122.0, 120.0)
        }));
        shell.push(vec2(116.0, 200.0));
        pen.solid(&shell, GILT);
        let inner: Vec<Vec2> = shell
            .iter()
            .map(|&at| (at - vec2(0.0, 160.0)) * vec2(0.86, 0.88) + vec2(0.0, 160.0))
            .collect();
        pen.flat(&inner, WINE);
        // Buttons in the velvet.
        for row in [0, 1, 2, 4, 6] {
            for column in -3..=3 {
                let x = 28.0 * column as f32 + if row % 2 == 0 { 0.0 } else { 14.0 };
                let y = 90.0 + 32.0 * row as f32;
                if x.abs() < 92.0 && vec2(x, (y - 200.0).max(0.0)).length() < 92.0 {
                    pen.dot(vec2(x, y), vec2(4.0, 4.0), GOLD);
                }
            }
        }
    });
}

pub fn front(pen: &mut Pen, time: f32) {
    chandelier(pen, time);
    let climb = 10.0 * (time * 2.6).sin();
    pen.within(vec2(62.0, 474.0 + climb), 0.0, Vec2::splat(1.06), |pen| {
        cat(pen, &SIAM, time)
    });
    let coal = Cat {
        sits: Sits::Hangs,
        ..COAL
    };
    pen.within(vec2(548.0, 400.0 - climb), 0.0, vec2(-1.0, 1.0), |pen| {
        cat(pen, &coal, time)
    });
    pen.within(vec2(150.0, 486.0), 0.0, Vec2::splat(0.9), |pen| {
        cat(pen, &SMOKE, time)
    });
    let queenly = Cat {
        coat: ROSE,
        marks: Some(WINE),
        ..GINGER
    };
    pen.within(vec2(452.0, 486.0), 0.0, vec2(-0.86, 0.86), |pen| {
        cat(pen, &queenly, time)
    });

    let alive = time > 0.25;
    let pose = Pose {
        mood: match (alive, (time * 0.9).fract() < 0.55) {
            (false, _) => Mood::Calm,
            (true, true) => Mood::Glad,
            (true, false) => Mood::Keen,
        },
        look: vec2(0.2, -0.8),
        time,
        hands: [
            vec2(50.0, 96.0 + 7.0 * (time * 6.0).sin()),
            vec2(-50.0, 92.0),
        ],
    };
    pen.within(vec2(292.0, 108.0), 0.0, Vec2::splat(1.28), |pen| {
        queen(pen, &pose, TEAL, Holds::Nothing);
    });
    arms(pen);
    let up = |k: f32| 6.0 * (time * 7.0 + k).sin().max(0.0) * (time * 3.0).min(1.0);
    pen.within(vec2(196.0, 262.0 + up(0.0)), 0.0, vec2(0.94, 0.94), |pen| {
        cat(pen, &GINGER, time)
    });
    let tabby = Cat {
        coat: STEEL,
        marks: Some(VIOLET),
        eyes: GOLD,
        ..GINGER
    };
    pen.within(
        vec2(410.0, 262.0 + up(2.0)),
        0.0,
        vec2(-0.94, 0.94),
        |pen| cat(pen, &tabby, time),
    );
    // One in her lap, and it is not getting up.
    pen.within(vec2(300.0, 178.0), 0.0, Vec2::splat(1.0), |pen| {
        cat(pen, &SNOW, time)
    });
    floor(pen, time);
}

fn arms(pen: &mut Pen) {
    for (x, way) in [(196.0, -1.0), (404.0, 1.0)] {
        pen.within(vec2(x, 100.0), 0.0, vec2(way, 1.0), |pen| {
            pen.cut(
                &[(-18.0, 0.0), (-14.0, 150.0), (18.0, 150.0), (22.0, 0.0)],
                GILT,
            );
            pen.cut(
                &[(-9.0, 14.0), (-7.0, 132.0), (10.0, 132.0), (12.0, 14.0)],
                WINE,
            );
            pen.solid(&pen.oval(vec2(2.0, 150.0), vec2(31.0, 16.0)), GILT);
        });
    }
}

fn chandelier(pen: &mut Pen, time: f32) {
    let swing = 0.09 * (time * 2.4).sin();
    pen.within(vec2(300.0, 616.0), swing, Vec2::ONE, |pen| {
        pen.line(&[(0.0, 0.0), (0.0, -50.0)], 5.0, GILT);
        let bowl = curve(vec2(-108.0, -56.0), vec2(0.0, -98.0), vec2(108.0, -56.0), 9);
        pen.rope(&bowl, |_| 9.0, GILT);
        for x in [-106.0, -56.0, 56.0, 106.0] {
            let y = -76.0 + 20.0 * (x / 108.0_f32).powi(2);
            candle(pen, vec2(x, y), 22.0, time);
        }
        for x in [-80.0, -30.0, 30.0, 80.0] {
            pen.cut(
                &[(x - 5.0, -76.0), (x, -66.0), (x + 5.0, -76.0), (x, -94.0)],
                SKY,
            );
        }
    });
}

fn floor(pen: &mut Pen, time: f32) {
    let sit = Cat { eyes: GOLD, ..COAL };
    pen.within(vec2(72.0, 44.0), 0.0, Vec2::splat(1.24), |pen| {
        cat(pen, &sit, time);
        pen.within(vec2(4.0, 76.0), 0.1, Vec2::splat(0.62), crown);
    });
    // Wool, and somebody winding it round the furniture.
    let roll = 16.0 * (time * 3.0).sin();
    let wool = vec2(238.0 + roll, 34.0);
    let strand = curve(wool, vec2(150.0, -20.0), vec2(118.0, 34.0), 7);
    pen.ribbon(&strand, |_| 3.4, CORAL);
    pen.solid(&pen.oval(wool, vec2(27.0, 27.0)), CORAL);
    pen.within(wool, -roll / 27.0, Vec2::ONE, |pen| {
        for k in 0..3 {
            let k = k as f32;
            let wind = curve(
                vec2(-22.0, 9.0 - 9.0 * k),
                vec2(0.0, 22.0 - 12.0 * k),
                vec2(23.0, 6.0 - 9.0 * k),
                6,
            );
            pen.ribbon(&wind, |_| 2.4, WINE);
        }
    });
    pen.within(vec2(352.0, 18.0), 0.0, vec2(-1.2, 1.2), |pen| {
        cat(pen, &COCOA, time)
    });
    // A kitten in a slipper, beside its supper.
    let peep = 7.0 * (time * 6.0).sin();
    pen.within(vec2(486.0, 40.0 + peep), 0.0, Vec2::splat(0.78), |pen| {
        cat(
            pen,
            &Cat {
                sits: Sits::Up,
                eyes: SKY,
                ..SNOW
            },
            time,
        );
    });
    pen.solid(
        &[
            vec2(446.0, 12.0),
            vec2(444.0, 52.0),
            vec2(508.0, 54.0),
            vec2(538.0, 38.0),
            vec2(546.0, 20.0),
            vec2(536.0, 10.0),
        ],
        VIOLET,
    );
    pen.ball(vec2(532.0, 38.0), vec2(12.0, 12.0), PINK);
    star(pen, vec2(480.0, 32.0), 12.0, GOLD);
    pen.within(vec2(564.0, 74.0), 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-27.0, 16.0), (27.0, 16.0), (33.0, -6.0), (-33.0, -6.0)],
            SAPPHIRE,
        );
        pen.ball(vec2(0.0, 18.0), vec2(25.0, 9.0), PAPER);
        pen.cut(
            &[
                (-16.0, 18.0),
                (0.0, 26.0),
                (14.0, 20.0),
                (24.0, 29.0),
                (24.0, 13.0),
                (12.0, 17.0),
                (0.0, 12.0),
            ],
            AMBER,
        );
        pen.dot(vec2(-8.0, 20.0), vec2(2.4, 2.4), SOOT);
    });
}
