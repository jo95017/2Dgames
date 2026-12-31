//! Animals without a backbone.

use std::f32::consts::PI;

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, Pupil, Sketch, bead, iris, shadow, whole};
use super::{AMETHYST, EMERALD, INDIGO, Picture, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("western honey bee", honey_bee, EMERALD),
    ("red admiral", red_admiral, TEAL),
    ("giant house spider", giant_house_spider, INDIGO),
    ("edible crab", edible_crab, TEAL),
    ("common octopus", common_octopus, INDIGO),
    ("garden snail", garden_snail, EMERALD),
    ("moon jellyfish", moon_jellyfish, INDIGO),
    ("goliath birdeater", goliath_birdeater, EMERALD),
    ("emperor scorpion", emperor_scorpion, AMETHYST),
];

const FULL: (f32, f32) = (0.0, std::f32::consts::TAU);

/// Dressed for the opera, on a Tuesday.
pub fn red_admiral(p: &mut Sketch) {
    const SOOT: Color = hex(0x33203c);
    const BROWN: Color = hex(0x6c4030);
    const RED: Color = hex(0xff3c1c);
    p.both(|p| {
        let hind = [
            (4.0, 0.0),
            (40.0, 6.0),
            (72.0, -8.0),
            (82.0, -34.0),
            (72.0, -62.0),
            (50.0, -78.0),
            (28.0, -72.0),
            (10.0, -40.0),
        ];
        p.coat(&hind, SOOT);
        p.patch(
            &[
                (6.0, -4.0),
                (34.0, 0.0),
                (48.0, -22.0),
                (38.0, -54.0),
                (24.0, -60.0),
                (10.0, -34.0),
            ],
            BROWN,
        );
        // The band along the edge, with a row of black spots.
        p.patch(
            &[
                (74.0, -12.0),
                (80.0, -34.0),
                (70.0, -60.0),
                (50.0, -75.0),
                (36.0, -72.0),
                (42.0, -62.0),
                (56.0, -56.0),
                (64.0, -36.0),
                (63.0, -14.0),
            ],
            RED,
        );
        for at in [(71.0, -24.0), (70.0, -41.0), (62.0, -56.0), (49.0, -66.0)] {
            p.dot(at, 3.4, 3.4, DARK);
        }
        p.dot((33.0, -70.0), 5.0, 3.4, hex(0x58a0ff));
        let fore = [
            (4.0, 10.0),
            (18.0, 34.0),
            (44.0, 62.0),
            (74.0, 82.0),
            (92.0, 80.0),
            (90.0, 62.0),
            (82.0, 44.0),
            (86.0, 24.0),
            (82.0, 2.0),
            (56.0, 0.0),
            (26.0, 0.0),
        ];
        p.coat(&fore, SOOT);
        p.patch(
            &[
                (6.0, 9.0),
                (18.0, 26.0),
                (32.0, 36.0),
                (44.0, 20.0),
                (54.0, 4.0),
                (26.0, 3.0),
            ],
            BROWN,
        );
        p.patch(
            &[
                (28.0, 43.0),
                (39.0, 54.0),
                (54.0, 42.0),
                (68.0, 24.0),
                (80.0, 6.0),
                (64.0, 4.0),
                (56.0, 18.0),
                (44.0, 32.0),
            ],
            RED,
        );
        p.patch(
            &[(54.0, 66.0), (62.0, 70.0), (72.0, 56.0), (66.0, 52.0)],
            CREAM,
        );
        for (x, y, r) in [
            (80.0, 70.0, 3.6),
            (80.0, 60.0, 3.2),
            (77.0, 49.0, 4.0),
            (72.0, 74.0, 2.6),
        ] {
            p.dot((x, y), r, r * 0.85, CREAM);
        }
        // Black veins across the red.
        p.line(&[(36.0, 40.0), (48.0, 47.0)], 1.4, SOOT);
        p.line(&[(50.0, 25.0), (66.0, 28.0)], 1.4, SOOT);
        // Three pairs of legs.
        p.line(
            &[(8.0, 6.0), (20.0, 8.0), (26.0, -6.0), (32.0, -8.0)],
            2.6,
            mix(BROWN, CREAM, 0.35),
        );
        p.line(
            &[(8.0, -4.0), (18.0, -8.0), (21.0, -24.0), (27.0, -28.0)],
            2.6,
            mix(BROWN, CREAM, 0.35),
        );
        p.line(
            &[(8.0, 14.0), (17.0, 22.0), (25.0, 16.0)],
            2.6,
            mix(BROWN, CREAM, 0.35),
        );
        // Clubbed feelers, as every butterfly has.
        p.taper(&[(5.0, 42.0), (12.0, 66.0), (26.0, 86.0)], 2.0, 2.4, SOOT);
        p.limb((24.0, 83.0), (28.0, 89.0), 2.8, 4.0, CREAM);
    });
    p.coat(
        &whole(&[
            (0.0, 4.0),
            (9.0, -6.0),
            (10.0, -30.0),
            (5.0, -58.0),
            (0.0, -64.0),
        ]),
        BROWN,
    );
    for y in [-16.0, -28.0, -40.0] {
        p.line(&[(-8.0, y), (0.0, y - 3.0), (8.0, y)], 1.8, SOOT);
    }
    p.coat(
        &whole(&[
            (0.0, 28.0),
            (12.0, 22.0),
            (14.0, 8.0),
            (8.0, -6.0),
            (0.0, -8.0),
        ]),
        mix(BROWN, SOOT, 0.3),
    );
    p.tufts(
        (0.0, 16.0),
        (9.0, 8.0),
        (18.0, 16.0),
        9,
        (3.5, 5.9),
        1.5,
        BROWN,
    );
    p.coat(
        &whole(&[
            (0.0, 48.0),
            (13.0, 44.0),
            (17.0, 32.0),
            (11.0, 21.0),
            (0.0, 18.0),
        ]),
        BROWN,
    );
    p.both(|p| {
        p.eye(
            (11.0, 36.0),
            9.0,
            10.5,
            bead(BROWN).droop(0.24).frown(-0.12),
        );
        // A tongue that rolls up. It wears it as a moustache.
        p.taper(
            &[
                (0.0, 25.0),
                (8.0, 20.0),
                (15.0, 22.0),
                (15.0, 28.0),
                (11.0, 27.0),
            ],
            2.8,
            1.8,
            CREAM,
        );
    });
}

