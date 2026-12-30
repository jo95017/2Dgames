//! The Queen at a small supper for one.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{block, candle, star};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::mole;
use crate::tile_palace_view::palette::{
    AMBER, CORAL, DARK_WOOD, EMERALD, EYE, GILT, GOLD, GRASS, LINEN, MINT, NIGHT, Nest, PAPER,
    PINK, ROSE, RUBY, SAPPHIRE, SKY, SOOT, STEEL, TEAL, VIOLET, WHITE, WINE, WOOD,
};
use crate::tile_palace_view::queen::{Holds, bust};

/// The top of the table.
const TABLE: f32 = 224.0;

pub fn back(pen: &mut Pen) {
    // Striped paper with a gold star on every other stripe.
    for k in 0..10 {
        let x = 60.0 * k as f32;
        let green = hex(0x0f7a68);
        let colour = if k % 2 == 0 {
            green
        } else {
            mix(green, NIGHT, 0.4)
        };
        block(pen, x - 1.0, 180.0, 62.0, 430.0, colour);
    }
    for (x, y) in [(30.0, 380.0), (150.0, 296.0), (510.0, 330.0)] {
        star(pen, vec2(x, y), 14.0, GILT);
    }
    window(pen, vec2(112.0, 330.0));
    ancestor(pen, vec2(484.0, 392.0));
    // A curtain gathered up along the top.
    for k in 0..4 {
        let x = 150.0 * k as f32;
        let colour = [RUBY, AMBER, VIOLET, SAPPHIRE][k];
        for (deep, shade) in [(1.0, 0.0), (0.66, 0.3), (0.34, 0.0)] {
            let swag: Vec<Vec2> = curve(
                vec2(x - 2.0, 606.0),
                vec2(x + 75.0, 606.0 - 150.0 * deep),
                vec2(x + 152.0, 606.0),
                7,
            );
            pen.form(&swag, mix(colour, SOOT, shade));
        }
        let fringe = curve(
            vec2(x - 2.0, 606.0),
            vec2(x + 75.0, 452.0),
            vec2(x + 152.0, 606.0),
            7,
        );
        pen.ribbon(&fringe, |_| 6.0, GILT);
    }
    for x in [0.0, 150.0, 300.0, 450.0, 600.0] {
        pen.rope(&[vec2(x, 606.0), vec2(x, 566.0)], |t| 8.0 + 8.0 * t, GILT);
    }
    // Something different hangs under each.
    for (x, y) in [(52.0, 508.0), (75.0, 500.0), (98.0, 508.0)] {
        pen.ball(vec2(x, y), vec2(14.0, 15.0), CORAL);
        pen.dot(vec2(x, y + 14.0), vec2(5.0, 3.0), GOLD);
    }
    star(pen, vec2(225.0, 488.0), 26.0, GOLD);
    pen.cut(
        &[
            (352.0, 516.0),
            (398.0, 516.0),
            (396.0, 486.0),
            (375.0, 466.0),
            (354.0, 486.0),
        ],
        LINEN,
    );
    pen.plain(
        &[
            (375.0, 516.0),
            (398.0, 516.0),
            (396.0, 486.0),
            (375.0, 466.0),
        ],
        RUBY,
    );
    pen.rope(&[vec2(489.0, 500.0), vec2(561.0, 500.0)], |_| 9.0, STEEL);
    pen.rope(&[vec2(482.0, 500.0), vec2(500.0, 500.0)], |_| 24.0, GILT);
    pen.plain(&[(556.0, 510.0), (584.0, 500.0), (556.0, 490.0)], STEEL);
    // Her chair.
    pen.solid(
        &[
            vec2(214.0, 200.0),
            vec2(206.0, 380.0),
            vec2(226.0, 424.0),
            vec2(300.0, 440.0),
            vec2(374.0, 424.0),
            vec2(394.0, 380.0),
            vec2(386.0, 200.0),
        ],
        GILT,
    );
    pen.cut(
        &[
            (230.0, 200.0),
            (224.0, 378.0),
            (240.0, 408.0),
            (300.0, 420.0),
            (360.0, 408.0),
            (376.0, 378.0),
            (370.0, 200.0),
        ],
        WINE,
    );
}

