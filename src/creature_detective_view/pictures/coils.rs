//! Snakes that do not fit in the drawer, and turtles that do not come ashore for long.

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, P, Pupil, Sketch, bead, ground, iris, whole};
use super::{AMETHYST, EMERALD, GARNET, INDIGO, Picture, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("Burmese python", python, EMERALD),
    ("king cobra", king_cobra, GARNET),
    ("green anaconda", anaconda, AMETHYST),
    ("green sea turtle", green_turtle, INDIGO),
    ("leatherback sea turtle", leatherback, TEAL),
];

/// The outline of a blotch, an ellipse turned to lie along a snake.
fn blotch(p: &mut Sketch, at: P, angle: f32, wide: f32, high: f32, colour: Color) {
    p.within(at, angle, 1.0, |p| {
        p.patch(
            &[
                (-wide, -high * 0.6),
                (-wide * 0.6, high),
                (wide * 0.6, high * 0.8),
                (wide, -high * 0.3),
                (0.0, -high),
            ],
            colour,
        );
    });
}

/// A hug is a perfectly friendly thing.
fn python(p: &mut Sketch) {
    const SAND: Color = hex(0xe8b868);
    const CHOC: Color = hex(0x744034);
    const EDGE: Color = hex(0x34203c);
    const BRANCH: Color = hex(0x6c5464);
    let mottled = |p: &mut Sketch, marks: &[(f32, f32, f32)]| {
        for &(x, y, turn) in marks {
            if !p.is_small() {
                blotch(p, (x, y), turn, 13.5, 9.6, EDGE);
            }
            blotch(p, (x, y), turn, 10.4, 6.8, CHOC);
        }
    };
    p.tube(
        &[(-108.0, 50.0), (-30.0, 42.0), (40.0, 50.0), (108.0, 40.0)],
        24.0,
        18.0,
        BRANCH,
    );
    // Loop after loop, all of it one snake.
    p.tube(
        &[
            (20.0, -8.0),
            (34.0, 14.0),
            (32.0, 44.0),
            (48.0, 68.0),
            (72.0, 58.0),
            (78.0, 20.0),
            (72.0, -20.0),
            (62.0, -52.0),
            (76.0, -86.0),
        ],
        40.0,
        5.0,
        SAND,
    );
    mottled(
        p,
        &[
            (33.0, 40.0, 1.5),
            (52.0, 63.0, 0.3),
            (75.0, 40.0, 1.6),
            (75.0, 4.0, 1.5),
        ],
    );
    blotch(p, (67.0, -32.0), 1.2, 8.0, 5.0, CHOC);
    p.tube(
        &[
            (-6.0, -46.0),
            (-34.0, -54.0),
            (-66.0, -40.0),
            (-82.0, -4.0),
            (-76.0, 36.0),
            (-62.0, 66.0),
            (-32.0, 64.0),
            (-20.0, 30.0),
            (-14.0, -8.0),
            (18.0, -14.0),
            (32.0, 10.0),
        ],
        32.0,
        36.0,
        SAND,
    );
    mottled(
        p,
        &[
            (29.0, 9.0, 1.2),
            (4.0, -13.0, 0.0),
            (-17.0, 10.0, 1.6),
            (-26.0, 46.0, 1.8),
            (-50.0, 65.0, 0.1),
            (-72.0, 44.0, 1.1),
            (-80.0, 14.0, 1.5),
            (-77.0, -18.0, 1.8),
            (-54.0, -46.0, 2.7),
        ],
    );
    p.within((8.0, -50.0), 0.16, 1.19, |p| {
        p.taper(&[(0.0, -24.0), (-3.0, -36.0)], 2.8, 2.0, DARK);
        p.line(&[(-9.0, -44.0), (-3.0, -36.0), (4.0, -45.0)], 1.8, DARK);
        p.coat(
            &whole(&[
                (0.0, 32.0),
                (18.0, 28.0),
                (31.0, 10.0),
                (26.0, -10.0),
                (14.0, -24.0),
                (0.0, -28.0),
            ]),
            SAND,
        );
        // An arrowhead on the top of its head, to show which end to avoid.
        p.patch(
            &whole(&[
                (0.0, -8.0),
                (7.0, 4.0),
                (16.0, 28.0),
                (6.0, 22.0),
                (0.0, 28.0),
            ]),
            CHOC,
        );
        p.both(|p| {
            p.taper(&[(25.0, 2.0), (30.0, -4.0), (22.0, -16.0)], 7.0, 3.0, CHOC);
            p.eye(
                (17.5, 3.0),
                8.0,
                8.0,
                iris(hex(0xc87c30), SAND)
                    .pupil(Pupil::Slit)
                    .droop(0.36)
                    .frown(0.1),
            );
            p.dot((5.0, -15.0), 1.8, 1.5, EDGE);
        });
        p.line(
            &[
                (-22.0, -14.0),
                (-10.0, -21.0),
                (0.0, -22.0),
                (10.0, -21.0),
                (22.0, -14.0),
            ],
            2.2,
            EDGE,
        );
    });
}

