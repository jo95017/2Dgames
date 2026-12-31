//! Large animals that eat plants, most of them on hooves.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, P, Sketch, bead, iris, shadow, whole};
use super::{EMERALD, GARNET, INDIGO, PLUM, Picture, SAPPHIRE, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("plains zebra", zebra, GARNET),
    ("hippopotamus", hippopotamus, EMERALD),
    ("white rhinoceros", white_rhinoceros, TEAL),
    ("red deer", red_deer, EMERALD),
    ("reindeer", reindeer, SAPPHIRE),
    ("impala", impala, INDIGO),
    ("Thomson's gazelle", thomsons_gazelle, PLUM),
    ("Bactrian camel", bactrian_camel, SAPPHIRE),
    ("okapi", okapi, TEAL),
    ("Asian elephant", asian_elephant, GARNET),
];

const HOOF: Color = hex(0x34203c);

/// A leg with a knee and a hoof. It is as wide as `wide` at the top.
fn leg(p: &mut Sketch, (x, y): P, (foot, ground): P, wide: f32, colour: Color) {
    let (half, knee, middle) = (wide / 2.0, (x + foot) / 2.0, (y + ground) / 2.0);
    let shape = [
        (x - half, y),
        (x + half, y),
        (knee + half * 0.7, middle),
        (foot + half * 0.55, ground),
        (foot - half * 0.55, ground),
        (knee - half * 0.7, middle),
    ];
    if p.is_small() {
        p.chip(&shape, p.tones(colour).base);
    } else {
        p.block(&shape, colour);
    }
    p.chip(
        &[
            (foot - half * 0.56, ground + 7.0),
            (foot + half * 0.56, ground + 7.0),
            (foot + half * 0.8, ground - 3.0),
            (foot - half * 0.8, ground - 3.0),
        ],
        HOOF,
    );
}

/// A point of an antler, bent in the middle. From far off it is straight.
fn tine(p: &mut Sketch, [from, bend, to]: [P; 3], colour: Color) {
    if p.is_small() {
        let way = Vec2::from(to) - Vec2::from(from);
        let side = way.normalize_or_zero().perp() * 2.8;
        let at = |(x, y): P, s: f32| (x + side.x * s, y + side.y * s);
        p.chip(
            &[at(from, 1.0), at(to, 1.0), at(to, -1.0), at(from, -1.0)],
            colour,
        );
    } else {
        p.taper(&[from, bend, to], 6.0, 5.0, colour);
    }
}

/// The long face of a deer, an antelope or an okapi, about 60 wide and 90 high, and looking
/// straight ahead.
struct Grazer {
    fur: Color,
    /// Inside the ears, and round the mouth.
    pale: Color,
    /// The point of an ear, and how thick the ear is.
    ear: (P, f32),
    /// The right half of its outline.
    face: &'static [P],
    /// Half the width of the end of its nose.
    nose: f32,
}

fn long_face(p: &mut Sketch, it: &Grazer, markings: impl Fn(&mut Sketch)) {
    let ((x, y), thick) = it.ear;
    p.both(|p| {
        let (mx, my) = ((x + 16.0) / 2.0, (y + 20.0) / 2.0);
        p.block(
            &[
                (14.0, 28.0),
                (mx, my + thick),
                (x, y),
                (mx + 4.0, my - thick),
                (16.0, 12.0),
            ],
            it.fur,
        );
        p.chip(
            &[
                (20.0, 22.0),
                (mx + 1.0, my + thick * 0.5),
                (x - 5.0, y - 2.0),
                (mx + 4.0, my - thick * 0.6),
            ],
            it.pale,
        );
    });
    p.coat(&whole(it.face), it.fur);
    markings(p);
    let wide = it.nose;
    p.coat(
        &whole(&[
            (0.0, -20.0),
            (wide, -24.0),
            (wide * 1.2, -37.0),
            (wide * 0.7, -47.0),
            (0.0, -49.0),
        ]),
        it.pale,
    );
    p.patch(
        &whole(&[
            (0.0, -23.0),
            (wide * 0.8, -24.0),
            (wide * 0.6, -33.0),
            (0.0, -36.0),
        ]),
        DARK,
    );
    p.line(
        &[(-wide * 0.7, -41.0), (0.0, -43.0), (wide * 0.7, -41.0)],
        2.2,
        DARK,
    );
}