/// Busy.
pub fn honey_bee(p: &mut Sketch) {
    const FUZZ: Color = hex(0xe09838);
    const BROWN: Color = hex(0x5c3430);
    const AMBER: Color = hex(0xf0ac40);
    const GLASS: Color = hex(0xb4e4f0);
    // Two pairs of wings.
    for wing in [
        [
            (8.0, 24.0),
            (20.0, 58.0),
            (52.0, 88.0),
            (72.0, 78.0),
            (58.0, 44.0),
            (26.0, 16.0),
        ],
        [
            (16.0, 20.0),
            (44.0, 44.0),
            (76.0, 50.0),
            (82.0, 36.0),
            (56.0, 22.0),
            (26.0, 10.0),
        ],
        [
            (-14.0, 26.0),
            (-26.0, 58.0),
            (-14.0, 92.0),
            (8.0, 90.0),
            (10.0, 56.0),
            (0.0, 24.0),
        ],
    ] {
        p.coat(&wing, GLASS);
    }
    p.line(
        &[(14.0, 24.0), (36.0, 54.0), (62.0, 76.0)],
        1.8,
        hex(0x5c7ca0),
    );
    p.line(&[(28.0, 44.0), (54.0, 52.0)], 1.5, hex(0x5c7ca0));
    p.line(
        &[(-7.0, 28.0), (-12.0, 60.0), (-4.0, 86.0)],
        1.8,
        hex(0x5c7ca0),
    );
    let abdomen = [
        (12.0, 14.0),
        (38.0, 20.0),
        (66.0, 6.0),
        (84.0, -20.0),
        (92.0, -44.0),
        (72.0, -42.0),
        (44.0, -34.0),
        (18.0, -18.0),
    ];
    p.coat(&abdomen, AMBER);
    for band in [
        [
            (26.0, 18.0),
            (35.0, 20.0),
            (34.0, -4.0),
            (28.0, -26.0),
            (20.0, -19.0),
            (26.0, 0.0),
        ],
        [
            (45.0, 18.0),
            (54.0, 13.0),
            (54.0, -10.0),
            (45.0, -34.0),
            (37.0, -30.0),
            (46.0, -8.0),
        ],
        [
            (64.0, 7.0),
            (72.0, -2.0),
            (72.0, -20.0),
            (62.0, -39.0),
            (54.0, -37.0),
            (64.0, -16.0),
        ],
        [
            (80.0, -12.0),
            (88.0, -28.0),
            (92.0, -44.0),
            (74.0, -42.0),
            (80.0, -28.0),
            (82.0, -20.0),
        ],
    ] {
        p.patch(&band, BROWN);
    }
    p.chip(&[(90.0, -40.0), (98.0, -54.0), (86.0, -44.0)], DARK);
    // Six legs, and a basket of pollen on the last.
    for leg in [
        [
            (-12.0, -18.0),
            (-20.0, -40.0),
            (-12.0, -54.0),
            (-20.0, -66.0),
        ],
        [(2.0, -20.0), (2.0, -44.0), (12.0, -58.0), (6.0, -72.0)],
        [(14.0, -16.0), (26.0, -42.0), (38.0, -56.0), (34.0, -74.0)],
        [(-6.0, -20.0), (-8.0, -44.0), (2.0, -56.0), (-6.0, -68.0)],
        [(8.0, -18.0), (14.0, -42.0), (24.0, -54.0), (20.0, -68.0)],
        [(20.0, -14.0), (38.0, -38.0), (50.0, -52.0), (48.0, -68.0)],
    ] {
        p.taper(&leg, 5.6, 3.6, BROWN);
    }
    p.ball((37.0, -55.0), 8.0, 10.0, hex(0xffd040));
    p.tufts((0.0, 4.0), (24.0, 24.0), (34.0, 33.0), 24, FULL, 1.9, FUZZ);
    p.ball((0.0, 4.0), 27.0, 26.0, FUZZ);
    p.within((-38.0, 8.0), 0.12, 1.0, |p| {
        for feeler in [
            [(-6.0, 22.0), (-16.0, 42.0), (-40.0, 40.0)],
            [(8.0, 24.0), (6.0, 48.0), (-14.0, 58.0)],
        ] {
            p.line(&feeler, 3.6, BROWN);
        }
        p.coat(
            &whole(&[
                (0.0, 30.0),
                (20.0, 24.0),
                (29.0, 4.0),
                (20.0, -18.0),
                (0.0, -30.0),
            ]),
            BROWN,
        );
        p.tufts(
            (0.0, 12.0),
            (14.0, 10.0),
            (20.0, 22.0),
            9,
            (0.3, 2.84),
            1.8,
            FUZZ,
        );
        p.coat(
            &whole(&[(0.0, 6.0), (10.0, 0.0), (11.0, -14.0), (0.0, -20.0)]),
            mix(FUZZ, BROWN, 0.4),
        );
        p.both(|p| {
            p.tilted_eye(
                (19.0, 5.0),
                10.4,
                14.0,
                0.12,
                bead(BROWN).droop(0.16).frown(0.36),
            )
        });
        p.taper(&[(0.0, -26.0), (-2.0, -44.0)], 4.0, 2.0, hex(0xa86430));
        p.line(&[(-7.0, -17.0), (0.0, -14.0), (7.0, -17.0)], 2.2, DARK);
    });
}