fn window(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        let arch = |wide: f32, low: f32| {
            let mut points = vec![vec2(wide, low), vec2(-wide, low)];
            points.extend((0..=8).map(|k| {
                let turn = PI - PI * k as f32 / 8.0;
                vec2(0.0, 96.0) + Vec2::from_angle(turn) * wide
            }));
            points
        };
        pen.form(&arch(62.0, -8.0), PAPER);
        pen.flat(&arch(51.0, 2.0), SAPPHIRE);
        pen.dot(
            vec2(16.0, 98.0),
            vec2(26.0, 26.0),
            mix(SAPPHIRE, WHITE, 0.35),
        );
        pen.dot(vec2(16.0, 98.0), vec2(18.0, 18.0), LINEN);
        for (x, y) in [(-30.0, 112.0), (-20.0, 72.0), (30.0, 50.0)] {
            star(pen, vec2(x, y), 6.0, WHITE);
        }
        let hills = [
            vec2(-51.0, 2.0),
            vec2(-51.0, 28.0),
            vec2(-20.0, 42.0),
            vec2(10.0, 24.0),
            vec2(51.0, 36.0),
            vec2(51.0, 2.0),
        ];
        pen.flat(&hills[..4], NIGHT);
        pen.flat(&[hills[0], hills[3], hills[4], hills[5]], NIGHT);
        pen.line(&[(0.0, 0.0), (0.0, 146.0)], 5.0, PAPER);
        pen.line(&[(-52.0, 56.0), (52.0, 56.0)], 5.0, PAPER);
    });
}

/// A great-aunt, who has the family nose.
fn ancestor(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        pen.solid(&pen.oval(Vec2::ZERO, vec2(56.0, 66.0)), GILT);
        pen.dot(Vec2::ZERO, vec2(45.0, 55.0), VIOLET);
        pen.cut(
            &[
                (-30.0, -40.0),
                (-18.0, -14.0),
                (22.0, -14.0),
                (32.0, -38.0),
                (0.0, -54.0),
            ],
            TEAL,
        );
        pen.ball(vec2(2.0, -14.0), vec2(26.0, 8.0), LINEN);
        pen.ball(vec2(-2.0, 28.0), vec2(26.0, 20.0), STEEL);
        pen.ball(vec2(2.0, 8.0), vec2(20.0, 22.0), hex(0xf0b48c));
        pen.cut(&[(10.0, 10.0), (40.0, 4.0), (12.0, -2.0)], hex(0xe89478));
        for x in [2.0, 15.0] {
            pen.line(&[(x - 5.0, 12.0), (x + 4.0, 10.0)], 3.0, EYE);
        }
        pen.line(&[(4.0, -6.0), (12.0, -4.0), (19.0, -7.0)], 2.4, WINE);
    });
}

pub fn front(pen: &mut Pen, time: f32) {
    let alive = time > 0.25;
    let nod = 5.0 * (time * 7.0).sin().max(0.0);
    let munch = Pose {
        mood: match (alive, (time * 2.2).fract() < 0.5) {
            (false, _) => Mood::Keen,
            (true, true) => Mood::Glad,
            (true, false) => Mood::Shock,
        },
        look: vec2(0.6, -0.5),
        time,
        hands: [vec2(58.0, 118.0 + nod), vec2(-58.0, 112.0 - nod)],
    };
    pen.within(vec2(292.0, 120.0), 0.0, Vec2::splat(1.2), |pen| {
        bust(pen, &munch, SAPPHIRE, Holds::Nothing);
        knife(pen, munch.hands[1] + vec2(-2.0, 2.0), 0.25);
        fork(pen, munch.hands[0] + vec2(2.0, 2.0), -0.2);
        // A napkin, to save the ruff.
        pen.cut(
            &[
                (-12.0, 130.0),
                (22.0, 130.0),
                (30.0, 92.0),
                (4.0, 78.0),
                (-20.0, 94.0),
            ],
            WHITE,
        );
    });
    table(pen);
    candles(pen, vec2(74.0, TABLE - 6.0), time);
    roast(pen, vec2(196.0, TABLE - 12.0), time);
    pie(pen, vec2(330.0, TABLE - 28.0), time);
    jelly(pen, vec2(434.0, TABLE - 10.0), time);
    cakes(pen, vec2(543.0, TABLE - 16.0));
    beneath(pen, time);
}

