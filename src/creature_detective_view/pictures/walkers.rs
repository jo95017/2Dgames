//! Birds that would rather walk.

use std::f32::consts::PI;

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, Sketch, bead, ground, iris, shadow, whole};
use super::{EMERALD, GARNET, INDIGO, PLUM, Picture, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("common ostrich", ostrich, TEAL),
    ("Indian peafowl", peafowl, INDIGO),
    ("southern cassowary", cassowary, EMERALD),
    ("North Island brown kiwi", kiwi, PLUM),
    ("kakapo", kakapo, GARNET),
];

/// Never once put its head in the sand. Is tired of being asked.
fn ostrich(p: &mut Sketch) {
    const COAL: Color = hex(0x3c3050);
    const SNOW: Color = hex(0xfff6ec);
    const SKIN: Color = hex(0xe8b4a4);
    const SAND: Color = hex(0xd89c54);
    ground(p, -80.0, SAND);
    shadow(p, (16.0, -90.0), 50.0);
    // Two long legs, and two toes on each.
    for (hip, knee, foot) in [
        ((28.0, -26.0), (46.0, -56.0), (34.0, -88.0)),
        ((6.0, -28.0), (12.0, -60.0), (-2.0, -90.0)),
    ] {
        p.leg(hip, knee, 11.0, 5.0, SKIN);
        p.leg(knee, foot, 5.0, 4.0, SKIN);
        p.leg(foot, (foot.0 - 18.0, foot.1 - 3.0), 5.0, 3.4, SKIN);
        p.leg(foot, (foot.0 - 8.0, foot.1 - 7.0), 3.4, 2.4, SKIN);
    }
    p.tufts(
        (70.0, 2.0),
        (14.0, 14.0),
        (34.0, 32.0),
        7,
        (-1.0, 1.7),
        1.6,
        SNOW,
    );
    p.tube(
        &[(-10.0, -8.0), (-34.0, 4.0), (-32.0, 36.0), (-36.0, 70.0)],
        25.0,
        15.0,
        SKIN,
    );
    p.coat(
        &[
            (-24.0, 6.0),
            (4.0, 24.0),
            (42.0, 24.0),
            (74.0, 10.0),
            (78.0, -14.0),
            (48.0, -36.0),
            (8.0, -38.0),
            (-22.0, -20.0),
        ],
        COAL,
    );
    p.tufts(
        (26.0, -4.0),
        (34.0, 16.0),
        (60.0, 38.0),
        9,
        (3.5, 6.0),
        1.5,
        COAL,
    );
    p.coat(
        &[
            (8.0, 14.0),
            (40.0, 14.0),
            (62.0, -4.0),
            (40.0, -20.0),
            (12.0, -14.0),
        ],
        COAL,
    );
    p.tufts(
        (40.0, -8.0),
        (16.0, 8.0),
        (44.0, 28.0),
        6,
        (-1.6, 0.1),
        1.6,
        SNOW,
    );
    p.within((-38.0, 72.0), 0.0, 1.0, |p| {
        p.tufts(
            (6.0, 6.0),
            (18.0, 14.0),
            (27.0, 25.0),
            9,
            (-0.2, 2.6),
            0.6,
            COAL,
        );
        p.coat(
            &[
                (-20.0, 14.0),
                (0.0, 24.0),
                (20.0, 16.0),
                (24.0, 0.0),
                (12.0, -14.0),
                (-14.0, -12.0),
            ],
            SKIN,
        );
        p.coat(
            &[
                (-14.0, 10.0),
                (-38.0, 4.0),
                (-52.0, -4.0),
                (-46.0, -12.0),
                (-28.0, -14.0),
                (-12.0, -12.0),
            ],
            hex(0xf0a070),
        );
        p.line(
            &[(-48.0, -6.0), (-28.0, -5.0), (-8.0, -7.0)],
            2.2,
            hex(0x8c4448),
        );
        p.dot((-32.0, 1.0), 2.4, 1.6, DARK);
        for (x, y) in [(-6.0, 20.0), (2.0, 22.0), (9.0, 20.0)] {
            p.line(&[(x, y - 4.0), (x - 1.0 + x * 0.3, y + 5.0)], 2.0, DARK);
        }
        p.eye((1.0, 7.0), 10.0, 10.4, bead(SKIN).droop(0.3).frown(-0.1));
    });
}