/// A web in the corner, for guests.
fn web(p: &mut Sketch) {
    let thread = hex(0x8878b8);
    for (x, y) in [
        (-10.0, 104.0),
        (-40.0, 40.0),
        (-104.0, 10.0),
        (-30.0, 80.0),
        (-74.0, 26.0),
    ] {
        p.line(&[(-104.0, 104.0), (x, y)], 1.4, thread);
    }
    for r in [30.0, 52.0, 74.0] {
        p.line(
            &[
                (-104.0, 104.0 - r),
                (-104.0 + r * 0.45, 104.0 - r),
                (-104.0 + r * 0.8, 104.0 - r * 0.8),
                (-104.0 + r, 104.0 - r * 0.45),
                (-104.0 + r, 104.0),
            ],
            1.4,
            thread,
        );
    }
}

/// Only came in to say that the bath is free.
pub fn giant_house_spider(p: &mut Sketch) {
    const BROWN: Color = hex(0xa06c4c);
    const DEEP: Color = hex(0x5c3438);
    const PALE: Color = hex(0xe8c090);
    if !p.is_small() {
        web(p);
    }
    // A pattern of pale hearts down its back.
    p.coat(
        &whole(&[
            (0.0, 44.0),
            (22.0, 38.0),
            (33.0, 16.0),
            (26.0, -10.0),
            (0.0, -20.0),
        ]),
        BROWN,
    );
    for (y, size) in [(32.0, 6.0), (20.0, 8.0), (7.0, 9.0)] {
        p.both(|p| {
            p.patch(
                &[
                    (2.0, y + 2.0),
                    (size, y + 5.0),
                    (size + 5.0, y - 1.0),
                    (3.0, y - 6.0),
                ],
                PALE,
            )
        });
    }
    p.both(|p| {
        // Eight long, hairy legs.
        for (k, leg) in [
            [(14.0, -10.0), (34.0, 40.0), (56.0, 66.0), (72.0, 98.0)],
            [(20.0, -14.0), (56.0, 26.0), (84.0, 22.0), (96.0, -10.0)],
            [(20.0, -22.0), (54.0, 0.0), (76.0, -24.0), (86.0, -62.0)],
            [(14.0, -30.0), (38.0, -24.0), (54.0, -56.0), (58.0, -92.0)],
        ]
        .into_iter()
        .enumerate()
        {
            p.taper(
                &leg,
                9.0,
                3.4,
                if p.is_small() {
                    mix(DEEP, BROWN, 0.5)
                } else {
                    DEEP
                },
            );
            if p.is_small() {
                continue;
            }
            p.taper(&leg.map(|(x, y)| (x - 1.0, y + 1.4)), 5.6, 2.0, BROWN);
            for at in &leg[1..3] {
                p.ball(*at, 4.6, 4.6, DEEP);
            }
            if k > 0 {
                let (a, b) = (leg[2], leg[3]);
                {
                    let t = 0.5;
                    let at = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    p.line(
                        &[(at.0 - 5.0, at.1 + 1.0), (at.0 + 5.0, at.1 + 1.0)],
                        1.2,
                        DEEP,
                    );
                }
            }
        }
    });
    p.coat(
        &whole(&[
            (0.0, 14.0),
            (22.0, 8.0),
            (31.0, -14.0),
            (24.0, -38.0),
            (0.0, -48.0),
        ]),
        BROWN,
    );
    p.both(|p| {
        p.patch(
            &[(16.0, 7.0), (25.0, 0.0), (28.0, -14.0), (20.0, -6.0)],
            DEEP,
        );
        // Two large eyes, and six more to keep an eye on them.
        p.eye((9.0, -10.0), 8.6, 9.0, bead(BROWN).frown(-0.3));
        p.eye((22.0, -11.0), 4.6, 5.0, bead(BROWN));
        p.eye((7.0, 4.0), 3.6, 3.8, bead(BROWN));
        p.eye((17.0, 2.0), 3.6, 3.8, bead(BROWN));
        // Feelers folded in front, and fangs, kept politely shut.
        p.tube(
            &[(18.0, -34.0), (26.0, -48.0), (18.0, -62.0)],
            8.0,
            6.0,
            BROWN,
        );
        p.ball((17.0, -63.0), 5.4, 6.0, DEEP);
        p.coat(
            &[
                (1.0, -26.0),
                (12.0, -26.0),
                (13.0, -44.0),
                (6.0, -54.0),
                (1.0, -48.0),
            ],
            DEEP,
        );
        p.taper(&[(9.0, -50.0), (4.0, -58.0)], 3.4, 1.0, DARK);
    });
    p.line(&[(-8.0, -22.0), (0.0, -25.0), (8.0, -22.0)], 2.2, DARK);
}