fn knife(pen: &mut Pen, at: Vec2, lean: f32) {
    pen.within(at, lean, Vec2::ONE, |pen| {
        pen.line(&[(0.0, -10.0), (0.0, 12.0)], 6.0, WOOD);
        pen.cut(
            &[(-4.0, 10.0), (-5.0, 48.0), (3.0, 56.0), (4.0, 10.0)],
            STEEL,
        );
    });
}

fn fork(pen: &mut Pen, at: Vec2, lean: f32) {
    pen.within(at, lean, Vec2::ONE, |pen| {
        pen.line(&[(0.0, -10.0), (0.0, 34.0)], 4.0, STEEL);
        for x in [-6.0, 0.0, 6.0] {
            pen.line(&[(0.0, 30.0), (x, 36.0), (x, 54.0)], 2.6, STEEL);
        }
        pen.ball(vec2(0.0, 52.0), vec2(11.0, 9.0), CORAL);
    });
}

fn table(pen: &mut Pen) {
    block(pen, -10.0, -10.0, 620.0, TABLE + 10.0, LINEN);
    block(pen, -10.0, TABLE - 36.0, 620.0, 36.0, WHITE);
    block(
        pen,
        -10.0,
        TABLE - 42.0,
        620.0,
        7.0,
        mix(LINEN, VIOLET, 0.45),
    );
    // The cloth hangs in folds.
    for k in 0..8 {
        let x = 75.0 * k as f32 + 37.0;
        pen.plain(
            &[
                (x, TABLE - 40.0),
                (x + 12.0, TABLE - 40.0),
                (x + 32.0, -10.0),
                (x - 6.0, -10.0),
            ],
            mix(LINEN, VIOLET, 0.22),
        );
    }
    for k in 0..9 {
        let x = 75.0 * k as f32 - 37.0;
        let swag = curve(
            vec2(x, TABLE - 40.0),
            vec2(x + 37.0, TABLE - 92.0),
            vec2(x + 75.0, TABLE - 40.0),
            6,
        );
        pen.form(&swag, [RUBY, SAPPHIRE, EMERALD][k % 3]);
        pen.dot(vec2(x, TABLE - 46.0), vec2(7.0, 7.0), GOLD);
    }
}

fn candles(pen: &mut Pen, at: Vec2, time: f32) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for x in [-42.0, 42.0] {
            let arm = curve(vec2(0.0, 40.0), vec2(x, 22.0), vec2(x, 74.0), 6);
            pen.rope(&arm, |_| 7.0, GILT);
        }
        pen.rope(&[vec2(0.0, 0.0), vec2(0.0, 92.0)], |_| 10.0, GILT);
        pen.ball(vec2(0.0, 0.0), vec2(26.0, 9.0), GILT);
        for (x, y) in [(-42.0, 76.0), (0.0, 94.0), (42.0, 76.0)] {
            pen.ball(vec2(x, y), vec2(13.0, 5.0), GILT);
            candle(pen, vec2(x, y + 2.0), 32.0, time);
        }
    });
}

fn dish(pen: &mut Pen, wide: f32, colour: Color) {
    pen.ball(vec2(0.0, 0.0), vec2(wide, 11.0), colour);
    pen.dot(
        vec2(0.0, 3.0),
        vec2(wide * 0.8, 6.0),
        mix(colour, SOOT, 0.3),
    );
}

