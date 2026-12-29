//! Animals, most of them faces, which read best at a glance.

use crate::shared::ink::{hex, mix};
use crate::word_rocket_view::palette::*;
use crate::word_rocket_view::pen::Pen;

pub fn bear(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.oval(side * 62.0, -58.0, 30.0, 30.0, BROWN);
        pen.oval(side * 62.0, -56.0, 16.0, 16.0, TAN);
    }
    pen.oval(0.0, 6.0, 88.0, 80.0, BROWN);
    pen.oval(0.0, 36.0, 40.0, 32.0, TAN);
    pen.oval(0.0, 20.0, 15.0, 10.0, OUTLINE);
    pen.smile(0.0, 42.0, 30.0);
    pen.eye(-34.0, -6.0, 10.0);
    pen.eye(34.0, -6.0, 10.0);
}

pub fn bee(pen: &mut Pen) {
    let flap = 0.12 * (pen.time * 22.0).sin();
    let wing = hex(0xdff3ff);
    pen.egg(-8.0, -54.0, 24.0, 44.0, -0.45 + flap, wing);
    pen.egg(30.0, -56.0, 24.0, 44.0, 0.35 - flap, wing);
    pen.patch(&[(78.0, 4.0), (104.0, 14.0), (78.0, 26.0)], OUTLINE);
    pen.oval(8.0, 14.0, 80.0, 52.0, YELLOW);
    pen.oval(12.0, 14.0, 10.0, 51.0, OUTLINE);
    pen.oval(48.0, 14.0, 10.0, 44.0, OUTLINE);
    pen.oval(-54.0, 6.0, 38.0, 38.0, YELLOW);
    for (x, tip) in [(-70.0, -88.0), (-46.0, -52.0)] {
        pen.bend(&[(x, -26.0), (x - 4.0, -46.0), (tip, -58.0)], 5.0, OUTLINE);
        pen.oval(tip, -58.0, 6.0, 6.0, OUTLINE);
    }
    pen.eye(-70.0, 0.0, 8.0);
    pen.eye(-42.0, 0.0, 8.0);
    pen.smile(-56.0, 15.0, 22.0);
}

pub fn cat(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.patch(
            &[
                (side * 80.0, -10.0),
                (side * 74.0, -92.0),
                (side * 18.0, -56.0),
            ],
            ORANGE,
        );
        pen.patch(
            &[
                (side * 68.0, -40.0),
                (side * 65.0, -74.0),
                (side * 38.0, -54.0),
            ],
            PINK,
        );
    }
    pen.oval(0.0, 12.0, 86.0, 70.0, ORANGE);
    for x in [-20.0, 0.0, 20.0] {
        let foot = if x == 0.0 { -24.0 } else { -32.0 };
        pen.line(&[(x, -48.0), (x * 0.8, foot)], 7.0, hex(0xd4701f));
    }
    pen.oval(-16.0, 38.0, 22.0, 17.0, CREAM);
    pen.oval(16.0, 38.0, 22.0, 17.0, CREAM);
    pen.patch(&[(-9.0, 22.0), (9.0, 22.0), (0.0, 32.0)], hex(0xe4607a));
    pen.smile(-10.0, 38.0, 20.0);
    pen.smile(10.0, 38.0, 20.0);
    pen.eye(-36.0, 6.0, 11.0);
    pen.eye(36.0, 6.0, 11.0);
    for side in [-1.0, 1.0] {
        for tilt in [-7.0, 6.0] {
            pen.line(
                &[
                    (side * 44.0, 34.0 + tilt * 0.6),
                    (side * 98.0, 28.0 + tilt * 2.0),
                ],
                3.0,
                OUTLINE,
            );
        }
    }
}