/// White with black stripes. Or the other way about. Would rather not go into it.
pub fn zebra(p: &mut Sketch) {
    const SNOW: Color = hex(0xfff6ee);
    const INK: Color = hex(0x2c1c38);
    // The mane stands up by itself, striped like the rest.
    p.block(
        &[
            (-18.0, 88.0),
            (-46.0, 60.0),
            (-64.0, 10.0),
            (-78.0, -112.0),
            (-40.0, -112.0),
            (-10.0, 60.0),
        ],
        SNOW,
    );
    for (x, y) in [
        (-34.0, 74.0),
        (-50.0, 46.0),
        (-58.0, 16.0),
        (-64.0, -20.0),
        (-69.0, -56.0),
        (-73.0, -92.0),
    ] {
        p.chip(
            &[
                (x - 7.0, y + 4.0),
                (x + 22.0, y + 6.0),
                (x + 18.0, y - 10.0),
                (x - 9.0, y - 12.0),
            ],
            INK,
        );
    }
    p.block(
        &[
            (-30.0, 50.0),
            (14.0, 40.0),
            (34.0, -20.0),
            (60.0, -112.0),
            (-60.0, -112.0),
            (-46.0, -30.0),
        ],
        SNOW,
    );
    for (left, right, y) in [
        (-42.0, 30.0, -26.0),
        (-48.0, 38.0, -54.0),
        (-54.0, 46.0, -82.0),
    ] {
        p.chip(
            &[
                (left, y + 4.0),
                (right, y - 2.0),
                (right + 3.0, y - 14.0),
                (left - 2.0, y - 10.0),
            ],
            INK,
        );
    }
    p.within((8.0, 24.0), -0.12, 1.08, |p| {
        p.both(|p| {
            p.coat(
                &[
                    (10.0, 34.0),
                    (16.0, 62.0),
                    (28.0, 66.0),
                    (34.0, 50.0),
                    (28.0, 28.0),
                ],
                SNOW,
            );
            p.chip(&[(18.0, 58.0), (28.0, 65.0), (33.0, 52.0)], INK);
            p.patch(
                &[(17.0, 38.0), (22.0, 52.0), (28.0, 48.0), (26.0, 34.0)],
                INK,
            );
        });
        p.coat(
            &whole(&[
                (0.0, 46.0),
                (18.0, 42.0),
                (30.0, 24.0),
                (26.0, 2.0),
                (19.0, -24.0),
                (22.0, -42.0),
                (12.0, -56.0),
                (0.0, -58.0),
            ]),
            SNOW,
        );
        p.tufts(
            (0.0, 44.0),
            (8.0, 4.0),
            (11.0, 26.0),
            5,
            (0.8, 2.34),
            1.8,
            INK,
        );
        p.chip(
            &[(-2.4, 38.0), (2.4, 38.0), (3.0, -18.0), (-3.0, -18.0)],
            INK,
        );
        p.both(|p| {
            for stripe in [
                [(6.0, 40.0), (12.0, 41.0), (7.0, 4.0)],
                [(28.0, 31.0), (30.0, 23.0), (13.0, 27.0)],
                [(30.0, 14.0), (28.0, 5.0), (11.0, 5.0)],
                [(26.0, -1.0), (24.0, -10.0), (7.0, -3.0)],
                [(22.0, -14.0), (20.0, -22.0), (6.0, -13.0)],
            ] {
                p.chip(&stripe, INK);
            }
            p.eye((21.0, 16.0), 8.0, 8.0, bead(SNOW).droop(0.2).frown(-0.12));
        });
        p.coat(
            &whole(&[
                (0.0, -22.0),
                (15.0, -24.0),
                (23.0, -40.0),
                (14.0, -56.0),
                (0.0, -59.0),
            ]),
            mix(INK, SNOW, 0.14),
        );
        p.both(|p| p.fleck((10.0, -33.0), 3.4, 4.4, hex(0x90788c)));
        p.patch(
            &[
                (-14.0, -44.0),
                (0.0, -42.0),
                (14.0, -44.0),
                (9.0, -53.0),
                (-9.0, -53.0),
            ],
            SNOW,
        );
        for x in [-6.0, 0.0, 6.0] {
            p.line(&[(x, -43.0), (x, -53.0)], 1.4, INK);
        }
    });
}

/// Is not yawning. Kindly step back from the river.
pub fn hippopotamus(p: &mut Sketch) {
    const HIDE: Color = hex(0x9880a4);
    const PINK: Color = hex(0xdc98a0);
    const MOUTH: Color = hex(0xb84464);
    const IVORY: Color = hex(0xfff0cc);
    p.coat(
        &[
            (-92.0, -112.0),
            (-88.0, -50.0),
            (-60.0, -20.0),
            (60.0, -20.0),
            (90.0, -50.0),
            (94.0, -112.0),
        ],
        mix(HIDE, DARK, 0.2),
    );
    // The lower jaw, with the tusks in it.
    p.coat(
        &whole(&[
            (0.0, -10.0),
            (52.0, -14.0),
            (56.0, -58.0),
            (40.0, -78.0),
            (0.0, -84.0),
        ]),
        PINK,
    );
    p.patch(
        &whole(&[
            (0.0, 8.0),
            (47.0, 6.0),
            (46.0, -54.0),
            (32.0, -68.0),
            (0.0, -72.0),
        ]),
        MOUTH,
    );
    p.coat(
        &whole(&[(0.0, -28.0), (18.0, -34.0), (22.0, -58.0), (0.0, -68.0)]),
        hex(0xe87c8c),
    );
    p.both(|p| {
        p.block(
            &[
                (29.0, -62.0),
                (44.0, -56.0),
                (45.0, -34.0),
                (36.0, -18.0),
                (32.0, -36.0),
            ],
            IVORY,
        );
        p.block(
            &[(8.0, -70.0), (17.0, -68.0), (15.0, -48.0), (9.0, -50.0)],
            IVORY,
        );
        p.ball((37.0, 86.0), 11.0, 11.0, HIDE);
        p.fleck((37.0, 85.0), 6.0, 6.0, PINK);
    });
    p.coat(
        &whole(&[
            (0.0, 82.0),
            (24.0, 82.0),
            (38.0, 66.0),
            (36.0, 44.0),
            (44.0, 20.0),
            (0.0, 10.0),
        ]),
        HIDE,
    );
    p.both(|p| {
        p.ball((26.0, 66.0), 15.0, 14.0, PINK);
        p.eye(
            (26.0, 67.0),
            8.6,
            8.6,
            iris(hex(0x8c5030), HIDE).droop(0.34).frown(0.1),
        );
    });
    // A nose the size of a suitcase.
    p.coat(
        &whole(&[
            (0.0, 40.0),
            (34.0, 42.0),
            (56.0, 24.0),
            (58.0, 2.0),
            (40.0, -10.0),
            (0.0, -4.0),
        ]),
        HIDE,
    );
    p.both(|p| {
        p.ball((24.0, 34.0), 12.0, 9.0, HIDE);
        p.dot((25.0, 34.0), 6.4, 4.6, DARK);
        for (x, y) in [(40.0, 12.0), (48.0, 18.0), (34.0, 4.0)] {
            p.fleck((x, y), 2.0, 2.0, DARK);
        }
        p.block(&[(28.0, -2.0), (38.0, -3.0), (34.0, -18.0)], IVORY);
    });
    p.chip(
        &[
            (-104.0, -84.0),
            (-60.0, -78.0),
            (-20.0, -86.0),
            (30.0, -80.0),
            (104.0, -88.0),
            (104.0, -104.0),
            (-104.0, -104.0),
        ],
        hex(0x2c94c0),
    );
}