fn roast(pen: &mut Pen, at: Vec2, time: f32) {
    let jump = 7.0 * (time * 9.0).sin().max(0.0);
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        dish(pen, 72.0, STEEL);
        for (x, colour) in [(-56.0, GRASS), (-44.0, RUBY), (54.0, GRASS), (42.0, GOLD)] {
            pen.ball(vec2(x, 9.0), vec2(12.0, 10.0), colour);
        }
        pen.within(vec2(0.0, jump), 0.0, Vec2::ONE, |pen| {
            let brown = hex(0xd8782c);
            pen.solid(&pen.oval(vec2(0.0, 34.0), vec2(46.0, 31.0)), brown);
            for (x, tip) in [(-24.0, -46.0), (26.0, 50.0)] {
                pen.form(&limb(vec2(x, 28.0), vec2(tip, 56.0), 18.0, 8.0), brown);
                pen.line(&[(tip, 56.0), (tip * 1.22, 68.0)], 7.0, LINEN);
                pen.ball(vec2(tip * 1.26, 71.0), vec2(7.0, 6.0), LINEN);
            }
        });
    });
}

fn pie(pen: &mut Pen, at: Vec2, time: f32) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        let crust = hex(0xeba24c);
        pen.cut(
            &[(-44.0, 22.0), (44.0, 22.0), (34.0, -4.0), (-34.0, -4.0)],
            CORAL,
        );
        pen.solid(
            &(0..=10)
                .map(|k| {
                    vec2(0.0, 20.0) + Vec2::from_angle(PI * k as f32 / 10.0) * vec2(50.0, 26.0)
                })
                .collect::<Vec<_>>(),
            crust,
        );
        // Blackbirds, naturally.
        let up = 9.0 * (time * 5.0).sin().abs();
        for (x, way) in [(-16.0, -1.0), (14.0, 1.0)] {
            pen.within(
                vec2(x, 42.0 + if way > 0.0 { up } else { up * 0.5 }),
                0.0,
                vec2(way, 1.0),
                |pen| {
                    pen.ball(Vec2::ZERO, vec2(11.0, 11.0), hex(0x3a3470));
                    pen.cut(&[(8.0, 4.0), (22.0, 1.0), (8.0, -3.0)], GOLD);
                    pen.dot(vec2(4.0, 3.0), vec2(3.2, 3.2), WHITE);
                    pen.dot(vec2(5.0, 3.0), vec2(1.6, 1.8), EYE);
                },
            );
        }
        let edge = curve(vec2(-50.0, 22.0), vec2(0.0, 6.0), vec2(50.0, 22.0), 6);
        pen.rope(&edge, |_| 9.0, crust);
    });
}

fn jelly(pen: &mut Pen, at: Vec2, time: f32) {
    let wobble = (time * 9.0).sin() * (time * 3.0).min(1.0);
    let squash = 1.0 + 0.05 * (time * 18.0).sin() * (time * 3.0).min(1.0);
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        dish(pen, 62.0, SKY);
        for (k, (y, wide, high)) in [(6.0, 46.0, 34.0), (38.0, 35.0, 30.0), (66.0, 23.0, 26.0)]
            .into_iter()
            .enumerate()
        {
            let lean = 5.0 * wobble * (k as f32 + 0.4);
            let top = lean + 4.0 * wobble;
            let shape = [
                vec2(lean - wide, y * squash),
                vec2(top - wide * 0.86, (y + high * 0.8) * squash),
                vec2(top - wide * 0.6, (y + high) * squash),
                vec2(top + wide * 0.6, (y + high) * squash),
                vec2(top + wide * 0.86, (y + high * 0.8) * squash),
                vec2(lean + wide, y * squash),
            ];
            pen.solid(&shape, [EMERALD, MINT, EMERALD][k]);
        }
        let tip = vec2(20.0 * wobble, 100.0 * squash);
        pen.ball(tip, vec2(10.0, 10.0), RUBY);
        pen.line(
            &[(tip.x, tip.y + 8.0), (tip.x + 7.0, tip.y + 20.0)],
            2.6,
            GRASS,
        );
    });
}

