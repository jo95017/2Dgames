//! Cats, apart from the lion.

use macroquad::prelude::Color;

use super::kit::{CREAM, DARK, P, Pupil, Sketch, iris, shadow, whole};
use super::{AMETHYST, EMERALD, GARNET, INDIGO, PLUM, Picture, TEAL};
use crate::shared::ink::{hex, mix};

pub const PICTURES: &[Picture] = &[
    ("tiger", tiger, EMERALD),
    ("leopard", leopard, INDIGO),
    ("jaguar", jaguar, TEAL),
    ("cheetah", cheetah, PLUM),
    ("European wildcat", wildcat, GARNET),
    ("snow leopard", snow_leopard, AMETHYST),
];

/// What tells one cat's face from another's, before its markings.
struct Cat {
    fur: Color,
    pale: Color,
    mark: Color,
    nose: Color,
    eye: Color,
    pupil: Pupil,
    /// The right half of its outline.
    face: &'static [P],
    /// The middle of an ear, and half its width and height.
    ear: (P, P),
    droop: f32,
    frown: f32,
}

/// A face some 120 wide, with its nose a little below the middle.
fn cat_face(p: &mut Sketch, cat: &Cat, markings: impl FnOnce(&mut Sketch)) {
    let ((x, y), (wide, high)) = cat.ear;
    p.both(|p| {
        if cat.pupil == Pupil::Slit {
            // The small ones have points to theirs.
            p.coat(
                &[
                    (x - wide, y - high),
                    (x + 3.0, y + high),
                    (x + wide, y - high),
                ],
                cat.fur,
            );
            p.chip(
                &[
                    (x - wide * 0.4, y - high * 0.6),
                    (x + 3.0, y + high * 0.6),
                    (x + wide * 0.6, y - high),
                ],
                cat.nose,
            );
        } else {
            paw(p, (x, y), wide, high, cat.mark);
            p.fleck((x - 1.5, y - 3.0), wide * 0.62, high * 0.62, cat.pale);
        }
    });
    p.coat(&whole(cat.face), cat.fur);
    p.both(|p| {
        p.patch(
            &[
                (13.5, 7.5),
                (27.0, -3.0),
                (48.0, 3.0),
                (52.5, 24.0),
                (37.5, 45.0),
                (18.0, 37.5),
            ],
            cat.pale,
        );
    });
    markings(p);
    p.both(|p| {
        let look = iris(cat.eye, cat.fur)
            .pupil(cat.pupil)
            .droop(cat.droop)
            .frown(cat.frown);
        p.tilted_eye((30.0, 16.5), 15.0, 14.1, 0.12, look);
    });
    let chin = whole(&[(0.0, -42.0), (18.0, -48.0), (12.0, -67.5), (0.0, -72.0)]);
    if p.is_small() {
        p.chip(&chin, mix(cat.pale, cat.nose, 0.3));
    } else {
        p.coat(&chin, cat.pale);
    }
    p.both(|p| {
        if p.is_small() {
            p.dot((16.5, -34.5), 21.8, 18.0, cat.pale);
        } else {
            p.ball((16.5, -34.5), 21.8, 18.0, cat.pale);
        }
        p.whiskers((31.5, -30.0), 48.0, CREAM);
    });
    p.coat(
        &whole(&[(0.0, -6.0), (16.5, -9.0), (10.5, -21.0), (0.0, -27.0)]),
        cat.nose,
    );
    p.line(
        &[
            (-22.5, -42.0),
            (-12.0, -48.0),
            (0.0, -36.0),
            (12.0, -48.0),
            (24.0, -40.5),
        ],
        3.9,
        DARK,
    );
}

/// Spots, each with its size. From far off there are half as many.
fn flecks(p: &mut Sketch, spots: &[(f32, f32, f32)], colour: Color) {
    for &(x, y, size) in spots.iter().step_by(if p.is_small() { 2 } else { 1 }) {
        p.fleck((x, y), size, size * 0.9, colour);
    }
}

