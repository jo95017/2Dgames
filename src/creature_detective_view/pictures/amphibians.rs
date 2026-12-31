//! Amphibians that are not the common frog.

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, Pupil, Sketch, bead, ground, iris, shadow, whole};
use super::{EMERALD, PLUM, Picture, SAPPHIRE, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("common toad", common_toad, TEAL),
    ("axolotl", axolotl, SAPPHIRE),
    ("fire salamander", fire_salamander, EMERALD),
    ("golden poison frog", poison_frog, PLUM),
];

/// Walks. Hopping is for frogs, and for people in a hurry.
fn common_toad(p: &mut Sketch) {
    const SKIN: Color = hex(0xa87c4c);
    const WART: Color = hex(0xe0b478);
    const DEEP: Color = hex(0x5c3c40);
    const EARTH: Color = hex(0x5c7444);
    ground(p, -66.0, EARTH);
    shadow(p, (4.0, -80.0), 86.0);
    p.coat(
        &[
            (48.0, -14.0),
            (78.0, -4.0),
            (96.0, -34.0),
            (88.0, -66.0),
            (56.0, -80.0),
            (36.0, -60.0),
        ],
        SKIN,
    );
    if !p.is_small() {
        p.line(&[(62.0, -10.0), (54.0, -32.0)], 5.0, DEEP);
    }
    if !p.is_small() {
        p.line(&[(84.0, -24.0), (68.0, -40.0)], 5.0, DEEP);
    }
    for x in [52.0, 66.0, 80.0]
        .into_iter()
        .step_by(if p.is_small() { 2 } else { 1 })
    {
        p.taper(&[(70.0, -70.0), (x, -88.0)], 7.0, 4.4, SKIN);
    }
    p.coat(
        &[
            (-40.0, 30.0),
            (0.0, 40.0),
            (40.0, 26.0),
            (70.0, -6.0),
            (68.0, -50.0),
            (36.0, -76.0),
            (-34.0, -76.0),
            (-66.0, -40.0),
            (-64.0, 0.0),
        ],
        SKIN,
    );
    p.coat(
        &[
            (-60.0, -18.0),
            (-10.0, -14.0),
            (8.0, -44.0),
            (-4.0, -74.0),
            (-36.0, -76.0),
            (-62.0, -48.0),
        ],
        hex(0xe4cca0),
    );
    // Hands turned in, like someone about to be difficult.
    for (x, side) in [(-60.0, 1.0), (10.0, -1.0)] {
        p.tube(
            &[
                (x + side * 4.0, -22.0),
                (x - side * 12.0, -48.0),
                (x + side * 2.0, -76.0),
            ],
            20.0,
            13.0,
            SKIN,
        );
        for toe in [-6.0, 5.0, 15.0] {
            p.taper(
                &[(x + side * 2.0, -76.0), (x + side * (4.0 + toe), -89.0)],
                7.0,
                4.6,
                SKIN,
            );
        }
    }
    p.within((-24.0, 24.0), 0.0, 1.02, |p| {
        p.both(|p| p.ball((30.0, 26.0), 18.0, 17.0, SKIN));
        p.coat(
            &whole(&[
                (0.0, 32.0),
                (30.0, 30.0),
                (54.0, 10.0),
                (58.0, -14.0),
                (40.0, -34.0),
                (0.0, -40.0),
            ]),
            SKIN,
        );
        p.both(|p| {
            // The poison is kept in these two lumps.
            p.ball((50.0, 14.0), 12.0, 8.0, WART);
            p.eye(
                (29.0, 25.0),
                12.4,
                12.4,
                iris(hex(0xe87c28), SKIN)
                    .pupil(Pupil::Bar)
                    .droop(0.36)
                    .frown(0.24),
            );
            p.dot((5.0, 2.0), 2.2, 1.7, DARK);
        });
        // It is not cross. It is a toad.
        p.line(
            &[
                (-55.0, -22.0),
                (-34.0, -12.0),
                (0.0, -9.0),
                (34.0, -12.0),
                (55.0, -22.0),
            ],
            3.2,
            DEEP,
        );
        if !p.is_small() {
            for (x, y, r) in [
                (-10.0, 20.0, 3.8),
                (6.0, 24.0, 3.2),
                (0.0, 12.0, 2.8),
                (-32.0, 0.0, 3.4),
                (36.0, 0.0, 3.4),
                (-18.0, -24.0, 3.0),
                (20.0, -26.0, 3.0),
            ] {
                p.dot((x, y), r, r * 0.86, WART);
            }
        }
    });
    for (x, y, r) in [
        (34.0, 14.0, 5.4),
        (48.0, 0.0, 4.6),
        (38.0, -16.0, 5.0),
        (56.0, -24.0, 5.4),
        (30.0, -40.0, 4.6),
        (48.0, -46.0, 5.0),
        (30.0, -60.0, 4.0),
        (80.0, -44.0, 4.2),
    ] {
        if p.is_small() {
            p.dot((x, y), r, r, WART);
        } else {
            p.ball((x, y), r, r * 0.86, WART);
        }
    }
}