/// A pie with opinions.
pub fn edible_crab(p: &mut Sketch) {
    const SHELL: Color = hex(0xc07048);
    const CRUST: Color = hex(0xe8a478);
    const TIP: Color = hex(0x2c1c34);
    const SAND: Color = hex(0xd8b888);
    p.coat(
        &[
            (-110.0, -74.0),
            (-30.0, -68.0),
            (50.0, -74.0),
            (110.0, -66.0),
            (110.0, -110.0),
            (-110.0, -110.0),
        ],
        SAND,
    );
    shadow(p, (0.0, -76.0), 84.0);
    p.both(|p| {
        // Eight legs for walking, sideways.
        for leg in [
            [(48.0, -8.0), (78.0, 14.0), (92.0, -14.0), (98.0, -44.0)],
            [(48.0, -18.0), (74.0, -4.0), (84.0, -32.0), (88.0, -62.0)],
            [(42.0, -26.0), (64.0, -20.0), (70.0, -48.0), (72.0, -76.0)],
            [(32.0, -32.0), (48.0, -34.0), (52.0, -58.0), (50.0, -84.0)],
        ] {
            p.tube(&leg, 11.0, 4.0, SHELL);
            if p.is_small() {
                continue;
            }
            let knuckle = ((leg[2].0 + leg[3].0) / 2.0, (leg[2].1 + leg[3].1) / 2.0);
            p.taper(&[knuckle, leg[3]], 6.4, 2.0, TIP);
        }
        // And two for shaking hands with. Do not.
        p.tube(
            &[(40.0, 10.0), (64.0, 24.0), (62.0, 44.0)],
            17.0,
            14.0,
            SHELL,
        );
        p.coat(
            &[
                (50.0, 38.0),
                (72.0, 40.0),
                (84.0, 58.0),
                (78.0, 74.0),
                (66.0, 70.0),
                (50.0, 62.0),
                (44.0, 50.0),
            ],
            SHELL,
        );
        p.coat(
            &[
                (84.0, 58.0),
                (82.0, 82.0),
                (56.0, 98.0),
                (58.0, 84.0),
                (62.0, 70.0),
            ],
            TIP,
        );
        p.coat(
            &[
                (45.0, 52.0),
                (34.0, 74.0),
                (42.0, 94.0),
                (53.0, 80.0),
                (60.0, 66.0),
            ],
            TIP,
        );
        p.tube(&[(13.0, 24.0), (15.0, 44.0)], 8.0, 7.0, SHELL);
    });
    // The crimped edge, in eleven neat pinches.
    let mut crust: Vec<(f32, f32)> = (0..34)
        .map(|k| {
            let turn = -0.32 + (PI + 0.64) * k as f32 / 33.0;
            let far = if k % 3 == 0 { 1.0 } else { 1.12 };
            (turn.cos() * 69.0 * far, turn.sin() * 33.0 * far - 1.0)
        })
        .collect();
    crust.push((0.0, -30.0));
    p.chip(&crust, CRUST);
    let back = [
        (0.0, 30.0),
        (34.0, 27.0),
        (60.0, 9.0),
        (64.0, -8.0),
        (46.0, -32.0),
        (20.0, -46.0),
        (0.0, -48.0),
    ];
    p.coat(&whole(&back), SHELL);
    p.patch(
        &whole(&[
            (0.0, 24.0),
            (28.0, 21.0),
            (48.0, 8.0),
            (30.0, 4.0),
            (0.0, 8.0),
        ]),
        mix(SHELL, CRUST, 0.5),
    );
    p.both(|p| {
        p.eye((14.0, 49.0), 9.6, 9.8, bead(SHELL).droop(0.2).frown(0.34));
        p.line(&[(4.0, 28.0), (6.0, 42.0)], 1.8, CRUST);
        p.line(&[(3.0, -24.0), (12.0, -28.0), (22.0, -22.0)], 3.0, TIP);
    });
    p.line(&[(-4.0, -24.0), (4.0, -24.0)], 3.0, TIP);
    // Froth at the mouth. It is thinking.
    for (x, y, r) in [(-7.0, -32.0, 4.4), (1.0, -34.0, 5.4), (9.0, -32.0, 3.6)] {
        p.ball((x, y), r, r, hex(0xc8ecf4));
    }
}

