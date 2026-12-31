//! Slugs, squid, worms and others with nothing hard to hold them up. The octopus, the snail
//! and the jellyfish are with the other small animals.

use macroquad::prelude::Color;

use super::fish::bubbles;
use super::kit::{CREAM, DARK, P, Pupil, Sketch, bead, iris, whole};
use super::{AMETHYST, EMERALD, INDIGO, PLUM, Picture, SAPPHIRE, TEAL};
use crate::shared::ink::{fade, hex, mix};

pub const PICTURES: &[Picture] = &[
    ("leopard slug", leopard_slug, AMETHYST),
    ("European squid", european_squid, SAPPHIRE),
    ("giant squid", giant_squid, INDIGO),
    ("common cuttlefish", cuttlefish, PLUM),
    ("chambered nautilus", nautilus, SAPPHIRE),
    ("common earthworm", earthworm, TEAL),
    ("common starfish", starfish, INDIGO),
    ("beadlet anemone", anemone, EMERALD),
];

/// A snail that has never owned a house, and is happier for it.
pub fn leopard_slug(p: &mut Sketch) {
    const BODY: Color = hex(0xb8a494);
    const SPOT: Color = hex(0x382c3c);
    const FOOT: Color = hex(0xe4d4bc);
    p.coat(
        &[
            (-110.0, -62.0),
            (-40.0, -70.0),
            (40.0, -62.0),
            (110.0, -70.0),
            (110.0, -110.0),
            (-110.0, -110.0),
        ],
        hex(0x3c7c50),
    );
    p.patch(
        &[(60.0, -62.0), (104.0, -64.0), (104.0, -76.0), (40.0, -76.0)],
        hex(0x9cd4d8),
    );
    p.coat(
        &[
            (-74.0, -62.0),
            (-30.0, -58.0),
            (40.0, -60.0),
            (98.0, -70.0),
            (40.0, -78.0),
            (-60.0, -78.0),
        ],
        FOOT,
    );
    p.coat(
        &[
            (-78.0, 18.0),
            (-60.0, 26.0),
            (-36.0, 18.0),
            (-10.0, 22.0),
            (28.0, 12.0),
            (66.0, -16.0),
            (100.0, -68.0),
            (40.0, -68.0),
            (-40.0, -68.0),
            (-72.0, -64.0),
            (-80.0, -40.0),
            (-88.0, -10.0),
        ],
        BODY,
    );
    // Spots in front, and stripes behind.
    for (line, wide) in [
        ([(14.0, 6.0), (46.0, -14.0), (82.0, -52.0)], 5.0),
        ([(18.0, -10.0), (46.0, -28.0), (80.0, -58.0)], 5.0),
        ([(12.0, -27.0), (40.0, -42.0), (72.0, -62.0)], 5.0),
        ([(-10.0, -44.0), (20.0, -52.0), (48.0, -60.0)], 4.6),
    ] {
        p.taper(&line, wide, 2.4, SPOT);
    }
    // A cloak over its shoulders, like a thumb print.
    p.patch(
        &[
            (-52.0, 14.0),
            (-34.0, 22.0),
            (-8.0, 24.0),
            (12.0, 16.0),
            (14.0, -8.0),
            (-4.0, -24.0),
            (-34.0, -24.0),
            (-52.0, -8.0),
        ],
        mix(BODY, FOOT, 0.55),
    );
    for (x, y, r) in [
        (-36.0, 14.0, 5.4),
        (-20.0, 18.0, 5.0),
        (-4.0, 15.0, 5.4),
        (-42.0, 0.0, 4.6),
        (-26.0, 2.0, 6.0),
        (-9.0, 0.0, 5.0),
        (5.0, 1.0, 4.6),
        (-31.0, -13.0, 5.0),
        (-13.0, -14.0, 5.0),
        (-62.0, -4.0, 4.6),
        (-66.0, -20.0, 5.0),
        (-52.0, -30.0, 5.0),
        (-34.0, -38.0, 5.0),
        (-64.0, -42.0, 4.6),
        (-46.0, -52.0, 4.6),
    ] {
        p.dot((x, y), r * 1.1, r * 0.8, SPOT);
    }
    p.dot((3.0, -12.0), 4.6, 5.0, mix(SPOT, BODY, 0.2));
    p.tube(
        &[(-60.0, 18.0), (-54.0, 42.0), (-44.0, 62.0)],
        11.0,
        7.0,
        BODY,
    );
    p.tube(
        &[(-76.0, 14.0), (-82.0, 40.0), (-80.0, 62.0)],
        11.0,
        7.0,
        BODY,
    );
    p.tube(&[(-84.0, -10.0), (-97.0, -18.0)], 7.0, 6.0, BODY);
    p.eye(
        (-42.0, 70.0),
        12.6,
        13.0,
        iris(hex(0x9c6438), BODY).droop(0.3).frown(-0.2),
    );
    p.eye(
        (-80.0, 72.0),
        12.6,
        13.0,
        iris(hex(0x9c6438), BODY).droop(0.24).frown(0.2),
    );
    p.line(&[(-84.0, -24.0), (-75.0, -30.0), (-64.0, -26.0)], 2.8, SPOT);
}