/// Never grew up. Has no plans to.
fn axolotl(p: &mut Sketch) {
    const PINK: Color = hex(0xffb8c8);
    const FROND: Color = hex(0xe0589c);
    const BLUSH: Color = hex(0xff90b0);
    ground(p, -78.0, hex(0xd0b080));
    // A tail with a fin all round it.
    p.coat(
        &[
            (20.0, -46.0),
            (52.0, -50.0),
            (78.0, -30.0),
            (86.0, 4.0),
            (100.0, 30.0),
            (106.0, -8.0),
            (98.0, -50.0),
            (70.0, -78.0),
            (28.0, -80.0),
        ],
        hex(0xffd8e4),
    );
    p.taper(
        &[(26.0, -62.0), (62.0, -60.0), (88.0, -34.0), (98.0, 10.0)],
        30.0,
        4.0,
        PINK,
    );
    p.coat(
        &whole(&[
            (0.0, 0.0),
            (28.0, -10.0),
            (38.0, -40.0),
            (32.0, -70.0),
            (0.0, -82.0),
        ]),
        PINK,
    );
    p.patch(
        &whole(&[
            (0.0, -20.0),
            (18.0, -26.0),
            (24.0, -48.0),
            (18.0, -70.0),
            (0.0, -78.0),
        ]),
        hex(0xffe0e4),
    );
    p.both(|p| {
        p.leg((28.0, -24.0), (48.0, -46.0), 9.0, 6.0, PINK);
        if !p.is_small() {
            for (x, y) in [(50.0, -60.0), (58.0, -56.0), (63.0, -48.0)]
                .into_iter()
                .step_by(if p.is_small() { 2 } else { 1 })
            {
                p.taper(&[(48.0, -45.0), (x, y)], 5.4, 3.4, PINK);
            }
        }
        p.leg((20.0, -68.0), (32.0, -84.0), 9.0, 6.0, PINK);
        for x in [24.0, 33.0, 42.0]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.taper(&[(32.0, -84.0), (x, -95.0)], 5.4, 3.4, PINK);
        }
        // Gills on the outside, three to a side, like feathers.
        for (from, by, to) in [
            ((38.0, 48.0), (60.0, 70.0), (74.0, 90.0)),
            ((48.0, 30.0), (76.0, 42.0), (98.0, 48.0)),
            ((46.0, 12.0), (72.0, 8.0), (92.0, -8.0)),
        ] {
            let (dx, dy) = ((to.0 - from.0) * 0.2, (to.1 - from.1) * 0.2);
            let fronds = if p.is_small() { 2 } else { 4 };
            for k in 1..fronds {
                let t = k as f32 * 1.2 / fronds as f32;
                let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                p.chip(
                    &[
                        (at.0 - dx * 0.6, at.1 - dy * 0.6),
                        (at.0 + dx * 0.5 - dy, at.1 + dy * 0.5 + dx),
                        (at.0 + dx * 0.4, at.1 + dy * 0.4),
                    ],
                    FROND,
                );
                p.chip(
                    &[
                        (at.0 - dx * 0.6, at.1 - dy * 0.6),
                        (at.0 + dx * 0.5 + dy, at.1 + dy * 0.5 - dx),
                        (at.0 + dx * 0.4, at.1 + dy * 0.4),
                    ],
                    FROND,
                );
            }
            p.taper(&[from, by, to], 11.0, 4.0, BLUSH);
        }
    });
    p.within((0.0, 26.0), 0.0, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 38.0),
                (28.0, 34.0),
                (50.0, 14.0),
                (56.0, -10.0),
                (40.0, -30.0),
                (0.0, -37.0),
            ]),
            PINK,
        );
        p.both(|p| {
            if !p.is_small() {
                p.dot((40.0, -11.0), 8.4, 5.4, BLUSH);
            }
            p.eye((34.0, 8.0), 7.0, 7.0, bead(PINK).frown(0.0));
            p.dot((6.0, 0.0), 1.8, 1.4, FROND);
        });
        // The most contented mouth in the river.
        p.line(
            &[
                (-34.0, -8.0),
                (-22.0, -17.0),
                (0.0, -20.0),
                (22.0, -17.0),
                (34.0, -8.0),
            ],
            2.8,
            hex(0x9c3c6c),
        );
    });
    if !p.is_small() {
        for (x, y, r) in [(-90.0, 88.0, 5.0), (-78.0, 72.0, 3.6), (-84.0, -40.0, 4.6)] {
            p.dot((x, y), r, r, hex(0x98d8f8));
        }
    }
}

