//! The eight skeletons, each in the seven parts that a hall hides.
//!
//! Each faces right and stands on a floor at 0. `metre` is how many units of the drawing the
//! real animal needs for a metre, so that whoever stands beside it is the right size: the length
//! of the drawing along the spine, from snout to tail tip, over the length that Wikipedia gives.

use macroquad::prelude::Color;

use super::bones::{
    FAR, FAR_HORN, HOLLOW, HORN, Leg, TOOTH, along, backbone, bone, claw, ribs, teeth, upward,
};
use super::kit::{Brush, IVORY, P};
use crate::museum_night::Part;
use crate::shared::ink::{fade, hex, mix};

pub struct Skeleton {
    pub metre: f32,
    /// The left and right ends, and the top.
    pub reach: (f32, f32, f32),
    /// Draws a part, or what is on the far side of it.
    pub draw: fn(&mut Brush, Part, bool),
}

/// The order that the parts are painted in. Those marked are the far legs.
pub const LAYERS: [(Part, bool); 9] = [
    (Part::FrontLegs, true),
    (Part::BackLegs, true),
    (Part::Tail, false),
    (Part::Ribs, false),
    (Part::Back, false),
    (Part::Neck, false),
    (Part::BackLegs, false),
    (Part::Skull, false),
    (Part::FrontLegs, false),
];

/// In the order of the halls.
pub const SKELETONS: [Skeleton; 8] = [
    Skeleton {
        // 8.5 m long.
        metre: 106.9,
        reach: (-450.0, 425.0, 350.0),
        draw: triceratops,
    },
    Skeleton {
        // 7 m long.
        metre: 116.4,
        reach: (-455.0, 368.0, 385.0),
        draw: stegosaurus,
    },
    Skeleton {
        // 1.8 m long.
        metre: 506.8,
        reach: (-445.0, 410.0, 385.0),
        draw: velociraptor,
    },
    Skeleton {
        // 10 m long.
        metre: 85.6,
        reach: (-460.0, 345.0, 405.0),
        draw: iguanodon,
    },
    Skeleton {
        // 7 m long.
        metre: 121.7,
        reach: (-475.0, 350.0, 250.0),
        draw: ankylosaurus,
    },
    Skeleton {
        // 14 m long.
        metre: 67.9,
        reach: (-475.0, 440.0, 330.0),
        draw: spinosaurus,
    },
    Skeleton {
        // 26 m long.
        metre: 44.0,
        reach: (-620.0, 480.0, 310.0),
        draw: diplodocus,
    },
    Skeleton {
        // 12.4 m long.
        metre: 70.4,
        reach: (-440.0, 385.0, 375.0),
        draw: tyrannosaurus,
    },
];

/// A bump of a curve: nothing at both ends, and 1 in the middle.
fn hump(t: f32) -> f32 {
    (t * std::f32::consts::PI).sin().max(0.0)
}

fn none(_: f32) -> f32 {
    0.0
}

/// Ribs on both sides, and those on the far side first.
fn cage(brush: &mut Brush, path: &[P], count: usize, long: impl Fn(f32) -> f32 + Copy, wide: f32) {
    let off: Vec<P> = path.iter().map(|&(x, y)| (x + wide * 1.1, y)).collect();
    if brush.scale() > 0.35 {
        ribs(brush, &off, count, |t| long(t) * 0.94, wide, FAR);
    }
    ribs(brush, path, count, long, wide, IVORY);
}

/// The shoulder blade.
fn blade(brush: &mut Brush, low: P, high: P, wide: f32) {
    let (x, y) = (high.0 - low.0, high.1 - low.1);
    let long = x.hypot(y);
    let (u, v) = (-y / long * wide, x / long * wide);
    let at = |t: f32, side: f32| (low.0 + x * t + u * side, low.1 + y * t + v * side);
    brush.form(
        &[
            at(-0.14, 0.2),
            at(0.0, 0.62),
            at(0.2, 0.34),
            at(0.6, 0.3),
            at(1.0, 0.6),
            at(1.05, 0.0),
            at(1.0, -0.56),
            at(0.6, -0.28),
            at(0.2, -0.36),
            at(0.02, -0.7),
            at(-0.16, -0.4),
        ],
        IVORY,
    );
}

/// The hips: a broad blade over the leg's socket, and two bones that hang from it.
fn hips(brush: &mut Brush, at: P, wide: f32, high: f32, pubis: P, ischium: P) {
    let (x, y) = at;
    bone(
        brush,
        (x + wide * 0.1, y),
        (x + pubis.0, y + pubis.1),
        high * 0.34,
        IVORY,
    );
    bone(
        brush,
        (x - wide * 0.1, y),
        (x + ischium.0, y + ischium.1),
        high * 0.3,
        IVORY,
    );
    brush.form(
        &[
            (x - wide * 0.2, y - high * 0.16),
            (x - wide * 0.36, y + high * 0.36),
            (x - wide * 0.56, y + high * 0.62),
            (x - wide * 0.3, y + high),
            (x + wide * 0.16, y + high * 1.04),
            (x + wide * 0.56, y + high * 0.74),
            (x + wide * 0.4, y + high * 0.4),
            (x + wide * 0.2, y - high * 0.16),
        ],
        IVORY,
    );
    brush.dot((x, y + high * 0.1), high * 0.17, high * 0.17, HOLLOW);
}

fn hole(brush: &mut Brush, points: &[P]) {
    brush.patch(points, HOLLOW);
}

/// A horn that bends, from its foot by way of its middle to its tip.
fn horn(brush: &mut Brush, points: [P; 3], wide: f32, colour: Color) {
    brush.tube(&points, wide, 1.0, colour);
}

