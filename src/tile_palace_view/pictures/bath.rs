//! Bath night, which comes once a year.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{block, chequers, star};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::mole;
use crate::tile_palace_view::palette::{
    AMBER, CORAL, EMERALD, EYE, GILT, GOLD, LINEN, MINT, NIGHT, Nest, PAPER, PINK, ROSE, RUBY,
    SAPPHIRE, SKIN, SKY, SOOT, STEEL, TEAL, VIOLET, WHITE, WINE,
};
use crate::tile_palace_view::queen::{Holds, bust};

/// How high the floor comes up the picture.
const FLOOR: f32 = 146.0;

pub fn back(pen: &mut Pen) {
    // Tiles on the wall, in a pattern that changes from place to place.
    for row in 0..8 {
        for column in 0..10 {
            let (x, y) = (60.0 * column as f32, FLOOR + 60.0 * row as f32);
            let colour = [TEAL, hex(0x0f7690), hex(0x1aa8a0)][(row * 2 + column) % 3];
            block(pen, x + 1.0, y + 1.0, 58.0, 58.0, colour);
            let middle = vec2(x + 30.0, y + 30.0);
            match (row + column * 3) % 4 {
                0 => star(pen, middle, 17.0, mix(MINT, colour, 0.25)),
                2 => pen.plain(
                    &[
                        (middle.x, middle.y + 15.0),
                        (middle.x + 15.0, middle.y),
                        (middle.x, middle.y - 15.0),
                        (middle.x - 15.0, middle.y),
                    ],
                    mix(NIGHT, colour, 0.45),
                ),
                _ => {}
            }
        }
    }
    chequers(pen, FLOOR, [hex(0x6c2c94), hex(0xf0a8c8)]);
    pen.rope(&[vec2(-10.0, FLOOR), vec2(610.0, FLOOR)], |_| 14.0, GILT);
    porthole(pen, vec2(112.0, 474.0));
    shelf(pen);
    towel(pen);
    shower(pen);
    // A mat, and a pair of slippers.
    pen.dot(vec2(300.0, 40.0), vec2(190.0, 40.0), WINE);
    pen.dot(vec2(300.0, 44.0), vec2(178.0, 34.0), CORAL);
    pen.dot(vec2(300.0, 44.0), vec2(150.0, 25.0), ROSE);
}

fn porthole(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        pen.solid(&pen.oval(Vec2::ZERO, vec2(94.0, 94.0)), GILT);
        pen.dot(Vec2::ZERO, vec2(78.0, 78.0), NIGHT);
        pen.dot(vec2(-14.0, 14.0), vec2(52.0, 52.0), hex(0x3a2c90));
        pen.dot(vec2(-14.0, 14.0), vec2(38.0, 38.0), hex(0x6a58c8));
        pen.dot(vec2(-14.0, 14.0), vec2(28.0, 28.0), LINEN);
        for (x, y, size) in [(-22.0, 22.0, 5.0), (-6.0, 8.0, 7.0), (-18.0, 2.0, 3.6)] {
            pen.dot(vec2(x, y), vec2(size, size), mix(LINEN, VIOLET, 0.3));
        }
        for (x, y, size) in [(46.0, 38.0, 9.0), (36.0, -6.0, 6.0), (-52.0, -32.0, 7.0)] {
            star(pen, vec2(x, y), size, GOLD);
        }
        // An owl on the sill, looking elsewhere.
        pen.ball(vec2(30.0, -44.0), vec2(20.0, 25.0), hex(0x9c5c3c));
        for x in [22.0, 38.0] {
            pen.dot(vec2(x, -34.0), vec2(8.0, 8.0), PAPER);
            pen.dot(vec2(x, -33.0), vec2(3.6, 3.6), EYE);
            pen.cut(
                &[(x - 6.0, -26.0), (x, -12.0), (x + 6.0, -26.0)],
                hex(0x9c5c3c),
            );
        }
        pen.cut(&[(26.0, -38.0), (34.0, -38.0), (30.0, -48.0)], GOLD);
        pen.line(&[(-78.0, 0.0), (78.0, 0.0)], 5.0, GILT);
    });
}