fn cakes(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        dish(pen, 56.0, GILT);
        for (k, (y, wide)) in [(6.0, 46.0), (42.0, 34.0), (78.0, 22.0)]
            .into_iter()
            .enumerate()
        {
            let sponge = [ROSE, LINEN, ROSE][k];
            pen.cut(
                &[(-wide, y), (-wide, y + 36.0), (wide, y + 36.0), (wide, y)],
                sponge,
            );
            let drips = (wide / 11.0) as i32;
            for d in -drips..=drips {
                let x = d as f32 * wide / (drips as f32 + 0.3);
                let long = 12.0 + 6.0 * ((d + k as i32) % 2).abs() as f32;
                pen.flat(
                    &limb(vec2(x, y + 34.0), vec2(x, y + 36.0 - long), 5.4, 5.0),
                    WINE,
                );
            }
            pen.line(
                &[(-wide - 2.0, y + 34.0), (wide + 2.0, y + 34.0)],
                8.0,
                WINE,
            );
        }
        for x in [-36.0, -28.0, 30.0, 38.0] {
            pen.ball(vec2(x, 48.0), vec2(6.0, 6.0), GOLD);
        }
        pen.ball(vec2(0.0, 122.0), vec2(10.0, 10.0), RUBY);
    });
}

/// What goes on under the table is nobody's business.
fn beneath(pen: &mut Pen, time: f32) {
    pawed(pen, vec2(70.0, 0.0), time);
    // The tiler, who was not invited, lifts the cloth.
    let duck = 9.0 * (time * 4.0).sin();
    pen.plain(
        &[
            (150.0, -10.0),
            (176.0, 84.0),
            (226.0, 122.0),
            (276.0, 84.0),
            (304.0, -10.0),
        ],
        NIGHT,
    );
    pen.within(vec2(210.0, -62.0 + duck), 0.0, Vec2::splat(0.92), |pen| {
        let pose = Pose {
            mood: if time > 0.25 { Mood::Glad } else { Mood::Keen },
            look: vec2(0.6, 0.7),
            time,
            hands: [vec2(52.0, 92.0), vec2(-44.0, 88.0)],
        };
        mole::mole(pen, &pose, mole::Kit::Nothing);
        let bite = curve(vec2(34.0, 98.0), vec2(56.0, 112.0), vec2(82.0, 98.0), 6);
        pen.rope(&bite, |_| 14.0, hex(0xd0603a));
    });
    pen.ribbon(
        &curve(vec2(148.0, -8.0), vec2(174.0, 104.0), vec2(228.0, 124.0), 6),
        |_| 9.0,
        WHITE,
    );
    pen.ribbon(
        &curve(vec2(306.0, -8.0), vec2(282.0, 104.0), vec2(226.0, 124.0), 6),
        |_| 9.0,
        WHITE,
    );
    cheese(pen, vec2(392.0, 6.0), time);
    barrel(pen, vec2(530.0, 0.0));
}