fn triceratops(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [
        (150.0, 222.0),
        (60.0, 250.0),
        (-40.0, 262.0),
        (-150.0, 250.0),
    ];
    match part {
        Part::Skull => {
            horn(
                brush,
                [(322.0, 226.0), (366.0, 262.0), (420.0, 276.0)],
                24.0,
                FAR_HORN,
            );
            // The frill is solid bone, with bony knobs round its edge.
            let rim: [P; 7] = [
                (238.0, 128.0),
                (186.0, 158.0),
                (142.0, 206.0),
                (118.0, 262.0),
                (128.0, 312.0),
                (170.0, 334.0),
                (222.0, 326.0),
            ];
            for (_, at, way) in along(&rim, 12) {
                let (foot, tip) = (way * 13.0, at - upward(way) * 15.0);
                brush.block(
                    &[
                        (at.x - foot.x, at.y - foot.y),
                        (at.x + foot.x, at.y + foot.y),
                        (tip.x, tip.y),
                    ],
                    HORN,
                );
            }
            let mut frill = rim.to_vec();
            frill.extend([
                (270.0, 298.0),
                (308.0, 252.0),
                (312.0, 200.0),
                (286.0, 140.0),
            ]);
            brush.form(&frill, IVORY);
            let groove = mix(IVORY, hex(0x9c78b8), 0.4);
            for end in [
                (166.0, 212.0),
                (146.0, 258.0),
                (156.0, 300.0),
                (192.0, 312.0),
                (234.0, 300.0),
            ] {
                let near = (
                    278.0 + (end.0 - 278.0) * 0.36,
                    214.0 + (end.1 - 214.0) * 0.36,
                );
                brush.line(&[near, end], 3.0, 7.0, groove);
            }
            // The lower jaw, with a beak of its own.
            brush.form(
                &[
                    (256.0, 146.0),
                    (270.0, 118.0),
                    (310.0, 96.0),
                    (356.0, 84.0),
                    (392.0, 92.0),
                    (408.0, 108.0),
                    (366.0, 112.0),
                    (318.0, 124.0),
                    (276.0, 152.0),
                ],
                IVORY,
            );
            // The face, which ends in a beak like a parrot's.
            brush.form(
                &[
                    (270.0, 196.0),
                    (292.0, 236.0),
                    (322.0, 236.0),
                    (350.0, 210.0),
                    (384.0, 190.0),
                    (408.0, 160.0),
                    (418.0, 126.0),
                    (412.0, 100.0),
                    (396.0, 118.0),
                    (362.0, 124.0),
                    (320.0, 134.0),
                    (290.0, 144.0),
                    (270.0, 118.0),
                    (258.0, 146.0),
                ],
                IVORY,
            );
            brush.patch(
                &[
                    (392.0, 176.0),
                    (408.0, 160.0),
                    (418.0, 126.0),
                    (412.0, 100.0),
                    (396.0, 119.0),
                    (390.0, 140.0),
                ],
                HORN,
            );
            hole(
                brush,
                &[
                    (360.0, 176.0),
                    (380.0, 172.0),
                    (390.0, 152.0),
                    (374.0, 142.0),
                    (358.0, 156.0),
                ],
            );
            brush.oval((308.0, 200.0), 17.0, 16.0, mix(IVORY, HOLLOW, 0.3));
            brush.dot((308.0, 199.0), 12.0, 11.5, HOLLOW);
            hole(
                brush,
                &[
                    (278.0, 172.0),
                    (292.0, 178.0),
                    (296.0, 162.0),
                    (282.0, 156.0),
                ],
            );
            brush.line(
                &[(316.0, 146.0), (352.0, 135.0), (386.0, 128.0)],
                3.0,
                2.0,
                HOLLOW,
            );
            // Three horns: a short one on the nose, and two long ones over the eyes.
            horn(
                brush,
                [(368.0, 192.0), (384.0, 214.0), (390.0, 240.0)],
                25.0,
                HORN,
            );
            horn(
                brush,
                [(302.0, 228.0), (330.0, 284.0), (392.0, 322.0)],
                31.0,
                HORN,
            );
        }
        Part::Neck => backbone(
            brush,
            &[(246.0, 196.0), (200.0, 206.0), (146.0, 222.0)],
            7,
            (30.0, 30.0),
            |_| 20.0,
            none,
        ),
        Part::Back => backbone(
            brush,
            &BACK,
            14,
            (27.0, 27.0),
            |t| 24.0 + 12.0 * hump(t),
            none,
        ),
        Part::Ribs => cage(
            brush,
            &BACK,
            13,
            |t| 74.0 + 84.0 * hump(0.12 + t * 0.72),
            9.5,
        ),
        Part::FrontLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (128.0 + x, 160.0),
                    (92.0 + x, 98.0),
                    (120.0 + x + step, 34.0),
                    (130.0 + x + step, 13.0),
                ],
                wide: (36.0, 15.0),
                toes: (4, 25.0, 0.45),
            };
            if far {
                leg(34.0, 16.0).draw(brush, true);
            } else {
                blade(brush, (136.0, 158.0), (54.0, 236.0), 25.0);
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::BackLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (-136.0 + x, 206.0),
                    (-92.0 + x, 122.0),
                    (-126.0 + x + step, 40.0),
                    (-112.0 + x + step, 15.0),
                ],
                wide: (42.0, 16.0),
                toes: (4, 30.0, 0.45),
            };
            if far {
                leg(34.0, 10.0).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-136.0, 206.0),
                    122.0,
                    54.0,
                    (66.0, -26.0),
                    (-74.0, -64.0),
                );
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::Tail => backbone(
            brush,
            &[
                (-158.0, 246.0),
                (-240.0, 222.0),
                (-330.0, 178.0),
                (-445.0, 134.0),
            ],
            22,
            (26.0, 6.0),
            |t| 26.0 * (1.0 - t),
            |t| 28.0 * (1.0 - t),
        ),
    }
}

/// A plate from a Stegosaurus's back, standing up from its foot.
fn plate(brush: &mut Brush, at: P, tilt: f32, high: f32, colour: Color) {
    let wide = high * 0.46;
    brush.turned(at, tilt, |brush| {
        brush.form(
            &[
                (-wide * 0.42, -high * 0.05),
                (-wide * 0.92, high * 0.36),
                (-wide * 0.62, high * 0.7),
                (0.0, high * 1.02),
                (wide * 0.62, high * 0.68),
                (wide * 0.92, high * 0.34),
                (wide * 0.42, -high * 0.05),
            ],
            colour,
        );
        let groove = mix(colour, HOLLOW, 0.25);
        for x in [-0.45, 0.0, 0.45] {
            brush.line(
                &[(x * wide * 0.3, high * 0.1), (x * wide, high * 0.6)],
                high * 0.035,
                high * 0.015,
                groove,
            );
        }
    });
}

/// Two rows of plates along a stretch of the back, and those in the far row first.
fn plates(brush: &mut Brush, path: &[P], count: usize, high: impl Fn(f32) -> f32, lift: f32) {
    for far in [true, false] {
        for (k, (t, at, way)) in along(path, count).into_iter().enumerate() {
            if (k % 2 == 0) == far {
                continue;
            }
            let at = at + upward(way) * lift;
            let tilt = -way.y.atan2(-way.x);
            let colour = if far { FAR_HORN } else { HORN };
            plate(brush, (at.x, at.y), tilt, high(t), colour);
        }
    }
}

