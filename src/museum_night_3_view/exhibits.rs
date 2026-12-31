//! Everybody on show who is not a dinosaur or a danger. All of them are awake. Whoever stands
//! has the ground at nothing; whoever hangs has the middle there.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::figure::{Figure, P, arc, whole};
use super::paint::{CREAM, GOLD, INK, IVORY, LEAF, PINK, SKY, TEAL, VIOLET};
use crate::shared::ink::{hex, mix};

/// Where the eyes and the mouth go. The number is the size.
pub struct Sitter {
    pub eyes: Vec<(P, f32)>,
    pub mouth: Option<(P, f32)>,
}

/// Two eyes, level, and a mouth under them.
fn face(at: P, apart: f32, size: f32, mouth: f32) -> Sitter {
    Sitter {
        eyes: vec![((at.0 - apart, at.1), size), ((at.0 + apart, at.1), size)],
        mouth: Some(((at.0, at.1 - mouth), size * 1.1)),
    }
}

fn one_eye(at: P, size: f32) -> Sitter {
    Sitter {
        eyes: vec![(at, size)],
        mouth: None,
    }
}

/// Points round an ellipse.
fn round(count: usize, wide: f32, high: f32) -> impl Iterator<Item = (Vec2, f32)> {
    (0..count).map(move |k| {
        let turn = k as f32 / count as f32 * TAU;
        (vec2(wide * turn.cos(), high * turn.sin()), turn)
    })
}

/// Petals, feathers or flames that stand out all round.
fn spray(f: &mut Figure, count: usize, near: f32, far: f32, wide: f32, paints: &[Color]) {
    for (k, (at, turn)) in round(count, near, near).enumerate() {
        let way = Vec2::from_angle(turn);
        let (side, tip) = (way.perp() * wide, way * far);
        let middle = way * (near + (far - near) * 0.55);
        f.coat(
            &[
                (at.x + side.x * 0.6, at.y + side.y * 0.6),
                (middle.x + side.x, middle.y + side.y),
                (tip.x, tip.y),
                (middle.x - side.x, middle.y - side.y),
                (at.x - side.x * 0.6, at.y - side.y * 0.6),
            ],
            paints[k % paints.len()],
        );
    }
}

// --- the mask room --------------------------------------------------------------------

pub fn sun_mask(f: &mut Figure) -> Sitter {
    spray(f, 16, 58.0, 106.0, 11.0, &[hex(0xff8c28), GOLD]);
    f.ball((0.0, 0.0), 66.0, 66.0, GOLD);
    f.coat(
        &whole(&[(0.0, 14.0), (8.0, 4.0), (12.0, -14.0), (0.0, -19.0)]),
        hex(0xff8c28),
    );
    for side in [-1.0, 1.0] {
        f.dot((side * 40.0, -16.0), 11.0, 11.0, hex(0xff5c3c));
        f.mark(
            &[
                (side * 12.0, 38.0),
                (side * 28.0, 44.0),
                (side * 44.0, 34.0),
            ],
            6.0,
            hex(0xb8481c),
        );
        f.dot((side * 26.0, 14.0), 18.0, 16.0, hex(0xb8481c));
    }
    for k in 0..5 {
        f.dot((-20.0 + 10.0 * k as f32, 54.0), 3.4, 3.4, hex(0xd83c5c));
    }
    face((0.0, 14.0), 26.0, 13.0, 46.0)
}

pub fn jaguar_mask(f: &mut Figure) -> Sitter {
    let coat = hex(0xf0a030);
    for side in [-1.0, 1.0] {
        f.ball((side * 32.0, 40.0), 15.0, 15.0, coat);
        f.dot((side * 32.0, 40.0), 8.0, 8.0, PINK);
    }
    f.coat(
        &whole(&[
            (0.0, 46.0),
            (28.0, 42.0),
            (44.0, 14.0),
            (36.0, -22.0),
            (18.0, -44.0),
            (0.0, -48.0),
        ]),
        coat,
    );
    for (x, y) in [
        (0.0, 36.0),
        (13.0, 31.0),
        (26.0, 32.0),
        (36.0, 8.0),
        (36.0, -8.0),
        (28.0, -20.0),
    ] {
        for side in [-1.0, 1.0] {
            f.dot((side * x, y), 4.4, 4.0, hex(0x5c2028));
        }
    }
    f.ball((0.0, -20.0), 20.0, 15.0, CREAM);
    f.chip(&[(-10.0, -6.0), (10.0, -6.0), (0.0, -17.0)], INK);
    f.patch(
        &[(-15.0, -24.0), (15.0, -24.0), (9.0, -40.0), (-9.0, -40.0)],
        hex(0x7c1030),
    );
    for side in [-1.0, 1.0] {
        f.chip(
            &[
                (side * 5.0, -24.0),
                (side * 12.0, -24.0),
                (side * 8.0, -34.0),
            ],
            CREAM,
        );
    }
    Sitter {
        mouth: None,
        ..face((0.0, 10.0), 18.0, 9.0, 0.0)
    }
}

pub fn bird_mask(f: &mut Figure) -> Sitter {
    for k in 0..7 {
        let turn = PI * (0.16 + 0.68 * k as f32 / 6.0);
        let way = Vec2::from_angle(turn);
        let side = way.perp() * 8.0;
        let (a, b, c) = (way * 24.0, way * 56.0, way * 74.0);
        f.coat(
            &[
                (a.x + side.x * 0.5, a.y + side.y * 0.5),
                (b.x + side.x, b.y + side.y),
                (c.x, c.y),
                (b.x - side.x, b.y - side.y),
                (a.x - side.x * 0.5, a.y - side.y * 0.5),
            ],
            [TEAL, PINK, GOLD][k % 3],
        );
    }
    f.coat(
        &whole(&[
            (0.0, 36.0),
            (32.0, 30.0),
            (42.0, 4.0),
            (24.0, -22.0),
            (0.0, -30.0),
        ]),
        hex(0x2858c8),
    );
    for side in [-1.0, 1.0] {
        f.dot((side * 19.0, 6.0), 15.0, 15.0, CREAM);
    }
    f.coat(
        &whole(&[(0.0, 6.0), (11.0, -4.0), (8.0, -34.0), (0.0, -58.0)]),
        GOLD,
    );
    f.mark(&[(0.0, 2.0), (0.0, -46.0)], 2.4, hex(0xb8581c));
    Sitter {
        mouth: None,
        ..face((0.0, 6.0), 19.0, 9.0, 0.0)
    }
}

pub fn moon_mask(f: &mut Figure) -> Sitter {
    f.ball((0.0, 0.0), 46.0, 50.0, hex(0xb8c8f8));
    f.patch(
        &[
            (0.0, 49.0),
            (30.0, 38.0),
            (45.0, 0.0),
            (30.0, -38.0),
            (0.0, -49.0),
            (13.0, -20.0),
            (15.0, 0.0),
            (13.0, 20.0),
        ],
        hex(0x5c50c8),
    );
    f.coat(
        &[(0.0, 14.0), (8.0, 0.0), (3.0, -12.0), (-5.0, -8.0)],
        hex(0xd8e0ff),
    );
    for (x, y) in [(-28.0, -16.0), (28.0, -16.0)] {
        f.dot((x, y), 7.0, 7.0, PINK);
    }
    face((0.0, 9.0), 18.0, 9.0, 34.0)
}