/// Her smallest dog, hopeful.
fn pawed(pen: &mut Pen, at: Vec2, time: f32) {
    let wag = 12.0 * (time * 16.0).sin();
    pen.within(at, 0.0, Vec2::splat(1.12), |pen| {
        let coat = hex(0xe8904a);
        pen.rope(
            &[vec2(-36.0, 26.0), vec2(-54.0 + wag * 0.4, 52.0 + wag * 0.2)],
            |t| 13.0 - 6.0 * t,
            coat,
        );
        pen.form(&pen.oval(vec2(-10.0, 26.0), vec2(36.0, 22.0)), coat);
        for x in [-32.0, -14.0, 10.0, 24.0] {
            pen.form(&limb(vec2(x, 18.0), vec2(x, 2.0), 8.0, 7.0), LINEN);
        }
        pen.ball(vec2(18.0, 34.0), vec2(16.0, 20.0), LINEN);
        for (x, lean) in [(14.0, 0.25), (40.0, -0.2)] {
            pen.within(vec2(x, 72.0), lean, Vec2::ONE, |pen| {
                pen.cut(&[(-11.0, -6.0), (0.0, 30.0), (11.0, -6.0)], coat);
                pen.plain(&[(-5.0, -2.0), (0.0, 20.0), (5.0, -2.0)], PINK);
            });
        }
        pen.ball(vec2(26.0, 60.0), vec2(24.0, 20.0), coat);
        pen.ball(vec2(36.0, 52.0), vec2(16.0, 11.0), LINEN);
        pen.dot(vec2(48.0, 57.0), vec2(5.0, 4.4), EYE);
        for x in [20.0, 36.0] {
            pen.dot(vec2(x, 66.0), vec2(5.0, 5.6), WHITE);
            pen.dot(vec2(x + 1.0, 67.5), vec2(2.8, 3.4), EYE);
        }
        pen.cut(
            &[(32.0, 43.0), (42.0, 43.0), (40.0, 30.0), (34.0, 30.0)],
            CORAL,
        );
        pen.line(&[(6.0, 42.0), (20.0, 36.0), (32.0, 38.0)], 5.0, RUBY);
    });
}

fn cheese(pen: &mut Pen, at: Vec2, time: f32) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-60.0, 0.0), (-60.0, 44.0), (52.0, 44.0), (52.0, 0.0)],
            GOLD,
        );
        pen.cut(
            &[(-60.0, 44.0), (30.0, 78.0), (52.0, 44.0)],
            mix(GOLD, WHITE, 0.3),
        );
        for (x, y, size) in [
            (-38.0, 20.0, 9.0),
            (-8.0, 30.0, 6.0),
            (8.0, 12.0, 8.0),
            (38.0, 28.0, 7.0),
            (12.0, 58.0, 6.0),
        ] {
            pen.dot(vec2(x, y), vec2(size, size * 0.85), hex(0xc87820));
        }
        // Someone lives in it.
        let peep = 5.0 * (time * 6.0).sin();
        pen.within(vec2(-30.0, 58.0 + peep), 0.0, Vec2::ONE, |pen| {
            for x in [-11.0, 11.0] {
                pen.ball(vec2(x, 13.0), vec2(9.0, 9.0), STEEL);
                pen.dot(vec2(x, 13.0), vec2(5.0, 5.0), PINK);
            }
            pen.ball(Vec2::ZERO, vec2(15.0, 13.0), STEEL);
            for x in [-5.0, 5.0] {
                pen.dot(vec2(x, 3.0), vec2(2.4, 3.0), EYE);
            }
            pen.dot(vec2(0.0, -4.0), vec2(3.2, 2.6), PINK);
        });
    });
}

fn barrel(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        pen.solid(
            &[
                vec2(-38.0, 0.0),
                vec2(-48.0, 46.0),
                vec2(-38.0, 94.0),
                vec2(38.0, 94.0),
                vec2(48.0, 46.0),
                vec2(38.0, 0.0),
            ],
            WOOD,
        );
        for x in [-20.0, 0.0, 20.0] {
            pen.line(&[(x, 4.0), (x * 1.24, 46.0), (x, 90.0)], 2.4, DARK_WOOD);
        }
        for (y, wide) in [(16.0, 42.0), (78.0, 42.0)] {
            pen.rope(&[vec2(-wide, y), vec2(wide, y)], |_| 9.0, STEEL);
        }
        pen.rope(&[vec2(0.0, 34.0), vec2(0.0, 22.0)], |_| 9.0, AMBER);
        for (x, y) in [
            (-10.0, 58.0),
            (2.0, 58.0),
            (14.0, 58.0),
            (-4.0, 48.0),
            (8.0, 48.0),
        ] {
            pen.ball(vec2(x, y), vec2(7.0, 7.0), VIOLET);
        }
    });
}