/// A round part, such as a paw, which is flat too.
fn paw(p: &mut Sketch, at: P, wide: f32, high: f32, colour: Color) {
    if p.is_small() {
        p.dot(at, wide, high, colour);
    } else {
        p.ball(at, wide, high, colour);
    }
}

/// A foreleg or a haunch, which is only a flat shape from far off.
fn quarter(p: &mut Sketch, points: &[P], colour: Color) {
    if p.is_small() {
        p.chip(points, p.tones(colour).base);
    } else {
        p.block(points, colour);
    }
}

/// A part of a rosette, turned and sized to its place.
fn arc(p: &mut Sketch, (x, y): P, size: f32, points: &[P], colour: Color) {
    let (sin, cos) = (x * 0.9 + y * 0.4).sin_cos();
    let points: Vec<P> = points
        .iter()
        .map(|&(a, b)| {
            (
                x + (a * cos - b * sin) * size,
                y + (a * sin + b * cos) * size,
            )
        })
        .collect();
    p.chip(&points, colour);
}

/// A spot of a big cat's flank: a ring with a gap in it. From far off it is only a spot.
fn rosette(p: &mut Sketch, at: P, size: f32, ring: Color, middle: Color) {
    if p.is_small() {
        return p.fleck(at, size * 0.7, size * 0.6, ring);
    }
    arc(
        p,
        at,
        size,
        &[
            (1.0, 0.1),
            (0.3, 1.0),
            (-0.8, 0.7),
            (-0.9, -0.6),
            (0.4, -0.95),
        ],
        ring,
    );
    arc(
        p,
        at,
        size,
        &[(0.95, -0.35), (0.35, 0.5), (-0.5, 0.35), (-0.4, -0.4)],
        middle,
    );
}

/// A jaguar's, which is larger and thicker, and has a dot in it.
fn dotted_rosette(p: &mut Sketch, at: P, size: f32, ring: Color, middle: Color) {
    arc(
        p,
        at,
        size,
        &[
            (1.05, -0.3),
            (0.8, 0.75),
            (-0.1, 1.05),
            (-1.0, 0.5),
            (-0.85, -0.7),
            (0.3, -1.0),
        ],
        ring,
    );
    arc(
        p,
        at,
        size,
        &[
            (0.6, -0.2),
            (0.45, 0.5),
            (-0.6, 0.35),
            (-0.45, -0.45),
            (0.2, -0.6),
        ],
        middle,
    );
    if !p.is_small() {
        arc(
            p,
            at,
            size,
            &[(0.8, 1.0), (1.2, 0.6), (0.3, 0.2), (0.2, 0.35)],
            middle,
        );
    }
    p.fleck(at, size * 0.24, size * 0.22, ring);
}

/// Has counted the exits. There were two; now there is one.
pub fn tiger(p: &mut Sketch) {
    const COAT: Color = hex(0xf07c28);
    const SNOW: Color = hex(0xfff2e4);
    const INK: Color = hex(0x2c1430);
    p.coat(
        &[
            (-74.0, -112.0),
            (-66.0, -54.0),
            (-30.0, -26.0),
            (30.0, -26.0),
            (66.0, -54.0),
            (74.0, -112.0),
        ],
        COAT,
    );
    p.patch(&whole(&[(0.0, -40.0), (26.0, -56.0), (20.0, -112.0)]), SNOW);
    p.both(|p| {
        for stripe in [
            [(74.0, -66.0), (68.0, -54.0), (34.0, -60.0)],
            [(78.0, -86.0), (74.0, -74.0), (32.0, -78.0)],
            [(80.0, -106.0), (77.0, -95.0), (36.0, -96.0)],
        ] {
            p.chip(&stripe, INK);
        }
    });
    let cat = Cat {
        fur: COAT,
        pale: SNOW,
        mark: INK,
        nose: hex(0xe07c84),
        eye: hex(0xe0b020),
        pupil: Pupil::Round,
        face: &[
            (0.0, 69.0),
            (33.0, 66.0),
            (57.0, 45.0),
            (66.0, 12.0),
            (75.0, -21.0),
            (57.0, -42.0),
            (36.0, -63.0),
            (0.0, -69.0),
        ],
        ear: ((54.0, 63.0), (19.5, 18.0)),
        droop: 0.24,
        frown: 0.3,
    };
    p.within((0.0, 10.0), 0.0, 1.0, |p| {
        cat_face(p, &cat, |p| {
            p.both(|p| {
                // White ruffs, and the stripes that no two share.
                p.patch(
                    &[
                        (39.0, -6.0),
                        (69.0, -6.0),
                        (76.0, -24.0),
                        (57.0, -43.0),
                        (36.0, -60.0),
                        (30.0, -36.0),
                    ],
                    SNOW,
                );
                for stripe in [
                    [(68.0, 18.0), (65.0, 29.0), (46.0, 18.0)],
                    [(72.0, -3.0), (69.0, 8.0), (50.0, -4.0)],
                    [(75.0, -26.0), (74.0, -13.0), (45.0, -20.0)],
                    [(58.0, -46.0), (66.0, -34.0), (40.0, -34.0)],
                    [(57.0, 48.0), (46.0, 59.0), (36.0, 44.0)],
                    [(39.0, 64.0), (27.0, 69.0), (23.0, 48.0)],
                ] {
                    p.chip(&stripe, INK);
                }
                p.chip(&[(0.0, 57.0), (17.0, 65.0), (0.0, 49.0)], INK);
                p.chip(&[(0.0, 42.0), (20.0, 51.0), (0.0, 34.0)], INK);
            });
            p.chip(&[(-3.6, 69.0), (3.6, 69.0), (0.0, 21.0)], INK);
        });
    });
}