/// Not on fire. It came out of a log that was.
fn fire_salamander(p: &mut Sketch) {
    const COAL: Color = hex(0x34284c);
    const GOLD: Color = hex(0xffcc1c);
    const MOSS: Color = hex(0x78a848);
    ground(p, -56.0, MOSS);
    shadow(p, (0.0, -70.0), 86.0);
    let splash = |p: &mut Sketch, marks: &[(f32, f32, f32, f32)]| {
        for &(x, y, wide, high) in marks {
            p.patch(
                &[
                    (x - wide, y - high * 0.4),
                    (x - wide * 0.5, y + high),
                    (x + wide * 0.6, y + high * 0.7),
                    (x + wide, y - high * 0.3),
                    (x, y - high),
                ],
                GOLD,
            );
        }
    };
    p.leg(
        (-42.0, -28.0),
        (-30.0, -58.0),
        10.0,
        8.0,
        mix(COAL, DARK, 0.5),
    );
    p.leg(
        (38.0, -20.0),
        (56.0, -56.0),
        10.0,
        8.0,
        mix(COAL, DARK, 0.5),
    );
    p.tube(
        &[
            (-42.0, -20.0),
            (-74.0, -26.0),
            (-94.0, -6.0),
            (-92.0, 26.0),
            (-72.0, 42.0),
        ],
        32.0,
        7.0,
        COAL,
    );
    splash(
        p,
        &[
            (-66.0, -20.0, 10.0, 6.0),
            (-91.0, 0.0, 5.0, 9.0),
            (-87.0, 30.0, 5.0, 6.0),
        ],
    );
    p.coat(
        &[
            (-60.0, -8.0),
            (-34.0, 12.0),
            (4.0, 16.0),
            (40.0, 22.0),
            (56.0, 6.0),
            (48.0, -24.0),
            (16.0, -42.0),
            (-28.0, -46.0),
            (-58.0, -32.0),
        ],
        COAL,
    );
    splash(
        p,
        &[
            (-34.0, 0.0, 15.0, 8.0),
            (0.0, 6.0, 14.0, 7.0),
            (-12.0, -18.0, 12.0, 6.0),
            (24.0, -8.0, 11.0, 7.0),
        ],
    );
    for (hip, knee, foot) in [
        ((-44.0, -24.0), (-64.0, -44.0), (-52.0, -66.0)),
        ((30.0, -20.0), (14.0, -46.0), (32.0, -68.0)),
    ] {
        p.leg(hip, knee, 12.0, 9.0, COAL);
        p.leg(knee, foot, 9.0, 7.0, COAL);
        splash(
            p,
            &[((hip.0 + knee.0) / 2.0, (hip.1 + knee.1) / 2.0, 8.0, 6.0)],
        );
        for (x, y) in [(-9.0, -11.0), (0.0, -14.0), (9.0, -12.0), (16.0, -6.0)]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.taper(&[foot, (foot.0 + x, foot.1 + y)], 6.4, 4.4, COAL);
        }
    }
    p.within((56.0, 32.0), 0.06, 1.19, |p| {
        p.coat(
            &whole(&[
                (0.0, 32.0),
                (20.0, 29.0),
                (34.0, 12.0),
                (35.0, -8.0),
                (22.0, -24.0),
                (0.0, -29.0),
            ]),
            COAL,
        );
        p.both(|p| {
            // Two gold lumps behind the eyes, full of something nasty.
            p.patch(
                &[(4.0, 25.0), (12.0, 29.0), (21.0, 24.0), (14.0, 18.0)],
                GOLD,
            );
            p.patch(
                &[(30.0, 14.0), (35.0, 4.0), (33.0, -9.0), (28.0, -2.0)],
                GOLD,
            );
            p.eye((19.0, 6.0), 9.4, 9.4, bead(COAL).droop(0.12).frown(-0.2));
            p.dot((5.0, -8.0), 1.8, 1.5, GOLD);
        });
        p.line(
            &[
                (-28.0, -8.0),
                (-16.0, -16.0),
                (0.0, -18.0),
                (16.0, -16.0),
                (28.0, -8.0),
            ],
            2.6,
            hex(0xa890c8),
        );
    });
}