/// Eight arms, three hearts, and your keys.
pub fn common_octopus(p: &mut Sketch) {
    const SKIN: Color = hex(0xd8744c);
    const DEEP: Color = hex(0x9c4048);
    const CUP: Color = hex(0xffd8b8);
    let suckers = |p: &mut Sketch, arm: &[(f32, f32)], off: (f32, f32), size: f32| {
        if p.is_small() {
            return;
        }
        for (k, at) in arm.iter().enumerate() {
            let r = size * (1.0 - 0.1 * k as f32);
            p.dot((at.0 + off.0, at.1 + off.1), r, r, CUP);
        }
    };
    p.both(|p| {
        p.tube(
            &[(16.0, -8.0), (72.0, 30.0), (92.0, 22.0), (80.0, 8.0)],
            22.0,
            5.0,
            DEEP,
        );
        p.tube(
            &[(20.0, -22.0), (82.0, -14.0), (98.0, -34.0), (80.0, -42.0)],
            23.0,
            5.0,
            SKIN,
        );
        suckers(p, &[(58.0, -27.0), (72.0, -23.0)], (0.0, 0.0), 3.6);
        p.tube(
            &[
                (18.0, -30.0),
                (44.0, -48.0),
                (74.0, -64.0),
                (86.0, -84.0),
                (64.0, -92.0),
            ],
            24.0,
            5.0,
            SKIN,
        );
        suckers(p, &[(41.0, -54.0), (57.0, -65.0)], (0.0, 0.0), 3.8);
        p.tube(
            &[
                (8.0, -30.0),
                (16.0, -58.0),
                (34.0, -80.0),
                (24.0, -99.0),
                (8.0, -86.0),
            ],
            24.0,
            5.0,
            SKIN,
        );
        suckers(p, &[(10.0, -58.0), (17.0, -73.0)], (0.0, 0.0), 3.8);
    });
    // A great soft head, which is mostly stomach.
    let mantle = [
        (0.0, 92.0),
        (26.0, 86.0),
        (44.0, 62.0),
        (42.0, 36.0),
        (30.0, 16.0),
        (30.0, -10.0),
        (20.0, -34.0),
        (0.0, -40.0),
    ];
    p.coat(&whole(&mantle), SKIN);
    for (x, y, r) in [(-16.0, 72.0, 5.0), (20.0, 62.0, 4.6)] {
        p.dot((x, y), r, r * 0.8, DEEP);
    }
    p.both(|p| {
        p.ball((21.0, 18.0), 17.0, 16.0, SKIN);
        p.eye(
            (22.0, 18.0),
            12.0,
            11.4,
            iris(hex(0xffc84c), SKIN)
                .pupil(Pupil::Bar)
                .droop(0.3)
                .frown(0.24),
        );
    });
    // The spout that it steers with.
    p.tube(
        &[(4.0, -16.0), (18.0, -18.0), (28.0, -8.0)],
        13.0,
        11.0,
        SKIN,
    );
    p.dot((30.0, -5.0), 4.0, 3.2, DARK);
    p.line(&[(-14.0, 1.0), (-4.0, -2.0), (7.0, 1.0)], 2.6, DEEP);
}