/// Yes, all of these eyes are looking at you as well.
fn peafowl(p: &mut Sketch) {
    const BLUE: Color = hex(0x1c54e8);
    const TRAIN: Color = hex(0x0c8c64);
    const LEAF: Color = hex(0x48c878);
    const GOLD: Color = hex(0xf0b43c);
    p.tufts(
        (0.0, -46.0),
        (84.0, 118.0),
        (100.0, 142.0),
        13,
        (-0.05, PI + 0.05),
        1.9,
        LEAF,
    );
    p.dot((0.0, -46.0), 88.0, 124.0, TRAIN);
    if !p.is_small() {
        p.dot((0.0, -46.0), 46.0, 66.0, mix(TRAIN, LEAF, 0.35));
    }
    // An eye on every feather.
    for (far, count, size) in [(1.0, 8, 1.1), (0.64, 4, 0.9)]
        .into_iter()
        .step_by(if p.is_small() { 2 } else { 1 })
    {
        for k in 0..count {
            let turn = PI * (0.04 + 0.92 * k as f32 / (count - 1) as f32);
            let at = (76.0 * far * turn.cos(), -44.0 + 108.0 * far * turn.sin());

            p.dot(at, 13.0 * size, 14.0 * size, GOLD);
            p.dot((at.0, at.1 - 1.0), 9.6 * size, 10.4 * size, hex(0x30c8d8));
            p.dot((at.0, at.1 - 2.0), 5.6 * size, 6.0 * size, hex(0x24208c));
        }
    }
    p.both(|p| {
        p.leg((10.0, -78.0), (12.0, -98.0), 4.4, 3.4, hex(0xb09c94));
        if !p.is_small() {
            p.coat(
                &[
                    (20.0, -24.0),
                    (38.0, -36.0),
                    (40.0, -66.0),
                    (24.0, -86.0),
                    (16.0, -56.0),
                ],
                hex(0xd8a878),
            );
        }
    });
    p.coat(
        &whole(&[
            (0.0, 34.0),
            (13.0, 28.0),
            (15.0, 0.0),
            (28.0, -30.0),
            (30.0, -62.0),
            (16.0, -88.0),
            (0.0, -92.0),
        ]),
        BLUE,
    );
    p.patch(
        &whole(&[(0.0, -46.0), (14.0, -52.0), (12.0, -78.0), (0.0, -88.0)]),
        hex(0x2c2c80),
    );
    // The crest is a small crown on wires.
    for (x, y) in [
        (-22.0, 74.0),
        (-11.0, 80.0),
        (0.0, 82.0),
        (11.0, 80.0),
        (22.0, 74.0),
    ]
    .into_iter()
    .step_by(if p.is_small() { 2 } else { 1 })
    {
        if !p.is_small() {
            p.line(&[(x * 0.2, 50.0), (x, y)], 1.8, DARK);
        }
        p.dot((x, y), 4.8, 5.4, hex(0x3cc8f0));
    }
    p.coat(
        &whole(&[
            (0.0, 56.0),
            (14.0, 52.0),
            (22.0, 36.0),
            (18.0, 20.0),
            (0.0, 12.0),
        ]),
        BLUE,
    );
    p.both(|p| {
        p.patch(
            &[(6.0, 46.0), (14.0, 50.0), (21.0, 42.0), (14.0, 43.0)],
            CREAM,
        );
        if !p.is_small() {
            p.patch(
                &[(7.0, 30.0), (14.0, 29.0), (20.0, 31.0), (15.0, 23.0)],
                CREAM,
            );
        }
        p.eye((11.6, 37.0), 7.2, 7.2, bead(BLUE).droop(0.36).frown(0.2));
    });
    p.coat(
        &whole(&[(0.0, 34.0), (6.0, 28.0), (0.0, 14.0)]),
        hex(0xd8ccc4),
    );
}

