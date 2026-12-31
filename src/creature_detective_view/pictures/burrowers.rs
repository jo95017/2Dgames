//! Four odd mammals of Australia: two with pouches, and two that lay eggs.

use std::f32::consts::PI;

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, Sketch, bead, ground, iris, shadow, whole};
use super::{AMETHYST, EMERALD, GARNET, Picture, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("koala", koala, AMETHYST),
    ("common wombat", wombat, EMERALD),
    ("platypus", platypus, GARNET),
    ("short-beaked echidna", echidna, TEAL),
];

/// Awake for four hours a day. This is not one of them.
fn koala(p: &mut Sketch) {
    const FUR: Color = hex(0xa8a4b8);
    const SNOW: Color = hex(0xfff4ec);
    const BARK: Color = hex(0xd8b48c);
    const LEAF: Color = hex(0x58b068);
    p.block(
        &[(40.0, -110.0), (74.0, -110.0), (64.0, 110.0), (42.0, 110.0)],
        BARK,
    );
    if !p.is_small() {
        p.taper(
            &[(56.0, 60.0), (78.0, 74.0), (104.0, 78.0)],
            12.0,
            7.0,
            BARK,
        );
    }
    if !p.is_small() {
        for (x, y, tip) in [(80.0, 74.0, 34.0), (92.0, 76.0, 44.0), (70.0, 68.0, 30.0)]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.coat(
                &[
                    (x, y),
                    (x + 7.0, y - 14.0),
                    (x + 4.0, tip),
                    (x - 5.0, y - 16.0),
                ],
                LEAF,
            );
        }
    }
    p.coat(
        &[
            (-34.0, 4.0),
            (18.0, 6.0),
            (40.0, -28.0),
            (42.0, -70.0),
            (20.0, -98.0),
            (-36.0, -98.0),
            (-60.0, -72.0),
            (-58.0, -28.0),
        ],
        FUR,
    );
    p.coat(
        &[
            (-24.0, 0.0),
            (8.0, 0.0),
            (22.0, -36.0),
            (14.0, -82.0),
            (-20.0, -86.0),
            (-38.0, -50.0),
        ],
        SNOW,
    );
    // Legs and arms round the tree, with claws like hooks.
    for (from, by, to) in [
        ((-44.0, -80.0), (-8.0, -98.0), (30.0, -88.0)),
        ((24.0, -70.0), (44.0, -82.0), (62.0, -72.0)),
        ((22.0, -14.0), (42.0, -24.0), (62.0, -14.0)),
        ((-46.0, -26.0), (-18.0, -56.0), (48.0, -44.0)),
    ] {
        p.tube(&[from, by, to], 27.0, 21.0, FUR);
        if !p.is_small() {
            for claw in [-6.0, 1.0, 8.0] {
                p.chip(
                    &[
                        (to.0 + 4.0, to.1 + claw + 3.0),
                        (to.0 + 17.0, to.1 + claw - 5.0),
                        (to.0 + 4.0, to.1 + claw - 3.0),
                    ],
                    DARK,
                );
            }
        }
    }
    p.within((-10.0, 36.0), 0.08, 1.02, |p| {
        p.both(|p| {
            p.tufts(
                (48.0, 30.0),
                (24.0, 24.0),
                (37.0, 35.0),
                8,
                (-1.3, 2.4),
                1.7,
                FUR,
            );
            p.ball((47.0, 29.0), 25.0, 25.0, FUR);
            if !p.is_small() {
                p.tufts(
                    (47.0, 24.0),
                    (12.0, 12.0),
                    (30.0, 28.0),
                    5,
                    (-1.6, 0.7),
                    1.6,
                    SNOW,
                );
            }
            p.dot((45.0, 27.0), 14.0, 15.0, hex(0xe8b8c0));
        });
        p.coat(
            &whole(&[
                (0.0, 44.0),
                (28.0, 40.0),
                (46.0, 18.0),
                (45.0, -10.0),
                (30.0, -32.0),
                (0.0, -40.0),
            ]),
            FUR,
        );
        p.patch(
            &whole(&[
                (0.0, -18.0),
                (18.0, -14.0),
                (28.0, -24.0),
                (18.0, -35.0),
                (0.0, -39.0),
            ]),
            SNOW,
        );
        p.both(|p| {
            p.eye(
                (24.0, 6.0),
                8.0,
                8.0,
                iris(hex(0xb87830), FUR).droop(0.5).frown(-0.12),
            )
        });
        p.coat(
            &whole(&[
                (0.0, 16.0),
                (9.0, 12.0),
                (14.0, -4.0),
                (12.0, -18.0),
                (0.0, -23.0),
            ]),
            hex(0x342840),
        );
        if !p.is_small() {
            p.line(&[(-11.0, -28.0), (0.0, -31.0), (11.0, -28.0)], 2.2, DARK);
        }
    });
}