/// Stands up to see you. Would rather you did not come up to see it.
fn king_cobra(p: &mut Sketch) {
    const OLIVE: Color = hex(0x949444);
    const DEEP: Color = hex(0x443c3c);
    const PALE: Color = hex(0xffe8a4);
    const LEAVES: Color = hex(0x744c60);
    ground(p, -72.0, LEAVES);
    p.taper(
        &[(56.0, -66.0), (88.0, -70.0), (100.0, -54.0), (90.0, -40.0)],
        18.0,
        4.0,
        OLIVE,
    );
    p.tube(
        &[
            (-66.0, -58.0),
            (-54.0, -80.0),
            (0.0, -88.0),
            (54.0, -80.0),
            (66.0, -58.0),
            (48.0, -44.0),
        ],
        29.0,
        27.0,
        OLIVE,
    );
    p.tube(
        &[
            (46.0, -54.0),
            (40.0, -40.0),
            (0.0, -33.0),
            (-40.0, -40.0),
            (-46.0, -54.0),
        ],
        25.0,
        25.0,
        OLIVE,
    );
    p.tube(
        &[(0.0, -60.0), (0.0, -30.0), (0.0, 20.0)],
        34.0,
        36.0,
        OLIVE,
    );
    p.tube(
        &[
            (-46.0, -48.0),
            (-38.0, -60.0),
            (0.0, -66.0),
            (38.0, -60.0),
            (46.0, -48.0),
        ],
        25.0,
        25.0,
        OLIVE,
    );
    for (x, y, lean) in [
        (-46.0, -78.0, -5.0),
        (-18.0, -86.0, -2.0),
        (18.0, -86.0, 2.0),
        (46.0, -78.0, 5.0),
        (-30.0, -59.0, -3.0),
        (32.0, -59.0, 3.0),
        (0.0, -63.0, 0.0),
    ] {
        p.line(&[(x - lean, y + 12.0), (x + lean, y - 12.0)], 6.0, PALE);
    }
    // Up it goes, with a long narrow hood.

    p.coat(
        &whole(&[
            (0.0, 76.0),
            (26.0, 68.0),
            (45.0, 42.0),
            (44.0, 10.0),
            (28.0, -22.0),
            (15.0, -40.0),
            (0.0, -42.0),
        ]),
        OLIVE,
    );
    p.coat(
        &whole(&[
            (0.0, 50.0),
            (17.0, 44.0),
            (23.0, 14.0),
            (14.0, -24.0),
            (8.0, -46.0),
            (0.0, -46.0),
        ]),
        PALE,
    );
    for (y, half) in [(12.0, 21.0), (-4.0, 18.0), (-19.0, 14.0), (-33.0, 10.0)]
        .into_iter()
        .step_by(if p.is_small() { 2 } else { 1 })
    {
        p.line(
            &[(-half, y + 2.0), (0.0, y - 1.0), (half, y + 2.0)],
            4.8,
            DEEP,
        );
    }
    p.both(|p| {
        if !p.is_small() {
            p.line(&[(27.0, 30.0), (41.0, 35.0)], 4.4, PALE);
        }
        if !p.is_small() {
            p.line(&[(27.0, 14.0), (41.0, 16.0)], 4.4, PALE);
        }
        if !p.is_small() {
            p.line(&[(24.0, -2.0), (36.0, -4.0)], 4.4, PALE);
        }
    });
    p.within((0.0, 62.0), 0.0, 1.02, |p| {
        p.taper(&[(0.0, -20.0), (1.0, -34.0)], 2.8, 2.0, DARK);
        p.line(&[(-6.0, -43.0), (1.0, -34.0), (7.0, -44.0)], 1.8, DARK);
        p.coat(
            &whole(&[
                (0.0, 30.0),
                (16.0, 27.0),
                (27.0, 11.0),
                (25.0, -7.0),
                (14.0, -20.0),
                (0.0, -23.0),
            ]),
            OLIVE,
        );
        for (a, b) in [((-13.0, 22.0), (0.0, 13.0)), ((0.0, 13.0), (13.0, 22.0))] {
            p.line(&[a, b], 1.8, DEEP);
        }
        p.coat(
            &whole(&[
                (0.0, -11.0),
                (14.0, -10.0),
                (22.0, -5.0),
                (14.0, -19.0),
                (0.0, -22.0),
            ]),
            PALE,
        );
        p.both(|p| {
            p.eye(
                (15.0, 4.0),
                8.2,
                8.2,
                iris(hex(0xf4b430), OLIVE).droop(0.26).frown(0.4),
            );
            p.dot((4.6, -7.0), 1.7, 1.4, DARK);
            p.line(&[(0.0, -12.0), (12.0, -11.0), (23.0, -5.0)], 2.0, DEEP);
        });
    });
}

