//! Things to eat, and to eat them with.

use crate::shared::ink::hex;
use crate::word_rocket_view::palette::*;
use crate::word_rocket_view::pen::Pen;

pub fn cake(pen: &mut Pen) {
    pen.oval(0.0, 74.0, 98.0, 15.0, GREY);
    pen.block(-72.0, -8.0, 144.0, 76.0, hex(0xf3b567));
    pen.block(-72.0, 34.0, 144.0, 12.0, hex(0xe4607a));
    let icing: Vec<(f32, f32)> = [(-74.0, -14.0), (0.0, -24.0), (74.0, -14.0)]
        .into_iter()
        .chain((0..=8).rev().map(|i| {
            let drip = if i % 2 == 0 { 18.0 } else { 4.0 };
            (-72.0 + 18.0 * i as f32, drip)
        }))
        .collect();
    pen.blob(&icing, PINK);
    let flicker = 2.0 * (pen.time * 13.0).sin();
    for (x, colour) in [(-40.0, TEAL), (0.0, YELLOW), (40.0, TEAL)] {
        pen.block(x - 6.0, -58.0, 12.0, 42.0, colour);
        pen.line(&[(x - 4.0, -34.0), (x + 4.0, -42.0)], 4.0, WHITE);
        pen.blob(
            &[
                (x, -92.0 - flicker),
                (x + 9.0, -72.0),
                (x, -61.0),
                (x - 9.0, -72.0),
            ],
            ORANGE,
        );
        pen.oval(x, -70.0, 4.0, 6.0, YELLOW);
    }
}

pub fn cup(pen: &mut Pen) {
    for (x, off) in [(-32.0, 0.0), (-4.0, 1.3), (24.0, 2.6)] {
        let sway = 6.0 * (pen.time * 2.0 + off).sin();
        pen.bend(
            &[
                (x, -54.0),
                (x + sway, -68.0),
                (x - sway, -82.0),
                (x + sway, -96.0),
            ],
            6.0,
            WHITE,
        );
    }
    pen.oval(-4.0, 78.0, 90.0, 13.0, TEAL_SHADE);
    pen.bend(
        &[(52.0, -16.0), (88.0, -14.0), (84.0, 26.0), (42.0, 34.0)],
        14.0,
        TEAL,
    );
    pen.blob(
        &[
            (-68.0, -34.0),
            (-4.0, -30.0),
            (60.0, -34.0),
            (54.0, 30.0),
            (30.0, 72.0),
            (-38.0, 72.0),
            (-62.0, 30.0),
        ],
        TEAL,
    );
    pen.oval(-4.0, -34.0, 64.0, 15.0, hex(0x7fdcd0));
    pen.oval(-4.0, -31.0, 52.0, 10.0, BROWN_SHADE);
    pen.oval(-4.0, 20.0, 13.0, 13.0, CREAM);
}

pub fn egg(pen: &mut Pen) {
    // In an egg cup, so that it cannot be taken for a ball or a stone.
    pen.blob(
        &[
            (0.0, -96.0),
            (36.0, -70.0),
            (54.0, -20.0),
            (40.0, 24.0),
            (0.0, 36.0),
            (-40.0, 24.0),
            (-54.0, -20.0),
            (-36.0, -70.0),
        ],
        hex(0xf8d2a6),
    );
    pen.egg(-20.0, -50.0, 10.0, 20.0, 0.35, hex(0xffeed8));
    pen.oval(0.0, 86.0, 42.0, 10.0, BLUE_SHADE);
    pen.block(-10.0, 46.0, 20.0, 38.0, BLUE);
    pen.blob(
        &[
            (-62.0, -4.0),
            (0.0, 6.0),
            (62.0, -4.0),
            (50.0, 36.0),
            (0.0, 58.0),
            (-50.0, 36.0),
        ],
        BLUE,
    );
    pen.bend(&[(-52.0, 16.0), (0.0, 28.0), (52.0, 16.0)], 7.0, WHITE);
}

pub fn fork(pen: &mut Pen) {
    for x in [-30.0, -10.0, 10.0, 30.0] {
        pen.line(&[(x, -88.0), (x, -26.0)], 8.0, GREY);
    }
    pen.blob(
        &[
            (-34.0, -40.0),
            (0.0, -36.0),
            (34.0, -40.0),
            (30.0, -10.0),
            (10.0, 10.0),
            (-10.0, 10.0),
            (-30.0, -10.0),
        ],
        GREY,
    );
    pen.line(&[(0.0, 4.0), (0.0, 86.0)], 16.0, GREY);
    pen.line(&[(-3.0, 30.0), (-3.0, 82.0)], 4.0, WHITE);
}

pub fn pear(pen: &mut Pen) {
    pen.bend(&[(0.0, -56.0), (4.0, -78.0), (16.0, -94.0)], 9.0, BROWN);
    pen.egg(38.0, -76.0, 25.0, 12.0, -0.3, GREEN_SHADE);
    pen.blob(
        &[
            (0.0, -66.0),
            (26.0, -50.0),
            (32.0, -12.0),
            (62.0, 32.0),
            (44.0, 78.0),
            (0.0, 88.0),
            (-44.0, 78.0),
            (-62.0, 32.0),
            (-32.0, -12.0),
            (-26.0, -50.0),
        ],
        hex(0xb9d94a),
    );
    pen.egg(-30.0, 28.0, 11.0, 25.0, 0.35, hex(0xdcf08c));
    for (x, y) in [(20.0, 36.0), (32.0, 54.0), (8.0, 60.0), (16.0, 8.0)] {
        pen.oval(x, y, 3.5, 3.5, hex(0x8da82e));
    }
}