/// Will be with you shortly.
pub fn garden_snail(p: &mut Sketch) {
    const BODY: Color = hex(0xa8907c);
    const FOOT: Color = hex(0xd8c0a0);
    const SHELL: Color = hex(0xb87840);
    const BAND: Color = hex(0x5c3034);
    const CREAMY: Color = hex(0xf4d498);
    // What it has done today.
    p.patch(
        &[(20.0, -78.0), (104.0, -80.0), (104.0, -90.0), (10.0, -92.0)],
        hex(0x8cc8d0),
    );
    p.coat(
        &[
            (-78.0, -76.0),
            (-70.0, -56.0),
            (-40.0, -52.0),
            (20.0, -56.0),
            (70.0, -70.0),
            (96.0, -86.0),
            (0.0, -92.0),
            (-66.0, -90.0),
        ],
        FOOT,
    );
    p.coat(
        &[
            (-84.0, -40.0),
            (-88.0, -6.0),
            (-72.0, 14.0),
            (-50.0, 8.0),
            (-40.0, -16.0),
            (-14.0, -40.0),
            (30.0, -50.0),
            (64.0, -72.0),
            (-20.0, -76.0),
            (-74.0, -76.0),
        ],
        BODY,
    );
    for (x, y) in [
        (-62.0, -56.0),
        (-48.0, -44.0),
        (-40.0, -62.0),
        (-24.0, -54.0),
        (-66.0, -36.0),
        (-52.0, -26.0),
    ] {
        p.dot((x, y), 4.4, 3.0, mix(BODY, FOOT, 0.7));
    }
    // One and a half turns of the shell, banded and flecked.
    let hub = (22.0, -4.0);
    p.coat(
        &[
            (-34.0, -34.0),
            (-42.0, 0.0),
            (-28.0, 36.0),
            (6.0, 58.0),
            (46.0, 54.0),
            (76.0, 26.0),
            (80.0, -12.0),
            (60.0, -46.0),
            (24.0, -60.0),
            (-10.0, -56.0),
        ],
        SHELL,
    );
    let ring = |far: f32, from: f32, turns: f32, shrink: f32| -> Vec<(f32, f32)> {
        (0..=14)
            .map(|k| {
                let t = k as f32 / 14.0;
                let turn = from + t * turns;
                let r = far * (1.0 - shrink * t);
                (hub.0 + turn.cos() * r * 1.04, hub.1 + turn.sin() * r)
            })
            .collect()
    };
    p.taper(&ring(47.0, 3.8, -6.0, 0.36), 9.0, 5.0, BAND);
    for k in 0..11 {
        let turn = 3.6 - 0.5 * k as f32;
        let far = 47.0 * (1.0 - 0.03 * k as f32);
        let at = (hub.0 + turn.cos() * far * 1.04, hub.1 + turn.sin() * far);
        p.within(at, turn, 1.0, |p| {
            p.chip(
                &[(-6.0, -2.4), (7.0, -1.0), (6.0, 2.6), (-7.0, 1.6)],
                CREAMY,
            )
        });
    }
    p.taper(&ring(37.0, 4.2, -9.4, 0.94), 4.4, 3.0, BAND);
    p.taper(&ring(26.0, 4.2, -5.0, 0.4), 7.0, 5.0, CREAMY);
    p.ball((22.0, -5.0), 8.0, 8.0, CREAMY);
    p.line(&[(-34.0, -36.0), (-40.0, -8.0), (-33.0, 22.0)], 4.4, CREAMY);
    // Eyes on stalks, and feelers underneath.
    p.tube(
        &[(-58.0, 4.0), (-52.0, 32.0), (-42.0, 56.0)],
        9.0,
        6.0,
        BODY,
    );
    p.tube(
        &[(-76.0, 6.0), (-82.0, 34.0), (-78.0, 60.0)],
        9.0,
        6.0,
        BODY,
    );
    p.tube(&[(-84.0, -14.0), (-96.0, -20.0)], 6.0, 5.0, BODY);
    p.eye(
        (-41.0, 64.0),
        13.0,
        13.4,
        iris(hex(0x7c4c34), BODY).droop(0.44),
    );
    p.within((-78.0, 68.0), 0.0, 1.0, |p| {
        p.eye(
            (0.0, 0.0),
            13.0,
            13.4,
            iris(hex(0x7c4c34), BODY).droop(0.36),
        )
    });
    p.line(&[(-86.0, -26.0), (-76.0, -32.0), (-62.0, -26.0)], 2.6, BAND);
}

