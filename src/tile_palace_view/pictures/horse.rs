//! The Queen on a rearing horse, with a sausage on her toasting fork.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::things::{block, cloud, flag, flower, hill, rings, star};
use crate::shared::ink::{hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::face::{Mood, Pose};
use crate::tile_palace_view::palette::{
    AMBER, CORAL, DARK_WOOD, EMERALD, EYE, GILT, GOLD, GRASS, LINEN, MINT, Nest, PAPER, PINK, ROSE,
    RUBY, SAPPHIRE, SKY, SOOT, STEEL, TEAL, VIOLET, WHITE, WOOD,
};
use crate::tile_palace_view::queen::{Holds, queen};

pub fn back(pen: &mut Pen) {
    let sky = [
        hex(0xfffbe0),
        hex(0xffe67e),
        hex(0xffbe40),
        hex(0xf6862e),
        hex(0xe4503e),
        hex(0xb02858),
        hex(0x7a1c6c),
        hex(0x4c1670),
        hex(0x34105c),
    ];
    rings(pen, vec2(438.0, 392.0), 74.0, 62.0, &sky);
    sun(pen, vec2(438.0, 392.0));
    cloud(pen, vec2(82.0, 556.0), 1.15, LINEN);
    cloud(pen, vec2(214.0, 508.0), 0.62, hex(0xffc89a));
    cloud(pen, vec2(540.0, 520.0), 1.0, LINEN);
    for (x, y, size) in [
        (330.0, 566.0, 1.0),
        (376.0, 534.0, 0.8),
        (406.0, 572.0, 0.7),
    ] {
        swallow(pen, vec2(x, y), size);
    }
    kite(pen, vec2(570.0, 396.0));
    for (x, y, size) in [
        (28.0, 478.0, 11.0),
        (166.0, 566.0, 9.0),
        (118.0, 440.0, 7.0),
    ] {
        star(pen, vec2(x, y), size, GOLD);
    }
    hill(pen, 300.0, 780.0, 250.0, hex(0x8a2e74));
    hill(pen, -190.0, 300.0, 276.0, hex(0x6a2478));
    castle(pen, vec2(28.0, 238.0));
    hill(pen, 120.0, 700.0, 196.0, TEAL);
    hill(pen, -260.0, 380.0, 172.0, GRASS);
    // A road that winds back to the castle.
    let road = curve(vec2(330.0, 40.0), vec2(20.0, 110.0), vec2(74.0, 236.0), 9);
    pen.ribbon(&road, |t| 54.0 * (1.0 - t).powi(2) + 7.0, hex(0xf2b878));
    pine(pen, vec2(500.0, 168.0), 1.0);
    pine(pen, vec2(566.0, 150.0), 1.35);
    pine(pen, vec2(446.0, 178.0), 0.7);
    block(pen, -5.0, -5.0, 610.0, 78.0, mix(GRASS, EMERALD, 0.5));
    let tufts: Vec<Vec2> = (0..=24)
        .map(|k| vec2(25.0 * k as f32, 72.0 + if k % 2 == 0 { 7.0 } else { -3.0 }))
        .collect();
    pen.ribbon(&tufts, |_| 9.0, mix(GRASS, MINT, 0.35));
    fence(pen);
    for (x, y, size, petal, lean) in [
        (24.0, 6.0, 1.5, CORAL, 0.1),
        (66.0, 22.0, 1.1, GOLD, -0.1),
        (376.0, 2.0, 1.0, SKY, 0.1),
        (420.0, 14.0, 1.35, ROSE, -0.12),
        (338.0, 20.0, 0.9, WHITE, 0.0),
        (578.0, 0.0, 1.2, GOLD, 0.15),
    ] {
        flower(pen, vec2(x, y), size, petal, lean);
    }
}

/// It rose early to see this, and wishes that it had not.
fn sun(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for x in [-4.0, 40.0] {
            let lid = curve(vec2(x - 13.0, 8.0), vec2(x, -5.0), vec2(x + 13.0, 8.0), 5);
            pen.ribbon(&lid, |_| 4.6, hex(0xf6862e));
            pen.dot(vec2(x + 4.0, -20.0), vec2(9.0, 6.0), hex(0xffc89a));
        }
        let smile = curve(vec2(2.0, -30.0), vec2(20.0, -50.0), vec2(38.0, -30.0), 5);
        pen.ribbon(&smile, |_| 4.6, hex(0xf6862e));
    });
}