/// The nearest thing left to a dinosaur, and it knows.
fn cassowary(p: &mut Sketch) {
    const COAL: Color = hex(0x342c48);
    const BLUE: Color = hex(0x1c88f0);
    const RED: Color = hex(0xff2c34);
    const HORN: Color = hex(0xb89068);
    p.within((0.0, -10.0), 0.0, 1.0, |p| {
        p.tufts(
            (44.0, -62.0),
            (62.0, 40.0),
            (92.0, 70.0),
            17,
            (-0.4, PI),
            1.6,
            COAL,
        );
        p.coat(
            &[
                (-30.0, -34.0),
                (10.0, -16.0),
                (60.0, -20.0),
                (98.0, -50.0),
                (110.0, -112.0),
                (-44.0, -112.0),
                (-46.0, -66.0),
            ],
            COAL,
        );
        for (x, y) in [
            (20.0, -40.0),
            (48.0, -42.0),
            (4.0, -64.0),
            (34.0, -68.0),
            (66.0, -66.0),
            (-14.0, -88.0),
            (18.0, -94.0),
            (52.0, -94.0),
        ] {
            p.taper(&[(x, y), (x + 12.0, y - 18.0)], 5.0, 1.6, hex(0x74688c));
        }
        p.tube(
            &[(16.0, -46.0), (2.0, -20.0), (6.0, 14.0), (0.0, 40.0)],
            48.0,
            32.0,
            BLUE,
        );
        // Red down the back of the neck, and two red wattles in front.
        p.coat(
            &[
                (20.0, 20.0),
                (32.0, 6.0),
                (30.0, -20.0),
                (44.0, -44.0),
                (20.0, -50.0),
                (12.0, -20.0),
            ],
            RED,
        );
        p.line(
            &[(-10.0, 0.0), (4.0, -4.0), (14.0, 0.0)],
            2.6,
            hex(0x1454a8),
        );
        p.line(
            &[(-12.0, -16.0), (2.0, -20.0), (12.0, -16.0)],
            2.6,
            hex(0x1454a8),
        );
        p.coat(
            &[
                (-4.0, 10.0),
                (10.0, 4.0),
                (8.0, -30.0),
                (0.0, -46.0),
                (-9.0, -32.0),
                (-10.0, -10.0),
            ],
            RED,
        );
        p.coat(
            &[
                (-22.0, 12.0),
                (-6.0, 8.0),
                (-8.0, -24.0),
                (-17.0, -40.0),
                (-26.0, -26.0),
                (-26.0, -6.0),
            ],
            RED,
        );
        // The helmet.
        p.coat(
            &[
                (-24.0, 60.0),
                (-24.0, 84.0),
                (-6.0, 104.0),
                (18.0, 100.0),
                (32.0, 74.0),
                (30.0, 48.0),
            ],
            HORN,
        );
        p.line(
            &[(-10.0, 66.0), (-8.0, 86.0), (4.0, 98.0)],
            3.0,
            mix(HORN, DARK, 0.4),
        );
        p.coat(
            &[
                (-34.0, 56.0),
                (-14.0, 68.0),
                (16.0, 66.0),
                (34.0, 48.0),
                (30.0, 22.0),
                (8.0, 8.0),
                (-22.0, 12.0),
                (-36.0, 32.0),
            ],
            BLUE,
        );
        p.coat(
            &[
                (-28.0, 58.0),
                (-56.0, 48.0),
                (-84.0, 28.0),
                (-80.0, 20.0),
                (-54.0, 26.0),
                (-26.0, 24.0),
            ],
            hex(0x4c4460),
        );
        p.line(&[(-78.0, 24.0), (-54.0, 34.0), (-24.0, 32.0)], 2.4, DARK);
        p.dot((-56.0, 41.0), 3.0, 2.0, DARK);
        p.dot((20.0, 32.0), 4.6, 5.0, hex(0x1454a8));
        p.eye(
            (-6.0, 45.0),
            10.6,
            10.6,
            iris(hex(0xe87828), BLUE).droop(0.24).frown(0.36),
        );
    });
}

