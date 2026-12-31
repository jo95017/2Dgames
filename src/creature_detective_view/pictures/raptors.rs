//! Birds that hunt.

use macroquad::prelude::Color;

use super::kit::{DARK, Sketch, bead, ground, iris, shadow, whole};
use super::{GARNET, INDIGO, Picture, SAPPHIRE, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("golden eagle", golden_eagle, TEAL),
    ("red kite", red_kite, SAPPHIRE),
    ("snowy owl", snowy_owl, INDIGO),
    ("peregrine falcon", peregrine, GARNET),
];

/// Is not frowning. That is just its face.
fn golden_eagle(p: &mut Sketch) {
    const BROWN: Color = hex(0x7c4c3c);
    const GOLD: Color = hex(0xe8a03c);
    const SUN: Color = hex(0xffc82c);
    p.coat(
        &[
            (-24.0, 30.0),
            (36.0, 40.0),
            (72.0, 4.0),
            (96.0, -50.0),
            (104.0, -112.0),
            (-72.0, -112.0),
            (-64.0, -60.0),
            (-44.0, -6.0),
        ],
        BROWN,
    );
    for (x, y) in [
        (-44.0, -44.0),
        (-14.0, -36.0),
        (-34.0, -72.0),
        (-2.0, -66.0),
        (-54.0, -96.0),
        (-20.0, -98.0),
        (12.0, -92.0),
    ] {
        p.coat(
            &[
                (x - 14.0, y + 8.0),
                (x + 14.0, y + 8.0),
                (x + 8.0, y - 10.0),
                (x, y - 22.0),
                (x - 8.0, y - 10.0),
            ],
            mix(BROWN, GOLD, 0.22),
        );
    }
    p.coat(
        &[
            (34.0, 10.0),
            (74.0, 6.0),
            (102.0, -50.0),
            (108.0, -112.0),
            (40.0, -112.0),
            (30.0, -50.0),
        ],
        mix(BROWN, DARK, 0.3),
    );
    p.line(&[(62.0, -24.0), (66.0, -100.0)], 3.0, BROWN);
    p.line(&[(82.0, -34.0), (90.0, -100.0)], 3.0, BROWN);
    p.coat(
        &[
            (-46.0, 62.0),
            (-18.0, 82.0),
            (22.0, 78.0),
            (46.0, 50.0),
            (46.0, 8.0),
            (20.0, -14.0),
            (-24.0, -12.0),
            (-42.0, 16.0),
        ],
        BROWN,
    );
    // The golden hackles down its neck.
    for (x, y, tip_x, tip_y) in [
        (4.0, 74.0, 50.0, 62.0),
        (18.0, 62.0, 64.0, 40.0),
        (26.0, 46.0, 70.0, 16.0),
        (26.0, 28.0, 68.0, -10.0),
        (14.0, 14.0, 50.0, -30.0),
        (0.0, 8.0, 24.0, -38.0),
        (4.0, 52.0, 46.0, 22.0),
        (2.0, 34.0, 38.0, -6.0),
    ] {
        p.block(
            &[(x - 8.0, y + 11.0), (tip_x, tip_y), (x - 6.0, y - 13.0)],
            GOLD,
        );
    }
    p.coat(
        &[
            (-42.0, 64.0),
            (-16.0, 82.0),
            (14.0, 76.0),
            (20.0, 52.0),
            (6.0, 26.0),
            (-26.0, 22.0),
            (-44.0, 40.0),
        ],
        mix(BROWN, GOLD, 0.3),
    );
    // A bill like a tin opener.
    p.coat(
        &[
            (-34.0, 58.0),
            (-58.0, 58.0),
            (-80.0, 40.0),
            (-84.0, 10.0),
            (-76.0, 4.0),
            (-70.0, 22.0),
            (-50.0, 26.0),
            (-32.0, 26.0),
        ],
        hex(0x545070),
    );
    p.coat(
        &[
            (-30.0, 58.0),
            (-52.0, 60.0),
            (-60.0, 48.0),
            (-56.0, 32.0),
            (-30.0, 28.0),
        ],
        SUN,
    );
    p.line(
        &[(-64.0, 27.0), (-48.0, 27.0), (-22.0, 24.0), (-12.0, 30.0)],
        3.4,
        hex(0xc87c20),
    );
    p.dot((-50.0, 48.0), 3.0, 3.8, DARK);
    p.eye(
        (-14.0, 52.0),
        11.0,
        11.0,
        iris(hex(0xe08c28), mix(BROWN, DARK, 0.2))
            .droop(0.2)
            .frown(0.36),
    );
    p.coat(
        &[
            (-36.0, 64.0),
            (-6.0, 74.0),
            (8.0, 68.0),
            (-12.0, 62.0),
            (-34.0, 56.0),
        ],
        mix(BROWN, DARK, 0.2),
    );
}