/// Built like a small sofa, and as easy to move.
fn wombat(p: &mut Sketch) {
    const FUR: Color = hex(0xa87c5c);
    const DEEP: Color = hex(0x5c4048);
    const EARTH: Color = hex(0x9c5c3c);
    ground(p, -62.0, EARTH);
    shadow(p, (8.0, -76.0), 84.0);
    p.leg(
        (32.0, -44.0),
        (34.0, -70.0),
        17.0,
        15.0,
        mix(FUR, DEEP, 0.4),
    );
    p.coat(
        &[
            (-44.0, 34.0),
            (-8.0, 58.0),
            (36.0, 58.0),
            (74.0, 36.0),
            (92.0, -4.0),
            (86.0, -44.0),
            (56.0, -62.0),
            (-30.0, -60.0),
            (-56.0, -20.0),
        ],
        FUR,
    );
    // Short legs, and long claws for digging.
    for x in [-50.0, 2.0, 56.0] {
        p.leg((x, -46.0), (x - 3.0, -74.0), 19.0, 16.0, FUR);
        for toe in [-13.0, -4.0, 5.0] {
            p.leg((x + toe, -82.0), (x + toe - 4.0, -91.0), 4.0, 1.6, CREAM);
        }
    }
    p.within((-34.0, -2.0), 0.04, 1.02, |p| {
        p.both(|p| {
            p.coat(
                &[(22.0, 32.0), (28.0, 54.0), (40.0, 50.0), (44.0, 24.0)],
                FUR,
            );
            if !p.is_small() {
                p.patch(
                    &[(29.0, 34.0), (31.0, 47.0), (38.0, 45.0), (39.0, 30.0)],
                    DEEP,
                );
            }
        });
        p.coat(
            &whole(&[
                (0.0, 40.0),
                (26.0, 38.0),
                (45.0, 18.0),
                (49.0, -10.0),
                (36.0, -34.0),
                (0.0, -40.0),
            ]),
            FUR,
        );
        p.coat(
            &whole(&[
                (0.0, -2.0),
                (22.0, -6.0),
                (30.0, -22.0),
                (18.0, -36.0),
                (0.0, -38.0),
            ]),
            mix(FUR, CREAM, 0.4),
        );
        p.both(|p| p.eye((27.0, 10.0), 7.0, 7.0, bead(FUR).droop(0.26).frown(0.1)));
        // The large bald nose.
        p.coat(
            &whole(&[
                (0.0, 9.0),
                (14.0, 6.0),
                (21.0, -6.0),
                (13.0, -16.0),
                (0.0, -14.0),
            ]),
            hex(0x483048),
        );
        p.both(|p| p.dot((9.0, -5.0), 3.6, 3.0, DARK));
        p.line(
            &[
                (-18.0, -23.0),
                (-8.0, -27.0),
                (0.0, -22.0),
                (8.0, -27.0),
                (18.0, -23.0),
            ],
            2.2,
            DARK,
        );
    });
}

/// Nobody believed in it, even with one on the table.
fn platypus(p: &mut Sketch) {
    const FUR: Color = hex(0x946044);
    const BILL: Color = hex(0x5c6c8c);
    const POOL: Color = hex(0x2c94a8);
    const BELLY: Color = hex(0xe0b088);
    ground(p, -62.0, POOL);
    // A flat tail, like a beaver's but with fur on.
    p.coat(
        &[
            (48.0, -30.0),
            (66.0, 4.0),
            (66.0, 40.0),
            (80.0, 60.0),
            (100.0, 50.0),
            (104.0, 18.0),
            (92.0, -22.0),
            (72.0, -46.0),
        ],
        mix(FUR, DARK, 0.24),
    );
    for k in 0..4 {
        let y = 42.0 - 16.0 * k as f32;
        p.line(
            &[(72.0, y - 4.0), (84.0, y + 2.0), (97.0, y - 6.0)],
            2.2,
            mix(FUR, DARK, 0.6),
        );
    }
    p.coat(
        &[
            (-30.0, 22.0),
            (10.0, 26.0),
            (48.0, 12.0),
            (76.0, -18.0),
            (72.0, -52.0),
            (40.0, -68.0),
            (-20.0, -68.0),
            (-50.0, -40.0),
        ],
        FUR,
    );
    p.patch(
        &[
            (-34.0, -44.0),
            (10.0, -48.0),
            (56.0, -48.0),
            (48.0, -66.0),
            (-20.0, -68.0),
        ],
        BELLY,
    );
    // Webs that reach past the claws.
    for (x, lean) in [(54.0, 1.0), (-2.0, 0.0)] {
        p.leg((x, -44.0), (x - 4.0, -64.0), 13.0, 10.0, FUR);
        p.coat(
            &[
                (x - 12.0, -62.0),
                (x + 6.0, -62.0),
                (x + 16.0 + lean, -82.0),
                (x + 2.0, -88.0),
                (x - 14.0, -90.0),
                (x - 28.0, -82.0),
            ],
            BILL,
        );
        for toe in [-22.0, -10.0, 3.0, 13.0] {
            p.line(
                &[(x - 3.0, -66.0), (x + toe, -84.0)],
                2.0,
                mix(BILL, DARK, 0.5),
            );
        }
    }
    p.within((-32.0, 24.0), 0.0, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 38.0),
                (24.0, 34.0),
                (38.0, 14.0),
                (36.0, -12.0),
                (20.0, -28.0),
                (0.0, -30.0),
            ]),
            FUR,
        );
        p.both(|p| {
            p.patch(
                &[(12.0, 24.0), (22.0, 27.0), (30.0, 18.0), (24.0, 12.0)],
                BELLY,
            );
            p.eye((20.0, 16.0), 7.4, 7.4, bead(FUR).droop(0.1).frown(-0.14));
        });
        // The bill, broad and soft, with a shield where it joins the face.
        p.coat(
            &whole(&[
                (0.0, 8.0),
                (20.0, 8.0),
                (25.0, -4.0),
                (30.0, -28.0),
                (36.0, -44.0),
                (24.0, -56.0),
                (0.0, -60.0),
            ]),
            BILL,
        );
        p.patch(
            &whole(&[
                (0.0, -48.0),
                (20.0, -44.0),
                (33.0, -42.0),
                (24.0, -54.0),
                (0.0, -58.0),
            ]),
            hex(0xe8a898),
        );
        p.line(
            &[
                (-34.0, -42.0),
                (-18.0, -45.0),
                (0.0, -47.0),
                (18.0, -45.0),
                (34.0, -42.0),
            ],
            2.2,
            DARK,
        );
        p.both(|p| p.dot((6.0, -31.0), 2.6, 2.0, DARK));
    });
    for (x, y) in [(-86.0, -74.0), (84.0, -78.0)] {
        p.line(
            &[(x - 14.0, y), (x, y + 3.0), (x + 14.0, y)],
            2.6,
            mix(POOL, CREAM, 0.6),
        );
    }
}