/// Goes backwards everywhere, and has never hit anything yet.
pub fn european_squid(p: &mut Sketch) {
    const SKIN: Color = hex(0xf4c4c8);
    const FRECKLE: Color = hex(0xb84c6c);
    const PALE: Color = hex(0xfff0ec);
    p.within((10.0, 10.0), 0.72, 0.94, |p| {
        // Two long arms for catching with, and eight short ones for holding.
        for y in [-7.0, 7.0] {
            p.taper(
                &[(-34.0, y * 0.4), (-72.0, y * 1.4), (-104.0, y * 3.4)],
                5.8,
                4.4,
                SKIN,
            );
            p.limb((-100.0, y * 3.1), (-116.0, y * 4.4), 4.0, 6.0, PALE);
        }
        for (k, y) in [-17.0, 17.0, -12.0, 12.0, -7.0, 7.0, -2.5, 2.5]
            .into_iter()
            .enumerate()
        {
            let far = 74.0 + 5.0 * (k / 2) as f32;
            p.taper(
                &[(-34.0, y * 0.8), (-56.0, y * 1.5), (-far, y * 1.2)],
                9.0,
                2.4,
                if k % 4 < 2 {
                    mix(SKIN, FRECKLE, 0.35)
                } else {
                    SKIN
                },
            );
        }
        // Fins that make a diamond, two thirds as long as itself.
        for side in [-1.0, 1.0] {
            p.coat(
                &[
                    (20.0, 14.0 * side),
                    (44.0, 40.0 * side),
                    (58.0, 38.0 * side),
                    (84.0, 14.0 * side),
                    (98.0, 0.0),
                    (60.0, 0.0),
                ],
                mix(SKIN, FRECKLE, 0.18),
            );
        }
        p.coat(
            &[
                (-16.0, 20.0),
                (10.0, 21.0),
                (50.0, 15.0),
                (84.0, 6.0),
                (100.0, 0.0),
                (84.0, -6.0),
                (50.0, -15.0),
                (10.0, -21.0),
                (-16.0, -20.0),
                (-20.0, 0.0),
            ],
            SKIN,
        );
        for (x, y) in [
            (0.0, 10.0),
            (12.0, -4.0),
            (24.0, 9.0),
            (36.0, -7.0),
            (48.0, 5.0),
            (62.0, -3.0),
            (74.0, 3.0),
            (0.0, -11.0),
            (24.0, -14.0),
            (46.0, 25.0),
            (54.0, -24.0),
        ] {
            p.dot((x, y), 2.8, 2.6, FRECKLE);
        }
        p.coat(
            &[
                (-42.0, 13.0),
                (-26.0, 21.0),
                (-12.0, 14.0),
                (-10.0, 0.0),
                (-12.0, -14.0),
                (-26.0, -21.0),
                (-42.0, -13.0),
            ],
            SKIN,
        );
        p.taper(
            &[(-14.0, 18.0), (-19.0, 0.0), (-14.0, -18.0)],
            3.0,
            3.0,
            FRECKLE,
        );
    });
    p.eye(
        (1.0, -18.0),
        11.0,
        11.6,
        iris(hex(0x3cb0b8), SKIN).droop(0.14).frown(-0.2),
    );
    p.eye(
        (-23.0, 5.0),
        11.0,
        11.6,
        iris(hex(0x3cb0b8), SKIN).droop(0.14).frown(-0.2),
    );
    bubbles(
        p,
        &[(-76.0, 40.0, 6.0), (-62.0, 58.0, 4.0), (60.0, -60.0, 5.0)],
    );
}

