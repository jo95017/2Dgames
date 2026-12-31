//! Sharks and rays. The great white is with the other fish.

use macroquad::prelude::Color;

use super::fish::bubbles;
use super::kit::{CREAM, DARK, Sketch, bead, iris, whole};
use super::{EMERALD, Picture, SAPPHIRE, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("giant oceanic manta ray", manta, SAPPHIRE),
    ("whale shark", whale_shark, TEAL),
    ("great hammerhead", hammerhead, EMERALD),
];

/// Flies. Will not be told that it is swimming.
pub fn manta(p: &mut Sketch) {
    const BACK: Color = hex(0x34406c);
    const WHITE: Color = hex(0xf0f0f8);
    p.taper(&[(0.0, 20.0), (8.0, 60.0), (26.0, 98.0)], 8.0, 1.6, BACK);
    p.both(|p| {
        p.coat(
            &[
                (0.0, 36.0),
                (22.0, 36.0),
                (52.0, 46.0),
                (78.0, 66.0),
                (100.0, 74.0),
                (97.0, 44.0),
                (78.0, 10.0),
                (50.0, -14.0),
                (26.0, -24.0),
                (0.0, -24.0),
            ],
            BACK,
        );
        // Pale shoulders, that meet in a T.
        p.patch(
            &[
                (7.0, 24.0),
                (28.0, 28.0),
                (54.0, 36.0),
                (46.0, 16.0),
                (28.0, 6.0),
                (7.0, 8.0),
            ],
            hex(0xc8d4ec),
        );
        p.patch(
            &[
                (20.0, -26.0),
                (46.0, -18.0),
                (78.0, 6.0),
                (54.0, -20.0),
                (30.0, -40.0),
            ],
            WHITE,
        );
    });
    p.coat(
        &[(-8.0, 40.0), (0.0, 54.0), (10.0, 38.0), (0.0, 32.0)],
        BACK,
    );
    p.coat(
        &whole(&[
            (0.0, 4.0),
            (24.0, 2.0),
            (38.0, -10.0),
            (38.0, -26.0),
            (24.0, -36.0),
            (0.0, -38.0),
        ]),
        BACK,
    );
    // A mouth like a letter box, for very small post.
    p.patch(
        &whole(&[
            (0.0, -18.0),
            (24.0, -18.0),
            (31.0, -25.0),
            (24.0, -34.0),
            (0.0, -37.0),
        ]),
        DARK,
    );
    p.coat(
        &whole(&[
            (0.0, -34.0),
            (24.0, -31.0),
            (30.0, -27.0),
            (26.0, -42.0),
            (0.0, -50.0),
        ]),
        WHITE,
    );
    p.both(|p| {
        // The horns that it steers its dinner with.
        p.coat(
            &[
                (28.0, -10.0),
                (42.0, -14.0),
                (48.0, -38.0),
                (40.0, -68.0),
                (26.0, -76.0),
                (32.0, -54.0),
                (32.0, -32.0),
            ],
            BACK,
        );
        p.patch(
            &[
                (32.0, -30.0),
                (38.0, -30.0),
                (38.0, -56.0),
                (28.0, -74.0),
                (33.0, -54.0),
            ],
            hex(0x8c98bc),
        );
        p.eye((40.0, -8.0), 7.4, 7.4, iris(hex(0xc89c58), BACK).droop(0.2));
    });
    bubbles(
        p,
        &[(-76.0, -60.0, 6.0), (-86.0, -78.0, 4.0), (76.0, -76.0, 5.0)],
    );
}

/// The biggest fish in the sea, and it eats soup.
pub fn whale_shark(p: &mut Sketch) {
    const BACK: Color = hex(0x4c6088);
    const PALE: Color = hex(0xdce8f0);
    p.coat(
        &[
            (74.0, 14.0),
            (84.0, 44.0),
            (98.0, 76.0),
            (102.0, 60.0),
            (94.0, 20.0),
            (100.0, -26.0),
            (88.0, -12.0),
            (76.0, 0.0),
        ],
        BACK,
    );
    p.coat(
        &[(22.0, 34.0), (38.0, 64.0), (54.0, 66.0), (54.0, 24.0)],
        BACK,
    );
    p.coat(&[(62.0, 18.0), (72.0, 32.0), (78.0, 14.0)], BACK);
    p.coat(
        &[(24.0, -14.0), (40.0, -34.0), (50.0, -34.0), (46.0, -8.0)],
        BACK,
    );
    p.coat(
        &[
            (-92.0, 36.0),
            (-64.0, 48.0),
            (-20.0, 48.0),
            (30.0, 34.0),
            (84.0, 16.0),
            (84.0, 2.0),
            (40.0, -12.0),
            (-6.0, -38.0),
            (-60.0, -56.0),
            (-86.0, -46.0),
            (-92.0, 0.0),
        ],
        BACK,
    );
    p.patch(
        &[
            (-94.0, -28.0),
            (-60.0, -34.0),
            (-20.0, -26.0),
            (30.0, -10.0),
            (60.0, -4.0),
            (30.0, -17.0),
            (-6.0, -37.0),
            (-60.0, -55.0),
            (-89.0, -46.0),
        ],
        PALE,
    );
    // A chequered back, and no two are alike.
    for (k, x) in [-46.0, -28.0, -10.0, 8.0, 26.0, 44.0]
        .into_iter()
        .enumerate()
    {
        let k = k as f32;
        let (top, low) = (44.0 - 4.4 * k, -22.0 + 3.4 * k);
        p.line(
            &[(x, top), (x + 3.0, (top + low) / 2.0), (x, low)],
            1.7,
            mix(BACK, PALE, 0.55),
        );
        let rows = if k < 4.0 && !p.is_small() { 4 } else { 3 };
        for row in 0..rows {
            let y = top - 6.0 - (top - low - 8.0) * row as f32 / (rows - 1) as f32;
            let r = if p.is_small() { 5.4 } else { 3.7 } - 0.22 * k;
            p.dot((x + 9.5, y - 1.5), r, r, PALE);
        }
    }
    for (x, y) in [
        (-62.0, 36.0),
        (-72.0, 27.0),
        (-58.0, 24.0),
        (-68.0, 40.0),
        (-70.0, 14.0),
    ] {
        p.dot((x, y), 2.8, 2.8, PALE);
    }
    // The widest mouth on the wall.
    p.ball((-80.0, -6.0), 18.0, 41.0, mix(BACK, PALE, 0.55));
    p.dot((-82.0, -6.0), 13.0, 34.0, hex(0x3c1c44));
    p.dot((-80.0, -16.0), 8.0, 18.0, hex(0x8c3c64));
    p.eye((-55.0, 4.0), 7.0, 7.0, bead(BACK).droop(0.2).frown(-0.2));
    p.coat(
        &[
            (-34.0, -26.0),
            (-12.0, -24.0),
            (12.0, -60.0),
            (18.0, -88.0),
            (-6.0, -74.0),
            (-28.0, -48.0),
        ],
        mix(BACK, DARK, 0.2),
    );
    for (x, y) in [(-16.0, -40.0), (-10.0, -54.0), (0.0, -66.0)] {
        p.dot((x, y), 3.0, 3.0, PALE);
    }
    // A pilot, going the same way.
    p.coat(
        &[
            (-70.0, -74.0),
            (-58.0, -68.0),
            (-46.0, -74.0),
            (-38.0, -68.0),
            (-38.0, -82.0),
            (-46.0, -76.0),
            (-58.0, -81.0),
        ],
        hex(0xffc83c),
    );
    p.dot((-62.0, -73.0), 1.6, 1.6, DARK);
}