/// Please do not lick the frog. This is not a joke.
fn poison_frog(p: &mut Sketch) {
    const GOLD: Color = hex(0xffc814);
    const SHINE: Color = hex(0xfff08c);
    const DEEP: Color = hex(0xb86c1c);
    const LEAF: Color = hex(0x18a06c);
    p.coat(
        &[
            (-112.0, -40.0),
            (-40.0, -56.0),
            (40.0, -50.0),
            (112.0, -22.0),
            (92.0, -72.0),
            (20.0, -100.0),
            (-60.0, -96.0),
            (-112.0, -84.0),
        ],
        LEAF,
    );
    p.line(
        &[(-108.0, -62.0), (-20.0, -78.0), (100.0, -40.0)],
        3.4,
        mix(LEAF, CREAM, 0.4),
    );
    if !p.is_small() {
        for (a, b) in [
            ((-50.0, -74.0), (-70.0, -92.0)),
            ((20.0, -72.0), (8.0, -95.0)),
            ((60.0, -58.0), (62.0, -82.0)),
        ] {
            p.line(&[a, b], 2.6, mix(LEAF, CREAM, 0.3));
        }
    }
    // Thin legs with a round pad on every toe.
    let hand = |p: &mut Sketch, at: (f32, f32), toes: &[(f32, f32)]| {
        for &(x, y) in toes {
            let tip = (at.0 + x, at.1 + y);
            p.taper(&[at, tip], 5.4, 4.0, GOLD);
            p.dot(tip, 4.6, 3.8, DEEP);
        }
    };
    p.leg(
        (-34.0, -10.0),
        (-62.0, -28.0),
        8.0,
        6.0,
        mix(GOLD, DEEP, 0.5),
    );
    p.leg(
        (-62.0, -28.0),
        (-58.0, -58.0),
        6.0,
        4.0,
        mix(GOLD, DEEP, 0.5),
    );
    hand(
        p,
        (-58.0, -58.0),
        &[(-18.0, -4.0), (-10.0, -12.0), (2.0, -13.0)],
    );
    p.coat(
        &[
            (-34.0, 30.0),
            (4.0, 40.0),
            (44.0, 18.0),
            (70.0, -14.0),
            (72.0, -38.0),
            (44.0, -48.0),
            (0.0, -46.0),
            (-32.0, -30.0),
            (-44.0, 0.0),
        ],
        GOLD,
    );
    p.coat(
        &[
            (28.0, 0.0),
            (58.0, 0.0),
            (80.0, -22.0),
            (72.0, -46.0),
            (40.0, -52.0),
            (22.0, -30.0),
        ],
        GOLD,
    );
    p.leg((70.0, -28.0), (24.0, -48.0), 9.0, 6.0, GOLD);
    p.leg((26.0, -48.0), (54.0, -60.0), 5.4, 4.0, GOLD);
    hand(
        p,
        (54.0, -60.0),
        &[(20.0, -4.0), (16.0, -13.0), (4.0, -16.0)],
    );
    p.leg((-16.0, -10.0), (0.0, -36.0), 9.0, 7.0, GOLD);
    p.leg((0.0, -36.0), (-18.0, -64.0), 7.0, 4.6, GOLD);
    hand(
        p,
        (-18.0, -64.0),
        &[(-20.0, -6.0), (-13.0, -15.0), (0.0, -17.0), (11.0, -12.0)],
    );
    p.patch(
        &[
            (4.0, 34.0),
            (30.0, 24.0),
            (52.0, 4.0),
            (30.0, 12.0),
            (8.0, 22.0),
        ],
        SHINE,
    );
    // A tadpole getting a lift to the nearest puddle.
    p.taper(
        &[(36.0, 30.0), (54.0, 24.0), (66.0, 10.0)],
        9.0,
        2.0,
        hex(0x44304c),
    );
    p.ball((32.0, 34.0), 11.0, 9.0, hex(0x44304c));
    p.within((-30.0, 34.0), 0.06, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 36.0),
                (24.0, 38.0),
                (43.0, 20.0),
                (46.0, -2.0),
                (30.0, -24.0),
                (0.0, -32.0),
            ]),
            GOLD,
        );
        p.both(|p| {
            p.eye((30.0, 17.0), 13.4, 13.4, bead(GOLD).droop(0.1).frown(-0.12));
            p.dot((6.0, 4.0), 2.0, 1.6, DEEP);
        });
        if !p.is_small() {
            p.patch(
                &whole(&[(0.0, 32.0), (10.0, 32.0), (6.0, 22.0), (0.0, 20.0)]),
                SHINE,
            );
        }
        p.line(
            &[
                (-42.0, 0.0),
                (-26.0, -9.0),
                (0.0, -12.0),
                (26.0, -9.0),
                (42.0, 0.0),
            ],
            2.8,
            DEEP,
        );
    });
}