fn swallow(pen: &mut Pen, at: Vec2, size: f32) {
    pen.within(at, 0.2, Vec2::splat(size), |pen| {
        let ink = hex(0x34105c);
        pen.plain(&[(-4.0, 3.0), (-32.0, 17.0), (-12.0, -3.0)], ink);
        pen.plain(&[(-2.0, 3.0), (22.0, 25.0), (10.0, -2.0)], ink);
        pen.plain(
            &[(-22.0, -13.0), (-6.0, 4.0), (22.0, 5.0), (8.0, -5.0)],
            ink,
        );
    });
}

fn kite(pen: &mut Pen, at: Vec2) {
    pen.ribbon(
        &curve(at, at + vec2(-20.0, -90.0), vec2(596.0, 196.0), 6),
        |_| 2.0,
        LINEN,
    );
    pen.within(at, -0.4, Vec2::ONE, |pen| {
        pen.plain(&[(0.0, 38.0), (-24.0, 6.0), (0.0, -38.0)], CORAL);
        pen.plain(&[(0.0, 38.0), (24.0, 6.0), (0.0, -38.0)], VIOLET);
        pen.line(&[(-24.0, 6.0), (24.0, 6.0)], 2.4, LINEN);
    });
}

fn castle(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        let stone = hex(0xf4b0a0);
        for (x, wide, high, roof) in [
            (6.0, 26.0, 104.0, SAPPHIRE),
            (76.0, 30.0, 126.0, RUBY),
            (36.0, 36.0, 74.0, SAPPHIRE),
        ] {
            pen.cut(
                &[(x, 0.0), (x, high), (x + wide, high), (x + wide, 0.0)],
                stone,
            );
            let middle = x + wide / 2.0;
            if high > 90.0 {
                pen.cut(
                    &[
                        (x - 7.0, high),
                        (middle, high + 46.0),
                        (x + wide + 7.0, high),
                    ],
                    roof,
                );
                block(pen, middle - 4.0, high - 28.0, 8.0, 15.0, VIOLET);
            } else {
                for k in 0..3 {
                    block(pen, x + 13.0 * k as f32, high, 9.0, 9.0, stone);
                }
                pen.dot(vec2(middle, 18.0), vec2(9.0, 11.0), VIOLET);
                block(pen, middle - 9.0, 0.0, 18.0, 18.0, VIOLET);
            }
        }
    });
}

fn pine(pen: &mut Pen, at: Vec2, size: f32) {
    pen.within(at, 0.0, Vec2::splat(size), |pen| {
        block(pen, -4.0, -14.0, 8.0, 20.0, DARK_WOOD);
        for (y, wide) in [(0.0, 26.0), (22.0, 21.0), (44.0, 15.0)] {
            pen.cut(&[(-wide, y), (0.0, y + 42.0), (wide, y)], hex(0x166e5c));
        }
    });
}

fn fence(pen: &mut Pen) {
    for y in [70.0, 98.0] {
        pen.rope(&[vec2(452.0, y - 2.0), vec2(606.0, y + 4.0)], |_| 9.0, WOOD);
    }
    for x in [466.0, 514.0, 562.0] {
        pen.cut(
            &[
                (x - 7.0, 44.0),
                (x - 7.0, 114.0),
                (x, 124.0),
                (x + 7.0, 114.0),
                (x + 7.0, 44.0),
            ],
            WOOD,
        );
    }
    // A bird that has seen it all before.
    pen.cut(&[(528.0, 116.0), (512.0, 128.0), (532.0, 122.0)], SAPPHIRE);
    pen.ball(vec2(541.0, 116.0), vec2(15.0, 13.0), SAPPHIRE);
    pen.ball(vec2(550.0, 129.0), vec2(9.5, 9.0), SAPPHIRE);
    pen.dot(vec2(546.0, 113.0), vec2(8.0, 7.0), CORAL);
    pen.plain(&[(558.0, 131.0), (571.0, 127.0), (558.0, 125.0)], GILT);
    pen.dot(vec2(552.0, 131.0), vec2(3.0, 3.2), WHITE);
    pen.dot(vec2(553.0, 131.0), vec2(1.6, 1.8), EYE);
}