pub fn cow(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.bend(
            &[
                (side * 34.0, -62.0),
                (side * 58.0, -76.0),
                (side * 56.0, -98.0),
            ],
            13.0,
            CREAM_SHADE,
        );
        pen.egg(side * 78.0, -38.0, 28.0, 15.0, side * 0.25, SLATE);
        pen.egg(side * 76.0, -37.0, 16.0, 7.0, side * 0.25, PINK);
    }
    pen.blob(
        &[
            (-46.0, -66.0),
            (0.0, -76.0),
            (46.0, -66.0),
            (58.0, -14.0),
            (48.0, 50.0),
            (0.0, 70.0),
            (-48.0, 50.0),
            (-58.0, -14.0),
        ],
        WHITE,
    );
    pen.blob(
        &[
            (12.0, -71.0),
            (45.0, -64.0),
            (55.0, -14.0),
            (34.0, 8.0),
            (14.0, -18.0),
        ],
        SLATE,
    );
    pen.oval(0.0, 50.0, 62.0, 38.0, PINK);
    pen.egg(-22.0, 42.0, 7.0, 10.0, 0.2, hex(0xc65f78));
    pen.egg(22.0, 42.0, 7.0, 10.0, -0.2, hex(0xc65f78));
    pen.smile(0.0, 62.0, 40.0);
    pen.eye(-28.0, -20.0, 10.0);
    pen.oval(29.0, -20.0, 14.0, 14.0, WHITE);
    pen.eye(29.0, -20.0, 10.0);
}

pub fn crab(pen: &mut Pen) {
    // Each claw is a round with a bite out of it, which opens and shuts.
    let gape = 11.0 + 5.0 * (pen.time * 3.0).sin();
    for side in [-1.0, 1.0] {
        for (k, reach) in [82.0, 86.0, 78.0].into_iter().enumerate() {
            let y = 22.0 + 16.0 * k as f32;
            pen.bend(
                &[
                    (side * 48.0, y),
                    (side * reach, y - 4.0),
                    (side * (reach + 12.0), y + 22.0),
                ],
                9.0,
                RED_SHADE,
            );
        }
        pen.bend(
            &[
                (side * 52.0, 8.0),
                (side * 80.0, -4.0),
                (side * 76.0, -30.0),
            ],
            13.0,
            RED_SHADE,
        );
        pen.blob(
            &[
                (side * 76.0, -26.0),
                (side * 50.0, -44.0),
                (side * 54.0, -78.0),
                (side * (76.0 - gape), -88.0),
                (side * 75.0, -56.0),
                (side * (78.0 + gape), -88.0),
                (side * 104.0, -72.0),
                (side * 100.0, -40.0),
            ],
            RED,
        );
        pen.line(
            &[(side * 20.0, -16.0), (side * 22.0, -40.0)],
            8.0,
            RED_SHADE,
        );
        pen.oval(side * 22.0, -44.0, 14.0, 14.0, WHITE);
        pen.eye(side * 22.0, -43.0, 8.0);
    }
    pen.oval(0.0, 26.0, 66.0, 44.0, RED);
    pen.oval(0.0, 6.0, 40.0, 13.0, hex(0xff8068));
    pen.smile(0.0, 32.0, 36.0);
}

pub fn dog(pen: &mut Pen) {
    pen.blob(
        &[
            (-44.0, -68.0),
            (0.0, -80.0),
            (44.0, -68.0),
            (64.0, -10.0),
            (54.0, 44.0),
            (0.0, 72.0),
            (-54.0, 44.0),
            (-64.0, -10.0),
        ],
        TAN,
    );
    pen.oval(32.0, -20.0, 24.0, 28.0, BROWN);
    for side in [-1.0, 1.0] {
        pen.blob(
            &[
                (side * 36.0, -72.0),
                (side * 72.0, -70.0),
                (side * 92.0, -20.0),
                (side * 84.0, 30.0),
                (side * 62.0, 18.0),
                (side * 56.0, -30.0),
            ],
            BROWN_SHADE,
        );
    }
    let pant = 5.0 * (pen.time * 6.0).sin();
    pen.blob(
        &[
            (-12.0, 46.0),
            (14.0, 46.0),
            (15.0, 74.0 + pant),
            (1.0, 88.0 + pant),
            (-13.0, 74.0 + pant),
        ],
        hex(0xf0637c),
    );
    pen.oval(-18.0, 36.0, 25.0, 20.0, CREAM);
    pen.oval(18.0, 36.0, 25.0, 20.0, CREAM);
    pen.oval(0.0, 20.0, 18.0, 13.0, OUTLINE);
    pen.smile(-14.0, 40.0, 26.0);
    pen.smile(14.0, 40.0, 26.0);
    pen.eye(-28.0, -16.0, 10.0);
    pen.eye(28.0, -16.0, 10.0);
}