/// Took lunch up here so as not to share it.
pub fn leopard(p: &mut Sketch) {
    const COAT: Color = hex(0xf4bc5c);
    const PALE: Color = hex(0xfff0d0);
    const SPOT: Color = hex(0x3c1c30);
    let far = mix(COAT, SPOT, 0.4);
    p.tube(
        &[
            (82.0, 6.0),
            (92.0, -24.0),
            (84.0, -62.0),
            (66.0, -78.0),
            (54.0, -66.0),
        ],
        13.0,
        11.0,
        COAT,
    );
    flecks(
        p,
        &[(91.0, -28.0, 6.0), (88.0, -48.0, 6.0), (78.0, -70.0, 6.0)],
        SPOT,
    );
    paw(p, (54.0, -64.0), 7.0, 8.0, PALE);
    quarter(
        p,
        &[(54.0, 0.0), (76.0, 0.0), (62.0, -62.0), (46.0, -62.0)],
        far,
    );
    quarter(
        p,
        &[(-18.0, -8.0), (4.0, -8.0), (6.0, -66.0), (-10.0, -66.0)],
        far,
    );
    // The branch, and what is left of it for anybody else.
    p.tube(
        &[
            (-108.0, -34.0),
            (-40.0, -26.0),
            (30.0, -28.0),
            (108.0, -10.0),
        ],
        26.0,
        18.0,
        hex(0x7c4838),
    );
    if !p.is_small() {
        p.block(
            &[(-104.0, -20.0), (-90.0, 4.0), (-74.0, 10.0), (-84.0, -12.0)],
            hex(0x3ca050),
        );
    }
    p.coat(
        &[
            (-46.0, -14.0),
            (-34.0, 26.0),
            (0.0, 34.0),
            (40.0, 32.0),
            (76.0, 30.0),
            (92.0, 8.0),
            (80.0, -14.0),
            (30.0, -20.0),
        ],
        COAT,
    );
    p.block(
        &[
            (44.0, -4.0),
            (62.0, 22.0),
            (84.0, 14.0),
            (82.0, -10.0),
            (74.0, -40.0),
            (80.0, -64.0),
            (66.0, -68.0),
            (58.0, -44.0),
        ],
        COAT,
    );
    p.block(
        &[
            (-52.0, -2.0),
            (-26.0, 6.0),
            (-24.0, -30.0),
            (-22.0, -66.0),
            (-40.0, -68.0),
            (-44.0, -34.0),
        ],
        COAT,
    );
    let gold = mix(COAT, SPOT, 0.14);
    let rings = [
        (13.0, 3.0),
        (50.0, 6.0),
        (-34.0, -20.0),
        (77.0, 5.0),
        (4.0, 20.0),
        (24.0, 22.0),
        (43.0, 19.0),
        (31.0, 4.0),
        (62.0, 10.0),
        (70.0, -14.0),
        (70.0, -34.0),
        (-32.0, -38.0),
    ];
    for at in rings.into_iter().skip(if p.is_small() { 4 } else { 0 }) {
        rosette(p, at, 9.4, SPOT, gold);
    }
    flecks(
        p,
        &[(20.0, -11.0, 3.4), (-32.0, -54.0, 3.4), (73.0, -52.0, 3.4)],
        SPOT,
    );
    let cat = Cat {
        fur: COAT,
        pale: PALE,
        mark: SPOT,
        nose: hex(0xc86c74),
        eye: hex(0x9cb43c),
        pupil: Pupil::Round,
        face: &[
            (0.0, 63.0),
            (30.0, 60.0),
            (51.0, 42.0),
            (57.0, 12.0),
            (52.5, -18.0),
            (39.0, -45.0),
            (18.0, -63.0),
            (0.0, -67.5),
        ],
        ear: ((46.5, 57.0), (16.5, 15.8)),
        droop: 0.42,
        frown: 0.05,
    };
    p.within((-38.0, 36.0), 0.1, 0.75, |p| {
        cat_face(p, &cat, |p| {
            p.both(|p| {
                flecks(
                    p,
                    &[
                        (10.0, 51.0, 5.0),
                        (27.0, 53.0, 4.6),
                        (9.0, 36.0, 4.6),
                        (42.0, 46.0, 4.2),
                        (49.0, -6.0, 4.6),
                    ],
                    SPOT,
                );
            });
        });
    });
}