/// The heaviest snake there is. In the water it weighs nothing, which is why it stays there.
fn anaconda(p: &mut Sketch) {
    const GREEN: Color = hex(0x6c8c3c);
    const SPOT: Color = hex(0x2c2838);
    const RIVER: Color = hex(0x1c7c8c);
    const GOLD: Color = hex(0xf8a834);
    ground(p, 8.0, mix(RIVER, DARK, 0.24));
    // Three humps, going away.
    for (x, y, wide) in [(66.0, 6.0, 30.0), (2.0, 2.0, 40.0)] {
        p.tube(
            &[
                (x - wide, y - 30.0),
                (x - wide * 0.7, y + 14.0),
                (x, y + 38.0),
                (x + wide * 0.7, y + 14.0),
                (x + wide, y - 30.0),
            ],
            32.0,
            32.0,
            GREEN,
        );
        for (dx, dy, turn) in [
            (-0.86, -4.0, 1.4),
            (-0.46, 26.0, 0.7),
            (0.06, 38.0, 0.0),
            (0.54, 24.0, -0.8),
            (0.9, -6.0, -1.4),
        ]
        .into_iter()
        .step_by(if p.is_small() { 2 } else { 1 })
        {
            blotch(p, (x + dx * wide, y + dy), turn, 9.0, 6.6, SPOT);
        }
    }
    ground(p, -20.0, RIVER);
    if !p.is_small() {
        for (x, y, long) in [(4.0, -30.0, 30.0), (74.0, -28.0, 28.0), (60.0, -84.0, 34.0)] {
            p.line(
                &[(x - long, y), (x, y + 2.4), (x + long, y)],
                3.0,
                mix(RIVER, CREAM, 0.6),
            );
        }
    }
    p.tube(
        &[
            (108.0, -56.0),
            (60.0, -66.0),
            (10.0, -52.0),
            (-22.0, -28.0),
            (-36.0, 4.0),
        ],
        44.0,
        36.0,
        GREEN,
    );
    for (x, y, turn) in [
        (94.0, -52.0, 0.2),
        (70.0, -72.0, 0.1),
        (48.0, -56.0, -0.2),
        (24.0, -62.0, -0.4),
        (4.0, -42.0, -0.6),
        (-14.0, -44.0, -0.7),
        (-20.0, -18.0, -1.0),
    ]
    .into_iter()
    .step_by(if p.is_small() { 2 } else { 1 })
    {
        blotch(p, (x, y), turn, 10.0, 7.4, SPOT);
    }
    p.within((-42.0, 26.0), 0.1, 1.34, |p| {
        p.taper(&[(0.0, -24.0), (-2.0, -36.0)], 2.8, 2.0, DARK);
        p.line(&[(-8.0, -44.0), (-2.0, -36.0), (5.0, -45.0)], 1.8, DARK);
        p.coat(
            &whole(&[
                (0.0, 28.0),
                (17.0, 27.0),
                (31.0, 10.0),
                (29.0, -10.0),
                (17.0, -24.0),
                (0.0, -28.0),
            ]),
            GREEN,
        );
        p.both(|p| {
            // Orange stripes from its eyes, and those eyes nearly on top.
            p.taper(&[(18.0, 10.0), (28.0, 4.0), (28.0, -8.0)], 6.0, 9.0, GOLD);
            p.line(&[(14.0, 21.0), (25.0, 14.0), (32.0, 2.0)], 3.4, SPOT);
            if !p.is_small() {
                p.line(&[(17.0, 1.0), (24.0, -8.0), (22.0, -15.0)], 3.4, SPOT);
            }
            p.eye(
                (13.5, 9.0),
                8.0,
                8.0,
                iris(hex(0xd8903c), GREEN)
                    .pupil(Pupil::Slit)
                    .droop(0.4)
                    .frown(0.12),
            );
            p.dot((4.4, -9.0), 1.8, 1.5, DARK);
        });
        if !p.is_small() {
            p.line(
                &[
                    (-25.0, -13.0),
                    (-12.0, -20.0),
                    (0.0, -21.0),
                    (12.0, -20.0),
                    (25.0, -13.0),
                ],
                2.2,
                SPOT,
            );
        }
    });
}