/// Two tonnes of lawnmower. Nobody has complained about the edges.
pub fn white_rhinoceros(p: &mut Sketch) {
    const HIDE: Color = hex(0xa8a0b0);
    const FOLD: Color = hex(0x706484);
    const HORN: Color = hex(0xe8d8c0);
    p.chip(
        &[
            (-104.0, -72.0),
            (20.0, -78.0),
            (104.0, -70.0),
            (104.0, -104.0),
            (-104.0, -104.0),
        ],
        hex(0x7ca03c),
    );
    let far = mix(HIDE, FOLD, 0.8);
    p.block(
        &[(2.0, -20.0), (28.0, -20.0), (24.0, -82.0), (2.0, -82.0)],
        far,
    );
    p.block(
        &[(56.0, -20.0), (82.0, -20.0), (78.0, -82.0), (56.0, -82.0)],
        far,
    );
    p.taper(
        &[(92.0, 14.0), (101.0, -8.0), (98.0, -34.0)],
        5.0,
        5.4,
        FOLD,
    );
    p.block(
        &[
            (-24.0, 40.0),
            (0.0, 60.0),
            (24.0, 46.0),
            (56.0, 52.0),
            (86.0, 38.0),
            (98.0, 4.0),
            (92.0, -30.0),
            (50.0, -46.0),
            (0.0, -44.0),
            (-26.0, -20.0),
        ],
        HIDE,
    );
    p.block(
        &[
            (-22.0, 0.0),
            (12.0, 2.0),
            (8.0, -40.0),
            (4.0, -86.0),
            (-26.0, -86.0),
            (-24.0, -40.0),
        ],
        HIDE,
    );
    p.block(
        &[
            (60.0, 6.0),
            (96.0, 4.0),
            (92.0, -40.0),
            (92.0, -86.0),
            (62.0, -86.0),
            (64.0, -44.0),
        ],
        HIDE,
    );
    p.line(&[(14.0, 38.0), (20.0, 8.0), (12.0, -20.0)], 3.0, FOLD);
    p.line(&[(62.0, 40.0), (56.0, 14.0), (62.0, -10.0)], 3.0, FOLD);
    for x in [-20.0, -10.0, 0.0, 68.0, 78.0, 88.0] {
        p.fleck((x, -83.0), 5.0, 4.4, CREAM);
    }
    // The head hangs low, and ends in a mouth as wide and as square as a doormat.
    p.within((-50.0, -5.0), 0.05, 1.0, |p| {
        p.both(|p| {
            p.coat(
                &[
                    (12.0, 34.0),
                    (15.0, 56.0),
                    (24.0, 66.0),
                    (32.0, 54.0),
                    (28.0, 32.0),
                ],
                HIDE,
            );
            p.patch(
                &[
                    (18.0, 38.0),
                    (20.0, 54.0),
                    (25.0, 58.0),
                    (28.0, 48.0),
                    (25.0, 36.0),
                ],
                hex(0xc08c98),
            );
        });
        p.block(
            &whole(&[
                (0.0, 44.0),
                (20.0, 42.0),
                (29.0, 24.0),
                (26.0, 0.0),
                (25.0, -18.0),
                (38.0, -34.0),
                (39.0, -56.0),
                (34.0, -62.0),
                (0.0, -63.0),
            ]),
            HIDE,
        );
        p.chip(
            &whole(&[
                (0.0, -30.0),
                (32.0, -32.0),
                (37.0, -40.0),
                (36.0, -55.0),
                (32.0, -59.0),
                (0.0, -60.0),
            ]),
            mix(HIDE, CREAM, 0.3),
        );
        p.both(|p| {
            p.dot((23.0, -39.0), 6.0, 4.6, DARK);
            p.line(&[(14.0, 5.0), (22.0, 2.0), (28.0, 7.0)], 2.4, FOLD);
            p.eye(
                (22.0, 14.0),
                7.4,
                7.4,
                iris(hex(0x9c5c34), HIDE).droop(0.32).frown(-0.1),
            );
        });
        p.line(&[(-35.0, -52.0), (0.0, -50.0), (35.0, -52.0)], 3.6, DARK);
        // Two horns, neither of them made of horn.
        p.block(
            &[
                (-6.0, 8.0),
                (13.0, 8.0),
                (15.0, 28.0),
                (12.0, 56.0),
                (3.0, 34.0),
            ],
            mix(HORN, FOLD, 0.12),
        );
        p.block(
            &[
                (-13.0, -26.0),
                (0.0, -30.0),
                (12.0, -26.0),
                (5.0, 2.0),
                (-6.0, 34.0),
                (-18.0, 66.0),
                (-15.0, 30.0),
                (-15.0, 0.0),
            ],
            HORN,
        );
    });
}