/// Swims to work. Bites first, and takes the statement afterwards.
pub fn jaguar(p: &mut Sketch) {
    const COAT: Color = hex(0xe89838);
    const PALE: Color = hex(0xffe8c4);
    const SPOT: Color = hex(0x301428);
    p.coat(
        &[
            (-92.0, -112.0),
            (-94.0, -50.0),
            (-74.0, -4.0),
            (-20.0, 12.0),
            (40.0, 14.0),
            (80.0, -2.0),
            (96.0, -48.0),
            (92.0, -112.0),
        ],
        COAT,
    );
    let gold = mix(COAT, SPOT, 0.22);
    // Large, few, thick, and each with a dot in it: that is how to know him.
    for (x, y, size) in [
        (-72.0, -26.0, 17.0),
        (-80.0, -60.0, 17.0),
        (74.0, -22.0, 17.0),
        (82.0, -56.0, 16.0),
        (54.0, -52.0, 16.0),
        (-50.0, -58.0, 16.0),
        (56.0, 2.0, 12.0),
        (-52.0, 0.0, 12.0),
    ] {
        if size > 14.0 || !p.is_small() {
            dotted_rosette(p, (x, y), size, SPOT, gold);
        }
    }
    let cat = Cat {
        fur: COAT,
        pale: PALE,
        mark: SPOT,
        nose: hex(0xb45464),
        eye: hex(0xf0c838),
        pupil: Pupil::Round,
        face: &[
            (0.0, 57.0),
            (36.0, 55.5),
            (61.5, 36.0),
            (69.0, 3.0),
            (67.5, -30.0),
            (51.0, -57.0),
            (24.0, -69.0),
            (0.0, -72.0),
        ],
        ear: ((57.0, 51.0), (15.8, 15.0)),
        droop: 0.3,
        frown: 0.4,
    };
    p.within((0.0, 22.0), 0.0, 0.91, |p| {
        cat_face(p, &cat, |p| {
            p.both(|p| {
                flecks(
                    p,
                    &[
                        (9.0, 48.0, 5.6),
                        (28.0, 48.0, 5.8),
                        (8.0, 33.0, 5.4),
                        (45.0, 44.0, 5.0),
                        (60.0, 9.0, 5.6),
                        (58.0, -13.0, 6.0),
                        (54.0, -33.0, 5.6),
                    ],
                    SPOT,
                );
            });
        });
        p.both(|p| p.chip(&[(10.0, -46.0), (18.0, -46.0), (14.0, -61.0)], CREAM));
    });
    p.patch(
        &[
            (-104.0, -72.0),
            (-60.0, -64.0),
            (-20.0, -74.0),
            (24.0, -66.0),
            (64.0, -74.0),
            (104.0, -66.0),
            (104.0, -110.0),
            (-104.0, -110.0),
        ],
        hex(0x2c9cc8),
    );
    for (x, y, wide) in [
        (-48.0, -84.0, 26.0),
        (30.0, -80.0, 30.0),
        (66.0, -94.0, 20.0),
        (-10.0, -98.0, 24.0),
    ] {
        p.dot((x, y), wide, 2.2, hex(0xa4e8f0));
    }
}