/// No brain, no bones, no worries.
pub fn moon_jellyfish(p: &mut Sketch) {
    const BELL: Color = hex(0xa8c4f8);
    const VEIL: Color = hex(0xdce8ff);
    const VIOLET: Color = hex(0xc054c8);
    p.both(|p| {
        // Frilly arms, four of them, and a fringe as fine as hair.
        p.taper(
            &[(26.0, -8.0), (40.0, -40.0), (28.0, -66.0), (42.0, -96.0)],
            17.0,
            4.0,
            mix(BELL, VIOLET, 0.35),
        );
        p.taper(
            &[(24.0, -8.0), (37.0, -40.0), (26.0, -66.0), (40.0, -96.0)],
            8.0,
            2.0,
            VEIL,
        );
        p.taper(
            &[(10.0, -10.0), (18.0, -44.0), (6.0, -72.0), (14.0, -104.0)],
            17.0,
            4.0,
            mix(BELL, VIOLET, 0.25),
        );
        p.taper(
            &[(9.0, -10.0), (15.0, -44.0), (4.0, -72.0), (12.0, -104.0)],
            8.0,
            2.0,
            VEIL,
        );
        for k in 0..9 {
            let x = 6.0 + 9.0 * k as f32;
            let long = 20.0 + 6.0 * ((k * 5) % 4) as f32;
            p.line(
                &[
                    (x, -6.0),
                    (x + 3.0, -6.0 - long * 0.5),
                    (x - 1.0, -6.0 - long),
                ],
                1.3,
                BELL,
            );
        }
    });
    p.coat(
        &whole(&[
            (0.0, 80.0),
            (38.0, 72.0),
            (72.0, 42.0),
            (86.0, 4.0),
            (80.0, -12.0),
            (50.0, -8.0),
            (0.0, -14.0),
        ]),
        BELL,
    );
    p.patch(
        &whole(&[
            (0.0, 72.0),
            (32.0, 65.0),
            (60.0, 40.0),
            (70.0, 12.0),
            (0.0, 4.0),
        ]),
        mix(BELL, VEIL, 0.6),
    );
    // Four rings, by which it is known.
    p.both(|p| {
        for (x, y, wide, high) in [(13.0, 55.0, 11.0, 7.0), (37.0, 42.0, 12.0, 9.0)] {
            p.dot((x, y), wide, high, VIOLET);
            p.dot((x, y - 1.0), wide * 0.56, high * 0.5, mix(BELL, VEIL, 0.6));
        }
        // Scallops along the edge.
        for x in [10.0, 28.0, 46.0, 63.0, 78.0] {
            p.ball((x, -9.0 + x * 0.05), 10.0, 6.0, VEIL);
        }
        p.eye((19.0, 17.0), 9.6, 10.0, bead(BELL).droop(0.3).frown(-0.2));
        p.dot((35.0, 6.0), 7.0, 4.0, mix(BELL, VIOLET, 0.4));
    });
    p.line(&[(-8.0, 8.0), (0.0, 4.0), (8.0, 8.0)], 2.6, hex(0x5c3c98));
}