fn stegosaurus(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 5] = [
        (164.0, 158.0),
        (110.0, 204.0),
        (30.0, 240.0),
        (-50.0, 252.0),
        (-118.0, 240.0),
    ];
    const NECK: [P; 4] = [
        (298.0, 116.0),
        (252.0, 122.0),
        (208.0, 134.0),
        (160.0, 160.0),
    ];
    const TAIL: [P; 5] = [
        (-126.0, 236.0),
        (-200.0, 206.0),
        (-270.0, 180.0),
        (-340.0, 168.0),
        (-396.0, 170.0),
    ];
    match part {
        Part::Skull => {
            // Small, long and low, with a beak.
            brush.form(
                &[
                    (290.0, 104.0),
                    (300.0, 90.0),
                    (330.0, 82.0),
                    (356.0, 82.0),
                    (362.0, 90.0),
                    (330.0, 96.0),
                    (302.0, 106.0),
                ],
                IVORY,
            );
            brush.form(
                &[
                    (284.0, 118.0),
                    (292.0, 132.0),
                    (314.0, 132.0),
                    (340.0, 118.0),
                    (362.0, 104.0),
                    (367.0, 90.0),
                    (356.0, 92.0),
                    (326.0, 100.0),
                    (300.0, 106.0),
                    (288.0, 98.0),
                ],
                IVORY,
            );
            brush.patch(
                &[(352.0, 111.0), (362.0, 104.0), (367.0, 89.0), (354.0, 92.0)],
                HORN,
            );
            brush.dot((311.0, 119.0), 7.0, 6.5, HOLLOW);
            brush.dot((344.0, 106.0), 5.0, 3.4, HOLLOW);
            brush.dot((294.0, 116.0), 3.6, 5.0, HOLLOW);
        }
        Part::Neck => {
            plates(brush, &NECK, 6, |t| 26.0 + 36.0 * t, 16.0);
            backbone(brush, &NECK, 10, (15.0, 24.0), |_| 8.0, none);
        }
        Part::Back => {
            plates(brush, &BACK, 9, |t| 78.0 + 50.0 * hump(0.1 + 0.7 * t), 24.0);
            backbone(brush, &BACK, 16, (24.0, 26.0), |_| 24.0, none);
        }
        Part::Ribs => cage(
            brush,
            &BACK[..4],
            13,
            |t| 62.0 + 78.0 * hump(0.1 + t * 0.75),
            8.5,
        ),
        Part::FrontLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (150.0 + x, 122.0),
                    (116.0 + x, 76.0),
                    (138.0 + x + step, 24.0),
                    (146.0 + x + step, 10.0),
                ],
                wide: (32.0, 13.0),
                toes: (4, 20.0, 0.5),
            };
            if far {
                leg(30.0, 12.0).draw(brush, true);
            } else {
                blade(brush, (156.0, 118.0), (92.0, 184.0), 24.0);
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::BackLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (-84.0 + x, 206.0),
                    (-50.0 + x, 102.0),
                    (-78.0 + x + step, 30.0),
                    (-68.0 + x + step, 12.0),
                ],
                wide: (38.0, 15.0),
                toes: (3, 26.0, 0.45),
            };
            if far {
                leg(38.0, 14.0).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-84.0, 206.0),
                    118.0,
                    42.0,
                    (76.0, -36.0),
                    (-62.0, -54.0),
                );
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::Tail => {
            for (x, y, tip) in [
                (-344.0, 170.0, (-352.0, 268.0)),
                (-378.0, 172.0, (-418.0, 256.0)),
            ] {
                let bend = ((x + tip.0) / 2.0 + 4.0, (y + tip.1) / 2.0);
                horn(brush, [(x, y), bend, tip], 17.0, FAR_HORN);
            }
            plates(brush, &TAIL[..4], 6, |t| 92.0 - 58.0 * t, 20.0);
            backbone(
                brush,
                &TAIL,
                24,
                (25.0, 9.0),
                |t| 20.0 * (1.0 - t),
                |t| 26.0 * (1.0 - t),
            );
            // The four spikes, which are called a thagomizer.
            for (x, y, tip) in [
                (-360.0, 164.0, (-388.0, 248.0)),
                (-390.0, 166.0, (-452.0, 220.0)),
            ] {
                let bend = ((x + tip.0) / 2.0 + 5.0, (y + tip.1) / 2.0 - 3.0);
                horn(brush, [(x, y), bend, tip], 20.0, HORN);
            }
        }
    }
}