/// Steers with its tail, and would like your sandwich.
fn red_kite(p: &mut Sketch) {
    const RUST: Color = hex(0xd06030);
    const COAL: Color = hex(0x3c2c48);
    const SNOW: Color = hex(0xfff0e0);
    const ASH: Color = hex(0xd8d4dc);

    // The forked tail is the way to tell it from every other hunter.
    p.coat(
        &[
            (-12.0, -24.0),
            (12.0, -24.0),
            (24.0, -62.0),
            (44.0, -98.0),
            (0.0, -72.0),
            (-44.0, -98.0),
            (-24.0, -62.0),
        ],
        RUST,
    );
    p.both(|p| {
        p.line(&[(6.0, -44.0), (28.0, -84.0)], 2.4, mix(RUST, COAL, 0.4));
        // Long wings: rust, then white, then fingers of black.
        for (x, y) in [(106.0, 18.0), (102.0, 2.0), (92.0, -10.0), (80.0, -20.0)] {
            p.block(
                &[(66.0, 40.0), (x + 3.0, y + 7.0), (x, y - 6.0), (56.0, 8.0)],
                COAL,
            );
        }
        p.coat(
            &[
                (8.0, 24.0),
                (34.0, 46.0),
                (68.0, 54.0),
                (84.0, 40.0),
                (74.0, 10.0),
                (44.0, -4.0),
                (12.0, -14.0),
            ],
            COAL,
        );
        p.coat(
            &[
                (50.0, 36.0),
                (76.0, 42.0),
                (80.0, 22.0),
                (68.0, 6.0),
                (50.0, 4.0),
            ],
            SNOW,
        );
        p.coat(
            &[
                (6.0, 26.0),
                (34.0, 48.0),
                (68.0, 56.0),
                (84.0, 46.0),
                (56.0, 34.0),
                (36.0, 14.0),
                (10.0, 2.0),
            ],
            RUST,
        );
    });
    p.coat(
        &whole(&[
            (0.0, 36.0),
            (16.0, 30.0),
            (22.0, 8.0),
            (16.0, -20.0),
            (0.0, -40.0),
        ]),
        RUST,
    );
    for (x, y) in [
        (-9.0, 6.0),
        (0.0, -4.0),
        (9.0, 6.0),
        (-6.0, -16.0),
        (6.0, -16.0),
    ] {
        p.taper(&[(x, y + 5.0), (x, y - 6.0)], 3.6, 1.6, COAL);
    }
    p.both(|p| {
        p.leg((7.0, -24.0), (9.0, -36.0), 4.0, 3.0, hex(0xffc830));
        p.chip(&[(5.0, -35.0), (13.0, -35.0), (8.0, -45.0)], COAL);
    });
    p.within((0.0, 46.0), 0.0, 0.96, |p| {
        p.coat(
            &whole(&[
                (0.0, 26.0),
                (16.0, 22.0),
                (25.0, 4.0),
                (19.0, -16.0),
                (0.0, -24.0),
            ]),
            ASH,
        );
        p.both(|p| {
            for (x, y) in [(6.0, 21.0), (15.0, 15.0), (20.0, -6.0), (12.0, -17.0)] {
                p.taper(&[(x, y + 3.0), (x + 1.0, y - 5.0)], 2.6, 1.2, COAL);
            }
            p.eye(
                (11.5, 4.0),
                7.0,
                7.0,
                iris(hex(0xf8d060), ASH).droop(0.26).frown(0.34),
            );
        });
        p.coat(
            &whole(&[(0.0, 2.0), (6.0, -3.0), (4.6, -12.0), (0.0, -22.0)]),
            hex(0xffc830),
        );
        p.patch(&whole(&[(0.0, -9.0), (4.6, -11.0), (0.0, -23.0)]), COAL);
    });
}

/// Works days in summer, when there is no night to speak of.
fn snowy_owl(p: &mut Sketch) {
    const SNOW: Color = hex(0xfffaf4);
    const COAL: Color = hex(0x4c4464);
    ground(p, -74.0, hex(0xc0dcf8));
    shadow(p, (4.0, -84.0), 66.0);
    p.coat(
        &whole(&[
            (0.0, 40.0),
            (34.0, 34.0),
            (56.0, 4.0),
            (62.0, -36.0),
            (50.0, -74.0),
            (22.0, -86.0),
            (0.0, -86.0),
        ]),
        SNOW,
    );
    p.both(|p| {
        p.coat(
            &[
                (36.0, 26.0),
                (56.0, 10.0),
                (70.0, -30.0),
                (64.0, -80.0),
                (46.0, -60.0),
                (38.0, -20.0),
            ],
            SNOW,
        );
        for (x, y) in [(48.0, 2.0), (56.0, -18.0), (60.0, -38.0), (59.0, -58.0)] {
            p.line(&[(x - 7.0, y), (x, y - 3.0), (x + 6.0, y + 1.0)], 5.2, COAL);
        }
        for (x, y) in [(9.0, -24.0), (24.0, -18.0), (18.0, -40.0), (30.0, -54.0)] {
            p.line(&[(x - 5.0, y), (x, y - 3.0), (x + 5.0, y)], 3.0, COAL);
        }
        // Slippers of feathers, with claws.
        p.coat(
            &[
                (6.0, -74.0),
                (24.0, -70.0),
                (34.0, -86.0),
                (20.0, -94.0),
                (4.0, -90.0),
            ],
            SNOW,
        );
        for x in [9.0, 18.0, 27.0] {
            p.chip(&[(x - 3.0, -88.0), (x + 3.0, -88.0), (x, -99.0)], DARK);
        }
    });
    p.within((0.0, 44.0), 0.1, 1.0, |p| {
        p.coat(
            &whole(&[
                (0.0, 46.0),
                (28.0, 42.0),
                (48.0, 20.0),
                (50.0, -8.0),
                (34.0, -32.0),
                (0.0, -40.0),
            ]),
            SNOW,
        );
        p.both(|p| {
            p.patch(
                &[
                    (4.0, 18.0),
                    (18.0, 24.0),
                    (36.0, 18.0),
                    (40.0, -2.0),
                    (28.0, -20.0),
                    (8.0, -16.0),
                ],
                hex(0xdcd4ec),
            );
            p.dot((10.0, 34.0), 3.6, 2.2, COAL);
            p.dot((26.0, 31.0), 3.4, 2.2, COAL);
            p.eye(
                (20.0, 5.0),
                13.0,
                13.0,
                iris(hex(0xffd41c), SNOW).droop(0.22).frown(0.2),
            );
        });
        p.dot((0.0, 40.0), 3.6, 2.2, COAL);
        p.coat(
            &whole(&[(0.0, 2.0), (6.0, -4.0), (5.0, -14.0), (0.0, -24.0)]),
            hex(0x342c44),
        );
    });
}