/// As big as your dinner, and would like to know what it is.
pub fn goliath_birdeater(p: &mut Sketch) {
    const BROWN: Color = hex(0x94543c);
    const DEEP: Color = hex(0x583038);
    const HAIR: Color = hex(0xd8986c);
    p.coat(
        &[
            (-110.0, -72.0),
            (-40.0, -66.0),
            (40.0, -72.0),
            (110.0, -64.0),
            (110.0, -110.0),
            (-110.0, -110.0),
        ],
        hex(0x7c5c44),
    );
    if !p.is_small() {
        shadow(p, (0.0, -80.0), 88.0);
    }
    // A great furry behind.
    p.tufts(
        (0.0, 42.0),
        (42.0, 38.0),
        (58.0, 54.0),
        17,
        (-0.5, PI + 0.5),
        1.5,
        HAIR,
    );
    p.ball((0.0, 42.0), 46.0, 42.0, BROWN);
    p.both(|p| {
        // Eight legs, as thick as fingers.
        for (k, (leg, wide)) in [
            (
                [(22.0, 0.0), (52.0, 58.0), (82.0, 72.0), (94.0, 40.0)],
                17.0,
            ),
            (
                [(28.0, -10.0), (72.0, 32.0), (94.0, 4.0), (92.0, -34.0)],
                18.0,
            ),
            (
                [(28.0, -18.0), (64.0, 8.0), (82.0, -34.0), (80.0, -72.0)],
                19.0,
            ),
            (
                [(20.0, -26.0), (42.0, -10.0), (56.0, -50.0), (50.0, -86.0)],
                20.0,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if p.is_small() {
                p.stroke(&leg, wide * 0.8, if k == 0 { DEEP } else { BROWN });
            } else if k == 0 {
                p.taper(&leg, wide, 9.0, DEEP);
            } else {
                p.tube(
                    &leg,
                    wide,
                    9.0,
                    if k == 2 { mix(BROWN, DEEP, 0.4) } else { BROWN },
                );
            }
            if p.is_small() || k == 0 {
                continue;
            }
            // A pale stripe on every knee, and hair on every shin.
            let (a, b) = (leg[1], leg[2]);
            p.line(&[(a.0 - 5.0, a.1 - 1.0), (a.0 + 6.0, a.1 + 2.0)], 3.4, HAIR);
            let at = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            p.chip(
                &[
                    (at.0 + 2.0, at.1 + 9.0),
                    (at.0 + 14.0, at.1 + 15.0),
                    (at.0 + 7.0, at.1 + 1.0),
                ],
                HAIR,
            );
        }
    });
    p.coat(
        &whole(&[
            (0.0, 24.0),
            (26.0, 18.0),
            (37.0, -4.0),
            (30.0, -30.0),
            (0.0, -40.0),
        ]),
        BROWN,
    );
    p.both(|p| {
        p.line(&[(6.0, 18.0), (22.0, 8.0)], 2.4, DEEP);
        p.tube(
            &[(20.0, -30.0), (31.0, -50.0), (22.0, -72.0)],
            13.0,
            9.0,
            BROWN,
        );
        // Fangs as long as a cheetah's claws.
        p.coat(
            &[
                (1.0, -18.0),
                (17.0, -20.0),
                (19.0, -42.0),
                (10.0, -56.0),
                (1.0, -50.0),
            ],
            DEEP,
        );
        p.taper(
            &[(12.0, -50.0), (13.0, -64.0), (6.0, -76.0)],
            6.0,
            1.4,
            DARK,
        );
        p.eye((11.0, -4.0), 9.4, 9.8, bead(BROWN).droop(0.24).frown(0.24));
        p.eye((25.0, -6.0), 4.4, 4.8, bead(BROWN));
        p.eye((8.0, 11.0), 3.8, 4.0, bead(BROWN));
        p.eye((18.0, 8.0), 3.8, 4.0, bead(BROWN));
    });
}

/// Glows in the dark under the right lamp. Would rather not say how it knows.
pub fn emperor_scorpion(p: &mut Sketch) {
    const BLACK: Color = hex(0x3c4860);
    const DEEP: Color = hex(0x24283c);
    const CLAW: Color = hex(0x5c4454);
    p.coat(
        &[
            (-110.0, -58.0),
            (-40.0, -50.0),
            (40.0, -58.0),
            (110.0, -50.0),
            (110.0, -110.0),
            (-110.0, -110.0),
        ],
        hex(0xe0b070),
    );
    if !p.is_small() {
        shadow(p, (0.0, -68.0), 88.0);
    }
    p.both(|p| {
        // Eight legs, and that is without the claws.
        for leg in [
            [(20.0, 0.0), (54.0, 20.0), (80.0, -4.0), (98.0, -38.0)],
            [(22.0, -10.0), (56.0, 2.0), (76.0, -28.0), (88.0, -60.0)],
            [(22.0, -20.0), (48.0, -14.0), (60.0, -46.0), (66.0, -76.0)],
            [(16.0, -30.0), (32.0, -32.0), (40.0, -60.0), (38.0, -86.0)],
        ] {
            if p.is_small() {
                p.stroke(&leg, 7.0, DEEP);
            } else {
                p.taper(&leg, 9.0, 4.4, DEEP);
            }
        }
    });
    // Its tail comes over the top, one bead after another.
    p.taper(
        &[(4.0, 6.0), (26.0, 38.0), (24.0, 72.0), (2.0, 86.0)],
        14.0,
        12.0,
        DEEP,
    );
    for (x, y, r) in [
        (12.0, 18.0, 14.0),
        (24.0, 38.0, 13.0),
        (28.0, 59.0, 12.4),
        (18.0, 78.0, 12.0),
    ] {
        if p.is_small() {
            p.dot((x, y), r, r, BLACK);
        } else {
            p.ball((x, y), r, r, BLACK);
        }
    }
    p.coat(
        &[
            (10.0, 96.0),
            (-8.0, 98.0),
            (-22.0, 86.0),
            (-18.0, 72.0),
            (-4.0, 72.0),
            (8.0, 82.0),
        ],
        CLAW,
    );
    p.taper(
        &[(-18.0, 82.0), (-28.0, 68.0), (-20.0, 50.0)],
        9.0,
        1.6,
        hex(0xe09060),
    );
    p.coat(
        &whole(&[
            (0.0, 22.0),
            (22.0, 18.0),
            (34.0, 0.0),
            (32.0, -18.0),
            (0.0, -22.0),
        ]),
        BLACK,
    );
    p.line(&[(-28.0, 6.0), (0.0, 11.0), (28.0, 6.0)], 2.6, DEEP);
    p.both(|p| {
        let arm = [(22.0, -24.0), (52.0, -20.0), (66.0, 4.0), (64.0, 26.0)];
        if p.is_small() {
            p.stroke(&arm, 12.0, BLACK);
        } else {
            p.tube(&arm, 13.0, 14.0, BLACK);
        }
        // Claws like a pair of boxing gloves, all over bumps.
        p.coat(
            &[
                (52.0, 26.0),
                (74.0, 22.0),
                (93.0, 38.0),
                (95.0, 62.0),
                (78.0, 94.0),
                (73.0, 78.0),
                (76.0, 62.0),
                (62.0, 54.0),
                (50.0, 42.0),
            ],
            CLAW,
        );
        p.coat(
            &[
                (50.0, 40.0),
                (64.0, 54.0),
                (66.0, 72.0),
                (58.0, 90.0),
                (48.0, 74.0),
                (43.0, 54.0),
            ],
            DEEP,
        );
        for at in [(70.0, 36.0), (82.0, 46.0), (85.0, 61.0)] {
            p.dot(at, 3.0, 3.0, mix(CLAW, CREAM, 0.35));
        }
    });
    p.coat(
        &whole(&[
            (0.0, 0.0),
            (26.0, -5.0),
            (34.0, -24.0),
            (26.0, -45.0),
            (0.0, -53.0),
        ]),
        BLACK,
    );
    p.both(|p| {
        p.eye(
            (12.0, -23.0),
            9.6,
            10.0,
            iris(hex(0x70e0b0), BLACK).droop(0.26).frown(0.34),
        )
    });
    p.line(
        &[(-7.0, -41.0), (0.0, -38.0), (7.0, -41.0)],
        2.6,
        mix(BLACK, CREAM, 0.5),
    );
}