pub fn front(pen: &mut Pen, time: f32) {
    flag(pen, vec2(119.0, 408.0), 0.9, CORAL, time);
    let rear = 0.17 * (time * 4.4).sin().abs();
    rabbit(pen, time);
    let hip = vec2(196.0, 178.0);
    pen.ink.ellipse(
        pen.place.apply(vec2(238.0, 42.0)),
        vec2(96.0, 13.0) * pen.place.scale.y,
        mix(EMERALD, SOOT, 0.55),
    );
    hind_leg(pen, hip + vec2(18.0, -4.0), vec2(262.0, 58.0), 0.8);
    pen.within(hip, 0.72 + rear, Vec2::splat(1.12), |pen| {
        horse(pen, time);
    });
    hind_leg(pen, hip, vec2(212.0, 42.0), 0.0);

    let seat = hip + Vec2::from_angle(0.72 + rear).rotate(vec2(62.0, 54.0)) * 1.12;
    let alive = time > 0.25;
    let wave = 0.12 * (time * 8.8).sin();
    let pose = Pose {
        mood: if alive { Mood::Glad } else { Mood::Calm },
        look: vec2(0.7, 0.3),
        time,
        hands: [vec2(48.0, 112.0), vec2(-54.0, 160.0)],
    };
    pen.within(seat - vec2(6.0, 66.0), 0.06, Vec2::splat(0.98), |pen| {
        pen.within(pose.hands[1], 0.3 + wave, Vec2::ONE, fork);
        queen(pen, &pose, SAPPHIRE, Holds::Nothing);
    });
}

fn fork(pen: &mut Pen) {
    pen.rope(&[vec2(0.0, -26.0), vec2(0.0, 84.0)], |_| 5.0, STEEL);
    for x in [-9.0, 0.0, 9.0] {
        pen.line(&[(0.0, 80.0), (x, 90.0), (x, 116.0)], 3.4, STEEL);
    }
    let sausage = curve(vec2(-34.0, 112.0), vec2(0.0, 92.0), vec2(34.0, 114.0), 6);
    pen.rope(
        &sausage,
        |t| 17.0 - 8.0 * (2.0 * t - 1.0).powi(4),
        hex(0xd0603a),
    );
}

fn hind_leg(pen: &mut Pen, hip: Vec2, hoof: Vec2, dim: f32) {
    let coat = mix(LINEN, hex(0xb898d0), dim);
    let knee = hip + vec2(44.0, -44.0);
    let hock = vec2(hoof.x - 16.0, hoof.y + 44.0);
    pen.form(&limb(hip + vec2(4.0, 0.0), knee, 34.0, 18.0), coat);
    pen.form(&limb(knee, hock, 16.0, 10.0), coat);
    pen.form(&limb(hock, hoof + vec2(0.0, 6.0), 10.0, 8.5), coat);
    pen.cut(
        &[
            (hoof.x - 11.0, hoof.y + 8.0),
            (hoof.x + 9.0, hoof.y + 9.0),
            (hoof.x + 15.0, hoof.y - 7.0),
            (hoof.x - 13.0, hoof.y - 7.0),
        ],
        DARK_WOOD,
    );
}