fn velociraptor(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [
        (166.0, 250.0),
        (110.0, 262.0),
        (50.0, 262.0),
        (-20.0, 250.0),
    ];
    match part {
        Part::Skull => {
            // The lower jaw hangs open a little.
            brush.form(
                &[
                    (276.0, 322.0),
                    (292.0, 304.0),
                    (330.0, 288.0),
                    (378.0, 286.0),
                    (398.0, 294.0),
                    (394.0, 302.0),
                    (340.0, 304.0),
                    (300.0, 326.0),
                ],
                IVORY,
            );
            teeth(brush, &[(392.0, 301.0), (344.0, 303.0)], 8, |_| -7.0, 5.0);
            // Long and low, and hollow along the top, so that the snout turns up.
            brush.form(
                &[
                    (262.0, 344.0),
                    (264.0, 364.0),
                    (284.0, 376.0),
                    (308.0, 370.0),
                    (334.0, 352.0),
                    (362.0, 346.0),
                    (388.0, 350.0),
                    (406.0, 346.0),
                    (410.0, 330.0),
                    (398.0, 320.0),
                    (350.0, 318.0),
                    (308.0, 326.0),
                    (282.0, 318.0),
                    (270.0, 326.0),
                ],
                IVORY,
            );
            teeth(
                brush,
                &[(402.0, 322.0), (350.0, 319.0), (322.0, 323.0)],
                11,
                |t| 11.0 - 4.0 * t,
                6.0,
            );
            hole(
                brush,
                &[
                    (296.0, 362.0),
                    (308.0, 358.0),
                    (312.0, 346.0),
                    (302.0, 338.0),
                    (290.0, 344.0),
                    (287.0, 355.0),
                ],
            );
            hole(
                brush,
                &[
                    (322.0, 350.0),
                    (344.0, 341.0),
                    (342.0, 329.0),
                    (318.0, 334.0),
                ],
            );
            brush.dot((356.0, 335.0), 5.0, 4.0, HOLLOW);
            brush.dot((391.0, 339.0), 7.0, 3.6, HOLLOW);
            hole(
                brush,
                &[
                    (272.0, 356.0),
                    (281.0, 360.0),
                    (280.0, 338.0),
                    (272.0, 340.0),
                ],
            );
        }
        Part::Neck => backbone(
            brush,
            &[
                (264.0, 348.0),
                (240.0, 336.0),
                (232.0, 300.0),
                (216.0, 262.0),
                (170.0, 250.0),
            ],
            10,
            (15.0, 20.0),
            |_| 8.0,
            none,
        ),
        Part::Back => backbone(brush, &BACK, 13, (18.0, 18.0), |_| 17.0, none),
        Part::Ribs => {
            cage(
                brush,
                &BACK[..3],
                11,
                |t| 62.0 + 34.0 * hump(0.1 + t * 0.7),
                6.0,
            );
            brush.form(
                &[
                    (176.0, 196.0),
                    (164.0, 176.0),
                    (110.0, 164.0),
                    (118.0, 178.0),
                    (156.0, 196.0),
                ],
                IVORY,
            );
        }
        Part::FrontLegs => {
            let arm = |brush: &mut Brush, x: f32, y: f32, bones: Color, claws: Color| {
                let (elbow, wrist) = ((128.0 + x, 166.0 + y), (196.0 + x, 190.0 + y));
                for (tip, thick) in [
                    ((262.0, 196.0), 9.0),
                    ((272.0, 168.0), 10.0),
                    ((248.0, 146.0), 8.0),
                ] {
                    let knuckle = (
                        wrist.0 + (tip.0 - 196.0) * 0.52,
                        wrist.1 + (tip.1 - 190.0) * 0.36,
                    );
                    let end = (tip.0 + x, tip.1 + y);
                    bone(brush, wrist, knuckle, thick, bones);
                    bone(brush, knuckle, end, thick * 0.9, bones);
                    claw(brush, end, (end.0 + 20.0, end.1 - 24.0), 9.0, 6.0, claws);
                }
                bone(brush, elbow, wrist, 13.0, bones);
                bone(brush, (168.0 + x, 222.0 + y), elbow, 17.0, bones);
            };
            if far {
                arm(brush, 22.0, 26.0, FAR, FAR_HORN);
            } else {
                blade(brush, (174.0, 220.0), (100.0, 244.0), 13.0);
                arm(brush, 0.0, 0.0, IVORY, HORN);
            }
        }
        Part::BackLegs => {
            let leg = |brush: &mut Brush, joints: [P; 4], far: bool| {
                Leg {
                    joints,
                    wide: (24.0, 11.0),
                    toes: (2, 58.0, 0.38),
                }
                .draw(brush, far);
                // The famous claw is held up off the ground, to keep it sharp.
                let (bones, claws) = if far { (FAR, FAR_HORN) } else { (IVORY, HORN) };
                let (x, y) = joints[3];
                bone(brush, (x, y + 8.0), (x + 25.0, y + 34.0), 13.0, bones);
                brush.form(
                    &[
                        (x + 16.0, y + 38.0),
                        (x + 32.0, y + 50.0),
                        (x + 52.0, y + 42.0),
                        (x + 60.0, y + 8.0),
                        (x + 44.0, y + 26.0),
                        (x + 28.0, y + 28.0),
                    ],
                    claws,
                );
            };
            if far {
                leg(
                    brush,
                    [(2.0, 220.0), (82.0, 156.0), (28.0, 74.0), (74.0, 12.0)],
                    true,
                );
            } else {
                hips(
                    brush,
                    (-14.0, 220.0),
                    84.0,
                    38.0,
                    (-14.0, -78.0),
                    (-58.0, -52.0),
                );
                leg(
                    brush,
                    [(-14.0, 220.0), (44.0, 146.0), (-54.0, 88.0), (-34.0, 12.0)],
                    false,
                );
            }
        }
        Part::Tail => {
            // Held out stiff by long, thin rods of bone.
            const TAIL: [P; 4] = [
                (-28.0, 248.0),
                (-150.0, 254.0),
                (-300.0, 262.0),
                (-440.0, 276.0),
            ];
            backbone(
                brush,
                &TAIL,
                24,
                (17.0, 6.0),
                |t| 14.0 * (1.0 - t * 1.6).max(0.0),
                |t| 18.0 * (1.0 - t * 1.3).max(0.0),
            );
            for (from, to, off) in [(-130.0, -436.0, 7.0), (-170.0, -430.0, -7.0)] {
                brush.tube(
                    &[
                        (from, 253.0 + off * 1.3),
                        ((from + to) / 2.0, 262.0 + off),
                        (to, 276.0 + off * 0.4),
                    ],
                    4.5,
                    2.5,
                    mix(IVORY, HORN, 0.4),
                );
            }
        }
    }
}