/// King of the glen. The glen has been told.
pub fn red_deer(p: &mut Sketch) {
    const FUR: Color = hex(0xb85c30);
    const PALE: Color = hex(0xf0c490);
    const MANE: Color = hex(0x7c3c30);
    const ANTLER: Color = hex(0xd8b07c);
    p.block(
        &whole(&[
            (0.0, 0.0),
            (22.0, -10.0),
            (40.0, -56.0),
            (66.0, -84.0),
            (72.0, -112.0),
        ]),
        FUR,
    );
    p.tufts(
        (0.0, -52.0),
        (30.0, 40.0),
        (44.0, 62.0),
        11,
        (3.3, 6.12),
        1.7,
        MANE,
    );
    // Sixteen points. He will wait while you count.
    p.both(|p| {
        p.taper(
            &[
                (10.0, 14.0),
                (24.0, 36.0),
                (48.0, 52.0),
                (60.0, 74.0),
                (56.0, 96.0),
            ],
            9.0,
            5.4,
            ANTLER,
        );
        tine(p, [(14.0, 20.0), (30.0, 22.0), (42.0, 34.0)], ANTLER);
        tine(p, [(32.0, 42.0), (54.0, 40.0), (68.0, 50.0)], ANTLER);
        tine(p, [(50.0, 54.0), (72.0, 60.0), (82.0, 76.0)], ANTLER);
        tine(p, [(58.0, 72.0), (44.0, 82.0), (40.0, 95.0)], ANTLER);
        tine(p, [(59.0, 76.0), (74.0, 86.0), (78.0, 97.0)], ANTLER);
    });
    p.within((0.0, -24.0), 0.0, 1.1, |p| {
        let deer = Grazer {
            fur: FUR,
            pale: PALE,
            ear: ((56.0, 22.0), 11.0),
            face: &[
                (0.0, 42.0),
                (18.0, 38.0),
                (27.0, 18.0),
                (22.0, -4.0),
                (15.0, -24.0),
                (14.0, -40.0),
                (0.0, -46.0),
            ],
            nose: 13.0,
        };
        long_face(p, &deer, |p| {
            p.patch(
                &whole(&[
                    (0.0, 40.0),
                    (12.0, 36.0),
                    (9.0, 10.0),
                    (6.0, -20.0),
                    (0.0, -22.0),
                ]),
                MANE,
            );
            p.both(|p| {
                p.eye(
                    (18.0, 14.0),
                    7.4,
                    7.4,
                    iris(hex(0x9c5420), FUR).droop(0.24).frown(0.2),
                )
            });
        });
    });
}

/// Yes, that kind. No, he is not here. He works one night a year.
pub fn reindeer(p: &mut Sketch) {
    const FUR: Color = hex(0x8c6c64);
    const PALE: Color = hex(0xf0e4dc);
    const VELVET: Color = hex(0xc89470);
    // Antlers like a pair of brackets, on her as well as on him.
    p.both(|p| {
        p.taper(
            &[
                (9.0, 16.0),
                (34.0, 24.0),
                (66.0, 44.0),
                (76.0, 72.0),
                (60.0, 94.0),
            ],
            9.0,
            6.0,
            VELVET,
        );
        tine(p, [(74.0, 60.0), (88.0, 72.0), (90.0, 86.0)], VELVET);
        tine(p, [(75.0, 76.0), (84.0, 88.0), (80.0, 98.0)], VELVET);
        tine(p, [(46.0, 30.0), (52.0, 46.0), (46.0, 60.0)], VELVET);
    });
    // One brow tine grows into a shovel, over the nose.
    p.block(
        &[
            (4.0, 14.0),
            (13.0, 18.0),
            (16.0, 36.0),
            (28.0, 48.0),
            (18.0, 50.0),
            (17.0, 60.0),
            (8.0, 54.0),
            (0.0, 58.0),
            (4.0, 38.0),
        ],
        VELVET,
    );
    tine(p, [(-8.0, 16.0), (-18.0, 32.0), (-14.0, 44.0)], VELVET);
    p.block(
        &whole(&[
            (0.0, 0.0),
            (30.0, -14.0),
            (56.0, -56.0),
            (80.0, -76.0),
            (84.0, -112.0),
        ]),
        FUR,
    );
    p.block(
        &whole(&[
            (0.0, 0.0),
            (24.0, -20.0),
            (36.0, -56.0),
            (24.0, -76.0),
            (16.0, -92.0),
            (8.0, -80.0),
            (0.0, -100.0),
        ]),
        PALE,
    );
    p.chip(
        &[
            (-104.0, -90.0),
            (-30.0, -98.0),
            (40.0, -92.0),
            (104.0, -98.0),
            (104.0, -104.0),
            (-104.0, -104.0),
        ],
        hex(0xfffaf4),
    );
    p.within((0.0, -24.0), 0.0, 1.1, |p| {
        let deer = Grazer {
            fur: FUR,
            pale: PALE,
            ear: ((46.0, 16.0), 9.0),
            face: &[
                (0.0, 38.0),
                (20.0, 34.0),
                (29.0, 14.0),
                (26.0, -10.0),
                (22.0, -30.0),
                (20.0, -42.0),
                (0.0, -48.0),
            ],
            nose: 18.0,
        };
        long_face(p, &deer, |p| {
            p.both(|p| {
                p.patch(
                    &[
                        (9.0, 10.0),
                        (17.0, 24.0),
                        (28.0, 14.0),
                        (24.0, -2.0),
                        (14.0, -2.0),
                    ],
                    PALE,
                );
                p.eye((19.0, 11.0), 7.4, 7.6, bead(FUR).droop(0.16).frown(-0.2));
            });
        });
    });
    for (x, y) in [
        (-70.0, 20.0),
        (-88.0, 60.0),
        (84.0, 16.0),
        (-36.0, 82.0),
        (90.0, -30.0),
        (-82.0, -34.0),
        (30.0, 84.0),
    ] {
        p.dot((x, y), 3.0, 3.0, CREAM);
    }
}