pub fn goat_mask(f: &mut Figure) -> Sitter {
    for side in [-1.0, 1.0] {
        f.rope(
            &[
                (side * 14.0, 26.0),
                (side * 26.0, 56.0),
                (side * 48.0, 56.0),
                (side * 50.0, 32.0),
            ],
            16.0,
            4.0,
            GOLD,
        );
        f.coat(
            &[
                (side * 24.0, 16.0),
                (side * 52.0, 6.0),
                (side * 48.0, -8.0),
                (side * 24.0, 0.0),
            ],
            hex(0xd8386c),
        );
    }
    f.coat(
        &whole(&[
            (0.0, 34.0),
            (24.0, 26.0),
            (27.0, 2.0),
            (16.0, -30.0),
            (0.0, -38.0),
        ]),
        hex(0xe84878),
    );
    f.coat(&whole(&[(0.0, -32.0), (10.0, -34.0), (0.0, -64.0)]), CREAM);
    f.coat(
        &whole(&[(0.0, 30.0), (7.0, 8.0), (10.0, -22.0), (0.0, -26.0)]),
        CREAM,
    );
    face((0.0, 8.0), 15.0, 7.6, 25.0)
}

/// The two that hang in a theatre: one for each side of a face.
fn stage_mask(f: &mut Figure, paint: Color, smiles: f32) -> Sitter {
    f.coat(
        &whole(&[
            (0.0, 42.0),
            (34.0, 40.0),
            (36.0, 4.0),
            (22.0, -34.0),
            (0.0, -46.0),
        ]),
        paint,
    );
    for side in [-1.0, 1.0] {
        f.mark(
            &[
                (side * 7.0, 26.0 + 4.0 * smiles),
                (side * 17.0, 30.0 + 2.0 * smiles),
                (side * 28.0, 26.0 - 4.0 * smiles),
            ],
            4.0,
            INK,
        );
        // Ribbons.
        f.rope(
            &[
                (side * 34.0, 20.0),
                (side * 48.0, 4.0),
                (side * 42.0, -20.0),
                (side * 54.0, -42.0),
            ],
            6.0,
            5.0,
            PINK,
        );
    }
    let y = -20.0 - 3.0 * smiles;
    f.patch(
        &[
            (-20.0, y + 8.0 * smiles),
            (0.0, y - 2.0 * smiles),
            (20.0, y + 8.0 * smiles),
            (0.0, y - 13.0 * smiles),
        ],
        INK,
    );
    Sitter {
        mouth: None,
        ..face((0.0, 10.0), 16.0, 8.0, 0.0)
    }
}

pub fn comedy(f: &mut Figure) -> Sitter {
    stage_mask(f, hex(0xffe4a0), 1.0)
}

pub fn tragedy(f: &mut Figure) -> Sitter {
    stage_mask(f, hex(0x68c8d8), -1.0)
}

// --- the butterfly house --------------------------------------------------------------

fn wings(f: &mut Figure, large: Color, small: Color, spot: Color) -> Sitter {
    for side in [-1.0, 1.0] {
        let by = |points: &[P]| -> Vec<P> { points.iter().map(|&(x, y)| (side * x, y)).collect() };
        f.coat(
            &by(&[
                (4.0, -2.0),
                (30.0, -8.0),
                (46.0, -28.0),
                (34.0, -52.0),
                (24.0, -40.0),
                (12.0, -30.0),
            ]),
            small,
        );
        f.coat(
            &by(&[
                (4.0, 6.0),
                (22.0, 40.0),
                (56.0, 54.0),
                (72.0, 40.0),
                (62.0, 10.0),
                (34.0, -6.0),
            ]),
            large,
        );
        f.dot((side * 47.0, 30.0), 11.0, 11.0, spot);
        f.dot((side * 47.0, 30.0), 5.0, 5.0, INK);
        f.dot((side * 31.0, -26.0), 7.0, 8.0, spot);
        for (x, y) in [(66.0, 40.0), (63.0, 26.0), (58.0, 49.0)] {
            f.dot((side * x, y), 2.6, 2.6, CREAM);
        }
        f.mark(
            &by(&[(3.0, 28.0), (10.0, 46.0), (20.0, 52.0)]),
            2.2,
            mix(small, INK, 0.5),
        );
        f.dot((side * 20.0, 52.0), 3.0, 3.0, spot);
    }
    f.ball((0.0, -8.0), 7.0, 24.0, mix(small, INK, 0.45));
    f.ball((0.0, 20.0), 13.0, 13.0, mix(small, INK, 0.3));
    face((0.0, 22.0), 6.4, 5.4, 10.0)
}

pub fn butterfly(f: &mut Figure) -> Sitter {
    wings(f, hex(0xff5ca0), hex(0xff9438), hex(0xffe070))
}

pub fn blue_butterfly(f: &mut Figure) -> Sitter {
    wings(f, hex(0x38a8ff), hex(0x6c5cf0), hex(0xa0fff0))
}

pub fn green_butterfly(f: &mut Figure) -> Sitter {
    wings(f, hex(0x5cd880), hex(0x18a098), hex(0xfff08c))
}

pub fn caterpillar(f: &mut Figure) -> Sitter {
    f.rope(&[(-64.0, 0.0), (0.0, -4.0), (66.0, 2.0)], 12.0, 7.0, LEAF);
    for k in 0..6 {
        let x = 50.0 - 18.0 * k as f32;
        let y = 16.0 + 11.0 * (k as f32 * 1.1).sin().max(0.0);
        for dx in [-4.0, 4.0] {
            f.rope(&[(x + dx, y - 8.0), (x + dx, y - 17.0)], 4.0, 3.0, INK);
        }
        f.ball(
            (x, y),
            13.0,
            13.0,
            if k % 2 == 0 { hex(0xb8e838) } else { GOLD },
        );
        f.dot((x, y + 2.0), 4.0, 4.0, PINK);
    }
    for (x, tip) in [(-60.0, -68.0), (-50.0, -46.0)] {
        f.rope(&[(x, 40.0), (tip, 60.0)], 3.0, 2.4, INK);
        f.ball((tip, 61.0), 4.0, 4.0, PINK);
    }
    f.ball((-55.0, 28.0), 19.0, 19.0, hex(0xff7c5c));
    face((-57.0, 31.0), 8.0, 6.4, 14.0)
}

/// Hung up by its tail, and nearly ready.
pub fn chrysalis(f: &mut Figure) -> Sitter {
    f.rope(
        &[(-30.0, 60.0), (0.0, 56.0), (32.0, 62.0)],
        8.0,
        5.0,
        hex(0x9c5c30),
    );
    f.coat(
        &[(14.0, 60.0), (40.0, 66.0), (56.0, 52.0), (30.0, 48.0)],
        LEAF,
    );
    f.coat(
        &whole(&[
            (0.0, 56.0),
            (12.0, 44.0),
            (24.0, 14.0),
            (18.0, -22.0),
            (0.0, -44.0),
        ]),
        hex(0x40d0a0),
    );
    for k in 0..4 {
        let y = 34.0 - 15.0 * k as f32;
        let wide = 16.0 + 5.0 * (k as f32 * 0.9).sin();
        f.mark(&[(-wide, y), (0.0, y - 5.0), (wide, y)], 2.6, hex(0x107c74));
    }
    for x in [-8.0, 0.0, 8.0] {
        f.dot((x, 40.0), 2.6, 2.6, GOLD);
    }
    face((0.0, 8.0), 9.0, 6.6, 15.0)
}