pub fn duck(pen: &mut Pen) {
    let bob = 3.0 * (pen.time * 2.6).sin();
    let afloat = |points: &[(f32, f32)]| -> Vec<(f32, f32)> {
        points.iter().map(|&(x, y)| (x, y + bob)).collect()
    };
    pen.blob(
        &afloat(&[
            (-8.0, 0.0),
            (30.0, 8.0),
            (66.0, 0.0),
            (98.0, -26.0),
            (92.0, 30.0),
            (52.0, 64.0),
            (-14.0, 66.0),
            (-52.0, 36.0),
            (-44.0, 0.0),
        ]),
        YELLOW,
    );
    pen.oval(-38.0, -36.0 + bob, 40.0, 38.0, YELLOW);
    pen.blob(
        &afloat(&[
            (-68.0, -40.0),
            (-104.0, -32.0),
            (-98.0, -18.0),
            (-64.0, -18.0),
        ]),
        ORANGE,
    );
    pen.blob(
        &afloat(&[
            (4.0, 14.0),
            (44.0, 10.0),
            (72.0, 18.0),
            (46.0, 44.0),
            (14.0, 40.0),
        ]),
        GOLD,
    );
    pen.eye(-50.0, -46.0 + bob, 8.0);
    pen.water(62.0, 100.0, SKY, WHITE);
}

pub fn fish(pen: &mut Pen) {
    let swish = 7.0 * (pen.time * 5.0).sin();
    pen.blob(
        &[
            (46.0, 0.0),
            (76.0, -34.0),
            (104.0, -48.0 + swish),
            (90.0, 0.0),
            (104.0, 48.0 + swish),
            (76.0, 34.0),
        ],
        ORANGE,
    );
    pen.blob(
        &[(-24.0, -40.0), (14.0, -78.0), (44.0, -60.0), (36.0, -28.0)],
        ORANGE,
    );
    pen.blob(
        &[(-6.0, 40.0), (20.0, 70.0), (36.0, 58.0), (28.0, 30.0)],
        ORANGE,
    );
    pen.oval(-18.0, 0.0, 80.0, 52.0, TEAL);
    for (x, y) in [(6.0, -20.0), (6.0, 12.0), (30.0, -4.0), (30.0, 24.0)] {
        pen.bend(
            &[(x, y - 13.0), (x + 11.0, y), (x, y + 13.0)],
            5.0,
            TEAL_SHADE,
        );
    }
    pen.bend(
        &[(-36.0, -38.0), (-22.0, 0.0), (-36.0, 38.0)],
        6.0,
        TEAL_SHADE,
    );
    pen.oval(-60.0, -14.0, 15.0, 15.0, WHITE);
    pen.eye(-62.0, -13.0, 9.0);
    pen.smile(-72.0, 14.0, 24.0);
}

pub fn frog(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.egg(side * 70.0, 50.0, 24.0, 38.0, side * 0.5, GREEN_SHADE);
        pen.oval(side * 74.0, 82.0, 28.0, 10.0, GREEN);
        pen.oval(side * 44.0, -56.0, 30.0, 30.0, GREEN);
    }
    pen.oval(0.0, 42.0, 60.0, 46.0, GREEN);
    pen.oval(0.0, 54.0, 38.0, 32.0, hex(0xd6f0a8));
    pen.oval(0.0, -14.0, 86.0, 50.0, GREEN);
    for side in [-1.0, 1.0] {
        pen.oval(side * 44.0, -58.0, 20.0, 20.0, WHITE);
        pen.eye(side * 42.0, -57.0, 12.0);
        pen.oval(side * 64.0, 0.0, 12.0, 8.0, hex(0x86dc7c));
        pen.oval(side * 24.0, 84.0, 18.0, 9.0, GREEN);
    }
    pen.bend(
        &[
            (-56.0, -8.0),
            (-28.0, 12.0),
            (0.0, 17.0),
            (28.0, 12.0),
            (56.0, -8.0),
        ],
        6.0,
        OUTLINE,
    );
}