/// Can jump over you. Would do it now, but the lighting is good here.
pub fn impala(p: &mut Sketch) {
    const RED: Color = hex(0xc4602c);
    const TAN: Color = hex(0xf0b070);
    const SNOW: Color = hex(0xfff4e8);
    shadow(p, (16.0, -90.0), 72.0);
    let far = mix(TAN, HOOF, 0.4);
    leg(p, (0.0, -20.0), (4.0, -88.0), 14.0, far);
    leg(p, (62.0, -20.0), (58.0, -88.0), 14.0, far);
    // Three colours, in layers, like a pudding.
    p.block(
        &[
            (-30.0, 50.0),
            (-8.0, 46.0),
            (10.0, 16.0),
            (50.0, 18.0),
            (80.0, 8.0),
            (88.0, -16.0),
            (72.0, -36.0),
            (10.0, -32.0),
            (-16.0, -24.0),
            (-30.0, 4.0),
        ],
        TAN,
    );
    p.chip(
        &[
            (-14.0, 46.0),
            (-6.0, 44.0),
            (12.0, 16.0),
            (50.0, 18.0),
            (80.0, 8.0),
            (86.0, -10.0),
            (50.0, 0.0),
            (4.0, -2.0),
            (-12.0, 14.0),
        ],
        RED,
    );
    p.chip(
        &[
            (-14.0, -25.0),
            (10.0, -20.0),
            (66.0, -24.0),
            (70.0, -36.0),
            (10.0, -33.0),
        ],
        SNOW,
    );
    leg(p, (-14.0, -14.0), (-18.0, -88.0), 17.0, TAN);
    p.block(
        &[
            (56.0, 0.0),
            (84.0, 4.0),
            (88.0, -20.0),
            (78.0, -44.0),
            (80.0, -88.0),
            (70.0, -88.0),
            (66.0, -44.0),
        ],
        TAN,
    );
    p.chip(
        &[(69.0, -81.0), (81.0, -81.0), (83.0, -91.0), (67.0, -91.0)],
        HOOF,
    );
    p.taper(&[(84.0, 6.0), (91.0, -10.0), (90.0, -34.0)], 8.0, 7.0, SNOW);
    p.taper(&[(80.0, 6.0), (83.0, -14.0), (79.0, -36.0)], 6.0, 5.0, DARK);
    p.within((-24.0, 20.0), 0.06, 0.84, |p| {
        p.both(|p| {
            // A lyre, for anybody who can play one.
            p.taper(
                &[
                    (7.0, 34.0),
                    (20.0, 44.0),
                    (31.0, 58.0),
                    (28.0, 72.0),
                    (18.0, 82.0),
                    (21.0, 92.0),
                ],
                8.4,
                6.0,
                HOOF,
            );
            p.line(&[(14.0, 45.0), (21.0, 38.0)], 2.0, TAN);
            p.line(&[(22.0, 56.0), (31.0, 50.0)], 2.0, TAN);
            p.line(&[(23.0, 67.0), (33.0, 67.0)], 2.0, TAN);
        });
        let it = Grazer {
            fur: RED,
            pale: SNOW,
            ear: ((56.0, 30.0), 10.0),
            face: &[
                (0.0, 40.0),
                (17.0, 36.0),
                (25.0, 16.0),
                (18.0, -8.0),
                (12.0, -28.0),
                (11.0, -40.0),
                (0.0, -46.0),
            ],
            nose: 11.0,
        };
        long_face(p, &it, |p| {
            p.both(|p| {
                p.chip(&[(48.0, 34.0), (58.0, 31.0), (50.0, 22.0)], DARK);
                p.patch(
                    &[
                        (9.0, 12.0),
                        (15.0, 25.0),
                        (26.0, 18.0),
                        (24.0, 8.0),
                        (14.0, 4.0),
                    ],
                    SNOW,
                );
                p.eye((18.0, 14.0), 7.6, 7.8, bead(RED).droop(0.1).frown(-0.1));
            });
            p.chip(
                &whole(&[(0.0, 34.0), (8.0, 28.0), (4.0, 6.0), (0.0, -18.0)]),
                HOOF,
            );
        });
    });
}