pub fn daisy(f: &mut Figure) -> Sitter {
    f.rope(&[(0.0, 0.0), (-6.0, 34.0), (0.0, 70.0)], 8.0, 6.0, LEAF);
    f.coat(
        &[(-4.0, 16.0), (-34.0, 40.0), (-44.0, 34.0), (-26.0, 14.0)],
        LEAF,
    );
    f.coat(
        &[(-2.0, 22.0), (28.0, 50.0), (42.0, 44.0), (24.0, 20.0)],
        hex(0x1c8c5c),
    );
    f.within((0.0, 92.0), 0.0, Vec2::ONE, |f| {
        spray(f, 13, 14.0, 44.0, 10.0, &[hex(0xffb0d8), hex(0xf070b0)]);
        f.ball((0.0, 0.0), 22.0, 22.0, GOLD);
    });
    face((0.0, 95.0), 8.4, 6.4, 13.0)
}

// --- the hall of mirrors --------------------------------------------------------------

/// Somebody very like Bonny, seen in a glass that is not to be trusted.
fn reflection(f: &mut Figure, squash: Vec2, lean: f32) -> Vec<(P, f32)> {
    let bone = hex(0xd8f0f0);
    let to = |x: f32, y: f32| (x * squash.x + lean * y * squash.y, y * squash.y);
    f.within((0.0, 0.0), 0.0, Vec2::ONE, |f| {
        let limb = |f: &mut Figure, a: P, b: P| {
            f.limb(
                to(a.0, a.1),
                to(b.0, b.1),
                3.0 * squash.x.max(0.8),
                2.6,
                bone,
            );
        };
        for side in [-1.0, 1.0] {
            limb(f, (side * 5.0, -22.0), (side * 9.0, -40.0));
            limb(f, (side * 9.0, -4.0), (side * 21.0, -14.0));
        }
        let (x, y) = to(0.0, -10.0);
        f.ball((x, y), 11.0 * squash.x, 15.0 * squash.y, bone);
        for k in 0..3 {
            let (a, b) = (
                to(-8.0, -4.0 - 6.0 * k as f32),
                to(8.0, -4.0 - 6.0 * k as f32),
            );
            f.mark(&[a, b], 2.2, INK);
        }
        let (x, y) = to(0.0, 4.0);
        f.ball((x, y), 13.0 * squash.x, 4.0, PINK);
        let (x, y) = to(0.0, 22.0);
        f.ball((x, y), 23.0 * squash.x, 20.0 * squash.y, bone);
        let (x, y) = to(-15.0, 39.0);
        f.ball((x, y), 7.0 * squash.x.max(0.8), 7.0, PINK);
        f.dot((x, y), 2.6, 2.6, GOLD);
        for k in 0..4 {
            let (x, y) = to(-7.5 + 5.0 * k as f32, 7.0);
            f.chip(&[(x - 2.0, y), (x + 2.0, y), (x, y - 5.0)], INK);
        }
    });
    let size = 6.6 * squash.min_element().clamp(0.86, 1.3);
    [-9.5, 9.5].map(|x| (to(x, 23.0), size)).into()
}

/// A mirror in a frame, with its middle at nothing.
fn mirror(f: &mut Figure, wide: f32, high: f32, frame: Color, squash: Vec2, lean: f32) -> Sitter {
    f.ball((0.0, 0.0), wide + 7.0, high + 7.0, frame);
    for (at, _) in round(12, wide + 7.0, high + 7.0) {
        f.chip(
            &[
                (at.x, at.y + 7.0),
                (at.x + 7.0, at.y),
                (at.x, at.y - 7.0),
                (at.x - 7.0, at.y),
            ],
            mix(frame, CREAM, 0.3),
        );
    }
    f.dot((0.0, 0.0), wide, high, hex(0x103c5c));
    f.dot(
        (-wide * 0.08, high * 0.06),
        wide * 0.86,
        high * 0.88,
        hex(0x2c7c9c),
    );
    f.mark(
        &[(-wide * 0.72, high * 0.1), (-wide * 0.3, high * 0.74)],
        5.0,
        hex(0xa0ecf4),
    );
    Sitter {
        eyes: reflection(f, squash, lean),
        mouth: None,
    }
}

pub fn plain_mirror(f: &mut Figure) -> Sitter {
    mirror(f, 46.0, 56.0, GOLD, vec2(1.15, 1.1), 0.0)
}

pub fn tall_mirror(f: &mut Figure) -> Sitter {
    mirror(f, 31.0, 63.0, hex(0xe85c9c), vec2(0.66, 1.34), 0.0)
}

pub fn wide_mirror(f: &mut Figure) -> Sitter {
    mirror(f, 78.0, 42.0, hex(0xff9c40), vec2(2.35, 0.78), 0.0)
}

pub fn leaning_mirror(f: &mut Figure) -> Sitter {
    mirror(f, 50.0, 56.0, hex(0x9c7cf8), vec2(1.0, 1.06), 0.42)
}

/// In this one she is upside down.
pub fn wrong_mirror(f: &mut Figure) -> Sitter {
    mirror(f, 46.0, 54.0, TEAL, vec2(1.1, -1.05), 0.0)
}

// --- the jungle house -----------------------------------------------------------------

pub fn toucan(f: &mut Figure) -> Sitter {
    f.rope(
        &[(-50.0, -34.0), (0.0, -38.0), (54.0, -32.0)],
        10.0,
        7.0,
        hex(0x9c5c30),
    );
    f.coat(
        &[(18.0, -10.0), (30.0, -62.0), (14.0, -66.0), (6.0, -20.0)],
        hex(0x302c50),
    );
    f.coat(
        &[
            (-14.0, 40.0),
            (8.0, 42.0),
            (24.0, 14.0),
            (22.0, -18.0),
            (4.0, -34.0),
            (-16.0, -22.0),
            (-24.0, 8.0),
        ],
        hex(0x3c3868),
    );
    f.patch(
        &[(-20.0, 24.0), (-2.0, 26.0), (-4.0, -4.0), (-20.0, -4.0)],
        CREAM,
    );
    f.coat(
        &[
            (-16.0, 38.0),
            (-48.0, 44.0),
            (-78.0, 28.0),
            (-84.0, 8.0),
            (-66.0, 16.0),
            (-18.0, 16.0),
        ],
        hex(0xff9c28),
    );
    f.patch(
        &[(-68.0, 30.0), (-82.0, 22.0), (-84.0, 8.0), (-70.0, 15.0)],
        INK,
    );
    f.mark(
        &[(-18.0, 26.0), (-50.0, 27.0), (-72.0, 20.0)],
        2.4,
        hex(0xb8401c),
    );
    f.dot((-5.0, 30.0), 11.0, 11.0, SKY);
    one_eye((-5.0, 30.0), 7.4)
}

/// It hangs from a branch, and is in no hurry.
pub fn sloth(f: &mut Figure) -> Sitter {
    f.rope(
        &[(-70.0, 50.0), (0.0, 56.0), (72.0, 48.0)],
        11.0,
        8.0,
        hex(0x8c5428),
    );
    let fur = hex(0xb89068);
    for (a, b) in [((-26.0, 6.0), (-36.0, 54.0)), ((30.0, 2.0), (40.0, 54.0))] {
        f.limb(a, b, 11.0, 7.0, fur);
        for dx in [-5.0, 0.0, 5.0] {
            f.rope(
                &[(b.0 + dx, b.1 + 4.0), (b.0 + dx, b.1 - 9.0)],
                3.0,
                2.0,
                CREAM,
            );
        }
    }
    f.coat(
        &[
            (-36.0, 14.0),
            (0.0, 4.0),
            (38.0, 12.0),
            (42.0, -14.0),
            (10.0, -34.0),
            (-30.0, -24.0),
        ],
        fur,
    );
    f.ball((-34.0, -8.0), 24.0, 22.0, mix(fur, CREAM, 0.3));
    for side in [-1.0, 1.0] {
        f.dot((-35.0 + side * 10.0, -5.0), 9.0, 7.0, hex(0x5c3c38));
    }
    f.dot((-35.0, -14.0), 4.4, 3.4, INK);
    face((-35.0, -5.0), 9.6, 5.4, 15.0)
}