/// Two hundred miles an hour. Hence the hair.
fn peregrine(p: &mut Sketch) {
    const SLATE: Color = hex(0x505c84);
    const HOOD: Color = hex(0x302c50);
    const SNOW: Color = hex(0xfff0dc);
    const GOLD: Color = hex(0xffc828);
    const STONE: Color = hex(0xc8a890);
    p.block(
        &[
            (-110.0, -76.0),
            (110.0, -76.0),
            (110.0, -92.0),
            (-110.0, -92.0),
        ],
        STONE,
    );
    p.block(
        &[
            (-110.0, -92.0),
            (110.0, -92.0),
            (110.0, -112.0),
            (-110.0, -112.0),
        ],
        mix(STONE, DARK, 0.4),
    );
    p.coat(
        &whole(&[
            (0.0, 36.0),
            (34.0, 30.0),
            (46.0, -4.0),
            (36.0, -46.0),
            (16.0, -66.0),
            (0.0, -68.0),
        ]),
        SNOW,
    );
    p.both(|p| {
        for (y, x) in [(-8.0, 32.0), (-25.0, 31.0), (-42.0, 24.0)]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.line(&[(4.0, y - 4.0), (x * 0.5, y), (x, y - 3.0)], 5.2, HOOD);
        }
        // Long wings that cross behind.
        p.coat(
            &[
                (30.0, 32.0),
                (50.0, 18.0),
                (60.0, -18.0),
                (48.0, -64.0),
                (26.0, -104.0),
                (32.0, -50.0),
                (36.0, -8.0),
            ],
            SLATE,
        );
        if !p.is_small() {
            p.line(&[(50.0, -10.0), (40.0, -66.0)], 2.6, HOOD);
        }
        p.leg((13.0, -58.0), (14.0, -72.0), 7.0, 5.0, GOLD);
        for x in [5.0, 14.0, 23.0]
            .into_iter()
            .step_by(if p.is_small() { 2 } else { 1 })
        {
            p.leg((14.0, -72.0), (x, -81.0), 4.0, 3.0, GOLD);
            if !p.is_small() {
                p.chip(&[(x - 2.6, -81.0), (x + 2.6, -81.0), (x, -90.0)], DARK);
            }
        }
    });
    p.within((0.0, 48.0), 0.0, 1.02, |p| {
        p.coat(
            &whole(&[
                (0.0, 40.0),
                (24.0, 36.0),
                (38.0, 16.0),
                (37.0, -8.0),
                (22.0, -28.0),
                (0.0, -32.0),
            ]),
            SNOW,
        );
        // The hood, with a moustache down each cheek.
        p.coat(
            &whole(&[
                (0.0, 41.0),
                (24.0, 37.0),
                (39.0, 16.0),
                (39.0, -4.0),
                (31.0, 0.0),
                (27.0, -20.0),
                (17.0, -24.0),
                (12.0, -2.0),
                (0.0, 6.0),
            ]),
            HOOD,
        );
        p.both(|p| {
            if !p.is_small() {
                p.dot((16.0, 8.0), 10.9, 10.9, GOLD);
            }
            p.eye((16.0, 8.0), 8.8, 8.8, bead(HOOD).droop(0.24).frown(0.34));
        });
        p.coat(
            &whole(&[(0.0, 6.0), (8.0, 0.0), (6.0, -12.0), (0.0, -22.0)]),
            hex(0x6c7498),
        );
        p.patch(
            &whole(&[(0.0, 6.0), (8.0, 0.0), (6.0, -5.0), (0.0, -4.0)]),
            GOLD,
        );
        p.both(|p| p.dot((3.4, -1.0), 1.4, 1.4, DARK));
    });
}