pub fn lion(pen: &mut Pen) {
    let mane = hex(0xc4622a);
    for i in 0..12 {
        let (sin, cos) = (i as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
        pen.oval(sin * 68.0, 2.0 + cos * 66.0, 28.0, 28.0, mane);
    }
    pen.oval(0.0, 2.0, 74.0, 72.0, mane);
    for side in [-1.0, 1.0] {
        pen.oval(side * 48.0, -46.0, 18.0, 18.0, GOLD);
        pen.oval(side * 48.0, -45.0, 9.0, 9.0, PINK);
    }
    pen.oval(0.0, 4.0, 58.0, 56.0, hex(0xffc64d));
    pen.oval(-14.0, 30.0, 19.0, 15.0, CREAM);
    pen.oval(14.0, 30.0, 19.0, 15.0, CREAM);
    pen.patch(&[(-12.0, 12.0), (12.0, 12.0), (0.0, 25.0)], BROWN_SHADE);
    pen.smile(-10.0, 30.0, 20.0);
    pen.smile(10.0, 30.0, 20.0);
    pen.eye(-24.0, -8.0, 9.0);
    pen.eye(24.0, -8.0, 9.0);
}

pub fn owl(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.patch(
            &[
                (side * 60.0, -40.0),
                (side * 58.0, -96.0),
                (side * 14.0, -66.0),
            ],
            BROWN_SHADE,
        );
    }
    pen.blob(
        &[
            (-52.0, -60.0),
            (0.0, -72.0),
            (52.0, -60.0),
            (68.0, 10.0),
            (46.0, 72.0),
            (0.0, 84.0),
            (-46.0, 72.0),
            (-68.0, 10.0),
        ],
        BROWN,
    );
    pen.oval(0.0, 38.0, 38.0, 40.0, TAN);
    for (x, y) in [
        (-16.0, 28.0),
        (16.0, 28.0),
        (0.0, 46.0),
        (-16.0, 62.0),
        (16.0, 62.0),
    ] {
        pen.bend(
            &[(x - 8.0, y - 4.0), (x, y + 4.0), (x + 8.0, y - 4.0)],
            4.0,
            BROWN,
        );
    }
    for side in [-1.0, 1.0] {
        pen.egg(side * 62.0, 24.0, 16.0, 42.0, side * 0.12, BROWN_SHADE);
        pen.oval(side * 27.0, -28.0, 28.0, 28.0, CREAM);
        pen.oval(side * 26.0, -27.0, 19.0, 19.0, YELLOW);
        pen.eye(side * 25.0, -26.0, 12.0);
        pen.oval(side * 18.0, 84.0, 14.0, 7.0, ORANGE);
    }
    pen.patch(&[(-9.0, -14.0), (9.0, -14.0), (0.0, 6.0)], ORANGE);
}

pub fn pig(pen: &mut Pen) {
    let deep = mix(PINK, RED, 0.35);
    for side in [-1.0, 1.0] {
        pen.blob(
            &[
                (side * 28.0, -58.0),
                (side * 76.0, -86.0),
                (side * 80.0, -46.0),
                (side * 62.0, -18.0),
            ],
            deep,
        );
    }
    pen.oval(0.0, 8.0, 86.0, 74.0, PINK);
    pen.oval(0.0, 24.0, 36.0, 26.0, deep);
    pen.oval(-13.0, 24.0, 7.0, 11.0, hex(0xa83a55));
    pen.oval(13.0, 24.0, 7.0, 11.0, hex(0xa83a55));
    pen.smile(0.0, 57.0, 34.0);
    pen.eye(-38.0, -10.0, 10.0);
    pen.eye(38.0, -10.0, 10.0);
}