/// Bounces when it is happy, or when it is chased. Is bouncing now.
pub fn thomsons_gazelle(p: &mut Sketch) {
    const FAWN: Color = hex(0xe89c4c);
    const SNOW: Color = hex(0xfff6ea);
    const INK: Color = hex(0x2c1834);
    shadow(p, (-6.0, -92.0), 50.0);
    let far = mix(FAWN, HOOF, 0.4);
    leg(p, (20.0, -20.0), (12.0, -72.0), 13.0, far);
    leg(p, (-52.0, -22.0), (-50.0, -74.0), 13.0, far);
    p.taper(&[(-82.0, 2.0), (-94.0, 14.0), (-98.0, 30.0)], 7.0, 5.4, INK);
    p.block(
        &[
            (28.0, 42.0),
            (6.0, 40.0),
            (-10.0, 14.0),
            (-46.0, 16.0),
            (-78.0, 8.0),
            (-86.0, -14.0),
            (-70.0, -34.0),
            (-10.0, -32.0),
            (18.0, -24.0),
            (32.0, 0.0),
        ],
        FAWN,
    );
    p.chip(
        &[
            (26.0, -8.0),
            (4.0, -14.0),
            (-68.0, -20.0),
            (-70.0, -34.0),
            (-10.0, -33.0),
            (18.0, -25.0),
        ],
        SNOW,
    );
    // The black stripe along the side, which an impala has not.
    p.chip(
        &[
            (27.0, 2.0),
            (4.0, -6.0),
            (-66.0, -10.0),
            (-70.0, -22.0),
            (0.0, -19.0),
            (26.0, -12.0),
        ],
        INK,
    );
    leg(p, (18.0, -14.0), (22.0, -76.0), 16.0, FAWN);
    p.block(
        &[
            (-56.0, -2.0),
            (-82.0, 2.0),
            (-88.0, -18.0),
            (-76.0, -44.0),
            (-74.0, -76.0),
            (-66.0, -76.0),
            (-64.0, -44.0),
        ],
        FAWN,
    );
    p.chip(
        &[
            (-77.0, -69.0),
            (-64.0, -69.0),
            (-62.0, -79.0),
            (-79.0, -79.0),
        ],
        HOOF,
    );
    p.chip(
        &[(-80.0, 6.0), (-88.0, -14.0), (-82.0, -28.0), (-76.0, -10.0)],
        SNOW,
    );
    p.within((24.0, 28.0), -0.08, 1.0, |p| {
        p.both(|p| {
            // Short horns, and hardly bent.
            p.taper(&[(7.0, 34.0), (12.0, 52.0), (13.0, 70.0)], 8.0, 5.0, INK);
            for y in [44.0, 51.0, 58.0] {
                p.line(&[(6.0, y), (17.0, y - 1.0)], 1.8, hex(0x907484));
            }
        });
        let it = Grazer {
            fur: FAWN,
            pale: SNOW,
            ear: ((50.0, 42.0), 9.0),
            face: &[
                (0.0, 40.0),
                (17.0, 36.0),
                (25.0, 16.0),
                (18.0, -8.0),
                (12.0, -28.0),
                (11.0, -40.0),
                (0.0, -46.0),
            ],
            nose: 11.0,
        };
        long_face(p, &it, |p| {
            p.both(|p| {
                p.patch(
                    &[
                        (6.0, 6.0),
                        (12.0, 30.0),
                        (26.0, 22.0),
                        (25.0, 8.0),
                        (16.0, -4.0),
                        (10.0, -20.0),
                    ],
                    SNOW,
                );
                p.taper(&[(21.0, 8.0), (16.0, -8.0), (12.0, -24.0)], 7.0, 5.0, INK);
                p.eye((18.0, 14.0), 7.6, 7.8, bead(FAWN));
            });
            p.chip(
                &whole(&[(0.0, 38.0), (7.0, 32.0), (5.0, 0.0), (0.0, -20.0)]),
                hex(0xb0582c),
            );
        });
    });
}

/// Two humps. The other sort has one, and they do not discuss it.
pub fn bactrian_camel(p: &mut Sketch) {
    const FUR: Color = hex(0xc08850);
    const SHAG: Color = hex(0x7c4838);
    const PALE: Color = hex(0xe8bc84);
    p.chip(
        &[
            (-104.0, -70.0),
            (-40.0, -80.0),
            (40.0, -72.0),
            (104.0, -82.0),
            (104.0, -104.0),
            (-104.0, -104.0),
        ],
        hex(0xe8b45c),
    );
    let far = mix(FUR, SHAG, 0.7);
    p.block(
        &[(0.0, -20.0), (18.0, -20.0), (14.0, -84.0), (2.0, -84.0)],
        far,
    );
    p.block(
        &[(56.0, -20.0), (74.0, -20.0), (70.0, -84.0), (58.0, -84.0)],
        far,
    );
    p.taper(&[(92.0, 2.0), (98.0, -18.0), (95.0, -38.0)], 6.0, 8.0, SHAG);
    // The neck goes down before it goes up, and up twice more behind.
    p.block(
        &[
            (-66.0, 44.0),
            (-44.0, 40.0),
            (-34.0, 4.0),
            (-14.0, 16.0),
            (-6.0, 48.0),
            (8.0, 66.0),
            (22.0, 58.0),
            (31.0, 25.0),
            (37.0, 25.0),
            (46.0, 54.0),
            (60.0, 68.0),
            (74.0, 55.0),
            (85.0, 20.0),
            (96.0, -4.0),
            (86.0, -34.0),
            (30.0, -40.0),
            (-14.0, -38.0),
            (-46.0, -24.0),
            (-62.0, 4.0),
        ],
        FUR,
    );
    // Each hump has a mop of darker wool.
    for x in [0.0, 52.0] {
        if p.is_small() {
            p.chip(
                &[
                    (x - 5.0, 49.0),
                    (x + 8.0, 67.0),
                    (x + 21.0, 59.0),
                    (x + 24.0, 47.0),
                    (x + 9.0, 42.0),
                ],
                SHAG,
            );
        } else {
            p.block(
                &[
                    (x - 6.0, 45.0),
                    (x - 4.0, 54.0),
                    (x + 8.0, 68.0),
                    (x + 21.0, 60.0),
                    (x + 25.0, 45.0),
                    (x + 18.0, 50.0),
                    (x + 12.0, 38.0),
                    (x + 5.0, 48.0),
                    (x, 39.0),
                ],
                SHAG,
            );
        }
    }
    p.block(
        &[
            (-64.0, 16.0),
            (-42.0, 18.0),
            (-32.0, -6.0),
            (-14.0, -10.0),
            (-18.0, -34.0),
            (-30.0, -30.0),
            (-36.0, -52.0),
            (-48.0, -34.0),
            (-56.0, -36.0),
        ],
        SHAG,
    );
    p.block(
        &[
            (-20.0, -14.0),
            (6.0, -14.0),
            (2.0, -48.0),
            (2.0, -86.0),
            (-14.0, -86.0),
            (-16.0, -48.0),
        ],
        FUR,
    );
    p.block(
        &[
            (64.0, -4.0),
            (94.0, -6.0),
            (90.0, -40.0),
            (90.0, -86.0),
            (74.0, -86.0),
            (72.0, -46.0),
        ],
        FUR,
    );
    for x in [-6.0, 82.0] {
        p.ball((x - 1.0, -85.0), 12.0, 5.4, far);
        if !p.is_small() {
            p.fleck((x, -50.0), 7.0, 5.0, SHAG);
        }
    }
    p.within((-58.0, 52.0), 0.1, 1.0, |p| {
        p.both(|p| {
            p.coat(
                &[
                    (18.0, 26.0),
                    (26.0, 38.0),
                    (35.0, 36.0),
                    (32.0, 22.0),
                    (22.0, 16.0),
                ],
                FUR,
            )
        });
        p.coat(
            &whole(&[
                (0.0, 34.0),
                (18.0, 30.0),
                (26.0, 14.0),
                (20.0, -4.0),
                (18.0, -26.0),
                (0.0, -34.0),
            ]),
            FUR,
        );
        p.tufts(
            (0.0, 30.0),
            (16.0, 6.0),
            (20.0, 18.0),
            7,
            (0.5, 2.64),
            1.8,
            SHAG,
        );
        p.coat(
            &whole(&[
                (0.0, 0.0),
                (12.0, -4.0),
                (21.0, -20.0),
                (15.0, -36.0),
                (0.0, -39.0),
            ]),
            PALE,
        );
        p.both(|p| {
            p.eye(
                (16.0, 14.0),
                7.6,
                7.6,
                iris(hex(0x8c5030), PALE).droop(0.44).frown(-0.1),
            );
            p.line(&[(4.0, -9.0), (10.0, -14.0)], 3.0, DARK);
            p.line(&[(22.0, 20.0), (29.0, 24.0)], 2.0, SHAG);
        });
        p.line(&[(0.0, -14.0), (0.0, -22.0)], 2.0, DARK);
        p.line(
            &[(-15.0, -27.0), (-6.0, -22.0), (6.0, -22.0), (15.0, -28.0)],
            2.4,
            DARK,
        );
    });
}