/// The nostrils are at the far end, where the worms are.
fn kiwi(p: &mut Sketch) {
    const BROWN: Color = hex(0xa87048);
    const DEEP: Color = hex(0x60403c);
    const BILL: Color = hex(0xf8dcb4);
    const EARTH: Color = hex(0x5c8c4c);
    ground(p, -74.0, EARTH);
    shadow(p, (-22.0, -86.0), 60.0);
    for (x, foot) in [(-34.0, -40.0), (0.0, 6.0)] {
        p.leg((x, -44.0), (foot, -82.0), 10.0, 6.0, hex(0xb89888));
        for toe in [-10.0, 6.0, 20.0] {
            p.leg((foot, -82.0), (foot + toe, -91.0), 4.6, 2.4, hex(0xb89888));
        }
    }
    // Feathers like a badly kept doormat. No tail, and no wings to mention.
    p.tufts(
        (-24.0, -10.0),
        (56.0, 46.0),
        (76.0, 64.0),
        22,
        (0.9, 6.0),
        1.7,
        BROWN,
    );
    p.coat(
        &[
            (-20.0, 44.0),
            (18.0, 34.0),
            (40.0, 6.0),
            (30.0, -34.0),
            (-6.0, -56.0),
            (-50.0, -52.0),
            (-78.0, -22.0),
            (-74.0, 14.0),
            (-52.0, 38.0),
        ],
        BROWN,
    );
    for (x, y) in [
        (-52.0, 26.0),
        (-28.0, 32.0),
        (-4.0, 24.0),
        (-64.0, 4.0),
        (-40.0, 8.0),
        (-16.0, 6.0),
        (6.0, 2.0),
        (-56.0, -20.0),
        (-32.0, -18.0),
        (-8.0, -20.0),
        (14.0, -22.0),
        (-42.0, -42.0),
        (-16.0, -42.0),
    ]
    .into_iter()
    .step_by(if p.is_small() { 2 } else { 1 })
    {
        p.taper(&[(x + 4.0, y + 8.0), (x - 5.0, y - 9.0)], 5.4, 2.0, DEEP);
    }
    p.tube(&[(8.0, 4.0), (28.0, 18.0), (38.0, 28.0)], 44.0, 36.0, BROWN);
    // As long as a pencil, and for much the same grip.
    p.taper(
        &[(48.0, 32.0), (76.0, -2.0), (92.0, -56.0)],
        13.0,
        5.0,
        mix(BILL, DEEP, 0.4),
    );
    p.taper(&[(47.0, 34.0), (74.0, 0.0), (90.0, -54.0)], 8.0, 3.0, BILL);
    p.dot((90.0, -50.0), 2.4, 2.4, DARK);
    p.coat(
        &[
            (20.0, 48.0),
            (38.0, 58.0),
            (56.0, 50.0),
            (64.0, 34.0),
            (52.0, 18.0),
            (30.0, 14.0),
            (18.0, 28.0),
        ],
        BROWN,
    );
    p.line(
        &[(91.0, -56.0), (82.0, -66.0), (94.0, -72.0), (86.0, -82.0)],
        5.0,
        hex(0xf48c94),
    );
    p.eye((43.0, 40.0), 7.4, 7.4, bead(BROWN).droop(0.1).frown(0.26));
}