/// The size of a bus. Has eyes like dinner plates, and has seen you.
pub fn giant_squid(p: &mut Sketch) {
    const SKIN: Color = hex(0xb86850);
    const DEEP: Color = hex(0x743c50);
    const CUP: Color = hex(0xf4d0b8);
    // Visitors, with their headlamp on.
    p.patch(
        &[(-60.0, 70.0), (-14.0, 88.0), (-14.0, 34.0)],
        fade(hex(0xfff0a0), 0.3),
    );
    p.coat(
        &[
            (-92.0, 70.0),
            (-84.0, 80.0),
            (-68.0, 80.0),
            (-59.0, 70.0),
            (-67.0, 60.0),
            (-84.0, 60.0),
        ],
        hex(0xffc83c),
    );
    p.dot((-68.0, 71.0), 5.6, 5.6, hex(0x9ce8f8));
    p.chip(
        &[(-80.0, 88.0), (-72.0, 88.0), (-72.0, 78.0), (-80.0, 78.0)],
        hex(0xffc83c),
    );
    // Two arms far longer than the rest, with hands on the ends.
    p.tube(
        &[
            (-14.0, -14.0),
            (-52.0, -10.0),
            (-86.0, -34.0),
            (-90.0, -4.0),
            (-76.0, 22.0),
        ],
        11.0,
        7.0,
        DEEP,
    );
    p.coat(
        &[
            (-82.0, 14.0),
            (-68.0, 16.0),
            (-56.0, 40.0),
            (-66.0, 48.0),
            (-80.0, 34.0),
        ],
        SKIN,
    );
    p.tube(
        &[
            (14.0, -14.0),
            (58.0, -6.0),
            (92.0, -34.0),
            (90.0, 22.0),
            (72.0, 48.0),
        ],
        11.0,
        7.0,
        DEEP,
    );
    p.coat(
        &[
            (80.0, 40.0),
            (68.0, 38.0),
            (48.0, 62.0),
            (54.0, 76.0),
            (70.0, 66.0),
        ],
        SKIN,
    );
    for (x, y) in [(-73.0, 25.0), (-66.0, 37.0), (67.0, 50.0), (58.0, 63.0)] {
        p.dot((x, y), 3.6, 3.6, CUP);
    }
    p.both(|p| {
        for (arm, colour) in [
            (
                [(16.0, -24.0), (50.0, -34.0), (74.0, -66.0), (98.0, -62.0)],
                DEEP,
            ),
            (
                [(14.0, -26.0), (40.0, -50.0), (52.0, -88.0), (78.0, -94.0)],
                SKIN,
            ),
            (
                [(10.0, -28.0), (24.0, -58.0), (28.0, -90.0), (46.0, -106.0)],
                DEEP,
            ),
            (
                [(5.0, -28.0), (8.0, -62.0), (8.0, -88.0), (18.0, -108.0)],
                SKIN,
            ),
        ] {
            p.tube(&arm, 17.0, 4.0, colour);
        }
        if !p.is_small() {
            for (x, y) in [(36.0, -48.0), (46.0, -66.0), (8.0, -56.0), (8.0, -72.0)] {
                p.dot((x, y), 3.0, 3.0, CUP);
            }
        }
        // Small fins, for something of its size.
        p.coat(
            &[(8.0, 98.0), (28.0, 88.0), (34.0, 72.0), (16.0, 58.0)],
            DEEP,
        );
    });
    p.coat(
        &whole(&[
            (0.0, 104.0),
            (12.0, 88.0),
            (24.0, 54.0),
            (28.0, 22.0),
            (22.0, 8.0),
            (0.0, 4.0),
        ]),
        SKIN,
    );
    for (x, y, r) in [
        (-8.0, 66.0, 4.0),
        (8.0, 54.0, 5.0),
        (-10.0, 38.0, 5.0),
        (10.0, 76.0, 3.6),
        (12.0, 32.0, 4.0),
    ] {
        p.dot((x, y), r, r, DEEP);
    }
    p.coat(
        &whole(&[
            (0.0, 14.0),
            (24.0, 10.0),
            (31.0, -10.0),
            (20.0, -32.0),
            (0.0, -36.0),
        ]),
        SKIN,
    );
    p.both(|p| {
        p.eye(
            (20.0, -7.0),
            16.4,
            17.0,
            iris(hex(0xffc44c), SKIN).droop(0.12).frown(0.2),
        )
    });
}