/// Related to the giraffe. Looks nothing like a zebra, from the front.
pub fn okapi(p: &mut Sketch) {
    const COAT: Color = hex(0x7c3830);
    const SNOW: Color = hex(0xfff2e8);
    const ASH: Color = hex(0xe0ccc4);
    shadow(p, (12.0, -92.0), 80.0);
    let far = mix(COAT, HOOF, 0.6);
    leg(p, (-2.0, -20.0), (4.0, -90.0), 17.0, far);
    leg(p, (56.0, -20.0), (52.0, -90.0), 17.0, far);
    p.taper(&[(90.0, 6.0), (97.0, -12.0), (94.0, -34.0)], 5.4, 6.0, HOOF);
    p.block(
        &[
            (-46.0, 54.0),
            (-18.0, 50.0),
            (4.0, 24.0),
            (46.0, 20.0),
            (82.0, 12.0),
            (94.0, -14.0),
            (78.0, -36.0),
            (10.0, -36.0),
            (-24.0, -30.0),
            (-42.0, 4.0),
        ],
        COAT,
    );
    // White on the ankles, and rings and stripes up to the tail.
    p.block(
        &[
            (-32.0, -10.0),
            (-6.0, -8.0),
            (-12.0, -48.0),
            (-10.0, -90.0),
            (-26.0, -90.0),
            (-28.0, -48.0),
        ],
        COAT,
    );
    p.block(
        &[
            (52.0, 4.0),
            (90.0, 6.0),
            (94.0, -18.0),
            (80.0, -48.0),
            (84.0, -90.0),
            (68.0, -90.0),
            (64.0, -48.0),
        ],
        COAT,
    );
    for (left, right, y) in [
        (-31.0, -8.0, -28.0),
        (-30.0, -10.0, -38.0),
        (-29.0, -11.0, -48.0),
        (60.0, 93.0, -20.0),
        (57.0, 92.0, -9.0),
        (64.0, 88.0, -31.0),
        (66.0, 83.0, -42.0),
        (56.0, 90.0, 1.0),
    ] {
        p.chip(
            &[
                (left, y),
                (right, y + 3.0),
                (right, y - 3.0),
                (left + 1.0, y - 4.0),
            ],
            SNOW,
        );
    }
    for x in [-18.0, 76.0] {
        p.chip(
            &[
                (x - 8.0, -58.0),
                (x + 7.0, -58.0),
                (x + 8.0, -84.0),
                (x - 8.0, -84.0),
            ],
            SNOW,
        );
        p.chip(
            &[
                (x - 8.0, -83.0),
                (x + 8.0, -83.0),
                (x + 10.0, -93.0),
                (x - 10.0, -93.0),
            ],
            HOOF,
        );
    }
    p.within((-36.0, 40.0), 0.05, 1.05, |p| {
        p.both(|p| p.taper(&[(9.0, 34.0), (12.0, 48.0)], 8.0, 6.0, HOOF));
        let it = Grazer {
            fur: COAT,
            pale: ASH,
            ear: ((54.0, 44.0), 14.0),
            face: &[
                (0.0, 40.0),
                (18.0, 37.0),
                (26.0, 18.0),
                (20.0, -6.0),
                (14.0, -26.0),
                (13.0, -40.0),
                (0.0, -46.0),
            ],
            nose: 13.0,
        };
        long_face(p, &it, |p| {
            p.both(|p| {
                p.patch(
                    &[
                        (24.0, 20.0),
                        (12.0, 6.0),
                        (6.0, -20.0),
                        (13.0, -30.0),
                        (19.0, -8.0),
                    ],
                    ASH,
                );
                p.eye((18.0, 13.0), 8.0, 8.0, bead(COAT).droop(0.2).frown(-0.14));
            });
        });
        // It can wash behind its ears with this, and does.
        p.taper(
            &[(4.0, -42.0), (24.0, -46.0), (38.0, -30.0), (36.0, -10.0)],
            8.0,
            5.0,
            hex(0x6878b8),
        );
    });
}