/// The heaviest parrot in the world. It climbs up, and then remembers that it cannot fly.
fn kakapo(p: &mut Sketch) {
    const MOSS: Color = hex(0x7cac34);
    const DEEP: Color = hex(0x3c5430);
    const STRAW: Color = hex(0xe4d47c);
    const LOG: Color = hex(0x8c5844);
    p.coat(
        &[(10.0, -60.0), (34.0, -60.0), (48.0, -104.0), (24.0, -112.0)],
        mix(MOSS, DEEP, 0.4),
    );
    p.tube(
        &[
            (-108.0, -84.0),
            (-30.0, -78.0),
            (40.0, -84.0),
            (108.0, -76.0),
        ],
        24.0,
        20.0,
        LOG,
    );
    p.coat(
        &whole(&[
            (0.0, 40.0),
            (36.0, 34.0),
            (58.0, 4.0),
            (62.0, -34.0),
            (46.0, -66.0),
            (0.0, -76.0),
        ]),
        MOSS,
    );
    p.coat(
        &whole(&[
            (0.0, 10.0),
            (28.0, 2.0),
            (36.0, -30.0),
            (26.0, -62.0),
            (0.0, -72.0),
        ]),
        mix(MOSS, STRAW, 0.6),
    );
    p.both(|p| {
        p.coat(
            &[
                (40.0, 28.0),
                (62.0, 10.0),
                (74.0, -26.0),
                (62.0, -70.0),
                (48.0, -50.0),
                (42.0, -10.0),
            ],
            MOSS,
        );
        for (x, y) in [(52.0, 6.0), (60.0, -12.0), (54.0, -28.0), (62.0, -42.0)]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.line(&[(x - 8.0, y), (x, y - 4.0), (x + 7.0, y + 1.0)], 5.2, DEEP);
        }
        if !p.is_small() {
            for (x, y) in [(10.0, -26.0), (24.0, -36.0), (12.0, -48.0)] {
                p.line(
                    &[(x - 6.0, y), (x, y - 4.0), (x + 6.0, y)],
                    3.4,
                    mix(MOSS, DEEP, 0.6),
                );
            }
        }
        for x in [12.0, 20.0, 28.0]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.leg((x, -68.0), (x + 1.0, -86.0), 5.0, 3.6, hex(0xa89c9c));
        }
    });
    p.within((0.0, 40.0), -0.1, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 46.0),
                (28.0, 42.0),
                (48.0, 20.0),
                (50.0, -8.0),
                (34.0, -32.0),
                (0.0, -40.0),
            ]),
            MOSS,
        );
        for (x, y) in [
            (-22.0, 34.0),
            (0.0, 38.0),
            (22.0, 34.0),
            (-11.0, 27.0),
            (11.0, 27.0),
        ]
        .into_iter()
        .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.line(
                &[(x - 5.0, y - 2.0), (x, y + 2.0), (x + 5.0, y - 2.0)],
                4.4,
                DEEP,
            );
        }
        p.both(|p| {
            // A round face, as an owl has, all of it whiskers.
            p.tufts(
                (20.0, 0.0),
                (16.0, 16.0),
                (29.0, 29.0),
                10,
                (-2.4, 1.5),
                1.6,
                STRAW,
            );
            p.dot((20.0, 0.0), 19.0, 19.0, STRAW);
            p.eye((23.0, 7.0), 9.0, 9.0, bead(STRAW).droop(0.16).frown(-0.3));
        });
        // A parrot's bill, broad and hooked.
        p.coat(
            &whole(&[
                (0.0, 14.0),
                (11.0, 8.0),
                (14.0, -8.0),
                (6.0, -22.0),
                (0.0, -30.0),
            ]),
            hex(0xd8d0dc),
        );
        p.both(|p| p.dot((5.0, 6.0), 2.2, 1.8, DARK));
        p.line(&[(0.0, 2.0), (0.0, -20.0)], 1.8, hex(0x948ca4));
    });
}