/// Is a rock. Is seaweed. Is a zebra. Is only joking.
pub fn cuttlefish(p: &mut Sketch) {
    const SKIN: Color = hex(0xd8a474);
    const STRIPE: Color = hex(0x6c3c44);
    const FRILL: Color = hex(0xf4dcc4);
    // A frill the whole way round, which never stops rippling.
    p.coat(
        &[
            (-22.0, 42.0),
            (0.0, 58.0),
            (18.0, 53.0),
            (38.0, 58.0),
            (56.0, 46.0),
            (76.0, 42.0),
            (86.0, 24.0),
            (100.0, 8.0),
            (94.0, -10.0),
            (92.0, -28.0),
            (74.0, -36.0),
            (56.0, -48.0),
            (36.0, -44.0),
            (14.0, -48.0),
            (-10.0, -36.0),
        ],
        FRILL,
    );
    p.coat(
        &[
            (-24.0, 34.0),
            (4.0, 44.0),
            (40.0, 42.0),
            (70.0, 28.0),
            (86.0, 4.0),
            (76.0, -20.0),
            (46.0, -34.0),
            (10.0, -36.0),
            (-20.0, -26.0),
        ],
        SKIN,
    );
    for (a, b, c) in [
        ((-10.0, 38.0), (4.0, 22.0), (-6.0, 6.0)),
        ((10.0, 42.0), (22.0, 14.0), (8.0, -12.0)),
        ((30.0, 41.0), (40.0, 10.0), (26.0, -24.0)),
        ((50.0, 36.0), (56.0, 8.0), (46.0, -22.0)),
        ((68.0, 27.0), (70.0, 4.0), (62.0, -16.0)),
    ] {
        p.taper(&[a, b, c], 8.0, 4.0, STRIPE);
    }
    // Eight arms, held like a bunch of bananas. Two are up, to look like weed.
    p.tube(
        &[(-56.0, 18.0), (-82.0, 40.0), (-78.0, 74.0)],
        13.0,
        4.0,
        SKIN,
    );
    p.tube(
        &[(-50.0, 24.0), (-62.0, 52.0), (-48.0, 82.0)],
        13.0,
        4.0,
        mix(SKIN, STRIPE, 0.3),
    );
    for (k, (x, y)) in [
        (-60.0, -84.0),
        (-94.0, -66.0),
        (-70.0, -88.0),
        (-98.0, -52.0),
        (-80.0, -84.0),
        (-90.0, -76.0),
    ]
    .into_iter()
    .enumerate()
    {
        let back = if k < 2 { 0.45 } else { 0.12 * (k % 2) as f32 };
        p.tube(
            &[
                (-54.0, 2.0),
                ((x - 74.0) / 2.0, (y - 20.0) / 2.0 + 6.0),
                (x, y),
            ],
            16.0,
            4.0,
            mix(SKIN, STRIPE, back),
        );
    }
    p.coat(
        &[
            (-68.0, 14.0),
            (-54.0, 32.0),
            (-32.0, 38.0),
            (-12.0, 28.0),
            (-10.0, -10.0),
            (-28.0, -26.0),
            (-54.0, -22.0),
            (-68.0, -6.0),
        ],
        SKIN,
    );
    p.taper(
        &[(-14.0, 34.0), (-6.0, 6.0), (-16.0, -24.0)],
        4.0,
        4.0,
        STRIPE,
    );
    // Its pupil is a W. Nobody knows what it stands for.
    p.eye(
        (-38.0, 10.0),
        14.0,
        13.6,
        iris(hex(0xf0c850), SKIN)
            .pupil(Pupil::Bar)
            .droop(0.32)
            .frown(-0.1),
    );
    p.line(&[(-52.0, 27.0), (-38.0, 31.0), (-24.0, 25.0)], 3.0, STRIPE);
    bubbles(
        p,
        &[(-90.0, 84.0, 4.0), (72.0, 70.0, 6.0), (86.0, 84.0, 4.0)],
    );
}