pub fn tree_frog(f: &mut Figure) -> Sitter {
    let skin = hex(0x58d838);
    for side in [-1.0, 1.0] {
        f.limb((side * 20.0, 14.0), (side * 42.0, 24.0), 10.0, 7.0, skin);
        f.limb((side * 42.0, 24.0), (side * 34.0, 3.0), 7.0, 5.0, skin);
        for dx in [-8.0, 0.0, 8.0] {
            f.ball((side * 36.0 + dx, 3.0), 4.6, 4.0, hex(0xff8c30));
        }
        f.rope(&[(side * 13.0, 18.0), (side * 16.0, 3.0)], 8.0, 6.0, skin);
        f.ball((side * 17.0, 3.0), 6.0, 4.0, hex(0xff8c30));
    }
    f.coat(
        &whole(&[
            (0.0, 52.0),
            (24.0, 48.0),
            (32.0, 32.0),
            (26.0, 10.0),
            (0.0, 4.0),
        ]),
        skin,
    );
    f.patch(
        &whole(&[(0.0, 26.0), (18.0, 24.0), (16.0, 10.0), (0.0, 6.0)]),
        hex(0xe8ffa0),
    );
    for side in [-1.0, 1.0] {
        f.ball((side * 17.0, 52.0), 14.0, 14.0, skin);
        f.dot((side * 17.0, 53.0), 11.0, 11.0, hex(0xff3c4c));
    }
    face((0.0, 53.0), 17.0, 8.6, 20.0)
}

pub fn monkey(f: &mut Figure) -> Sitter {
    let fur = hex(0xa85830);
    f.rope(
        &[
            (16.0, 14.0),
            (44.0, 10.0),
            (54.0, 38.0),
            (40.0, 54.0),
            (32.0, 42.0),
        ],
        7.0,
        5.0,
        fur,
    );
    f.coat(
        &whole(&[
            (0.0, 58.0),
            (20.0, 48.0),
            (26.0, 16.0),
            (18.0, 0.0),
            (0.0, 0.0),
        ]),
        fur,
    );
    f.ball((0.0, 24.0), 14.0, 18.0, hex(0xf0c088));
    for side in [-1.0, 1.0] {
        f.limb((side * 18.0, 48.0), (side * 34.0, 30.0), 7.0, 6.0, fur);
        f.limb((side * 34.0, 30.0), (side * 11.0, 34.0), 6.0, 5.0, fur);
        f.ball((side * 17.0, 3.0), 13.0, 6.0, hex(0xf0c088));
        f.ball((side * 27.0, 80.0), 10.0, 11.0, fur);
        f.dot((side * 27.0, 80.0), 5.6, 6.6, hex(0xf0a088));
    }
    // It has found something.
    f.rope(&[(-12.0, 32.0), (0.0, 26.0), (13.0, 34.0)], 9.0, 6.0, GOLD);
    f.ball((0.0, 80.0), 27.0, 26.0, fur);
    f.patch(
        &whole(&[
            (0.0, 88.0),
            (12.0, 96.0),
            (22.0, 84.0),
            (18.0, 66.0),
            (0.0, 58.0),
        ]),
        hex(0xf0c088),
    );
    f.dot((0.0, 74.0), 4.4, 3.0, INK);
    face((0.0, 84.0), 9.4, 6.6, 18.0)
}

pub fn snake(f: &mut Figure) -> Sitter {
    let skin = hex(0xe8c830);
    let coil: Vec<P> = vec![
        (40.0, -56.0),
        (30.0, -34.0),
        (-26.0, -34.0),
        (-30.0, -8.0),
        (26.0, -4.0),
        (28.0, 22.0),
        (-18.0, 28.0),
        (-30.0, 48.0),
    ];
    f.rope(
        &[(-52.0, -20.0), (0.0, -18.0), (54.0, -14.0)],
        11.0,
        8.0,
        hex(0x8c5428),
    );
    f.rope(&coil, 6.0, 17.0, skin);
    for &(x, y) in &coil[1..7] {
        f.dot((x, y), 5.0, 5.0, hex(0xc8385c));
    }
    f.rope(
        &[(-56.0, 46.0), (-68.0, 42.0), (-76.0, 46.0)],
        3.0,
        2.0,
        hex(0xff4c5c),
    );
    f.coat(
        &[
            (-18.0, 62.0),
            (-40.0, 66.0),
            (-60.0, 52.0),
            (-58.0, 42.0),
            (-34.0, 38.0),
            (-18.0, 46.0),
        ],
        skin,
    );
    one_eye((-39.0, 55.0), 7.0)
}

pub fn chameleon(f: &mut Figure) -> Sitter {
    f.rope(
        &[(-60.0, -24.0), (0.0, -28.0), (62.0, -22.0)],
        10.0,
        7.0,
        hex(0x8c5428),
    );
    let curl: Vec<P> = (0..16)
        .map(|k| {
            let (turn, far) = (0.6 + k as f32 * 0.52, 21.0 - 1.2 * k as f32);
            (50.0 - far * turn.cos(), -4.0 + far * turn.sin())
        })
        .collect();
    f.rope(&curl, 9.0, 3.0, hex(0x28b8a0));
    for x in [-16.0, 16.0] {
        f.rope(
            &[(x, -2.0), (x - 8.0, -13.0), (x + 1.0, -24.0)],
            8.0,
            6.0,
            hex(0x28b8a0),
        );
    }
    f.coat(
        &[
            (-30.0, 6.0),
            (-14.0, 26.0),
            (14.0, 28.0),
            (36.0, 12.0),
            (32.0, -6.0),
            (0.0, -13.0),
            (-28.0, -8.0),
        ],
        hex(0x30c8a8),
    );
    for k in 0..4 {
        let x = -14.0 + 13.0 * k as f32;
        f.mark(
            &[(x, 21.0), (x + 4.0, 6.0), (x, -6.0)],
            5.0,
            [PINK, GOLD][k % 2],
        );
    }
    f.coat(
        &[
            (-24.0, 16.0),
            (-28.0, 38.0),
            (-42.0, 26.0),
            (-66.0, 8.0),
            (-58.0, -4.0),
            (-34.0, -8.0),
        ],
        hex(0x30c8a8),
    );
    f.mark(&[(-64.0, 3.0), (-46.0, 0.0), (-34.0, 3.0)], 2.2, INK);
    f.ball((-42.0, 14.0), 11.0, 11.0, GOLD);
    one_eye((-42.0, 14.0), 8.0)
}

// --- the robot room -------------------------------------------------------------------

/// A bolt at each of these places.
fn bolts(f: &mut Figure, at: &[P], paint: Color) {
    for &(x, y) in at {
        f.dot((x, y), 3.2, 3.2, paint);
    }
}