fn iguanodon(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [(140.0, 290.0), (70.0, 296.0), (0.0, 280.0), (-86.0, 250.0)];
    match part {
        Part::Skull => {
            brush.form(
                &[
                    (222.0, 342.0),
                    (232.0, 318.0),
                    (270.0, 298.0),
                    (316.0, 286.0),
                    (334.0, 290.0),
                    (330.0, 302.0),
                    (276.0, 316.0),
                    (238.0, 348.0),
                ],
                IVORY,
            );
            teeth(brush, &[(306.0, 316.0), (262.0, 330.0)], 9, |_| 8.0, 6.0);
            // A long face, rather like a horse's, with a beak at the end.
            brush.form(
                &[
                    (208.0, 354.0),
                    (208.0, 384.0),
                    (228.0, 398.0),
                    (258.0, 394.0),
                    (292.0, 370.0),
                    (326.0, 348.0),
                    (344.0, 322.0),
                    (342.0, 296.0),
                    (328.0, 308.0),
                    (292.0, 322.0),
                    (252.0, 336.0),
                    (232.0, 330.0),
                    (220.0, 332.0),
                ],
                IVORY,
            );
            brush.patch(
                &[
                    (330.0, 340.0),
                    (344.0, 322.0),
                    (342.0, 295.0),
                    (327.0, 309.0),
                ],
                HORN,
            );
            brush.dot((246.0, 370.0), 12.0, 11.0, HOLLOW);
            hole(
                brush,
                &[
                    (222.0, 374.0),
                    (230.0, 376.0),
                    (232.0, 352.0),
                    (222.0, 350.0),
                ],
            );
            hole(
                brush,
                &[
                    (300.0, 350.0),
                    (322.0, 338.0),
                    (326.0, 322.0),
                    (306.0, 330.0),
                ],
            );
        }
        Part::Neck => backbone(
            brush,
            &[
                (214.0, 362.0),
                (192.0, 334.0),
                (172.0, 306.0),
                (142.0, 290.0),
            ],
            8,
            (21.0, 26.0),
            |_| 12.0,
            none,
        ),
        Part::Back => backbone(
            brush,
            &BACK,
            15,
            (25.0, 26.0),
            |t| 28.0 + 8.0 * hump(t),
            none,
        ),
        Part::Ribs => cage(
            brush,
            &BACK[..3],
            13,
            |t| 76.0 + 52.0 * hump(0.1 + t * 0.72),
            8.5,
        ),
        Part::FrontLegs => {
            let arm = |brush: &mut Brush, points: [P; 3], thumb: P, bones: Color, claws: Color| {
                let [shoulder, elbow, wrist] = points;
                for (k, spread) in [-9.0, 0.0, 9.0].into_iter().enumerate() {
                    let (x, y) = wrist;
                    let knuckle = (x + 26.0 + spread * 0.3, y - 16.0 + spread * 0.7);
                    let tip = (
                        x + 50.0 + spread * 0.2,
                        y - 44.0 + spread * 0.9 + 3.0 * k as f32,
                    );
                    bone(brush, wrist, knuckle, 14.0, bones);
                    bone(brush, knuckle, tip, 12.0, bones);
                    claw(brush, tip, (tip.0 + 6.0, tip.1 - 17.0), 12.0, 1.0, claws);
                }
                bone(brush, elbow, wrist, 24.0, bones);
                bone(brush, shoulder, elbow, 30.0, bones);
                // The thumb is a great spike.
                let (x, y) = wrist;
                brush.form(
                    &[
                        (x - 6.0, y + 6.0),
                        (x + 8.0, y + 30.0),
                        (x + thumb.0, y + thumb.1),
                        (x + 24.0, y + 18.0),
                        (x + 18.0, y - 4.0),
                    ],
                    claws,
                );
            };
            if far {
                arm(
                    brush,
                    [(158.0, 234.0), (142.0, 168.0), (218.0, 206.0)],
                    (40.0, 66.0),
                    FAR,
                    FAR_HORN,
                );
            } else {
                blade(brush, (138.0, 234.0), (58.0, 284.0), 24.0);
                arm(
                    brush,
                    [(132.0, 232.0), (94.0, 162.0), (164.0, 138.0)],
                    (42.0, 64.0),
                    IVORY,
                    HORN,
                );
            }
        }
        Part::BackLegs => {
            let leg = |joints: [P; 4]| Leg {
                joints,
                wide: (44.0, 18.0),
                toes: (3, 46.0, 0.38),
            };
            if far {
                leg([(-60.0, 222.0), (24.0, 142.0), (-24.0, 54.0), (4.0, 16.0)]).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-82.0, 220.0),
                    140.0,
                    46.0,
                    (84.0, -34.0),
                    (-84.0, -72.0),
                );
                leg([
                    (-82.0, 220.0),
                    (-30.0, 128.0),
                    (-104.0, 58.0),
                    (-84.0, 16.0),
                ])
                .draw(brush, false);
            }
        }
        Part::Tail => backbone(
            brush,
            &[
                (-96.0, 246.0),
                (-200.0, 222.0),
                (-320.0, 204.0),
                (-455.0, 196.0),
            ],
            27,
            (25.0, 7.0),
            |t| 34.0 * (1.0 - t),
            |t| 38.0 * (1.0 - t),
        ),
    }
}

/// A keeled plate of armour, lying flat on the skin.
fn scute(brush: &mut Brush, at: P, wide: f32, high: f32, colour: Color) {
    let (x, y) = at;
    brush.block(
        &[
            (x - wide, y - high * 0.1),
            (x - wide * 0.55, y + high * 0.8),
            (x + wide * 0.4, y + high),
            (x + wide, y + high * 0.1),
            (x + wide * 0.5, y - high * 0.9),
            (x - wide * 0.5, y - high * 0.9),
        ],
        colour,
    );
    brush.mark(
        &[
            (x - wide * 0.8, y),
            (x + wide * 0.1, y + high * 0.6),
            (x + wide * 0.8, y + high * 0.1),
        ],
        mix(colour, TOOTH, 0.55),
    );
}