/// Moves house every month, by adding a room.
pub fn nautilus(p: &mut Sketch) {
    const SHELL: Color = hex(0xfcf0e0);
    const FLAME: Color = hex(0xc85c30);
    const FLESH: Color = hex(0xf0b890);
    // Ninety arms, more or less, and not a sucker among them.
    for (k, (x, y)) in [
        (-96.0, 2.0),
        (-88.0, -72.0),
        (-99.0, -14.0),
        (-74.0, -84.0),
        (-101.0, -32.0),
        (-58.0, -90.0),
        (-98.0, -50.0),
        (-42.0, -86.0),
        (-92.0, -62.0),
    ]
    .into_iter()
    .enumerate()
    {
        let colour = if k % 2 == 0 {
            FLESH
        } else {
            mix(FLESH, FLAME, 0.4)
        };
        p.taper(
            &[
                (-34.0, -30.0),
                ((x - 50.0) / 2.0 - 4.0, (y - 40.0) / 2.0),
                (x, y),
            ],
            9.0,
            3.4,
            colour,
        );
    }
    p.coat(
        &[
            (-66.0, -14.0),
            (-36.0, 2.0),
            (-8.0, -10.0),
            (-8.0, -50.0),
            (-34.0, -66.0),
            (-60.0, -48.0),
        ],
        FLESH,
    );
    // A shell full of empty rooms, which is how it floats.
    p.coat(
        &[
            (-54.0, 6.0),
            (-52.0, 42.0),
            (-30.0, 72.0),
            (4.0, 86.0),
            (42.0, 80.0),
            (74.0, 54.0),
            (88.0, 16.0),
            (80.0, -26.0),
            (54.0, -56.0),
            (20.0, -68.0),
            (-6.0, -60.0),
            (-10.0, -36.0),
            (-26.0, -8.0),
        ],
        SHELL,
    );
    // Tiger stripes over the back only.
    for stripe in [
        [
            (-44.0, 53.0),
            (-30.0, 71.0),
            (-14.0, 50.0),
            (-10.0, 26.0),
            (-26.0, 40.0),
        ],
        [
            (-14.0, 80.0),
            (6.0, 85.0),
            (12.0, 58.0),
            (8.0, 34.0),
            (-2.0, 54.0),
        ],
        [
            (22.0, 85.0),
            (42.0, 79.0),
            (38.0, 54.0),
            (24.0, 36.0),
            (26.0, 60.0),
        ],
        [
            (56.0, 71.0),
            (72.0, 55.0),
            (58.0, 38.0),
            (38.0, 28.0),
            (52.0, 50.0),
        ],
        [
            (81.0, 38.0),
            (87.0, 17.0),
            (66.0, 12.0),
            (44.0, 14.0),
            (64.0, 26.0),
        ],
        [
            (87.0, 0.0),
            (82.0, -22.0),
            (64.0, -14.0),
            (46.0, 0.0),
            (66.0, -2.0),
        ],
    ] {
        p.patch(&stripe, FLAME);
    }
    p.taper(
        &[
            (-6.0, -58.0),
            (30.0, -46.0),
            (50.0, -16.0),
            (42.0, 12.0),
            (18.0, 20.0),
            (4.0, 6.0),
            (12.0, -8.0),
            (24.0, -4.0),
        ],
        3.6,
        5.0,
        hex(0xa87c78),
    );
    p.ball((19.0, 1.0), 8.0, 8.0, hex(0x5c3444));
    p.line(
        &[(-53.0, 8.0), (-28.0, -6.0), (-12.0, -34.0), (-8.0, -58.0)],
        4.0,
        hex(0x5c3444),
    );
    // A leather hood, for shutting the door with.
    p.coat(
        &[
            (-76.0, -8.0),
            (-66.0, 10.0),
            (-44.0, 14.0),
            (-22.0, 0.0),
            (-14.0, -20.0),
            (-34.0, -14.0),
            (-58.0, -14.0),
        ],
        FLAME,
    );
    for (x, y) in [(-56.0, 2.0), (-42.0, 4.0), (-30.0, -4.0)] {
        p.dot((x, y), 3.0, 2.4, SHELL);
    }
    p.eye(
        (-36.0, -30.0),
        13.0,
        13.0,
        iris(hex(0xf8dca8), FLESH).droop(0.24).frown(-0.2),
    );
    p.line(&[(-54.0, -50.0), (-44.0, -55.0), (-32.0, -52.0)], 2.6, DARK);
    bubbles(
        p,
        &[(-76.0, 62.0, 6.0), (-88.0, 80.0, 4.0), (76.0, -76.0, 5.0)],
    );
}