pub fn giant_robot(f: &mut Figure) -> Sitter {
    let (steel, dark) = (hex(0x68a8c8), hex(0x24405c));
    for side in [-1.0, 1.0] {
        f.block(
            &[
                (side * 172.0, 40.0),
                (side * 204.0, 30.0),
                (side * 204.0, -40.0),
                (side * 172.0, -50.0),
            ],
            hex(0xe07030),
        );
        f.rope(
            &[(side * 110.0, 112.0), (side * 130.0, 156.0)],
            9.0,
            6.0,
            steel,
        );
        f.ball((side * 131.0, 160.0), 13.0, 13.0, hex(0xff5c4c));
    }
    f.block(
        &whole(&[
            (0.0, 120.0),
            (150.0, 120.0),
            (174.0, 96.0),
            (174.0, -92.0),
            (140.0, -128.0),
            (0.0, -128.0),
        ]),
        steel,
    );
    f.chip(
        &whole(&[(0.0, 92.0), (146.0, 92.0), (146.0, -6.0), (0.0, -6.0)]),
        dark,
    );
    for side in [-1.0, 1.0] {
        f.dot((side * 96.0, 44.0), 40.0, 40.0, GOLD);
    }
    f.chip(
        &whole(&[(0.0, -44.0), (112.0, -44.0), (112.0, -92.0), (0.0, -92.0)]),
        dark,
    );
    for k in 0..9 {
        let x = -100.0 + 25.0 * k as f32;
        f.chip(
            &[
                (x - 9.0, -48.0),
                (x + 9.0, -48.0),
                (x + 9.0, -88.0),
                (x - 9.0, -88.0),
            ],
            [TEAL, hex(0xff9c40)][k % 2],
        );
    }
    bolts(
        f,
        &[
            (-160.0, 104.0),
            (160.0, 104.0),
            (-160.0, -24.0),
            (160.0, -24.0),
            (-140.0, -112.0),
            (140.0, -112.0),
        ],
        dark,
    );
    face((0.0, 44.0), 96.0, 27.0, 0.0).silent()
}

impl Sitter {
    /// The same, without a mouth.
    fn silent(self) -> Self {
        Self {
            mouth: None,
            ..self
        }
    }
}

pub fn box_robot(f: &mut Figure) -> Sitter {
    let (tin, red) = (hex(0xe06838), hex(0x40c8d8));
    for side in [-1.0, 1.0] {
        f.block(
            &[
                (side * 6.0, 0.0),
                (side * 24.0, 0.0),
                (side * 20.0, 22.0),
                (side * 8.0, 22.0),
            ],
            red,
        );
        f.rope(
            &[
                (side * 26.0, 56.0),
                (side * 44.0, 46.0),
                (side * 42.0, 24.0),
            ],
            8.0,
            7.0,
            red,
        );
        f.ball((side * 42.0, 22.0), 8.0, 8.0, GOLD);
    }
    f.block(
        &whole(&[(0.0, 66.0), (28.0, 66.0), (28.0, 20.0), (0.0, 20.0)]),
        tin,
    );
    f.chip(
        &whole(&[(0.0, 56.0), (17.0, 56.0), (17.0, 36.0), (0.0, 36.0)]),
        hex(0x24405c),
    );
    f.mark(
        &[
            (-14.0, 44.0),
            (-6.0, 44.0),
            (-2.0, 53.0),
            (3.0, 39.0),
            (7.0, 46.0),
            (14.0, 46.0),
        ],
        2.4,
        hex(0x70ff9c),
    );
    bolts(f, &[(-9.0, 28.0), (0.0, 28.0), (9.0, 28.0)], GOLD);
    f.block(
        &whole(&[(0.0, 74.0), (9.0, 74.0), (9.0, 64.0), (0.0, 64.0)]),
        red,
    );
    f.rope(&[(0.0, 104.0), (0.0, 122.0)], 4.0, 3.0, red);
    f.ball((0.0, 124.0), 6.0, 6.0, hex(0xff4c5c));
    f.block(
        &whole(&[(0.0, 108.0), (30.0, 108.0), (30.0, 72.0), (0.0, 72.0)]),
        tin,
    );
    face((0.0, 93.0), 13.0, 8.4, 14.0)
}

/// One wheel, one eye, and very sure of itself.
pub fn wheel_robot(f: &mut Figure) -> Sitter {
    f.ball((0.0, 17.0), 17.0, 17.0, hex(0x38405c));
    f.dot((0.0, 17.0), 7.0, 7.0, GOLD);
    f.block(
        &whole(&[(0.0, 46.0), (7.0, 46.0), (10.0, 18.0), (0.0, 18.0)]),
        hex(0x9cb8c8),
    );
    f.rope(
        &[(-22.0, 70.0), (-46.0, 80.0), (-54.0, 100.0)],
        7.0,
        6.0,
        hex(0x9cb8c8),
    );
    f.rope(
        &[(22.0, 66.0), (44.0, 54.0), (52.0, 66.0)],
        7.0,
        6.0,
        hex(0x9cb8c8),
    );
    for (x, y) in [(-55.0, 104.0), (53.0, 70.0)] {
        f.ball((x, y), 8.0, 8.0, PINK);
    }
    f.ball((0.0, 74.0), 34.0, 32.0, hex(0xf0c040));
    f.patch(
        &whole(&[(0.0, 54.0), (20.0, 56.0), (12.0, 46.0), (0.0, 44.0)]),
        hex(0xb8641c),
    );
    f.dot((0.0, 80.0), 20.0, 20.0, hex(0x24405c));
    f.rope(&[(8.0, 104.0), (18.0, 120.0)], 3.4, 3.0, hex(0x9cb8c8));
    f.ball((19.0, 122.0), 5.0, 5.0, TEAL);
    one_eye((0.0, 80.0), 14.0)
}

pub fn robot_dog(f: &mut Figure) -> Sitter {
    let (tin, joint) = (hex(0x58c0a8), hex(0xffa040));
    f.rope(&[(34.0, 44.0), (48.0, 58.0), (44.0, 72.0)], 5.0, 4.0, joint);
    f.ball((44.0, 74.0), 5.0, 5.0, hex(0xff5c4c));
    for x in [-26.0, -12.0, 18.0, 32.0] {
        f.block(
            &[
                (x - 5.0, 0.0),
                (x + 5.0, 0.0),
                (x + 4.0, 26.0),
                (x - 4.0, 26.0),
            ],
            joint,
        );
    }
    f.block(
        &[(-32.0, 24.0), (38.0, 24.0), (38.0, 50.0), (-32.0, 50.0)],
        tin,
    );
    bolts(
        f,
        &[(-22.0, 42.0), (28.0, 42.0), (-22.0, 31.0), (28.0, 31.0)],
        hex(0x185c58),
    );
    f.block(
        &[
            (-60.0, 42.0),
            (-24.0, 42.0),
            (-20.0, 80.0),
            (-46.0, 80.0),
            (-62.0, 62.0),
        ],
        tin,
    );
    f.block(
        &[(-28.0, 78.0), (-20.0, 98.0), (-12.0, 74.0), (-20.0, 62.0)],
        joint,
    );
    f.ball((-61.0, 60.0), 6.0, 5.0, INK);
    f.mark(&[(-58.0, 50.0), (-40.0, 48.0), (-28.0, 52.0)], 3.0, INK);
    one_eye((-39.0, 67.0), 8.4)
}