fn shelf(pen: &mut Pen) {
    pen.within(vec2(452.0, 446.0), 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-12.0, 0.0), (162.0, 0.0), (162.0, -12.0), (-12.0, -12.0)],
            AMBER,
        );
        let bottle = |pen: &mut Pen, x: f32, wide: f32, high: f32, colour: Color| {
            pen.cut(
                &[
                    (x - wide, 0.0),
                    (x - wide, high * 0.62),
                    (x - 5.0, high * 0.8),
                    (x + 5.0, high * 0.8),
                    (x + wide, high * 0.62),
                    (x + wide, 0.0),
                ],
                colour,
            );
            block(pen, x - 5.0, high * 0.78, 10.0, high * 0.2, GILT);
            pen.dot(vec2(x, high * 0.32), vec2(wide * 0.6, high * 0.15), LINEN);
        };
        bottle(pen, 6.0, 15.0, 88.0, RUBY);
        bottle(pen, 42.0, 19.0, 62.0, EMERALD);
        bottle(pen, 82.0, 13.0, 104.0, VIOLET);
        pen.solid(&pen.oval(vec2(124.0, 22.0), vec2(26.0, 23.0)), AMBER);
        for (x, y) in [(112.0, 26.0), (124.0, 34.0), (134.0, 20.0), (120.0, 12.0)] {
            pen.dot(vec2(x, y), vec2(4.0, 3.4), hex(0xb05a20));
        }
    });
}

fn towel(pen: &mut Pen) {
    pen.rope(&[vec2(478.0, 372.0), vec2(612.0, 372.0)], |_| 9.0, GILT);
    pen.cut(
        &[
            (500.0, 376.0),
            (500.0, 254.0),
            (574.0, 254.0),
            (574.0, 376.0),
        ],
        LINEN,
    );
    for (y, colour) in [(280.0, RUBY), (294.0, GOLD), (308.0, SAPPHIRE)] {
        pen.line(&[(500.0, y), (574.0, y)], 8.0, colour);
    }
    for k in 0..7 {
        let x = 505.0 + 11.0 * k as f32;
        pen.line(&[(x, 254.0), (x, 242.0)], 4.0, LINEN);
    }
}

fn shower(pen: &mut Pen) {
    let pipe = curve(
        vec2(262.0, 610.0),
        vec2(262.0, 566.0),
        vec2(300.0, 560.0),
        6,
    );
    pen.rope(&pipe, |_| 11.0, GILT);
    pen.cut(
        &[
            (284.0, 562.0),
            (330.0, 562.0),
            (344.0, 540.0),
            (270.0, 540.0),
        ],
        GILT,
    );
    // A rail with a curtain, drawn back out of the way.
    pen.rope(&[vec2(222.0, 592.0), vec2(612.0, 592.0)], |_| 8.0, STEEL);
    for k in 0..6 {
        let x = 372.0 + 15.0 * k as f32;
        let colour = if k % 2 == 0 { RUBY } else { ROSE };
        pen.rope(
            &curve(
                vec2(x, 590.0),
                vec2(x + 8.0, 500.0),
                vec2(x - 14.0 + 3.0 * k as f32, 408.0),
                6,
            ),
            |t| 17.0 + 3.0 * t,
            colour,
        );
        pen.dot(vec2(x, 594.0), vec2(5.0, 6.0), GILT);
    }
    pen.rope(&[vec2(350.0, 452.0), vec2(448.0, 446.0)], |_| 10.0, GOLD);
}