/// All but its hind legs, level, with its hip at the origin.
fn horse(pen: &mut Pen, time: f32) {
    let paw = 9.0 * (time * 11.0).sin();
    let blown = 7.0 * (time * 6.0).sin();
    for k in 0..4 {
        let k = k as f32;
        let tail = curve(
            vec2(-22.0, 26.0),
            vec2(-66.0 - 5.0 * k, 58.0 - 12.0 * k),
            vec2(-84.0 + 14.0 * k, -8.0 - 18.0 * k + blown),
            6,
        );
        let colour = [AMBER, GOLD, AMBER, GILT][k as usize];
        pen.rope(&tail, |t| 15.0 - 12.0 * (2.0 * t - 1.0).powi(2), colour);
    }
    let far = mix(LINEN, hex(0xb898d0), 0.8);
    fore_leg(
        pen,
        vec2(146.0, -8.0),
        vec2(204.0, 2.0),
        vec2(212.0, -42.0 + paw),
        far,
    );
    pen.solid(
        &[
            vec2(-32.0, 8.0),
            vec2(-20.0, 38.0),
            vec2(18.0, 50.0),
            vec2(72.0, 44.0),
            vec2(130.0, 54.0),
            vec2(164.0, 40.0),
            vec2(174.0, 6.0),
            vec2(160.0, -28.0),
            vec2(118.0, -42.0),
            vec2(60.0, -40.0),
            vec2(8.0, -42.0),
            vec2(-24.0, -24.0),
        ],
        LINEN,
    );
    for (x, y, size) in [
        (4.0, 26.0, 8.0),
        (24.0, 34.0, 5.0),
        (-8.0, 6.0, 6.0),
        (18.0, 10.0, 6.5),
    ] {
        pen.dot(vec2(x, y), vec2(size, size * 0.8), hex(0xcbb2de));
    }
    // A cloth with a gold edge.
    pen.cut(
        &[(38.0, 48.0), (102.0, 50.0), (112.0, -34.0), (34.0, -32.0)],
        RUBY,
    );
    pen.line(&[(36.0, -30.0), (111.0, -32.0)], 8.0, GILT);
    star(pen, vec2(74.0, -4.0), 15.0, GOLD);
    fore_leg(
        pen,
        vec2(140.0, -14.0),
        vec2(190.0, -40.0 - paw * 0.4),
        vec2(166.0, -78.0 - paw),
        LINEN,
    );

    pen.form(
        &[
            vec2(112.0, 48.0),
            vec2(172.0, 12.0),
            vec2(206.0, 58.0),
            vec2(226.0, 98.0),
            vec2(190.0, 128.0),
            vec2(150.0, 96.0),
        ],
        LINEN,
    );
    pen.cut(&[(192.0, 118.0), (194.0, 152.0), (212.0, 126.0)], LINEN);
    pen.form(
        &[
            vec2(186.0, 122.0),
            vec2(212.0, 132.0),
            vec2(238.0, 116.0),
            vec2(272.0, 84.0),
            vec2(272.0, 66.0),
            vec2(254.0, 56.0),
            vec2(222.0, 76.0),
            vec2(196.0, 96.0),
        ],
        LINEN,
    );
    pen.ball(vec2(262.0, 70.0), vec2(14.0, 13.0), PINK);
    pen.dot(vec2(266.0, 76.0), vec2(3.0, 4.0), EYE);
    // It is not sure about this.
    pen.dot(vec2(224.0, 108.0), vec2(10.0, 11.0), WHITE);
    pen.dot(vec2(227.0, 106.0), vec2(4.6, 5.4), EYE);
    pen.dot(vec2(225.0, 109.0), vec2(1.7, 1.7), WHITE);
    pen.line(&[(244.0, 60.0), (252.0, 64.0), (258.0, 58.0)], 2.6, EYE);
    pen.line(&[(238.0, 114.0), (224.0, 76.0)], 5.0, RUBY);
    pen.line(&[(240.0, 84.0), (170.0, 74.0), (112.0, 88.0)], 3.6, RUBY);
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let root = vec2(196.0, 130.0).lerp(vec2(120.0, 60.0), t);
        let lift = blown * (0.4 + 0.6 * t);
        pen.cut(
            &[
                (root.x + 10.0, root.y + 2.0),
                (root.x - 4.0, root.y + 18.0),
                (root.x - 34.0, root.y + 14.0 + lift),
                (root.x - 12.0, root.y - 10.0),
            ],
            if k % 2 == 0 { AMBER } else { GOLD },
        );
    }
}

fn fore_leg(pen: &mut Pen, from: Vec2, knee: Vec2, hoof: Vec2, coat: Color) {
    pen.form(&limb(from, knee, 19.0, 11.0), coat);
    pen.form(&limb(knee, hoof, 10.0, 8.0), coat);
    let along = (hoof - knee).normalize_or(vec2(0.0, -1.0));
    let across = along.perp();
    pen.form(
        &[
            hoof + across * 9.0,
            hoof - across * 9.0,
            hoof + along * 15.0 - across * 12.0,
            hoof + along * 15.0 + across * 12.0,
        ],
        DARK_WOOD,
    );
}

/// It has somewhere else to be.
fn rabbit(pen: &mut Pen, time: f32) {
    let hop = 26.0 * (time * 7.0).sin().abs();
    pen.within(vec2(110.0, 48.0 + hop), 0.0, vec2(-1.0, 1.0), |pen| {
        let fur = hex(0xd89068);
        pen.ball(vec2(-26.0, 14.0), vec2(8.0, 8.0), WHITE);
        pen.form(&pen.oval(vec2(-4.0, 14.0), vec2(24.0, 16.0)), fur);
        for lean in [0.35, 0.0] {
            pen.within(vec2(16.0, 36.0), lean, Vec2::ONE, |pen| {
                pen.ball(vec2(0.0, 18.0), vec2(5.5, 18.0), fur);
                pen.dot(vec2(1.0, 18.0), vec2(2.4, 12.0), PINK);
            });
        }
        pen.ball(vec2(20.0, 28.0), vec2(14.0, 12.0), fur);
        pen.dot(vec2(24.0, 31.0), vec2(4.0, 5.0), WHITE);
        pen.dot(vec2(25.0, 31.0), vec2(2.2, 3.0), EYE);
        pen.dot(vec2(34.0, 27.0), vec2(2.6, 2.2), PINK);
        pen.ball(vec2(-12.0, 3.0), vec2(14.0, 5.0), fur);
        pen.ball(vec2(12.0, 3.0), vec2(8.0, 4.5), PAPER);
    });
}