/// Has five hearts, and has put every one of them into your garden.
pub fn earthworm(p: &mut Sketch) {
    const PINK: Color = hex(0xd08478);
    const RING: Color = hex(0x94505c);
    const SADDLE: Color = hex(0xf0a868);
    const SOIL: Color = hex(0x6c4438);
    p.coat(
        &[
            (-110.0, -40.0),
            (-60.0, -32.0),
            (0.0, -42.0),
            (60.0, -34.0),
            (110.0, -44.0),
            (110.0, -112.0),
            (-110.0, -112.0),
        ],
        SOIL,
    );
    for (x, y, r) in [
        (-84.0, -62.0, 6.0),
        (-24.0, -92.0, 7.0),
        (88.0, -66.0, 6.0),
        (26.0, -84.0, 5.0),
        (-62.0, -92.0, 5.0),
    ] {
        p.dot((x, y), r * 1.3, r, mix(SOIL, CREAM, 0.3));
    }
    for (x, lean) in [
        (-96.0, -4.0),
        (-86.0, 6.0),
        (92.0, 6.0),
        (82.0, -5.0),
        (-14.0, 4.0),
    ] {
        p.taper(&[(x, -46.0), (x + lean, -12.0)], 7.0, 1.0, hex(0x4cb84c));
    }
    // Only half of it is out. The rest is thinking about it.
    p.dot((60.0, -44.0), 24.0, 8.0, DARK);
    let body: [P; 9] = [
        (60.0, -46.0),
        (66.0, 0.0),
        (44.0, 32.0),
        (10.0, 26.0),
        (-8.0, -4.0),
        (-30.0, -20.0),
        (-48.0, 6.0),
        (-46.0, 40.0),
        (-28.0, 66.0),
    ];
    p.tube(&body, 21.0, 25.0, PINK);
    // The saddle, by which you know that it is grown up.
    p.tube(&body[4..7], 28.0, 28.0, SADDLE);
    for (a, b) in [
        ((50.0, -22.0), (73.0, -26.0)),
        ((54.0, -6.0), (76.0, -5.0)),
        ((52.0, 8.0), (71.0, 19.0)),
        ((41.0, 18.0), (51.0, 38.0)),
        ((27.0, 21.0), (25.0, 42.0)),
        ((12.0, 14.0), (-1.0, 32.0)),
        ((4.0, 2.0), (-12.0, 14.0)),
        ((-60.0, 14.0), (-37.0, 13.0)),
        ((-60.0, 28.0), (-37.0, 25.0)),
        ((-57.0, 42.0), (-35.0, 34.0)),
    ] {
        p.line(&[a, b], 2.6, RING);
    }
    p.dot((60.0, -52.0), 24.0, 7.0, SOIL);
    p.coat(
        &[
            (-48.0, 52.0),
            (-44.0, 76.0),
            (-26.0, 92.0),
            (-4.0, 88.0),
            (6.0, 72.0),
            (-2.0, 54.0),
            (-20.0, 46.0),
            (-34.0, 40.0),
        ],
        PINK,
    );
    p.eye((-28.0, 72.0), 8.4, 9.0, bead(PINK).droop(0.1).frown(-0.2));
    p.eye((-8.0, 74.0), 8.4, 9.0, bead(PINK).droop(0.1).frown(-0.2));
    p.line(&[(-26.0, 57.0), (-17.0, 53.0), (-7.0, 58.0)], 2.6, DARK);
}