pub fn front(pen: &mut Pen, time: f32) {
    let alive = time > 0.25;
    drops(pen, time);
    let slosh = 5.0 * (time * 5.0).sin();
    let scrub = 17.0 * (time * 13.0).sin();
    let pose = Pose {
        mood: if alive { Mood::Laugh } else { Mood::Calm },
        look: vec2(0.7, 0.2),
        time,
        hands: [vec2(64.0, 116.0), vec2(-46.0, 166.0 + scrub)],
    };
    // A back brush, going like a fiddler's bow.
    pen.within(
        vec2(268.0, 142.0 + slosh * 0.6),
        0.04,
        Vec2::splat(1.26),
        |pen| {
            pen.within(pose.hands[1], 0.5, Vec2::ONE, |pen| {
                pen.rope(&[vec2(0.0, 26.0), vec2(0.0, -74.0)], |_| 6.0, AMBER);
                pen.cut(
                    &[(-10.0, 24.0), (-10.0, 58.0), (3.0, 58.0), (3.0, 24.0)],
                    AMBER,
                );
                for y in [28.0, 36.0, 44.0, 52.0] {
                    pen.line(&[(3.0, y), (15.0, y)], 5.0, LINEN);
                }
            });
            bust(pen, &pose, ROSE, Holds::Nothing);
        },
    );
    foot(pen, vec2(462.0, 300.0 + slosh), time);
    suds(pen, time);
    tub(pen);
    duck(pen, vec2(362.0, 292.0 + slosh), 1.0, time);
    ducklings(pen, time);
    attendant(pen, time);
    for k in 0..9 {
        let k = k as f32;
        let from = vec2(150.0 + 47.0 * k, 330.0 + 60.0 * (k * 2.4).sin());
        let rise = (34.0 + 9.0 * (k * 1.7).sin()) * time;
        let drift = 8.0 * ((time * 2.0 + k).sin() - k.sin());
        bubble(
            pen,
            from + vec2(drift, rise),
            9.0 + 6.0 * (k * 3.1).sin().abs(),
        );
    }
}

fn drops(pen: &mut Pen, time: f32) {
    for k in 0..9 {
        let x = 276.0 + 8.0 * k as f32;
        let t = (time * 1.5 + 0.37 * k as f32).fract();
        let y = 534.0 - 90.0 * t;
        pen.line(&[(x, y), (x + (x - 307.0) * 0.06, y - 15.0)], 3.4, SKY);
    }
}

fn bubble(pen: &mut Pen, at: Vec2, size: f32) {
    pen.dot(at, Vec2::splat(size), fade(mix(SKY, WHITE, 0.4), 0.55));
    let turn = |k: usize| Vec2::from_angle(TAU * k as f32 / 9.0) * size;
    let rim: Vec<Vec2> = (0..=9).map(|k| at + turn(k)).collect();
    pen.ribbon(&rim, |_| 1.8, WHITE);
    pen.dot(
        at + vec2(-0.35, 0.4) * size,
        Vec2::splat(size * 0.22),
        WHITE,
    );
}

fn foot(pen: &mut Pen, at: Vec2, time: f32) {
    pen.within(at, -0.12, Vec2::ONE, |pen| {
        pen.form(&limb(vec2(-14.0, -50.0), vec2(0.0, 14.0), 20.0, 14.0), SKIN);
        pen.form(&limb(vec2(-2.0, 10.0), vec2(8.0, 48.0), 16.0, 17.0), SKIN);
        for k in 0..5 {
            let k = k as f32;
            let wag = 5.0 * (time * 10.0 + k * 0.9).sin() - 5.0 * (k * 0.9).sin();
            let size = 9.6 - 1.2 * k;
            let toe = vec2(-8.0 + 11.0 * k + wag * 0.5, 70.0 - 2.6 * k * k + wag);
            pen.ball(toe, vec2(size * 0.8, size), SKIN);
            pen.dot(
                toe + vec2(0.0, size * 0.4),
                vec2(size * 0.42, size * 0.4),
                RUBY,
            );
        }
    });
}