/// Nought to gone in three seconds. Naps for the rest of the day.
pub fn cheetah(p: &mut Sketch) {
    const COAT: Color = hex(0xf8c878);
    const PALE: Color = hex(0xfff4e0);
    const SPOT: Color = hex(0x2c1830);
    shadow(p, (4.0, -90.0), 66.0);
    p.tube(
        &[
            (24.0, -80.0),
            (62.0, -84.0),
            (82.0, -62.0),
            (80.0, -30.0),
            (88.0, -8.0),
        ],
        11.0,
        10.0,
        COAT,
    );
    for (x, y) in [(81.0, -56.0), (80.0, -38.0)] {
        p.fleck((x, y), 6.4, 4.4, SPOT);
    }
    p.ball((86.0, -17.0), 6.6, 6.4, SPOT);
    p.ball((89.0, -4.0), 6.6, 7.0, PALE);
    // All leg and lungs.
    p.both(|p| {
        quarter(
            p,
            &[
                (12.0, -34.0),
                (30.0, -38.0),
                (40.0, -62.0),
                (36.0, -86.0),
                (16.0, -90.0),
            ],
            COAT,
        );
        if !p.is_small() {
            paw(p, (29.0, -88.0), 12.0, 5.6, PALE);
        }
        flecks(
            p,
            &[(30.0, -47.0, 3.6), (34.0, -61.0, 3.6), (28.0, -74.0, 3.6)],
            SPOT,
        );
    });
    p.block(
        &whole(&[
            (0.0, 24.0),
            (15.0, 20.0),
            (24.0, 0.0),
            (22.0, -26.0),
            (18.0, -56.0),
            (0.0, -60.0),
        ]),
        COAT,
    );
    p.patch(
        &whole(&[(0.0, 10.0), (10.0, 2.0), (12.0, -24.0), (0.0, -44.0)]),
        PALE,
    );
    p.both(|p| {
        quarter(
            p,
            &[
                (4.0, -14.0),
                (18.0, -14.0),
                (20.0, -30.0),
                (16.0, -88.0),
                (5.0, -88.0),
            ],
            COAT,
        );
        paw(p, (11.0, -89.0), 10.0, 6.0, PALE);
        flecks(
            p,
            &[
                (18.0, 6.0, 3.4),
                (18.0, -12.0, 3.4),
                (10.0, -30.0, 3.4),
                (14.0, -46.0, 3.4),
                (9.0, -62.0, 3.4),
            ],
            SPOT,
        );
    });
    let cat = Cat {
        fur: COAT,
        pale: PALE,
        mark: SPOT,
        nose: SPOT,
        eye: hex(0xe08c20),
        pupil: Pupil::Round,
        face: &[
            (0.0, 60.0),
            (27.0, 57.0),
            (48.0, 39.0),
            (54.0, 12.0),
            (48.0, -18.0),
            (33.0, -45.0),
            (15.0, -61.5),
            (0.0, -66.0),
        ],
        ear: ((46.5, 46.5), (15.8, 14.2)),
        droop: 0.16,
        frown: -0.16,
    };
    p.within((0.0, 50.0), -0.06, 0.67, |p| {
        cat_face(p, &cat, |p| {
            p.both(|p| {
                flecks(
                    p,
                    &[
                        (8.0, 50.0, 3.4),
                        (23.0, 51.0, 3.4),
                        (15.0, 39.0, 3.4),
                        (48.0, -3.0, 3.4),
                    ],
                    SPOT,
                );
            });
        });
        // Not tears. They keep out the glare, thank you.
        p.both(|p| {
            p.taper(
                &[(20.0, 5.0), (19.0, -9.0), (28.0, -25.0), (30.0, -42.0)],
                7.0,
                7.6,
                SPOT,
            )
        });
    });
}