/// Crossed an ocean to get back to the beach where it hatched. Did not ask the way.
fn green_turtle(p: &mut Sketch) {
    const SHELL: Color = hex(0x8c7834);
    const SEAM: Color = hex(0x4c4430);
    const SKIN: Color = hex(0xe8dca0);
    const SCALE: Color = hex(0x6c7848);
    p.coat(
        &[(60.0, -58.0), (80.0, -72.0), (68.0, -76.0), (52.0, -66.0)],
        SKIN,
    );
    // Oars in front, rudders behind.
    let scaled = |p: &mut Sketch, points: &[P], scales: &[(f32, f32, f32)]| {
        p.coat(points, SKIN);
        for &(x, y, r) in scales {
            p.patch(
                &[
                    (x - r, y - r * 0.5),
                    (x - r * 0.4, y + r),
                    (x + r, y + r * 0.5),
                    (x + r * 0.4, y - r),
                ],
                SCALE,
            );
        }
    };
    scaled(
        p,
        &[
            (4.0, 40.0),
            (24.0, 74.0),
            (62.0, 92.0),
            (92.0, 88.0),
            (66.0, 70.0),
            (44.0, 38.0),
            (26.0, 22.0),
        ],
        &[
            (28.0, 56.0, 10.0),
            (46.0, 72.0, 10.0),
            (66.0, 82.0, 8.0),
            (30.0, 36.0, 7.0),
        ],
    );
    scaled(
        p,
        &[
            (-44.0, -14.0),
            (-72.0, -40.0),
            (-82.0, -76.0),
            (-72.0, -98.0),
            (-56.0, -72.0),
            (-28.0, -46.0),
            (-16.0, -30.0),
        ],
        &[
            (-54.0, -38.0, 10.0),
            (-68.0, -58.0, 9.0),
            (-71.0, -78.0, 7.0),
            (-36.0, -36.0, 7.0),
        ],
    );
    scaled(
        p,
        &[
            (58.0, -20.0),
            (84.0, -14.0),
            (102.0, -30.0),
            (84.0, -38.0),
            (60.0, -38.0),
        ],
        &[(80.0, -25.0, 8.0)],
    );
    scaled(
        p,
        &[
            (16.0, -58.0),
            (14.0, -84.0),
            (32.0, -100.0),
            (38.0, -80.0),
            (38.0, -60.0),
        ],
        &[(26.0, -78.0, 8.0)],
    );
    p.tube(
        &[(-16.0, 14.0), (-34.0, 32.0), (-48.0, 42.0)],
        36.0,
        30.0,
        SKIN,
    );
    p.within((14.0, -12.0), 0.8, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 60.0),
                (30.0, 50.0),
                (48.0, 22.0),
                (46.0, -14.0),
                (26.0, -48.0),
                (0.0, -64.0),
            ]),
            mix(SHELL, SEAM, 0.35),
        );
        // Five plates down the middle and four on either side.
        for (y, half, high) in [
            (41.0, 11.0, 11.0),
            (18.0, 15.0, 10.0),
            (-4.0, 14.0, 10.0),
            (-25.0, 11.0, 9.0),
            (-44.0, 8.0, 8.0),
        ] {
            p.block(
                &[
                    (-half * 0.6, y + high),
                    (half * 0.6, y + high),
                    (half, y),
                    (half * 0.6, y - high),
                    (-half * 0.6, y - high),
                    (-half, y),
                ],
                SHELL,
            );
        }
        p.both(|p| {
            for plate in [
                [(12.0, 50.0), (28.0, 44.0), (38.0, 28.0), (18.0, 24.0)],
                [(18.0, 20.0), (40.0, 24.0), (43.0, 2.0), (17.0, 2.0)],
                [(16.0, -4.0), (42.0, -2.0), (36.0, -24.0), (14.0, -22.0)],
                [(12.0, -27.0), (33.0, -28.0), (20.0, -46.0), (10.0, -42.0)],
            ] {
                if p.is_small() {
                    p.chip(&plate, SHELL);
                } else {
                    p.block(&plate, SHELL);
                }
            }
        });
    });
    p.within((-58.0, 54.0), 0.5, 1.16, |p| {
        p.coat(
            &whole(&[
                (0.0, 28.0),
                (17.0, 24.0),
                (26.0, 6.0),
                (22.0, -12.0),
                (10.0, -24.0),
                (0.0, -27.0),
            ]),
            SKIN,
        );
        p.patch(
            &whole(&[
                (0.0, 27.0),
                (10.0, 24.0),
                (12.0, 12.0),
                (7.0, 2.0),
                (0.0, 0.0),
            ]),
            SCALE,
        );
        p.both(|p| {
            if !p.is_small() {
                p.patch(&[(15.0, 21.0), (23.0, 12.0), (15.0, 13.0)], SCALE);
            }
            if !p.is_small() {
                p.patch(
                    &[(17.0, -8.0), (23.0, -4.0), (19.0, -14.0), (13.0, -14.0)],
                    SCALE,
                );
            }
            p.tilted_eye(
                (14.6, 3.0),
                8.4,
                8.4,
                -0.2,
                bead(SKIN).droop(0.3).frown(-0.2),
            );
            p.dot((3.0, -9.0), 1.5, 1.3, DARK);
        });
        p.line(
            &[
                (-14.0, -15.0),
                (-5.0, -17.0),
                (0.0, -20.0),
                (5.0, -17.0),
                (14.0, -15.0),
            ],
            2.2,
            SEAM,
        );
    });
    if !p.is_small() {
        for (x, y, r) in [(-88.0, 84.0, 5.0), (-74.0, 94.0, 3.6), (92.0, 30.0, 4.4)] {
            p.dot((x, y), r, r, hex(0x98d8f8));
        }
    }
}