fn suds(pen: &mut Pen, time: f32) {
    for k in 0..15 {
        let t = k as f32;
        let heave = 5.0 * ((time * 4.0 + t).sin() - t.sin());
        let at = vec2(124.0 + 25.0 * t, 272.0 + 9.0 * (t * 2.1).sin() + heave);
        let size = 23.0 + 5.0 * (t * 1.3).sin();
        pen.ball(
            at,
            vec2(size, size * 0.86),
            mix(WHITE, SKY, 0.12 * (k % 3) as f32),
        );
    }
}

fn tub(pen: &mut Pen) {
    for (x, way) in [(168.0, -1.0), (424.0, 1.0)] {
        let paw = curve(
            vec2(x, 118.0),
            vec2(x + way * 34.0, 96.0),
            vec2(x + way * 12.0, 58.0),
            6,
        );
        pen.rope(&paw, |t| 22.0 - 8.0 * t, GILT);
        pen.ball(vec2(x + way * 16.0, 52.0), vec2(18.0, 11.0), GILT);
    }
    let copper = hex(0xf07850);
    pen.solid(
        &[
            vec2(86.0, 262.0),
            vec2(98.0, 192.0),
            vec2(132.0, 130.0),
            vec2(186.0, 98.0),
            vec2(300.0, 88.0),
            vec2(408.0, 98.0),
            vec2(462.0, 130.0),
            vec2(496.0, 192.0),
            vec2(508.0, 262.0),
        ],
        copper,
    );
    let dark = pen.lamp.tones(copper).deep;
    for (x, foot) in [(186.0, 220.0), (298.0, 299.0), (410.0, 380.0)] {
        pen.line(&[(x, 250.0), (foot, 96.0)], 3.0, dark);
    }
    for k in 0..11 {
        pen.dot(vec2(118.0 + 36.0 * k as f32, 240.0), vec2(4.4, 4.4), GOLD);
    }
    // Her arms, in enamel.
    pen.solid(
        &[
            vec2(250.0, 216.0),
            vec2(346.0, 216.0),
            vec2(342.0, 160.0),
            vec2(298.0, 118.0),
            vec2(254.0, 160.0),
        ],
        LINEN,
    );
    pen.plain(
        &[
            (256.0, 210.0),
            (298.0, 210.0),
            (298.0, 168.0),
            (259.0, 168.0),
        ],
        RUBY,
    );
    pen.plain(
        &[
            (298.0, 168.0),
            (337.0, 168.0),
            (336.0, 162.0),
            (298.0, 126.0),
        ],
        SAPPHIRE,
    );
    star(pen, vec2(278.0, 189.0), 13.0, GOLD);
    pen.dot(vec2(317.0, 190.0), vec2(11.0, 12.0), VIOLET);
    pen.dot(vec2(281.0, 152.0), vec2(9.0, 9.0), EMERALD);
    let rim = curve(
        vec2(76.0, 270.0),
        vec2(297.0, 246.0),
        vec2(518.0, 270.0),
        10,
    );
    pen.rope(&rim, |_| 19.0, GILT);
}

fn duck(pen: &mut Pen, at: Vec2, size: f32, time: f32) {
    let rock = 0.14 * (time * 5.0).sin();
    pen.within(at, rock, Vec2::splat(size), |pen| {
        pen.solid(
            &[
                vec2(-42.0, 24.0),
                vec2(-30.0, 2.0),
                vec2(-8.0, -8.0),
                vec2(22.0, -5.0),
                vec2(34.0, 12.0),
                vec2(20.0, 28.0),
                vec2(-14.0, 26.0),
            ],
            GOLD,
        );
        pen.ball(vec2(-6.0, 11.0), vec2(17.0, 10.0), mix(GOLD, AMBER, 0.5));
        pen.solid(&pen.oval(vec2(18.0, 42.0), vec2(21.0, 20.0)), GOLD);
        pen.cut(
            &[(34.0, 46.0), (54.0, 41.0), (52.0, 34.0), (33.0, 34.0)],
            AMBER,
        );
        pen.dot(vec2(24.0, 48.0), vec2(5.0, 6.0), WHITE);
        pen.dot(vec2(25.4, 48.0), vec2(2.8, 3.8), EYE);
        pen.within(
            vec2(15.0, 58.0),
            0.12,
            Vec2::splat(0.62),
            crate::tile_palace_view::queen::crown,
        );
    });
}