pub fn drone(f: &mut Figure) -> Sitter {
    for side in [-1.0, 1.0] {
        f.rope(
            &[(side * 20.0, 4.0), (side * 48.0, 16.0)],
            6.0,
            5.0,
            hex(0x9cb8c8),
        );
        f.ball((side * 50.0, 24.0), 26.0, 3.6, hex(0xc8f0f8));
        f.block(
            &[
                (side * 46.0, 14.0),
                (side * 54.0, 14.0),
                (side * 53.0, 26.0),
                (side * 47.0, 26.0),
            ],
            hex(0xff9c40),
        );
    }
    f.ball((0.0, 0.0), 27.0, 21.0, hex(0xb05cd0));
    f.dot((0.0, 1.0), 20.0, 13.0, hex(0x24405c));
    face((0.0, 2.0), 9.6, 7.0, 0.0).silent()
}

// --- the haunted library --------------------------------------------------------------

pub fn ghost(f: &mut Figure) -> Sitter {
    f.coat(
        &[
            (0.0, 56.0),
            (24.0, 48.0),
            (34.0, 20.0),
            (52.0, 16.0),
            (52.0, 4.0),
            (34.0, 0.0),
            (32.0, -26.0),
            (44.0, -52.0),
            (22.0, -42.0),
            (8.0, -56.0),
            (-6.0, -42.0),
            (-24.0, -54.0),
            (-28.0, -26.0),
            (-34.0, -2.0),
            (-54.0, 6.0),
            (-52.0, 18.0),
            (-34.0, 22.0),
            (-24.0, 48.0),
        ],
        hex(0xb8f8d0),
    );
    for side in [-1.0, 1.0] {
        f.dot((side * 19.0, 14.0), 6.0, 4.0, hex(0x68d8a8));
    }
    face((0.0, 26.0), 11.0, 8.4, 20.0)
}

/// A ghost behind a book, which it reads from the inside.
pub fn reader(f: &mut Figure) -> Sitter {
    let eyes = ghost(f);
    f.block(
        &[
            (-34.0, -4.0),
            (0.0, -12.0),
            (34.0, -4.0),
            (34.0, -40.0),
            (0.0, -48.0),
            (-34.0, -40.0),
        ],
        hex(0xc83c5c),
    );
    f.mark(&[(0.0, -12.0), (0.0, -47.0)], 3.0, GOLD);
    f.dot((17.0, -26.0), 6.0, 6.0, GOLD);
    eyes.silent()
}

/// It bites.
pub fn biting_book(f: &mut Figure) -> Sitter {
    let cover = hex(0xa838a0);
    f.block(
        &[(-44.0, 0.0), (42.0, 0.0), (48.0, 12.0), (-44.0, 12.0)],
        cover,
    );
    f.block(
        &[(-40.0, 12.0), (44.0, 12.0), (42.0, 20.0), (-38.0, 20.0)],
        CREAM,
    );
    f.rope(
        &[(-30.0, 18.0), (-60.0, 10.0), (-74.0, 18.0)],
        9.0,
        6.0,
        hex(0xff4c6c),
    );
    f.turned((44.0, 16.0), -0.42, |f| {
        f.block(
            &[(-88.0, 6.0), (0.0, 4.0), (0.0, 14.0), (-86.0, 16.0)],
            CREAM,
        );
        f.block(
            &[(-92.0, 14.0), (6.0, 12.0), (6.0, 30.0), (-90.0, 32.0)],
            cover,
        );
        for k in 0..6 {
            let x = -84.0 + 13.0 * k as f32;
            f.block(&[(x, 7.0), (x + 10.0, 7.0), (x + 5.0, -7.0)], IVORY);
        }
    });
    for k in 0..5 {
        let x = -38.0 + 14.0 * k as f32;
        f.block(&[(x, 19.0), (x + 10.0, 19.0), (x + 5.0, 31.0)], IVORY);
    }
    let eyes = [(-20.0, 72.0), (6.0, 61.0)];
    for (x, y) in eyes {
        f.ball((x, y), 14.0, 14.0, cover);
    }
    Sitter {
        eyes: eyes.map(|at| (at, 9.0)).into(),
        mouth: None,
    }
}

pub fn candle(f: &mut Figure) -> Sitter {
    f.coat(
        &whole(&[
            (0.0, 14.0),
            (28.0, 12.0),
            (32.0, 4.0),
            (24.0, 0.0),
            (0.0, 0.0),
        ]),
        GOLD,
    );
    f.rope(&[(28.0, 8.0), (44.0, 16.0), (30.0, 24.0)], 5.0, 4.0, GOLD);
    f.block(
        &whole(&[(0.0, 74.0), (17.0, 74.0), (18.0, 12.0), (0.0, 12.0)]),
        hex(0xf8e8c0),
    );
    f.rope(&[(-17.0, 73.0), (-19.0, 52.0)], 8.0, 9.0, hex(0xf8e8c0));
    f.rope(&[(13.0, 73.0), (16.0, 40.0)], 7.0, 8.0, hex(0xf8e8c0));
    f.rope(&[(0.0, 74.0), (1.0, 84.0)], 3.0, 3.0, INK);
    f.coat(
        &[
            (-10.0, 90.0),
            (-5.0, 104.0),
            (3.0, 124.0),
            (9.0, 104.0),
            (11.0, 90.0),
            (0.0, 80.0),
        ],
        hex(0xff9428),
    );
    f.patch(
        &[(-5.0, 90.0), (1.0, 108.0), (6.0, 90.0), (0.0, 83.0)],
        hex(0xfff0a0),
    );
    face((0.0, 54.0), 8.0, 6.0, 15.0)
}

pub fn owl(f: &mut Figure) -> Sitter {
    let down = hex(0xb87850);
    f.block(
        &whole(&[(0.0, 10.0), (30.0, 10.0), (34.0, 0.0), (0.0, 0.0)]),
        hex(0x6c3440),
    );
    f.coat(
        &whole(&[
            (0.0, 88.0),
            (24.0, 82.0),
            (34.0, 48.0),
            (24.0, 14.0),
            (0.0, 9.0),
        ]),
        down,
    );
    f.patch(
        &whole(&[(0.0, 50.0), (18.0, 48.0), (16.0, 20.0), (0.0, 14.0)]),
        hex(0xf0d0a0),
    );
    for (x, y) in [
        (-8.0, 40.0),
        (0.0, 34.0),
        (8.0, 40.0),
        (-5.0, 26.0),
        (5.0, 26.0),
    ] {
        f.mark(&[(x - 3.0, y), (x, y - 4.0), (x + 3.0, y)], 2.0, down);
    }
    for side in [-1.0, 1.0] {
        f.coat(
            &[
                (side * 24.0, 60.0),
                (side * 42.0, 44.0),
                (side * 32.0, 14.0),
                (side * 22.0, 30.0),
            ],
            mix(down, INK, 0.3),
        );
        f.block(
            &[
                (side * 8.0, 82.0),
                (side * 28.0, 102.0),
                (side * 27.0, 74.0),
            ],
            down,
        );
        f.dot((side * 14.0, 68.0), 15.0, 15.0, hex(0xf0d0a0));
        f.rope(&[(side * 8.0, 11.0), (side * 9.0, 5.0)], 9.0, 6.0, GOLD);
    }
    // It wears spectacles, on the end of its beak.
    f.coat(&whole(&[(0.0, 64.0), (5.0, 58.0), (0.0, 48.0)]), GOLD);
    face((0.0, 68.0), 14.0, 10.0, 0.0).silent()
}