/// Is not your cat. Is not anybody's cat.
pub fn wildcat(p: &mut Sketch) {
    const COAT: Color = hex(0xb89878);
    const PALE: Color = hex(0xf4dcbc);
    const STRIPE: Color = hex(0x3c2834);
    shadow(p, (6.0, -88.0), 80.0);
    // The thick tail with its blunt black end, which house cats would like to have.
    p.tube(
        &[
            (34.0, -72.0),
            (70.0, -74.0),
            (84.0, -44.0),
            (76.0, -8.0),
            (80.0, 24.0),
        ],
        24.0,
        24.0,
        COAT,
    );
    p.ball((80.0, 26.0), 13.0, 15.0, STRIPE);
    for (x, y) in [(77.0, 0.0), (80.0, -24.0), (82.0, -48.0)] {
        p.fleck((x, y), 13.0, 4.8, STRIPE);
    }
    p.coat(
        &[
            (-34.0, -86.0),
            (-40.0, -44.0),
            (-30.0, 0.0),
            (0.0, 14.0),
            (30.0, 2.0),
            (52.0, -36.0),
            (54.0, -72.0),
            (42.0, -90.0),
        ],
        COAT,
    );
    for stripe in [
        [(38.0, -10.0), (44.0, -20.0), (18.0, -26.0)],
        [(48.0, -30.0), (53.0, -42.0), (24.0, -44.0)],
        [(54.0, -54.0), (54.0, -66.0), (28.0, -60.0)],
        [(-33.0, -12.0), (-36.0, -22.0), (-16.0, -26.0)],
        [(-38.0, -34.0), (-40.0, -46.0), (-18.0, -44.0)],
    ] {
        p.chip(&stripe, STRIPE);
    }
    p.patch(
        &[(-14.0, -4.0), (12.0, -4.0), (12.0, -44.0), (-12.0, -44.0)],
        PALE,
    );
    for x in [-16.0, 14.0] {
        quarter(
            p,
            &[
                (x - 9.0, -28.0),
                (x + 7.0, -26.0),
                (x + 11.0, -42.0),
                (x + 8.0, -88.0),
                (x - 9.0, -88.0),
                (x - 11.0, -44.0),
            ],
            COAT,
        );
        p.ball((x - 1.0, -86.0), 13.0, 7.4, mix(COAT, PALE, 0.4));
        p.fleck((x, -56.0), 9.0, 3.2, STRIPE);
        p.fleck((x, -68.0), 8.0, 2.8, STRIPE);
    }
    let cat = Cat {
        fur: COAT,
        pale: PALE,
        mark: STRIPE,
        nose: hex(0xd8848c),
        eye: hex(0x8ccc48),
        pupil: Pupil::Slit,
        face: &[
            (0.0, 54.0),
            (30.0, 54.0),
            (54.0, 33.0),
            (66.0, 3.0),
            (73.5, -24.0),
            (51.0, -39.0),
            (30.0, -60.0),
            (0.0, -66.0),
        ],
        ear: ((43.5, 60.0), (19.5, 22.5)),
        droop: 0.24,
        frown: 0.42,
    };
    p.within((-4.0, 34.0), 0.05, 0.73, |p| {
        cat_face(p, &cat, |p| {
            for x in [-20.0, -7.0, 7.0, 20.0] {
                p.chip(&[(x - 4.0, 55.0), (x + 4.0, 55.0), (x * 0.8, 26.0)], STRIPE);
            }
            p.both(|p| {
                p.chip(&[(69.0, -6.0), (63.0, 10.0), (42.0, -2.0)], STRIPE);
                p.chip(&[(70.0, -27.0), (72.0, -15.0), (40.0, -17.0)], STRIPE);
            });
        });
    });
}