/// Has lost an arm before now. It is growing another.
pub fn starfish(p: &mut Sketch) {
    const RED: Color = hex(0xf4582c);
    const PALE: Color = hex(0xffdcb8);
    p.coat(
        &[
            (-110.0, -56.0),
            (-50.0, -44.0),
            (10.0, -52.0),
            (70.0, -42.0),
            (110.0, -54.0),
            (110.0, -112.0),
            (-110.0, -112.0),
        ],
        hex(0x5c5c80),
    );
    let arms: [[P; 3]; 5] = [
        [(0.0, 20.0), (4.0, 54.0), (-8.0, 90.0)],
        [(20.0, 6.0), (56.0, 18.0), (92.0, 40.0)],
        [(14.0, -14.0), (40.0, -44.0), (62.0, -84.0)],
        [(-14.0, -14.0), (-36.0, -46.0), (-64.0, -80.0)],
        [(-20.0, 6.0), (-58.0, 14.0), (-94.0, 14.0)],
    ];
    // Five arms, each with a row of short white spines.
    let round: [P; 10] = std::array::from_fn(|k| {
        let turn = std::f32::consts::PI * (0.3 - 0.2 * k as f32) + std::f32::consts::PI * 0.2;
        let far = if k % 2 == 0 { 40.0 } else { 31.0 };
        (turn.cos() * far, turn.sin() * far)
    });
    for arm in &arms {
        p.tube(arm, 44.0, 13.0, RED);
    }
    p.coat(&round, RED);
    for arm in &arms {
        for t in [0.16_f32, 0.42, 0.66, 0.88] {
            let (u, v) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t));
            // The bend is drawn through its middle, not towards it.
            let mid = |a: f32, b: f32, c: f32| u * a + v * (2.0 * b - (a + c) / 2.0) + t * t * c;
            let at = (
                mid(arm[0].0 * 1.7, arm[1].0, arm[2].0),
                mid(arm[0].1 * 1.7, arm[1].1, arm[2].1),
            );
            let r = 5.2 - 2.4 * t;
            p.dot(at, r, r, PALE);
        }
    }
    if !p.is_small() {
        for (x, y) in [
            (14.0, 44.0),
            (-9.0, 50.0),
            (42.0, 4.0),
            (40.0, 26.0),
            (-42.0, 22.0),
            (-40.0, 1.0),
            (38.0, -26.0),
            (18.0, -38.0),
            (-36.0, -26.0),
            (-17.0, -38.0),
        ] {
            p.dot((x, y), 2.4, 2.4, PALE);
        }
    }
    p.both(|p| p.eye((12.0, 6.0), 9.6, 10.4, bead(RED).droop(0.1).frown(-0.2)));
    p.line(&[(-9.0, -13.0), (0.0, -18.0), (9.0, -13.0)], 3.0, DARK);
    bubbles(
        p,
        &[(-78.0, 72.0, 5.0), (-66.0, 86.0, 3.6), (76.0, 80.0, 6.0)],
    );
}