fn ankylosaurus(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [
        (190.0, 166.0),
        (90.0, 194.0),
        (-20.0, 200.0),
        (-140.0, 182.0),
    ];
    const TAIL: [P; 4] = [
        (-148.0, 178.0),
        (-240.0, 146.0),
        (-330.0, 122.0),
        (-440.0, 116.0),
    ];
    match part {
        Part::Skull => {
            brush.form(
                &[
                    (250.0, 122.0),
                    (262.0, 98.0),
                    (300.0, 84.0),
                    (336.0, 82.0),
                    (344.0, 92.0),
                    (300.0, 104.0),
                    (270.0, 124.0),
                ],
                IVORY,
            );
            // Broad, low and armoured, with a horn at each back corner.
            brush.form(
                &[
                    (240.0, 146.0),
                    (258.0, 180.0),
                    (292.0, 184.0),
                    (324.0, 164.0),
                    (346.0, 138.0),
                    (350.0, 112.0),
                    (340.0, 98.0),
                    (308.0, 106.0),
                    (276.0, 116.0),
                    (250.0, 124.0),
                ],
                IVORY,
            );
            for (points, tint) in [
                (
                    [
                        (262.0, 176.0),
                        (290.0, 180.0),
                        (286.0, 162.0),
                        (264.0, 158.0),
                    ],
                    0.5,
                ),
                (
                    [
                        (294.0, 179.0),
                        (318.0, 164.0),
                        (306.0, 150.0),
                        (290.0, 160.0),
                    ],
                    0.7,
                ),
                (
                    [
                        (322.0, 161.0),
                        (340.0, 140.0),
                        (328.0, 132.0),
                        (310.0, 148.0),
                    ],
                    0.5,
                ),
            ] {
                brush.mark(&points, mix(IVORY, HORN, tint));
            }
            brush.block(&[(266.0, 180.0), (252.0, 158.0), (212.0, 192.0)], HORN);
            brush.block(&[(276.0, 124.0), (250.0, 132.0), (240.0, 92.0)], HORN);
            brush.dot((296.0, 146.0), 10.0, 7.5, HOLLOW);
            brush.dot((334.0, 122.0), 7.0, 5.0, HOLLOW);
            brush.mark(
                &[
                    (338.0, 114.0),
                    (350.0, 114.0),
                    (346.0, 101.0),
                    (339.0, 97.0),
                    (328.0, 101.0),
                ],
                HORN,
            );
        }
        Part::Neck => {
            const NECK: [P; 3] = [(250.0, 146.0), (222.0, 154.0), (188.0, 164.0)];
            backbone(brush, &NECK, 6, (22.0, 26.0), |_| 8.0, none);
            // Two half rings of armour.
            for (x, y) in [(232.0, 176.0), (200.0, 188.0)] {
                scute(brush, (x, y), 17.0, 13.0, HORN);
                scute(brush, (x - 8.0, y - 32.0), 14.0, 12.0, HORN);
            }
        }
        Part::Back => {
            backbone(brush, &BACK, 15, (24.0, 24.0), |_| 14.0, none);
            // Rows of armour: spikes along the top, and flat plates down the side.
            for (_, at, way) in along(&BACK, 9) {
                let foot = at + upward(way) * 20.0;
                brush.block(
                    &[
                        (foot.x + 17.0, foot.y - 5.0),
                        (foot.x - 17.0, foot.y - 5.0),
                        (foot.x - 15.0, foot.y + 27.0),
                    ],
                    HORN,
                );
            }
            for (row, count) in [(0, 10), (1, 9), (2, 8)] {
                for (t, at, way) in along(&BACK, count) {
                    let down = 18.0 + 29.0 * row as f32;
                    let at = at - upward(way) * down;
                    scute(
                        brush,
                        (at.x + 8.0 * row as f32, at.y),
                        17.0 + 3.0 * hump(t),
                        13.0,
                        mix(HORN, hex(0xd07858), 0.3 * row as f32),
                    );
                }
            }
        }
        Part::Ribs => cage(
            brush,
            &BACK,
            13,
            |t| 74.0 + 52.0 * hump(0.08 + t * 0.8),
            9.0,
        ),
        Part::FrontLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (160.0 + x, 116.0),
                    (130.0 + x, 70.0),
                    (152.0 + x + step, 24.0),
                    (160.0 + x + step, 10.0),
                ],
                wide: (36.0, 13.0),
                toes: (4, 20.0, 0.5),
            };
            if far {
                leg(28.0, 14.0).draw(brush, true);
            } else {
                blade(brush, (166.0, 114.0), (106.0, 156.0), 24.0);
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::BackLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (-116.0 + x, 146.0),
                    (-82.0 + x, 80.0),
                    (-108.0 + x + step, 26.0),
                    (-98.0 + x + step, 11.0),
                ],
                wide: (38.0, 14.0),
                toes: (3, 25.0, 0.48),
            };
            if far {
                leg(30.0, 12.0).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-116.0, 146.0),
                    116.0,
                    34.0,
                    (40.0, -24.0),
                    (-52.0, -44.0),
                );
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::Tail => {
            backbone(
                brush,
                &TAIL,
                20,
                (24.0, 13.0),
                |t| 9.0 * (1.0 - t),
                |t| 18.0 * (1.0 - t),
            );
            for (t, at, way) in along(&TAIL[..3], 6) {
                let foot = at + upward(way) * 12.0;
                let high = 26.0 - 12.0 * t;
                brush.block(
                    &[
                        (foot.x + 14.0, foot.y - 3.0),
                        (foot.x - 14.0, foot.y - 3.0),
                        (foot.x - 14.0, foot.y + high),
                    ],
                    HORN,
                );
            }
            // The club: knobs of bone grown together, on a handle that does not bend.
            brush.tube(
                &[(-330.0, 122.0), (-430.0, 116.0)],
                20.0,
                22.0,
                mix(IVORY, HORN, 0.35),
            );
            brush.oval((-438.0, 136.0), 32.0, 22.0, FAR_HORN);
            brush.oval((-464.0, 118.0), 18.0, 17.0, HORN);
            brush.oval((-428.0, 108.0), 40.0, 29.0, HORN);
        }
    }
}

/// The skin that was stretched between the spines, as faint as glass.
fn sail(brush: &mut Brush, path: &[P], high: impl Fn(f32) -> f32, below: impl Fn(f32) -> f32) {
    let places = along(path, 22);
    let edge = |up: bool| {
        places
            .iter()
            .map(move |&(t, at, way)| (t, at, upward(way) * if up { 1.0 } else { -1.0 }, way))
    };
    let mut points: Vec<P> = edge(true)
        .map(|(t, at, up, way)| at + up * high(t) + way * high(t) * 0.3)
        .map(|at| (at.x, at.y))
        .collect();
    points.extend(
        edge(false)
            .rev()
            .map(|(t, at, down, way)| at + down * below(t) + way * below(t) * 0.3)
            .map(|at| (at.x, at.y)),
    );
    brush.mark(&points, fade(hex(0x30d8c0), 0.34));
}