/// An armchair which has been sat on long enough.
pub fn armchair(f: &mut Figure) -> Sitter {
    let cloth = hex(0x2c8c78);
    for x in [-36.0, 36.0] {
        f.block(
            &[
                (x - 5.0, 0.0),
                (x + 5.0, 0.0),
                (x + 7.0, 12.0),
                (x - 7.0, 12.0),
            ],
            GOLD,
        );
    }
    f.coat(
        &whole(&[
            (0.0, 104.0),
            (26.0, 100.0),
            (40.0, 82.0),
            (38.0, 40.0),
            (34.0, 12.0),
            (0.0, 12.0),
        ]),
        cloth,
    );
    for (x, y) in [(-14.0, 92.0), (14.0, 92.0), (0.0, 97.0)] {
        f.dot((x, y), 2.6, 2.6, GOLD);
    }
    f.coat(
        &whole(&[(0.0, 40.0), (30.0, 38.0), (32.0, 22.0), (0.0, 20.0)]),
        hex(0xe85c78),
    );
    for side in [-1.0, 1.0] {
        f.coat(
            &[
                (side * 30.0, 12.0),
                (side * 52.0, 12.0),
                (side * 56.0, 46.0),
                (side * 42.0, 56.0),
                (side * 30.0, 46.0),
            ],
            cloth,
        );
        f.dot((side * 43.0, 44.0), 6.0, 6.0, mix(cloth, INK, 0.4));
    }
    face((0.0, 74.0), 13.0, 8.6, 22.0)
}

// --- the volcano hall -----------------------------------------------------------------

/// Only its face. The mountain is on the wall.
pub fn mountain(f: &mut Figure) -> Sitter {
    for side in [-1.0, 1.0] {
        f.coat(
            &[
                (side * 18.0, 30.0),
                (side * 50.0, 44.0),
                (side * 78.0, 30.0),
                (side * 50.0, 32.0),
            ],
            hex(0x5c1c3c),
        );
        f.dot((side * 46.0, 8.0), 25.0, 23.0, hex(0x3c1030));
    }
    f.coat(
        &[
            (-52.0, -44.0),
            (-24.0, -34.0),
            (0.0, -38.0),
            (26.0, -34.0),
            (54.0, -44.0),
            (34.0, -72.0),
            (0.0, -80.0),
            (-34.0, -72.0),
        ],
        hex(0x3c1030),
    );
    f.patch(
        &[
            (-40.0, -50.0),
            (0.0, -46.0),
            (42.0, -50.0),
            (26.0, -68.0),
            (0.0, -73.0),
            (-26.0, -68.0),
        ],
        hex(0xffa030),
    );
    face((0.0, 8.0), 46.0, 18.0, 0.0).silent()
}

/// A piece of the mountain, on its way up, and delighted.
pub fn lava_bomb(f: &mut Figure) -> Sitter {
    f.coat(
        &[
            (-14.0, 20.0),
            (6.0, 62.0),
            (18.0, 38.0),
            (32.0, 54.0),
            (34.0, 8.0),
        ],
        hex(0xffb030),
    );
    f.coat(
        &[
            (-6.0, 20.0),
            (8.0, 46.0),
            (18.0, 28.0),
            (26.0, 38.0),
            (26.0, 6.0),
        ],
        hex(0xfff0a0),
    );
    f.coat(
        &[
            (-30.0, 14.0),
            (-6.0, 32.0),
            (24.0, 24.0),
            (34.0, -4.0),
            (18.0, -30.0),
            (-14.0, -32.0),
            (-36.0, -12.0),
        ],
        hex(0x8c3840),
    );
    for line in [
        [(-30.0, -4.0), (-18.0, -16.0), (-20.0, -29.0)],
        [(28.0, 12.0), (18.0, 2.0), (26.0, -12.0)],
        [(-4.0, 29.0), (2.0, 21.0), (12.0, 25.0)],
    ] {
        f.mark(&line, 4.4, hex(0xffa030));
    }
    face((-1.0, 3.0), 11.0, 8.0, 18.0)
}

pub fn fire_lizard(f: &mut Figure) -> Sitter {
    let skin = hex(0xff7428);
    f.rope(
        &[(30.0, 16.0), (56.0, 12.0), (72.0, 28.0), (60.0, 42.0)],
        16.0,
        3.0,
        skin,
    );
    for x in [-14.0, 24.0] {
        f.rope(
            &[(x, 16.0), (x - 9.0, 8.0), (x - 4.0, 2.0)],
            9.0,
            7.0,
            mix(skin, INK, 0.3),
        );
    }
    for k in 0..6 {
        let x = -16.0 + 10.0 * k as f32;
        f.coat(
            &[
                (x - 6.0, 24.0),
                (x + 4.0, 46.0 - 2.0 * k as f32),
                (x + 7.0, 22.0),
            ],
            GOLD,
        );
    }
    f.coat(
        &[
            (-26.0, 26.0),
            (0.0, 33.0),
            (34.0, 24.0),
            (36.0, 10.0),
            (0.0, 5.0),
            (-26.0, 9.0),
        ],
        skin,
    );
    f.coat(
        &[
            (-22.0, 40.0),
            (-44.0, 42.0),
            (-68.0, 26.0),
            (-66.0, 13.0),
            (-36.0, 9.0),
            (-20.0, 18.0),
        ],
        skin,
    );
    f.mark(&[(-66.0, 18.0), (-48.0, 18.0), (-34.0, 23.0)], 2.4, INK);
    for (x, y) in [(-6.0, 20.0), (8.0, 16.0), (22.0, 17.0)] {
        f.dot((x, y), 4.0, 3.4, hex(0x8c1c3c));
    }
    one_eye((-42.0, 32.0), 8.0)
}

/// Columns of basalt, as a volcano leaves them.
pub fn columns(f: &mut Figure) -> Sitter {
    let rock = hex(0x7c60a0);
    for (k, (x, high)) in [
        (-40.0, 58.0),
        (42.0, 70.0),
        (-20.0, 92.0),
        (22.0, 104.0),
        (0.0, 82.0),
    ]
    .into_iter()
    .enumerate()
    {
        let paint = mix(rock, INK, 0.08 * (4 - k) as f32);
        f.block(
            &[
                (x - 12.0, 0.0),
                (x + 12.0, 0.0),
                (x + 12.0, high),
                (x + 4.0, high + 6.0),
                (x - 8.0, high + 5.0),
                (x - 12.0, high),
            ],
            paint,
        );
        f.chip(
            &[
                (x - 10.0, high),
                (x - 7.0, high + 4.0),
                (x + 4.0, high + 5.0),
                (x + 10.0, high),
                (x, high - 3.0),
            ],
            mix(paint, CREAM, 0.35),
        );
    }
    face((0.0, 60.0), 9.0, 7.4, 17.0)
}

pub fn smoke(f: &mut Figure) -> Sitter {
    let puff = hex(0xb088a8);
    for (x, y, r) in [
        (-40.0, -6.0, 22.0),
        (40.0, -8.0, 22.0),
        (-22.0, 18.0, 25.0),
        (22.0, 20.0, 25.0),
        (0.0, 32.0, 20.0),
        (-14.0, -16.0, 24.0),
        (16.0, -16.0, 24.0),
    ] {
        f.ball((x, y), r, r * 0.9, puff);
    }
    f.dot((0.0, 4.0), 30.0, 24.0, mix(puff, CREAM, 0.12));
    face((0.0, 9.0), 12.0, 8.0, 19.0)
}

// --- the great dome -------------------------------------------------------------------