/// Prickly. Lays eggs. Eats with its nose. Does not see what the fuss is about.
fn echidna(p: &mut Sketch) {
    const FUR: Color = hex(0x6c4844);
    const QUILL: Color = hex(0xf4cc7c);
    const EARTH: Color = hex(0xb8683c);
    ground(p, -60.0, EARTH);
    shadow(p, (12.0, -74.0), 78.0);
    p.coat(
        &[
            (-46.0, 0.0),
            (-14.0, 40.0),
            (30.0, 46.0),
            (70.0, 22.0),
            (84.0, -24.0),
            (72.0, -66.0),
            (0.0, -72.0),
            (-44.0, -56.0),
        ],
        FUR,
    );
    // Quills in rows, the farthest first, all combed back.
    for (row, count) in [(1.0, 12), (0.76, 11), (0.52, 9), (0.28, 6)] {
        for k in 0..count {
            let turn = PI * (0.98 - 1.02 * k as f32 / (count - 1) as f32);
            let (x, y) = (
                20.0 + 56.0 * row * turn.cos(),
                -18.0 + 58.0 * row * turn.sin(),
            );
            let way = turn * 0.72;
            let (dx, dy) = (way.cos(), way.sin());
            let colour = if (k + count) % 2 == 0 {
                QUILL
            } else {
                mix(QUILL, FUR, 0.34)
            };
            p.chip(
                &[
                    (x - dy * 5.0, y + dx * 5.0),
                    (x + dx * 40.0, y + dy * 40.0),
                    (x + dy * 5.0, y - dx * 5.0),
                ],
                colour,
            );
        }
    }
    for x in [56.0, -8.0] {
        p.leg((x, -52.0), (x - 6.0, -72.0), 17.0, 14.0, FUR);
        for toe in [-16.0, -7.0, 2.0] {
            p.leg((x + toe, -78.0), (x + toe - 6.0, -90.0), 4.2, 1.6, CREAM);
        }
    }
    p.coat(
        &[
            (-34.0, 12.0),
            (-10.0, -2.0),
            (-4.0, -32.0),
            (-24.0, -52.0),
            (-50.0, -46.0),
            (-64.0, -26.0),
            (-58.0, 0.0),
        ],
        FUR,
    );
    // The beak is a drinking straw for ants.
    p.tube(
        &[(-50.0, -24.0), (-72.0, -38.0), (-92.0, -58.0)],
        22.0,
        9.0,
        hex(0x483848),
    );
    p.line(
        &[(-91.0, -58.0), (-98.0, -72.0), (-90.0, -80.0)],
        2.6,
        hex(0xf08c98),
    );
    for (x, y) in [
        (-80.0, -80.0),
        (-68.0, -84.0),
        (-100.0, -84.0),
        (-56.0, -80.0),
    ] {
        p.dot((x, y), 3.4, 2.4, DARK);
    }
    p.eye((-43.0, -12.0), 8.0, 8.0, bead(FUR).droop(0.18).frown(-0.2));
}