/// Nobody has seen her for eleven days. She has been here for ten of them.
pub fn snow_leopard(p: &mut Sketch) {
    const COAT: Color = hex(0xdcd8e0);
    const PALE: Color = hex(0xfffaf4);
    const SPOT: Color = hex(0x4c4058);
    p.coat(
        &[
            (-104.0, -64.0),
            (-60.0, -56.0),
            (-6.0, -72.0),
            (50.0, -62.0),
            (104.0, -74.0),
            (104.0, -112.0),
            (-104.0, -112.0),
        ],
        hex(0x6c64a0),
    );
    p.chip(
        &[
            (-104.0, -58.0),
            (-60.0, -52.0),
            (-6.0, -68.0),
            (50.0, -58.0),
            (104.0, -70.0),
            (104.0, -80.0),
            (52.0, -70.0),
            (0.0, -82.0),
            (-52.0, -66.0),
            (-104.0, -74.0),
        ],
        PALE,
    );
    p.block(
        &[
            (-52.0, -74.0),
            (-58.0, -30.0),
            (-40.0, 6.0),
            (0.0, 18.0),
            (40.0, 6.0),
            (60.0, -30.0),
            (54.0, -74.0),
            (0.0, -82.0),
        ],
        COAT,
    );
    let grey = mix(COAT, SPOT, 0.16);
    for (x, y) in [
        (-40.0, -14.0),
        (-46.0, -40.0),
        (40.0, -12.0),
        (50.0, -36.0),
        (-28.0, -30.0),
    ] {
        rosette(p, (x, y), 12.0, SPOT, grey);
    }
    // A tail as long as the rest of her. It is a scarf, too.
    p.tube(
        &[
            (40.0, -60.0),
            (76.0, -66.0),
            (88.0, -30.0),
            (70.0, 6.0),
            (74.0, 44.0),
            (90.0, 62.0),
        ],
        30.0,
        26.0,
        COAT,
    );
    paw(p, (88.0, 62.0), 13.0, 13.0, SPOT);
    for (x, y) in [(66.0, -64.0), (84.0, -42.0), (80.0, -8.0), (73.0, 28.0)] {
        p.fleck((x, y), 11.0, 5.4, SPOT);
    }
    for x in [-20.0, 16.0] {
        quarter(
            p,
            &[
                (x - 10.0, -24.0),
                (x + 8.0, -22.0),
                (x + 14.0, -40.0),
                (x + 12.0, -76.0),
                (x - 12.0, -76.0),
                (x - 13.0, -40.0),
            ],
            COAT,
        );
        paw(p, (x, -74.0), 18.0, 9.6, PALE);
        if !p.is_small() {
            p.fleck((x, -48.0), 5.6, 4.0, SPOT);
        }
        for toe in [-5.0, 5.0] {
            p.line(&[(x + toe, -75.0), (x + toe, -82.0)], 1.8, SPOT);
        }
    }
    let cat = Cat {
        fur: COAT,
        pale: PALE,
        mark: SPOT,
        nose: hex(0xd08c9c),
        eye: hex(0x88c8c0),
        pupil: Pupil::Round,
        face: &[
            (0.0, 60.0),
            (36.0, 58.5),
            (60.0, 39.0),
            (67.5, 6.0),
            (69.0, -24.0),
            (51.0, -51.0),
            (24.0, -66.0),
            (0.0, -70.5),
        ],
        ear: ((54.0, 54.0), (14.4, 12.0)),
        droop: 0.2,
        frown: -0.22,
    };
    p.within((-8.0, 36.0), -0.05, 0.81, |p| {
        cat_face(p, &cat, |p| {
            p.both(|p| {
                flecks(
                    p,
                    &[
                        (9.0, 50.0, 6.0),
                        (28.0, 51.0, 6.0),
                        (8.0, 33.0, 5.0),
                        (46.0, 45.0, 5.0),
                        (60.0, 6.0, 6.0),
                        (56.0, -20.0, 5.6),
                    ],
                    SPOT,
                );
            });
        });
    });
}