/// The size of a small car, and runs entirely on jellyfish.
fn leatherback(p: &mut Sketch) {
    const HIDE: Color = hex(0x44486c);
    const RIDGE: Color = hex(0x8c94bc);
    const PALE: Color = hex(0xf4e8f0);
    p.within((-7.0, 0.0), 0.0, 1.0, |p| {
        // The far flipper.
        p.coat(
            &[
                (22.0, 14.0),
                (34.0, 46.0),
                (20.0, 80.0),
                (-10.0, 98.0),
                (0.0, 66.0),
                (0.0, 24.0),
            ],
            mix(HIDE, DARK, 0.3),
        );
        p.coat(
            &[
                (-66.0, -4.0),
                (-94.0, 8.0),
                (-108.0, -6.0),
                (-92.0, -22.0),
                (-66.0, -22.0),
            ],
            HIDE,
        );
        p.tube(&[(26.0, 0.0), (50.0, 14.0), (62.0, 22.0)], 52.0, 44.0, HIDE);
        // Not a hard shell but a leathery one, with ridges like an upturned boat.
        p.coat(
            &[
                (46.0, 22.0),
                (24.0, 44.0),
                (-14.0, 44.0),
                (-54.0, 20.0),
                (-94.0, -26.0),
                (-50.0, -34.0),
                (0.0, -38.0),
                (36.0, -24.0),
                (50.0, 0.0),
            ],
            HIDE,
        );
        p.patch(
            &[
                (44.0, -14.0),
                (0.0, -30.0),
                (-60.0, -28.0),
                (-20.0, -46.0),
                (24.0, -40.0),
            ],
            PALE,
        );
        for (a, b, c, d) in [
            ((34.0, 34.0), (0.0, 38.0), (-40.0, 20.0), (-90.0, -24.0)),
            ((44.0, 20.0), (4.0, 22.0), (-40.0, 5.0), (-86.0, -25.0)),
            ((48.0, 4.0), (6.0, 5.0), (-36.0, -9.0), (-80.0, -27.0)),
            ((44.0, -11.0), (6.0, -12.0), (-32.0, -21.0), (-72.0, -29.0)),
        ] {
            p.taper(&[a, b, c, d], 5.4, 2.0, RIDGE);
        }
        for (x, y) in [
            (14.0, 30.0),
            (-14.0, 26.0),
            (26.0, 13.0),
            (-6.0, 11.0),
            (-34.0, 13.0),
            (16.0, -4.0),
            (-14.0, -5.0),
            (-54.0, 0.0),
        ] {
            p.dot((x, y), 2.8, 2.4, PALE);
        }
        // Longer front flippers than any other turtle has, and not one claw.
        p.coat(
            &[
                (42.0, -4.0),
                (36.0, -36.0),
                (10.0, -72.0),
                (-30.0, -98.0),
                (-22.0, -68.0),
                (-2.0, -34.0),
                (14.0, -6.0),
            ],
            HIDE,
        );
        p.line(&[(36.0, -34.0), (12.0, -70.0), (-26.0, -96.0)], 3.4, PALE);
        for (x, y) in [(24.0, -20.0), (16.0, -38.0), (4.0, -56.0), (-10.0, -72.0)] {
            p.dot((x, y), 5.1, 3.8, PALE);
        }
        p.coat(
            &[
                (46.0, 42.0),
                (60.0, 56.0),
                (80.0, 52.0),
                (96.0, 36.0),
                (100.0, 18.0),
                (90.0, 4.0),
                (66.0, -2.0),
                (48.0, 10.0),
            ],
            HIDE,
        );
        p.patch(
            &[
                (98.0, 14.0),
                (90.0, 4.0),
                (66.0, -2.0),
                (54.0, 4.0),
                (76.0, 11.0),
            ],
            PALE,
        );
        p.patch(
            &[(58.0, 53.0), (72.0, 53.0), (68.0, 45.0), (58.0, 46.0)],
            hex(0xf49cb0),
        );
        for (x, y) in [
            (54.0, 36.0),
            (50.0, 24.0),
            (62.0, 17.0),
            (84.0, 42.0),
            (40.0, 6.0),
        ] {
            p.dot((x, y), 2.8, 2.4, PALE);
        }
        // Two points on the upper lip, to hold on to something slippery.
        p.line(
            &[
                (100.0, 18.0),
                (95.0, 10.0),
                (89.0, 15.0),
                (74.0, 11.0),
                (58.0, 12.0),
            ],
            2.6,
            DARK,
        );
        p.dot((95.0, 28.0), 2.4, 2.0, DARK);
        p.eye((76.0, 31.0), 9.0, 9.0, bead(HIDE).droop(0.32).frown(0.2));
    });
    for (x, y, r) in [(88.0, 74.0, 5.0), (76.0, 88.0, 3.6), (-88.0, 60.0, 5.6)] {
        p.dot((x, y), r, r, hex(0x98d8f8));
    }
}