/// In order of size.
fn ducklings(pen: &mut Pen, time: f32) {
    pen.within(vec2(64.0, 26.0), 0.0, Vec2::ONE, |pen| {
        // A jug of something hot.
        pen.solid(
            &[
                vec2(-46.0, 0.0),
                vec2(-54.0, 40.0),
                vec2(-34.0, 78.0),
                vec2(-36.0, 104.0),
                vec2(14.0, 104.0),
                vec2(12.0, 78.0),
                vec2(30.0, 40.0),
                vec2(22.0, 0.0),
            ],
            SAPPHIRE,
        );
        let handle = curve(vec2(12.0, 92.0), vec2(58.0, 78.0), vec2(26.0, 30.0), 6);
        pen.rope(&handle, |_| 9.0, SAPPHIRE);
        pen.ball(vec2(-12.0, 38.0), vec2(22.0, 22.0), LINEN);
        for k in 0..6 {
            let way = Vec2::from_angle(TAU * k as f32 / 6.0);
            pen.dot(vec2(-12.0, 38.0) + way * 11.0, vec2(6.0, 6.0), CORAL);
        }
        pen.dot(vec2(-12.0, 38.0), vec2(5.6, 5.6), GOLD);
    });
    for (x, size) in [(182.0, 0.72), (252.0, 0.54)] {
        let waddle = 5.0 * (time * 9.0 + x).sin() - 5.0 * x.sin();
        duck(pen, vec2(x + waddle, 24.0), size, time);
    }
    pen.cut(
        &[(306.0, 14.0), (306.0, 36.0), (352.0, 40.0), (356.0, 16.0)],
        MINT,
    );
    pen.dot(vec2(331.0, 28.0), vec2(14.0, 6.0), EMERALD);
}

/// The tiler holds the towel, and does not look.
fn attendant(pen: &mut Pen, time: f32) {
    let shuffle = 4.0 * (time * 6.0).sin();
    let pose = Pose {
        mood: Mood::Wince,
        look: Vec2::ZERO,
        time,
        hands: [vec2(48.0, 58.0), vec2(-36.0, 60.0)],
    };
    pen.within(vec2(534.0 + shuffle, 20.0), 0.0, vec2(-1.1, 1.1), |pen| {
        mole::mole(pen, &pose, mole::Kit::Nothing);
        let cloth = [
            vec2(-36.0, 66.0),
            vec2(54.0, 64.0),
            vec2(62.0, 6.0),
            vec2(10.0, -2.0),
            vec2(-42.0, 6.0),
        ];
        pen.solid(&cloth, PINK);
        for (y, colour) in [(20.0, WINE), (30.0, WHITE)] {
            pen.line(&[(-41.0, y), (60.0, y)], 7.0, colour);
        }
        for x in [-36.0, 54.0] {
            pen.ball(vec2(x, 64.0), vec2(12.0, 11.0), PINK);
            for k in 0..3 {
                let x = x - 7.0 + 7.0 * k as f32;
                pen.form(&limb(vec2(x, 60.0), vec2(x, 48.0), 3.8, 2.0), LINEN);
            }
        }
        let stitched: Vec<Vec2> = (0..=6)
            .map(|k| vec2(12.0, 44.0) + Vec2::from_angle(PI * k as f32 / 3.0) * 8.0)
            .collect();
        pen.ribbon(&stitched, |_| 3.0, mix(WINE, SOOT, 0.1));
    });
}