/// Domes on top, ears of a sensible size. The cousin's are showing off.
pub fn asian_elephant(p: &mut Sketch) {
    const HIDE: Color = hex(0x94909c);
    const FOLD: Color = hex(0x685c78);
    const PINK: Color = hex(0xc49ca4);
    const IVORY: Color = hex(0xfff2d0);
    p.block(
        &whole(&[(0.0, 0.0), (48.0, -8.0), (74.0, -50.0), (78.0, -112.0)]),
        mix(HIDE, FOLD, 0.35),
    );
    p.both(|p| {
        // Small, square, and folded over at the top.
        p.block(
            &[
                (30.0, 46.0),
                (54.0, 54.0),
                (74.0, 42.0),
                (76.0, 12.0),
                (62.0, -26.0),
                (46.0, -18.0),
                (34.0, 6.0),
            ],
            HIDE,
        );
        p.block(
            &[
                (32.0, 47.0),
                (54.0, 55.0),
                (76.0, 43.0),
                (72.0, 34.0),
                (54.0, 42.0),
                (36.0, 36.0),
            ],
            mix(HIDE, FOLD, 0.3),
        );
        for (x, y, r) in [
            (66.0, 6.0, 4.4),
            (58.0, -14.0, 5.0),
            (68.0, 20.0, 3.6),
            (52.0, -2.0, 3.4),
        ] {
            p.fleck((x, y), r, r, PINK);
        }
    });
    p.coat(
        &whole(&[
            (0.0, 74.0),
            (10.0, 86.0),
            (28.0, 86.0),
            (41.0, 66.0),
            (42.0, 36.0),
            (35.0, 4.0),
            (26.0, -20.0),
            (0.0, -26.0),
        ]),
        HIDE,
    );
    p.both(|p| {
        p.line(&[(4.0, 74.0), (3.0, 58.0)], 3.0, FOLD);
        if !p.is_small() {
            p.tufts(
                (18.0, 84.0),
                (8.0, 2.0),
                (11.0, 12.0),
                3,
                (0.9, 2.2),
                0.6,
                FOLD,
            );
        }
        p.line(&[(15.0, 44.0), (25.0, 47.0), (34.0, 41.0)], 2.2, FOLD);
        p.eye(
            (25.0, 30.0),
            8.4,
            8.2,
            iris(hex(0xb06c2c), HIDE).droop(0.3).frown(-0.2),
        );
        p.taper(
            &[(19.0, -8.0), (26.0, -34.0), (38.0, -56.0), (40.0, -72.0)],
            11.0,
            3.0,
            IVORY,
        );
        p.ball((18.0, -6.0), 10.0, 9.0, HIDE);
    });
    // Reaching up for something, with the one finger at the end.
    p.tube(
        &[
            (0.0, 34.0),
            (0.0, -10.0),
            (-2.0, -52.0),
            (-22.0, -82.0),
            (-56.0, -80.0),
            (-76.0, -50.0),
            (-78.0, -14.0),
        ],
        34.0,
        14.0,
        HIDE,
    );
    let freckles: &[(f32, f32, f32)] = &[
        (-4.0, 24.0, 4.0),
        (6.0, 12.0, 5.0),
        (-6.0, 4.0, 4.4),
        (4.0, -8.0, 4.0),
        (-5.0, -20.0, 4.6),
        (7.0, 34.0, 3.6),
    ];
    for &(x, y, r) in freckles.iter().skip(if p.is_small() { 4 } else { 0 }) {
        p.fleck((x, y), r, r * 0.8, PINK);
    }
    for (a, b, c) in [
        ((-14.0, -32.0), (-2.0, -36.0), (13.0, -31.0)),
        ((-15.0, -48.0), (-3.0, -50.0), (11.0, -44.0)),
        ((-24.0, -66.0), (-12.0, -62.0), (-2.0, -72.0)),
        ((-38.0, -72.0), (-36.0, -84.0), (-38.0, -92.0)),
        ((-64.0, -58.0), (-72.0, -66.0), (-76.0, -74.0)),
    ] {
        p.line(&[a, b, c], 2.0, FOLD);
    }
    p.coat(
        &[
            (-86.0, -16.0),
            (-88.0, 0.0),
            (-80.0, 10.0),
            (-75.0, -2.0),
            (-68.0, -4.0),
            (-70.0, -18.0),
        ],
        HIDE,
    );
    p.dot((-77.0, -9.0), 3.4, 2.6, DARK);
    p.line(
        &[(-80.0, 0.0), (-64.0, 26.0), (-66.0, 46.0)],
        3.0,
        hex(0x5c8c3c),
    );
    for leaf in [
        [(-66.0, 42.0), (-84.0, 54.0), (-94.0, 72.0), (-72.0, 66.0)],
        [(-66.0, 42.0), (-60.0, 60.0), (-44.0, 76.0), (-50.0, 54.0)],
        [(-68.0, 28.0), (-84.0, 28.0), (-98.0, 40.0), (-78.0, 42.0)],
    ] {
        p.block(&leaf, hex(0x4cb050));
    }
}