fn spinosaurus(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 5] = [
        (150.0, 186.0),
        (90.0, 196.0),
        (20.0, 194.0),
        (-50.0, 180.0),
        (-110.0, 166.0),
    ];
    match part {
        Part::Skull => {
            // Long and narrow as a crocodile's.
            brush.form(
                &[
                    (268.0, 240.0),
                    (280.0, 216.0),
                    (330.0, 192.0),
                    (392.0, 174.0),
                    (424.0, 172.0),
                    (430.0, 184.0),
                    (396.0, 192.0),
                    (336.0, 212.0),
                    (288.0, 242.0),
                ],
                IVORY,
            );
            teeth(
                brush,
                &[(426.0, 185.0), (396.0, 192.0), (326.0, 217.0)],
                13,
                |t| -11.0 + 4.0 * t,
                5.5,
            );
            brush.form(
                &[
                    (258.0, 254.0),
                    (260.0, 278.0),
                    (278.0, 290.0),
                    (300.0, 292.0),
                    (314.0, 278.0),
                    (350.0, 252.0),
                    (396.0, 228.0),
                    (430.0, 218.0),
                    (440.0, 204.0),
                    (432.0, 192.0),
                    (416.0, 196.0),
                    (404.0, 208.0),
                    (384.0, 206.0),
                    (340.0, 222.0),
                    (300.0, 242.0),
                    (276.0, 236.0),
                ],
                IVORY,
            );
            teeth(
                brush,
                &[
                    (434.0, 194.0),
                    (412.0, 201.0),
                    (384.0, 207.0),
                    (320.0, 232.0),
                ],
                16,
                |t| if t < 0.3 { 17.0 } else { 13.0 - 5.0 * t },
                6.5,
            );
            // A little crest over the eyes, and nostrils a long way back.
            brush.block(
                &[
                    (298.0, 290.0),
                    (314.0, 300.0),
                    (350.0, 254.0),
                    (326.0, 268.0),
                ],
                HORN,
            );
            brush.dot((294.0, 272.0), 9.5, 10.5, HOLLOW);
            hole(
                brush,
                &[
                    (312.0, 264.0),
                    (338.0, 248.0),
                    (336.0, 236.0),
                    (310.0, 248.0),
                ],
            );
            brush.dot((358.0, 237.0), 9.0, 4.0, HOLLOW);
            hole(
                brush,
                &[
                    (266.0, 270.0),
                    (276.0, 274.0),
                    (278.0, 250.0),
                    (268.0, 250.0),
                ],
            );
        }
        Part::Neck => backbone(
            brush,
            &[
                (264.0, 262.0),
                (238.0, 250.0),
                (216.0, 220.0),
                (186.0, 196.0),
                (152.0, 186.0),
            ],
            10,
            (18.0, 22.0),
            |t| 9.0 + 10.0 * t,
            none,
        ),
        Part::Back => {
            let high = |t: f32| 24.0 + 108.0 * hump(0.06 + t * 0.84).powf(0.7);
            sail(brush, &BACK, |t| high(t) + 9.0, |_| 0.0);
            backbone(brush, &BACK, 17, (22.0, 22.0), high, none);
        }
        Part::Ribs => cage(
            brush,
            &BACK[..4],
            13,
            |t| 66.0 + 36.0 * hump(0.1 + t * 0.7),
            7.5,
        ),
        Part::FrontLegs => {
            let arm = |brush: &mut Brush, x: f32, y: f32, bones: Color, claws: Color| {
                let (elbow, wrist) = ((122.0 + x, 96.0 + y), (174.0 + x, 58.0 + y));
                for (tip, thick, long) in [
                    ((202.0, 60.0), 13.0, 34.0),
                    ((206.0, 40.0), 11.0, 26.0),
                    ((196.0, 26.0), 10.0, 20.0),
                ] {
                    let end = (tip.0 + x, tip.1 + y);
                    bone(brush, wrist, end, thick, bones);
                    claw(
                        brush,
                        end,
                        (end.0 + long * 0.8, end.1 - long * 0.7),
                        12.0,
                        7.0,
                        claws,
                    );
                }
                bone(brush, elbow, wrist, 18.0, bones);
                bone(brush, (150.0 + x, 144.0 + y), elbow, 23.0, bones);
            };
            if far {
                arm(brush, 20.0, 14.0, FAR, FAR_HORN);
            } else {
                blade(brush, (158.0, 142.0), (84.0, 178.0), 17.0);
                arm(brush, 0.0, 0.0, IVORY, HORN);
            }
        }
        Part::BackLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (-104.0 + x, 142.0),
                    (-68.0 + x, 88.0),
                    (-112.0 + x + step, 38.0),
                    (-92.0 + x + step, 10.0),
                ],
                wide: (24.0, 11.0),
                toes: (4, 36.0, 0.42),
            };
            if far {
                leg(34.0, 18.0).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-104.0, 142.0),
                    84.0,
                    32.0,
                    (30.0, -44.0),
                    (-50.0, -40.0),
                );
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::Tail => {
            // Deep and flat, like a paddle or a newt's tail.
            const TAIL: [P; 4] = [
                (-118.0, 164.0),
                (-230.0, 156.0),
                (-350.0, 152.0),
                (-470.0, 158.0),
            ];
            let high = |t: f32| 18.0 + 52.0 * hump(0.12 + t * 0.8);
            let low = |t: f32| 14.0 + 26.0 * hump(0.14 + t * 0.78);
            sail(brush, &TAIL, |t| high(t) + 10.0, |t| low(t) + 8.0);
            backbone(brush, &TAIL, 30, (20.0, 5.0), high, low);
        }
    }
}

fn diplodocus(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [(80.0, 172.0), (30.0, 190.0), (-20.0, 194.0), (-84.0, 182.0)];
    match part {
        Part::Skull => {
            brush.form(
                &[
                    (440.0, 262.0),
                    (450.0, 252.0),
                    (474.0, 248.0),
                    (478.0, 255.0),
                    (456.0, 264.0),
                ],
                IVORY,
            );
            // Small, with a flat snout and a few thin teeth right at the front.
            brush.form(
                &[
                    (430.0, 280.0),
                    (436.0, 294.0),
                    (450.0, 297.0),
                    (466.0, 284.0),
                    (482.0, 268.0),
                    (481.0, 256.0),
                    (460.0, 262.0),
                    (442.0, 264.0),
                ],
                IVORY,
            );
            teeth(brush, &[(481.0, 257.0), (468.0, 260.0)], 5, |_| 8.0, 2.6);
            brush.dot((448.0, 281.0), 5.0, 5.0, HOLLOW);
            brush.dot((455.0, 291.0), 3.0, 2.0, HOLLOW);
            brush.dot((463.0, 274.0), 3.4, 2.6, HOLLOW);
        }
        Part::Neck => backbone(
            brush,
            &[
                (434.0, 284.0),
                (360.0, 262.0),
                (260.0, 222.0),
                (160.0, 186.0),
                (84.0, 172.0),
            ],
            15,
            (10.0, 22.0),
            |t| 4.0 + 12.0 * t,
            none,
        ),
        Part::Back => backbone(brush, &BACK, 11, (20.0, 20.0), |t| 17.0 + 13.0 * t, none),
        Part::Ribs => cage(
            brush,
            &BACK,
            10,
            |t| 56.0 + 40.0 * hump(0.14 + t * 0.7),
            6.5,
        ),
        Part::FrontLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (72.0 + x, 126.0),
                    (56.0 + x, 74.0),
                    (66.0 + x + step, 26.0),
                    (68.0 + x + step, 8.0),
                ],
                wide: (23.0, 9.0),
                toes: (3, 12.0, 0.5),
            };
            if far {
                leg(22.0, 10.0).draw(brush, true);
            } else {
                blade(brush, (76.0, 124.0), (36.0, 172.0), 16.0);
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::BackLegs => {
            let leg = |x: f32, step: f32| Leg {
                joints: [
                    (-76.0 + x, 162.0),
                    (-58.0 + x, 88.0),
                    (-74.0 + x + step, 24.0),
                    (-70.0 + x + step, 9.0),
                ],
                wide: (27.0, 10.0),
                toes: (3, 17.0, 0.5),
            };
            if far {
                leg(26.0, 10.0).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-76.0, 162.0),
                    74.0,
                    30.0,
                    (32.0, -34.0),
                    (-34.0, -38.0),
                );
                leg(0.0, 0.0).draw(brush, false);
            }
        }
        Part::Tail => {
            // A quarter of its bones are the lash of a whip.
            const TAIL: [P; 6] = [
                (-90.0, 180.0),
                (-190.0, 152.0),
                (-300.0, 116.0),
                (-410.0, 96.0),
                (-520.0, 100.0),
                (-616.0, 132.0),
            ];
            backbone(
                brush,
                &TAIL[..5],
                34,
                (20.0, 4.5),
                |t| 20.0 * (1.0 - t * 1.4).max(0.0),
                none,
            );
            brush.tube(&TAIL[3..], 6.0, 1.6, IVORY);
            // The double beams, like little skids under the tail.
            for (t, at, way) in along(&TAIL[..4], 14) {
                let long = 15.0 * (1.0 - t * 0.55);
                let foot = at - upward(way) * (long + 9.0 * (1.0 - t));
                brush.tube(&[(at.x, at.y), (foot.x, foot.y)], 3.0, 2.4, IVORY);
                brush.tube(
                    &[
                        (foot.x - way.x * long * 0.7, foot.y - way.y * long * 0.7),
                        (foot.x + way.x * long * 0.7, foot.y + way.y * long * 0.7),
                    ],
                    3.8,
                    2.6,
                    HORN,
                );
            }
        }
    }
}