/// Can see both ends of a corridor at once.
pub fn hammerhead(p: &mut Sketch) {
    const BACK: Color = hex(0x94846c);
    const BELLY: Color = hex(0xf4ecdc);
    const DEEP: Color = hex(0x5c4c54);
    // The tail, some way behind.
    p.coat(
        &[
            (66.0, 60.0),
            (70.0, 82.0),
            (94.0, 98.0),
            (86.0, 72.0),
            (88.0, 58.0),
            (96.0, 40.0),
            (76.0, 48.0),
        ],
        DEEP,
    );
    p.tube(&[(4.0, 24.0), (40.0, 46.0), (74.0, 62.0)], 44.0, 9.0, BACK);
    // A back fin like a sickle.
    p.coat(
        &[
            (-16.0, 26.0),
            (-12.0, 62.0),
            (10.0, 98.0),
            (10.0, 66.0),
            (20.0, 30.0),
        ],
        BACK,
    );
    p.both(|p| {
        p.coat(
            &[
                (24.0, 0.0),
                (48.0, -22.0),
                (76.0, -64.0),
                (82.0, -84.0),
                (56.0, -66.0),
                (26.0, -40.0),
            ],
            BACK,
        )
    });
    p.coat(
        &whole(&[
            (0.0, 34.0),
            (24.0, 26.0),
            (38.0, 0.0),
            (36.0, -34.0),
            (22.0, -62.0),
            (0.0, -72.0),
        ]),
        BACK,
    );
    p.patch(
        &whole(&[
            (0.0, 4.0),
            (28.0, 0.0),
            (30.0, -32.0),
            (19.0, -59.0),
            (0.0, -69.0),
        ]),
        BELLY,
    );
    // A mouth where a tie would be.
    p.coat(
        &whole(&[
            (0.0, -12.0),
            (15.0, -17.0),
            (21.0, -32.0),
            (12.0, -38.0),
            (0.0, -36.0),
        ]),
        hex(0x5c1c40),
    );
    for x in [-12.0, -4.0, 4.0, 12.0] {
        let lift = x * x * 0.03;
        p.chip(
            &[
                (x - 3.8, -14.0 - lift),
                (x + 3.8, -14.0 - lift),
                (x, -24.0 - lift),
            ],
            CREAM,
        );
        p.chip(&[(x - 3.4, -37.0), (x + 3.4, -37.0), (x, -29.0)], CREAM);
    }
    p.both(|p| {
        for y in [-46.0, -52.0, -58.0] {
            p.line(&[(17.0, y + 2.0), (27.0, y + 9.0)], 2.0, DEEP);
        }
    });
    // The hammer: nearly straight along the front, with an eye at each end.
    p.coat(
        &whole(&[
            (0.0, 28.0),
            (12.0, 31.0),
            (40.0, 28.0),
            (72.0, 32.0),
            (92.0, 35.0),
            (97.0, 16.0),
            (90.0, 2.0),
            (62.0, 0.0),
            (32.0, -7.0),
            (0.0, -9.0),
        ]),
        BACK,
    );
    p.both(|p| {
        p.patch(
            &[
                (4.0, -8.0),
                (32.0, -6.0),
                (62.0, 1.0),
                (88.0, 3.0),
                (60.0, 7.0),
                (30.0, 1.0),
                (4.0, -2.0),
            ],
            BELLY,
        );
        p.line(&[(70.0, 7.0), (78.0, 11.0)], 2.4, DARK);
        p.eye(
            (87.0, 19.0),
            9.0,
            9.4,
            iris(hex(0xf0c850), BACK).droop(0.24).frown(-0.2),
        );
    });
}