/// Has been on this rock for forty years, and likes the view.
pub fn anemone(p: &mut Sketch) {
    const FLESH: Color = hex(0x9c4448);
    const TIP: Color = hex(0xc87870);
    const BEAD: Color = hex(0x3ca0ff);
    p.coat(
        &[
            (-110.0, -52.0),
            (-70.0, -44.0),
            (0.0, -56.0),
            (70.0, -46.0),
            (110.0, -58.0),
            (110.0, -112.0),
            (-110.0, -112.0),
        ],
        hex(0x646484),
    );
    // Rows of arms, the far ones first.
    for (count, wide, high, root, colour) in [
        (9, 88.0, 90.0, 24.0, mix(FLESH, DARK, 0.2)),
        (8, 74.0, 66.0, 22.0, FLESH),
        (7, 88.0, 40.0, 20.0, TIP),
    ] {
        let count = if p.is_small() { count - 3 } else { count };
        for k in 0..count {
            let t = k as f32 / (count - 1) as f32 * 2.0 - 1.0;
            let lift = high * (1.0 - 0.62 * t * t);
            let bend = if k % 2 == 0 { 8.0 } else { -7.0 };
            p.taper(
                &[
                    (t * 42.0, root),
                    (t * 0.72 * wide, root + (lift - root) * 0.62 + 4.0),
                    (t * wide + bend, lift),
                ],
                13.0,
                5.0,
                colour,
            );
        }
    }
    p.coat(
        &whole(&[
            (0.0, 26.0),
            (36.0, 24.0),
            (52.0, 12.0),
            (48.0, -14.0),
            (52.0, -44.0),
            (68.0, -62.0),
            (40.0, -72.0),
            (0.0, -74.0),
        ]),
        FLESH,
    );
    p.line(&[(-66.0, -62.0), (0.0, -71.0), (66.0, -62.0)], 3.6, BEAD);
    // The bright blue beads that it is named after. They sting.
    for k in 0..9 {
        let t = k as f32 / 4.0 - 1.0;
        let at = (t * 49.0, 9.0 + 5.0 * t * t);
        if p.is_small() {
            p.dot(at, 5.4, 5.4, BEAD);
        } else {
            p.ball(at, 6.4, 6.4, BEAD);
        }
    }
    p.both(|p| {
        p.eye(
            (17.0, -18.0),
            10.0,
            10.6,
            bead(FLESH).droop(0.3).frown(-0.2),
        )
    });
    p.line(&[(-9.0, -38.0), (0.0, -42.0), (9.0, -38.0)], 3.0, DARK);
    if !p.is_small() {
        bubbles(
            p,
            &[(-84.0, 66.0, 5.0), (-90.0, 82.0, 3.6), (86.0, 78.0, 6.0)],
        );
    }
}