fn tyrannosaurus(brush: &mut Brush, part: Part, far: bool) {
    const BACK: [P; 4] = [(156.0, 252.0), (90.0, 266.0), (20.0, 266.0), (-56.0, 252.0)];
    match part {
        Part::Skull => {
            brush.form(
                &[
                    (222.0, 300.0),
                    (228.0, 262.0),
                    (268.0, 236.0),
                    (330.0, 222.0),
                    (364.0, 228.0),
                    (370.0, 242.0),
                    (330.0, 250.0),
                    (276.0, 266.0),
                    (248.0, 300.0),
                ],
                IVORY,
            );
            teeth(
                brush,
                &[(364.0, 242.0), (326.0, 251.0), (278.0, 265.0)],
                10,
                |_| -17.0,
                10.0,
            );
            // Huge, deep and full of holes, which kept it light.
            brush.form(
                &[
                    (208.0, 312.0),
                    (210.0, 350.0),
                    (232.0, 370.0),
                    (270.0, 374.0),
                    (300.0, 362.0),
                    (344.0, 350.0),
                    (374.0, 330.0),
                    (384.0, 304.0),
                    (378.0, 280.0),
                    (340.0, 278.0),
                    (300.0, 288.0),
                    (266.0, 290.0),
                    (246.0, 272.0),
                    (226.0, 284.0),
                ],
                IVORY,
            );
            teeth(
                brush,
                &[
                    (378.0, 283.0),
                    (340.0, 280.0),
                    (300.0, 289.0),
                    (274.0, 291.0),
                ],
                12,
                |t| 27.0 - 13.0 * (t - 0.3).abs() * 1.6,
                12.0,
            );
            hole(
                brush,
                &[
                    (252.0, 354.0),
                    (270.0, 356.0),
                    (278.0, 342.0),
                    (268.0, 322.0),
                    (260.0, 318.0),
                    (254.0, 334.0),
                ],
            );
            hole(
                brush,
                &[
                    (292.0, 342.0),
                    (322.0, 334.0),
                    (334.0, 314.0),
                    (316.0, 302.0),
                    (290.0, 306.0),
                    (282.0, 322.0),
                ],
            );
            brush.dot((345.0, 318.0), 6.5, 6.0, HOLLOW);
            hole(
                brush,
                &[
                    (354.0, 332.0),
                    (370.0, 322.0),
                    (372.0, 308.0),
                    (358.0, 316.0),
                ],
            );
            hole(
                brush,
                &[
                    (222.0, 346.0),
                    (238.0, 350.0),
                    (240.0, 326.0),
                    (248.0, 304.0),
                    (234.0, 300.0),
                    (224.0, 316.0),
                ],
            );
            // A heavy brow.
            brush.form(
                &[
                    (250.0, 368.0),
                    (266.0, 374.0),
                    (284.0, 364.0),
                    (280.0, 355.0),
                    (256.0, 357.0),
                ],
                mix(IVORY, HORN, 0.35),
            );
        }
        Part::Neck => backbone(
            brush,
            &[
                (218.0, 334.0),
                (204.0, 306.0),
                (190.0, 272.0),
                (160.0, 252.0),
            ],
            8,
            (31.0, 32.0),
            |_| 21.0,
            none,
        ),
        Part::Back => backbone(brush, &BACK, 14, (28.0, 28.0), |_| 27.0, none),
        Part::Ribs => {
            cage(
                brush,
                &BACK[..3],
                12,
                |t| 84.0 + 46.0 * hump(0.1 + t * 0.72),
                8.5,
            );
            // The little ribs of the belly.
            for (_, at, _) in along(&[(128.0, 146.0), (60.0, 134.0), (0.0, 148.0)], 9) {
                brush.tube(
                    &[
                        (at.x + 14.0, at.y + 7.0),
                        (at.x, at.y),
                        (at.x - 12.0, at.y - 1.0),
                    ],
                    5.0,
                    3.0,
                    IVORY,
                );
            }
        }
        Part::FrontLegs => {
            // Short, strong, and with two fingers each.
            let arm = |brush: &mut Brush, x: f32, y: f32, bones: Color, claws: Color| {
                let (elbow, wrist) = ((134.0 + x, 148.0 + y), (164.0 + x, 136.0 + y));
                for tip in [(184.0, 138.0), (178.0, 121.0)] {
                    let end = (tip.0 + x, tip.1 + y);
                    bone(brush, wrist, end, 9.5, bones);
                    claw(brush, end, (end.0 + 13.0, end.1 - 17.0), 10.0, 4.0, claws);
                }
                bone(brush, elbow, wrist, 13.0, bones);
                bone(brush, (158.0 + x, 180.0 + y), elbow, 16.0, bones);
            };
            if far {
                arm(brush, 14.0, 18.0, FAR, FAR_HORN);
            } else {
                blade(brush, (160.0, 180.0), (92.0, 240.0), 19.0);
                arm(brush, 0.0, 0.0, IVORY, HORN);
            }
        }
        Part::BackLegs => {
            let leg = |joints: [P; 4]| Leg {
                joints,
                wide: (46.0, 19.0),
                toes: (3, 56.0, 0.38),
            };
            if far {
                leg([(-18.0, 222.0), (68.0, 150.0), (16.0, 64.0), (58.0, 15.0)]).draw(brush, true);
            } else {
                hips(
                    brush,
                    (-42.0, 222.0),
                    142.0,
                    52.0,
                    (46.0, -98.0),
                    (-70.0, -76.0),
                );
                leg([(-42.0, 222.0), (18.0, 134.0), (-76.0, 76.0), (-46.0, 15.0)])
                    .draw(brush, false);
            }
        }
        Part::Tail => backbone(
            brush,
            &[
                (-66.0, 248.0),
                (-170.0, 238.0),
                (-300.0, 240.0),
                (-435.0, 262.0),
            ],
            28,
            (28.0, 7.0),
            |t| 27.0 * (1.0 - t),
            |t| 40.0 * (1.0 - t),
        ),
    }
}