/// He holds up the roof, and would like somebody else to have a turn.
pub fn atlas(f: &mut Figure) -> Sitter {
    let stone = hex(0xe8dcc0);
    f.block(
        &whole(&[(0.0, 14.0), (30.0, 14.0), (36.0, 0.0), (0.0, 0.0)]),
        GOLD,
    );
    for side in [-1.0, 1.0] {
        f.limb((side * 9.0, 50.0), (side * 13.0, 16.0), 11.0, 8.0, stone);
        f.limb((side * 24.0, 84.0), (side * 42.0, 100.0), 10.0, 8.0, stone);
        f.limb((side * 42.0, 100.0), (side * 34.0, 128.0), 8.0, 7.0, stone);
    }
    f.coat(
        &whole(&[
            (0.0, 92.0),
            (28.0, 90.0),
            (24.0, 62.0),
            (18.0, 42.0),
            (0.0, 38.0),
        ]),
        stone,
    );
    f.coat(
        &[
            (-21.0, 56.0),
            (20.0, 60.0),
            (24.0, 34.0),
            (6.0, 28.0),
            (-20.0, 34.0),
        ],
        hex(0x4870d8),
    );
    f.block(
        &whole(&[(0.0, 144.0), (62.0, 144.0), (54.0, 128.0), (0.0, 128.0)]),
        GOLD,
    );
    f.ball((0.0, 107.0), 18.0, 19.0, stone);
    for (x, y) in [(-12.0, 97.0), (-4.0, 92.0), (5.0, 92.0), (13.0, 97.0)] {
        f.ball((x, y), 7.0, 7.0, mix(stone, CREAM, 0.6));
    }
    face((0.0, 111.0), 7.6, 5.6, 14.0)
}

pub fn telescope(f: &mut Figure) -> Sitter {
    for x in [-26.0, 0.0, 26.0] {
        f.rope(&[(0.0, 58.0), (x, 0.0)], 6.0, 5.0, hex(0xa05c38));
    }
    f.turned((0.0, 66.0), -0.5, |f| {
        f.block(
            &[(20.0, -9.0), (54.0, -7.0), (54.0, 7.0), (20.0, 9.0)],
            hex(0xb87828),
        );
        f.block(
            &[(-20.0, -13.0), (26.0, -11.0), (26.0, 11.0), (-20.0, 13.0)],
            GOLD,
        );
        f.block(
            &[(-58.0, -20.0), (-16.0, -17.0), (-16.0, 17.0), (-58.0, 20.0)],
            hex(0x4c68d0),
        );
        f.block(
            &[(-64.0, -23.0), (-54.0, -23.0), (-54.0, 23.0), (-64.0, 23.0)],
            GOLD,
        );
    });
    f.ball((-49.0, 93.0), 17.0, 20.0, CREAM);
    one_eye((-49.0, 93.0), 14.0)
}

/// A bear made of stars.
pub fn star_bear(f: &mut Figure) -> Sitter {
    let night = hex(0x3c5ce0);
    f.coat(
        &[
            (-52.0, 30.0),
            (-34.0, 44.0),
            (-14.0, 30.0),
            (24.0, 34.0),
            (52.0, 20.0),
            (60.0, -6.0),
            (54.0, -42.0),
            (36.0, -42.0),
            (30.0, -14.0),
            (-6.0, -14.0),
            (-12.0, -42.0),
            (-30.0, -42.0),
            (-34.0, -4.0),
            (-64.0, 4.0),
            (-68.0, 16.0),
        ],
        night,
    );
    f.ball((-34.0, 42.0), 8.0, 8.0, night);
    let stars = [
        (-64.0, 11.0),
        (-36.0, 40.0),
        (-12.0, 24.0),
        (22.0, 28.0),
        (52.0, 12.0),
        (46.0, -34.0),
        (32.0, -8.0),
        (-8.0, -8.0),
        (-22.0, -34.0),
    ];
    f.mark(&stars, 1.8, hex(0xb0c8ff));
    for (x, y) in stars {
        f.chip(
            &[(x, y + 7.0), (x + 2.4, y), (x, y - 7.0), (x - 2.4, y)],
            CREAM,
        );
        f.chip(
            &[(x + 7.0, y), (x, y + 2.4), (x - 7.0, y), (x, y - 2.4)],
            CREAM,
        );
    }
    one_eye((-45.0, 20.0), 6.6)
}

pub fn chandelier(f: &mut Figure) -> Sitter {
    f.rope(&[(0.0, 88.0), (0.0, 34.0)], 5.0, 5.0, GOLD);
    for (long, y) in [(66.0, 8.0), (38.0, 0.0)] {
        for side in [-1.0, 1.0] {
            f.rope(
                &[
                    (0.0, y - 4.0),
                    (side * long * 0.5, y - 20.0),
                    (side * long, y + 4.0),
                ],
                6.0,
                5.0,
                GOLD,
            );
            let x = side * long;
            f.block(
                &[
                    (x - 5.0, y + 4.0),
                    (x + 5.0, y + 4.0),
                    (x + 4.0, y + 22.0),
                    (x - 4.0, y + 22.0),
                ],
                CREAM,
            );
            f.coat(
                &[
                    (x - 6.0, y + 28.0),
                    (x, y + 46.0),
                    (x + 6.0, y + 28.0),
                    (x, y + 21.0),
                ],
                hex(0xffb038),
            );
        }
    }
    for x in [-44.0, -20.0, 20.0, 44.0] {
        f.coat(
            &[(x, -14.0), (x + 4.0, -26.0), (x, -34.0), (x - 4.0, -26.0)],
            hex(0xa8e8ff),
        );
    }
    f.ball((0.0, 6.0), 26.0, 26.0, GOLD);
    f.coat(
        &whole(&[(0.0, -18.0), (8.0, -24.0), (0.0, -44.0)]),
        hex(0xa8e8ff),
    );
    face((0.0, 10.0), 9.6, 7.4, 16.0)
}

pub fn globe(f: &mut Figure) -> Sitter {
    f.coat(
        &whole(&[
            (0.0, 16.0),
            (8.0, 14.0),
            (26.0, 4.0),
            (24.0, 0.0),
            (0.0, 0.0),
        ]),
        hex(0xa05c38),
    );
    f.rope(&arc((0.0, 60.0), 45.0, 45.0), 5.0, 5.0, GOLD);
    f.ball((0.0, 58.0), 39.0, 39.0, hex(0x2c94d8));
    for land in [
        &[(-30.0, 78.0), (-12.0, 90.0), (-6.0, 78.0), (-20.0, 68.0)][..],
        &[(8.0, 34.0), (22.0, 44.0), (28.0, 34.0), (14.0, 24.0)],
        &[(14.0, 86.0), (30.0, 78.0), (36.0, 62.0), (24.0, 72.0)],
        &[(-34.0, 46.0), (-22.0, 42.0), (-20.0, 28.0), (-30.0, 34.0)],
    ] {
        f.patch(land, hex(0x58c868));
    }
    face((0.0, 62.0), 13.0, 9.0, 21.0)
}

pub fn comet(f: &mut Figure) -> Sitter {
    for (y, long, paint) in [
        (12.0, 96.0, VIOLET),
        (-10.0, 84.0, PINK),
        (1.0, 118.0, TEAL),
    ] {
        f.coat(
            &[
                (0.0, y + 11.0),
                (long * 0.6, y + 13.0),
                (long, y + 18.0),
                (long * 0.7, y),
                (0.0, y - 11.0),
            ],
            paint,
        );
    }
    f.ball((0.0, 0.0), 25.0, 25.0, hex(0xfff0b0));
    face((-4.0, 4.0), 9.0, 7.0, 14.0)
}
