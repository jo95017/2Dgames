//! The eight dinosaurs, bone by bone. Each is about 950 units long.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::carve::Joint::*;
use super::carve::{FAR, Foot, Rig, claw, teeth};
use super::figure::{Figure, P, along};
use super::paint::{GOLD, INK, IVORY, LEAF, PINK, SKY, TEAL};
use crate::shared::ink::{hex, mix};

pub struct Breed {
    pub build: fn(&mut Rig),
    /// The paint of the animal, and its markings.
    pub coat: Color,
    pub hot: Color,
    /// How large it is on its page, against the others. All fill the page but one.
    pub size: f32,
    /// Whether bones stand out of the hide all along its back.
    pub plated: bool,
}

/// In the order of the halls.
pub const BREEDS: [Breed; 8] = [
    Breed {
        build: triceratops,
        coat: hex(0x0c7468),
        hot: hex(0xff7a28),
        size: 1.0,
        plated: false,
    },
    Breed {
        build: stegosaurus,
        coat: hex(0x9c2c4c),
        hot: GOLD,
        size: 1.0,
        plated: true,
    },
    Breed {
        build: velociraptor,
        coat: hex(0xb0501c),
        hot: TEAL,
        size: 0.72,
        plated: false,
    },
    Breed {
        build: iguanodon,
        coat: hex(0x4c7c1c),
        hot: PINK,
        size: 1.0,
        plated: false,
    },
    Breed {
        build: ankylosaurus,
        coat: hex(0x8c3c94),
        hot: hex(0xffa030),
        size: 1.08,
        plated: true,
    },
    Breed {
        build: spinosaurus,
        coat: hex(0x14588c),
        hot: hex(0xff4c50),
        size: 1.0,
        plated: false,
    },
    Breed {
        build: diplodocus,
        coat: hex(0x5c48b0),
        hot: LEAF,
        size: 1.05,
        plated: false,
    },
    Breed {
        build: tyrannosaurus,
        coat: hex(0xa82c2c),
        hot: SKY,
        size: 1.0,
        plated: false,
    },
];

/// A hole in a bone.
fn hole(f: &mut Figure, at: P, wide: f32, high: f32) {
    f.dot(at, wide, high, INK);
}

/// Rises to 1 in the middle of the way.
fn hump(t: f32) -> f32 {
    (t * std::f32::consts::PI).sin().max(0.0)
}

fn blend(a: f32, b: f32) -> impl Fn(f32) -> f32 {
    move |t| a + (b - a) * t
}

/// Rows of painted spots, a line's worth between each two places.
fn spots(f: &mut Figure, rows: &[(P, P, usize, f32)], paint: Color) {
    for &(from, to, count, size) in rows {
        for k in 0..count {
            let t = k as f32 / (count - 1).max(1) as f32;
            let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            f.dot(at, size, size, paint);
        }
    }
}

fn triceratops(r: &mut Rig) {
    let fine = r.fine;
    let hot = r.hot;
    r.hang(Back, (30.0, 250.0));
    r.spine(
        Back,
        &[
            (-120.0, 246.0),
            (-40.0, 276.0),
            (50.0, 284.0),
            (150.0, 264.0),
        ],
        13,
        (&blend(25.0, 27.0), &|t| 20.0 + 12.0 * hump(t), &|_| 0.0),
    );
    r.pelvis((144.0, 246.0), 112.0, true);
    r.hang(Tail, (170.0, 256.0));
    r.spine(
        Tail,
        &[(166.0, 258.0), (240.0, 234.0), (322.0, 192.0)],
        9,
        (&blend(25.0, 17.0), &blend(24.0, 15.0), &blend(28.0, 16.0)),
    );
    r.hang(Whip, (322.0, 192.0));
    r.spine(
        Whip,
        &[(322.0, 192.0), (390.0, 156.0), (462.0, 138.0)],
        10,
        (&blend(17.0, 7.0), &blend(12.0, 2.0), &blend(14.0, 2.0)),
    );
    r.ribs(
        &[(-112.0, 240.0), (-20.0, 270.0), (100.0, 272.0)],
        11,
        &|t| 78.0 + 78.0 * hump(0.12 + t * 0.8),
        11.0,
    );
    r.hang(Neck, (-120.0, 242.0));
    r.spine(
        Neck,
        &[(-200.0, 226.0), (-160.0, 232.0), (-120.0, 246.0)],
        5,
        (&|_| 25.0, &|_| 16.0, &|_| 0.0),
    );
    r.leg(
        FarLeg,
        (170.0, 236.0),
        &[(172.0, 236.0), (150.0, 146.0), (194.0, 52.0), (182.0, 6.0)],
        20.0,
        Foot::Pillar,
    );
    r.leg(
        Leg,
        (140.0, 246.0),
        &[(140.0, 246.0), (100.0, 150.0), (142.0, 50.0), (126.0, 0.0)],
        22.0,
        Foot::Pillar,
    );
    r.leg(
        FarArm,
        (-70.0, 190.0),
        &[(-72.0, 192.0), (-38.0, 120.0), (-60.0, 46.0), (-70.0, 6.0)],
        17.0,
        Foot::Pillar,
    );
    r.leg(
        Arm,
        (-104.0, 192.0),
        &[
            (-104.0, 194.0),
            (-66.0, 118.0),
            (-104.0, 44.0),
            (-116.0, 0.0),
        ],
        19.0,
        Foot::Pillar,
    );
    r.shoulder(Arm, (-100.0, 200.0), 108.0, 0.72);

    // The skull is a third of the whole.
    let at = (-198.0, 214.0);
    let f = r.hang(Skull, at);
    f.within(at, 0.06, Vec2::ONE, |f| {
        f.rope(
            &[(-104.0, 40.0), (-160.0, 104.0), (-246.0, 142.0)],
            28.0,
            3.0,
            FAR,
        );
        // Small bones like teeth round the edge of a solid frill.
        let edge = [
            (-34.0, 98.0),
            (-6.0, 136.0),
            (32.0, 166.0),
            (78.0, 184.0),
            (116.0, 164.0),
            (128.0, 120.0),
            (118.0, 70.0),
            (98.0, 26.0),
            (68.0, -12.0),
        ];
        for (x, y) in edge {
            let way = vec2(x - 30.0, y - 50.0).normalize();
            let side = way.perp() * 14.0;
            let tip = way * 17.0;
            f.coat(
                &[
                    (x + side.x, y + side.y),
                    (x + tip.x, y + tip.y),
                    (x - side.x, y - side.y),
                ],
                mix(IVORY, hot, 0.5),
            );
        }
        f.coat(
            &[
                (-66.0, 32.0),
                (-40.0, 94.0),
                (0.0, 142.0),
                (46.0, 176.0),
                (94.0, 182.0),
                (122.0, 154.0),
                (126.0, 106.0),
                (108.0, 48.0),
                (72.0, -10.0),
                (24.0, -44.0),
                (-24.0, -34.0),
            ],
            IVORY,
        );
        if fine {
            // Painted for the night, as the best exhibits are.
            f.mark(
                &[
                    (2.0, 100.0),
                    (46.0, 140.0),
                    (88.0, 142.0),
                    (96.0, 106.0),
                    (74.0, 50.0),
                    (40.0, 6.0),
                ],
                4.0,
                hot,
            );
            spots(
                f,
                &[
                    ((-2.0, 70.0), (62.0, 112.0), 5, 5.0),
                    ((22.0, 40.0), (74.0, 88.0), 4, 4.0),
                ],
                hex(0x0c7468),
            );
        }
        f.coat(
            &[
                (6.0, 22.0),
                (-44.0, 50.0),
                (-96.0, 50.0),
                (-142.0, 24.0),
                (-188.0, 10.0),
                (-222.0, -10.0),
                (-246.0, -46.0),
                (-240.0, -92.0),
                (-216.0, -74.0),
                (-168.0, -64.0),
                (-108.0, -64.0),
                (-62.0, -58.0),
                (-38.0, -100.0),
                (-14.0, -56.0),
                (12.0, -20.0),
            ],
            IVORY,
        );
        hole(f, (-90.0, 12.0), 17.0, 16.0);
        f.patch(
            &[
                (-196.0, -20.0),
                (-184.0, -34.0),
                (-206.0, -46.0),
                (-226.0, -40.0),
                (-220.0, -20.0),
            ],
            INK,
        );
        hole(f, (-34.0, -10.0), 8.0, 14.0);
        f.coat(
            &[
                (-226.0, -14.0),
                (-232.0, 46.0),
                (-208.0, 28.0),
                (-180.0, 10.0),
            ],
            mix(IVORY, hot, 0.2),
        );
        f.rope(
            &[(-84.0, 36.0), (-128.0, 108.0), (-216.0, 170.0)],
            33.0,
            3.0,
            IVORY,
        );
    });
    r.eye = ((-288.0, 220.0), 11.0);
    let hinge = (-222.0, 150.0);
    let f = r.hang(Jaw, hinge);
    f.within(at, 0.06, Vec2::ONE, |f| {
        f.coat(
            &[
                (-14.0, -56.0),
                (-18.0, -92.0),
                (-70.0, -114.0),
                (-140.0, -120.0),
                (-196.0, -126.0),
                (-230.0, -98.0),
                (-206.0, -92.0),
                (-150.0, -84.0),
                (-70.0, -76.0),
            ],
            IVORY,
        );
    });

    let coat = r.coat;
    r.skin(Skull).within(at, 0.06, Vec2::ONE, |f| {
        f.coat(
            &[
                (-86.0, 58.0),
                (-54.0, 108.0),
                (-8.0, 160.0),
                (44.0, 200.0),
                (104.0, 206.0),
                (146.0, 168.0),
                (150.0, 104.0),
                (128.0, 40.0),
                (86.0, -30.0),
                (24.0, -70.0),
                (-60.0, -124.0),
                (-150.0, -136.0),
                (-222.0, -128.0),
                (-262.0, -80.0),
                (-250.0, -14.0),
                (-180.0, 30.0),
            ],
            coat,
        );
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-190.0, 262.0),
            (-100.0, 300.0),
            (40.0, 326.0),
            (170.0, 306.0),
            (250.0, 262.0),
            (236.0, 186.0),
            (150.0, 134.0),
            (40.0, 98.0),
            (-70.0, 106.0),
            (-160.0, 150.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-60.0, 296.0), (140.0, 304.0), 9, 8.0),
            ((-20.0, 124.0), (110.0, 134.0), 7, 6.0),
        ],
        hot,
    );
    r.skin(Tail).rope(
        &[(170.0, 240.0), (250.0, 222.0), (330.0, 186.0)],
        130.0,
        62.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(318.0, 192.0), (392.0, 154.0), (488.0, 134.0)],
        66.0,
        5.0,
        coat,
    );
    r.haunch(
        FarLeg,
        &[(172.0, 236.0), (150.0, 146.0), (194.0, 52.0), (182.0, 6.0)],
        [60.0, 38.0, 26.0],
    );
    r.haunch(
        Leg,
        &[(140.0, 236.0), (100.0, 150.0), (142.0, 50.0), (126.0, 0.0)],
        [68.0, 44.0, 28.0],
    );
    r.haunch(
        FarArm,
        &[(-72.0, 192.0), (-38.0, 120.0), (-60.0, 46.0), (-70.0, 6.0)],
        [40.0, 30.0, 22.0],
    );
    r.haunch(
        Arm,
        &[
            (-104.0, 194.0),
            (-66.0, 118.0),
            (-104.0, 44.0),
            (-116.0, 0.0),
        ],
        [46.0, 33.0, 24.0],
    );
}

fn stegosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    let back: [P; 5] = [
        (-214.0, 190.0),
        (-120.0, 256.0),
        (-10.0, 300.0),
        (80.0, 304.0),
        (156.0, 282.0),
    ];
    let tail: [P; 3] = [(152.0, 284.0), (246.0, 246.0), (340.0, 216.0)];
    let neck: [P; 3] = [(-352.0, 128.0), (-290.0, 142.0), (-214.0, 190.0)];
    r.hang(Back, (0.0, 260.0));
    // The plates stand in two rows, and those of one row show between those of the other.
    let plate = |f: &mut Figure, at: P, high: f32, lean: f32, far: bool| {
        let wide = high * 0.42;
        let paint = if far {
            mix(hot, INK, 0.36)
        } else {
            mix(IVORY, hot, 0.62)
        };
        f.turned(at, -lean, |f| {
            f.coat(
                &[
                    (-wide * 0.34, -6.0),
                    (-wide * 0.96, high * 0.36),
                    (-wide * 0.62, high * 0.72),
                    (0.0, high),
                    (wide * 0.7, high * 0.66),
                    (wide * 0.94, high * 0.32),
                    (wide * 0.36, -6.0),
                ],
                paint,
            );
            if fine && !far && high > 40.0 {
                for x in [-0.34, 0.0, 0.34] {
                    f.mark(
                        &[
                            (x * wide * 0.5, high * 0.12),
                            (x * wide * 1.3, high * (0.62 - x.abs() * 0.5)),
                        ],
                        3.0,
                        hex(0x9c2c4c),
                    );
                }
            }
        });
    };
    for far in [true, false] {
        let off = if far { 0.5 } else { 0.0 };
        for k in 0..6 {
            let t = (k as f32 + 0.35 + off) / 6.2;
            let (at, way) = along(&back, t);
            let high = 66.0 + 72.0 * hump(0.1 + t * 0.62);
            plate(r.on(Back), (at.x, at.y + 26.0), high, -way.y * 0.8, far);
        }
    }
    r.spine(
        Back,
        &back,
        15,
        (&blend(20.0, 27.0), &|t| 18.0 + 14.0 * t, &|_| 0.0),
    );
    r.pelvis((140.0, 262.0), 116.0, true);
    r.hang(Tail, (160.0, 280.0));
    for (t, high, far) in [
        (0.2, 96.0, true),
        (0.0, 112.0, false),
        (0.62, 70.0, true),
        (0.42, 84.0, false),
        (0.86, 54.0, false),
    ] {
        let (at, way) = along(&tail, t);
        plate(r.on(Tail), (at.x, at.y + 20.0), high, -way.y * 0.8, far);
    }
    r.spine(
        Tail,
        &tail,
        10,
        (&blend(25.0, 16.0), &blend(22.0, 12.0), &blend(24.0, 14.0)),
    );
    // Four spikes, in two pairs.
    let f = r.hang(Whip, (340.0, 216.0));
    for (from, tip, far) in [
        ((404.0, 208.0), (424.0, 316.0), true),
        ((440.0, 206.0), (498.0, 290.0), true),
        ((394.0, 204.0), (380.0, 312.0), false),
        ((432.0, 204.0), (466.0, 308.0), false),
    ] {
        let paint = if far {
            mix(hot, INK, 0.36)
        } else {
            mix(IVORY, hot, 0.62)
        };
        let (x, y) = ((from.0 + tip.0) / 2.0 - 6.0, (from.1 + tip.1) / 2.0);
        f.rope(&[from, (x, y), tip], 21.0, 0.5, paint);
    }
    r.spine(
        Whip,
        &[(338.0, 217.0), (394.0, 206.0), (452.0, 204.0)],
        9,
        (&blend(16.0, 8.0), &blend(9.0, 2.0), &blend(12.0, 2.0)),
    );
    r.ribs(
        &[(-200.0, 200.0), (-110.0, 260.0), (90.0, 300.0)],
        13,
        &|t| 66.0 + 112.0 * hump(0.08 + t * 0.78),
        11.0,
    );
    r.hang(Neck, (-214.0, 190.0));
    r.spine(
        Neck,
        &neck,
        9,
        (&blend(15.0, 21.0), &blend(8.0, 15.0), &|_| 0.0),
    );
    for (t, high, far) in [
        (0.36, 28.0, true),
        (0.2, 24.0, false),
        (0.82, 50.0, true),
        (0.56, 38.0, false),
        (1.0, 58.0, false),
    ] {
        let (at, way) = along(&neck, t);
        plate(r.on(Neck), (at.x, at.y + 14.0), high, -way.y * 0.8, far);
    }
    let far_leg = [(166.0, 252.0), (146.0, 146.0), (184.0, 44.0), (172.0, 6.0)];
    let leg = [(136.0, 262.0), (98.0, 150.0), (134.0, 42.0), (120.0, 0.0)];
    let far_arm = [
        (-158.0, 158.0),
        (-122.0, 98.0),
        (-146.0, 34.0),
        (-154.0, 6.0),
    ];
    let arm = [
        (-190.0, 158.0),
        (-150.0, 94.0),
        (-184.0, 32.0),
        (-194.0, 0.0),
    ];
    r.leg(FarLeg, far_leg[0], &far_leg, 20.0, Foot::Pillar);
    r.leg(Leg, leg[0], &leg, 22.0, Foot::Pillar);
    r.leg(FarArm, far_arm[0], &far_arm, 16.0, Foot::Pillar);
    r.leg(Arm, arm[0], &arm, 18.0, Foot::Pillar);
    r.shoulder(Arm, (-188.0, 164.0), 96.0, 0.8);

    let at = (-350.0, 126.0);
    r.hang(Skull, at).turned(at, 0.14, |f| {
        f.coat(
            &[
                (4.0, 10.0),
                (-16.0, 26.0),
                (-46.0, 28.0),
                (-84.0, 17.0),
                (-116.0, 6.0),
                (-136.0, -14.0),
                (-128.0, -26.0),
                (-98.0, -20.0),
                (-40.0, -20.0),
                (-14.0, -36.0),
                (8.0, -14.0),
            ],
            IVORY,
        );
        hole(f, (-42.0, 9.0), 10.0, 10.0);
        hole(f, (-108.0, -3.0), 10.0, 6.0);
        hole(f, (-14.0, -4.0), 6.0, 11.0);
    });
    r.eye = ((-392.0, 129.0), 7.0);
    let hinge = (-360.0, 94.0);
    r.hang(Jaw, hinge).turned(at, 0.14, |f| {
        f.coat(
            &[
                (-6.0, -34.0),
                (-16.0, -52.0),
                (-62.0, -48.0),
                (-112.0, -42.0),
                (-132.0, -30.0),
                (-98.0, -28.0),
                (-40.0, -28.0),
            ],
            IVORY,
        );
    });

    let coat = r.coat;
    let f = r.skin(Back);
    f.coat(
        &[
            (-250.0, 200.0),
            (-130.0, 292.0),
            (0.0, 338.0),
            (100.0, 338.0),
            (200.0, 300.0),
            (240.0, 220.0),
            (150.0, 134.0),
            (20.0, 92.0),
            (-120.0, 84.0),
            (-226.0, 120.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-150.0, 116.0), (60.0, 112.0), 9, 7.0),
            ((-130.0, 268.0), (-20.0, 318.0), 5, 7.0),
        ],
        hot,
    );
    r.skin(Neck).rope(
        &[(-368.0, 120.0), (-290.0, 142.0), (-200.0, 190.0)],
        48.0,
        116.0,
        coat,
    );
    r.skin(Skull).turned(at, 0.14, |f| {
        f.coat(
            &[
                (24.0, 22.0),
                (-20.0, 40.0),
                (-84.0, 30.0),
                (-146.0, -8.0),
                (-138.0, -36.0),
                (-70.0, -58.0),
                (0.0, -52.0),
            ],
            coat,
        );
    });
    r.skin(Tail).rope(
        &[(150.0, 262.0), (246.0, 240.0), (344.0, 214.0)],
        138.0,
        52.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(336.0, 216.0), (394.0, 206.0), (478.0, 204.0)],
        54.0,
        12.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [58.0, 38.0, 24.0]);
    r.haunch(Leg, &leg, [66.0, 42.0, 26.0]);
    r.haunch(FarArm, &far_arm, [34.0, 26.0, 20.0]);
    r.haunch(Arm, &arm, [40.0, 30.0, 22.0]);
}

/// Long feathers from a line of places, all leaning one way.
fn feathers(f: &mut Figure, from: P, to: P, tip: P, count: usize, long: f32, paints: [Color; 2]) {
    for k in 0..count {
        let t = k as f32 / (count - 1) as f32;
        let at = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        let grow = 0.72 + 0.28 * hump(t);
        let end = (at.0 + tip.0 * long * grow, at.1 + tip.1 * long * grow);
        let middle = ((at.0 + end.0) / 2.0, (at.1 + end.1) / 2.0);
        let side = (-tip.1 * long * 0.1, tip.0 * long * 0.1);
        f.coat(
            &[
                at,
                (middle.0 + side.0, middle.1 + side.1),
                end,
                (middle.0 - side.0, middle.1 - side.1),
            ],
            paints[k % 2],
        );
    }
}

fn velociraptor(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    let back: [P; 3] = [(-112.0, 262.0), (-20.0, 272.0), (72.0, 262.0)];
    r.hang(Back, (60.0, 256.0));
    r.spine(Back, &back, 13, (&|_| 19.0, &|_| 17.0, &|_| 0.0));
    r.pelvis((62.0, 246.0), 88.0, true);
    // The tail is stiff, with long rods of bone along it.
    r.hang(Tail, (80.0, 260.0));
    r.spine(
        Tail,
        &[(72.0, 262.0), (160.0, 262.0), (260.0, 272.0)],
        11,
        (&blend(17.0, 12.0), &blend(17.0, 6.0), &blend(20.0, 9.0)),
    );
    r.hang(Whip, (260.0, 272.0));
    r.spine(
        Whip,
        &[(260.0, 272.0), (360.0, 286.0), (470.0, 306.0)],
        15,
        (&blend(12.0, 6.0), &blend(4.0, 2.0), &blend(6.0, 2.5)),
    );
    r.ribs(
        &[(-104.0, 256.0), (-20.0, 264.0), (40.0, 260.0)],
        10,
        &|t| 56.0 + 42.0 * hump(0.1 + t * 0.7),
        7.5,
    );
    r.hang(Neck, (-112.0, 262.0));
    r.spine(
        Neck,
        &[
            (-214.0, 366.0),
            (-186.0, 334.0),
            (-168.0, 288.0),
            (-112.0, 262.0),
        ],
        10,
        (&blend(15.0, 19.0), &blend(6.0, 13.0), &|_| 0.0),
    );
    let far_leg = [(76.0, 240.0), (16.0, 178.0), (88.0, 92.0), (52.0, 6.0)];
    let leg = [(58.0, 244.0), (-14.0, 180.0), (50.0, 88.0), (6.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 14.0, Foot::Sickle);
    r.leg(Leg, leg[0], &leg, 15.0, Foot::Sickle);
    // Three long fingers on each hand.
    let hand = |f: &mut Figure, at: P, paint: Color| {
        for (x, y) in [(-46.0, -6.0), (-54.0, -28.0), (-38.0, -44.0)] {
            let tip = (at.0 + x, at.1 + y);
            f.rope(
                &[at, (at.0 + x * 0.5, at.1 + y * 0.5 + 6.0), tip],
                8.0,
                6.0,
                paint,
            );
            claw(f, tip, 21.0, 0.6, mix(paint, hot, 0.5));
        }
    };
    let f = r.hang(FarArm, (-84.0, 214.0));
    f.bone((-84.0, 214.0), (-46.0, 160.0), 9.0, FAR);
    hand(f, (-104.0, 138.0), FAR);
    f.bone((-46.0, 160.0), (-104.0, 138.0), 7.0, FAR);
    r.shoulder(Arm, (-110.0, 214.0), 84.0, 0.36);
    let f = r.hang(Arm, (-112.0, 212.0));
    f.bone((-112.0, 212.0), (-76.0, 152.0), 10.0, IVORY);
    let f = r.hang(Hand, (-76.0, 152.0));
    hand(f, (-140.0, 126.0), IVORY);
    f.rope(&[(-76.0, 146.0), (-138.0, 120.0)], 6.0, 5.0, IVORY);
    f.bone((-76.0, 152.0), (-138.0, 128.0), 7.0, IVORY);

    // Long and low, with a snout that turns up.
    let at = (-212.0, 366.0);
    r.hang(Skull, at).within(at, 0.1, Vec2::splat(1.08), |f| {
        f.coat(
            &[
                (4.0, 10.0),
                (-18.0, 34.0),
                (-48.0, 38.0),
                (-76.0, 27.0),
                (-106.0, 15.0),
                (-138.0, 15.0),
                (-162.0, 18.0),
                (-176.0, 6.0),
                (-168.0, -8.0),
                (-112.0, -16.0),
                (-60.0, -14.0),
                (-30.0, -30.0),
                (-4.0, -26.0),
                (10.0, -8.0),
            ],
            IVORY,
        );
        if fine {
            teeth(f, (-166.0, -8.0), (-74.0, -14.0), 12, 10.0, IVORY);
        }
        hole(f, (-46.0, 13.0), 15.0, 15.0);
        f.patch(
            &[(-74.0, 12.0), (-90.0, 11.0), (-112.0, -4.0), (-76.0, -5.0)],
            INK,
        );
        hole(f, (-128.0, 2.0), 8.0, 4.0);
        hole(f, (-152.0, 6.0), 9.0, 4.0);
        hole(f, (-13.0, 0.0), 7.0, 14.0);
    });
    r.eye = ((-263.0, 375.0), 10.0);
    r.hang(Jaw, (-216.0, 338.0))
        .within(at, 0.1, Vec2::splat(1.08), |f| {
            if fine {
                teeth(f, (-158.0, -24.0), (-74.0, -30.0), 10, -8.0, IVORY);
            }
            f.coat(
                &[
                    (-4.0, -28.0),
                    (-14.0, -46.0),
                    (-62.0, -46.0),
                    (-122.0, -36.0),
                    (-164.0, -22.0),
                    (-160.0, -17.0),
                    (-110.0, -24.0),
                    (-50.0, -32.0),
                ],
                IVORY,
            );
        });

    // The real one had feathers.
    let coat = r.coat;
    let paints = [coat, mix(coat, hot, 0.55)];
    let f = r.skin(Whip);
    feathers(
        f,
        (300.0, 280.0),
        (478.0, 308.0),
        (0.9, 0.42),
        9,
        96.0,
        paints,
    );
    feathers(
        f,
        (300.0, 276.0),
        (478.0, 304.0),
        (0.93, -0.3),
        9,
        96.0,
        paints,
    );
    f.rope(
        &[(250.0, 272.0), (360.0, 286.0), (480.0, 308.0)],
        40.0,
        12.0,
        coat,
    );
    r.skin(Tail).rope(
        &[(70.0, 250.0), (160.0, 258.0), (264.0, 272.0)],
        94.0,
        38.0,
        coat,
    );
    let f = r.skin(Back);
    f.coat(
        &[
            (-160.0, 280.0),
            (-90.0, 304.0),
            (20.0, 310.0),
            (110.0, 298.0),
            (130.0, 236.0),
            (60.0, 186.0),
            (-40.0, 160.0),
            (-120.0, 172.0),
            (-160.0, 220.0),
        ],
        coat,
    );
    spots(f, &[((-90.0, 292.0), (90.0, 294.0), 9, 5.0)], hot);
    let f = r.skin(Neck);
    feathers(
        f,
        (-172.0, 390.0),
        (-124.0, 300.0),
        (0.75, 0.55),
        6,
        44.0,
        paints,
    );
    f.rope(
        &[
            (-212.0, 372.0),
            (-184.0, 334.0),
            (-164.0, 288.0),
            (-100.0, 246.0),
        ],
        60.0,
        104.0,
        coat,
    );
    let f = r.skin(Skull);
    f.within(at, 0.1, Vec2::splat(1.08), |f| {
        feathers(f, (-40.0, 38.0), (10.0, 20.0), (0.7, 0.75), 5, 46.0, paints);
        f.coat(
            &[
                (24.0, 14.0),
                (-20.0, 50.0),
                (-70.0, 40.0),
                (-130.0, 26.0),
                (-184.0, 20.0),
                (-180.0, -16.0),
                (-110.0, -48.0),
                (-20.0, -52.0),
                (22.0, -26.0),
            ],
            coat,
        );
    });
    let f = r.skin(Hand);
    feathers(
        f,
        (-76.0, 152.0),
        (-146.0, 126.0),
        (0.62, -0.72),
        8,
        88.0,
        paints,
    );
    f.limb((-76.0, 152.0), (-140.0, 126.0), 15.0, 11.0, coat);
    r.skin(Arm)
        .limb((-112.0, 212.0), (-76.0, 152.0), 26.0, 17.0, coat);
    r.haunch(FarLeg, &far_leg, [40.0, 23.0, 10.0]);
    r.haunch(Leg, &leg, [47.0, 26.0, 11.0]);
}

fn iguanodon(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (90.0, 268.0));
    r.spine(
        Back,
        &[
            (-130.0, 268.0),
            (-40.0, 292.0),
            (40.0, 292.0),
            (120.0, 272.0),
        ],
        14,
        (&blend(22.0, 25.0), &|t| 26.0 + 14.0 * hump(t), &|_| 0.0),
    );
    r.pelvis((108.0, 254.0), 112.0, true);
    r.hang(Tail, (130.0, 270.0));
    r.spine(
        Tail,
        &[(120.0, 272.0), (220.0, 258.0), (310.0, 252.0)],
        11,
        (&blend(24.0, 15.0), &blend(32.0, 17.0), &blend(32.0, 18.0)),
    );
    r.hang(Whip, (310.0, 252.0));
    r.spine(
        Whip,
        &[(310.0, 252.0), (390.0, 250.0), (478.0, 260.0)],
        12,
        (&blend(15.0, 6.0), &blend(14.0, 2.0), &blend(15.0, 2.0)),
    );
    r.ribs(
        &[(-122.0, 262.0), (-40.0, 286.0), (70.0, 286.0)],
        12,
        &|t| 82.0 + 62.0 * hump(0.1 + t * 0.76),
        10.0,
    );
    r.hang(Neck, (-130.0, 268.0));
    r.spine(
        Neck,
        &[
            (-268.0, 344.0),
            (-236.0, 318.0),
            (-206.0, 272.0),
            (-130.0, 268.0),
        ],
        10,
        (&blend(17.0, 22.0), &blend(8.0, 16.0), &|_| 0.0),
    );
    let far_leg = [(140.0, 250.0), (100.0, 156.0), (152.0, 64.0), (128.0, 6.0)];
    let leg = [(106.0, 254.0), (60.0, 156.0), (106.0, 60.0), (80.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 21.0, Foot::Pillar);
    r.leg(Leg, leg[0], &leg, 23.0, Foot::Pillar);
    // The great spike is its thumb.
    let hand = |f: &mut Figure, at: P, paint: Color| {
        for x in [18.0, 4.0, -10.0] {
            f.limb(
                (at.0 + x * 0.6, at.1 - 6.0),
                (at.0 + x - 10.0, at.1 - 40.0),
                7.0,
                7.0,
                paint,
            );
            f.block(
                &[
                    (at.0 + x - 18.0, at.1 - 42.0),
                    (at.0 + x - 1.0, at.1 - 42.0),
                    (at.0 + x - 4.0, at.1 - 60.0),
                    (at.0 + x - 20.0, at.1 - 60.0),
                ],
                paint,
            );
        }
        f.coat(
            &[
                (at.0 - 2.0, at.1 + 14.0),
                (at.0 - 30.0, at.1 + 22.0),
                (at.0 - 74.0, at.1 + 40.0),
                (at.0 - 34.0, at.1 - 2.0),
                (at.0 - 8.0, at.1 - 12.0),
            ],
            mix(paint, hot, 0.62),
        );
    };
    let f = r.hang(FarArm, (-108.0, 200.0));
    hand(f, (-122.0, 66.0), FAR);
    f.bone((-84.0, 134.0), (-120.0, 68.0), 11.0, FAR);
    f.bone((-108.0, 200.0), (-84.0, 134.0), 14.0, FAR);
    r.shoulder(Arm, (-136.0, 210.0), 116.0, 0.5);
    r.hang(Arm, (-140.0, 206.0))
        .bone((-140.0, 206.0), (-112.0, 132.0), 16.0, IVORY);
    let f = r.hang(Hand, (-112.0, 132.0));
    hand(f, (-160.0, 60.0), IVORY);
    f.rope(&[(-104.0, 128.0), (-150.0, 62.0)], 9.0, 8.0, IVORY);
    f.bone((-112.0, 132.0), (-158.0, 64.0), 11.0, IVORY);

    // Long and deep, as a horse's, with a beak in front and teeth behind.
    let at = (-266.0, 344.0);
    r.hang(Skull, at).turned(at, 0.16, |f| {
        f.coat(
            &[
                (4.0, 18.0),
                (-16.0, 44.0),
                (-58.0, 50.0),
                (-104.0, 37.0),
                (-154.0, 23.0),
                (-198.0, 2.0),
                (-216.0, -28.0),
                (-208.0, -48.0),
                (-188.0, -36.0),
                (-132.0, -32.0),
                (-72.0, -32.0),
                (-32.0, -62.0),
                (-6.0, -54.0),
                (10.0, -14.0),
            ],
            IVORY,
        );
        if fine {
            // Flat ones, for grinding leaves.
            for k in 0..8 {
                let x = -136.0 + 10.0 * k as f32;
                f.block(
                    &[
                        (x, -30.0),
                        (x + 8.0, -30.0),
                        (x + 7.0, -44.0),
                        (x + 1.0, -44.0),
                    ],
                    IVORY,
                );
            }
        }
        hole(f, (-60.0, 20.0), 16.0, 16.0);
        f.patch(
            &[
                (-146.0, 6.0),
                (-170.0, 4.0),
                (-194.0, -14.0),
                (-184.0, -24.0),
                (-156.0, -14.0),
            ],
            INK,
        );
        hole(f, (-22.0, 0.0), 8.0, 20.0);
        hole(f, (-104.0, 6.0), 7.0, 4.0);
    });
    r.eye = ((-328.0, 354.0), 11.0);
    r.hang(Jaw, (-272.0, 288.0)).turned(at, 0.16, |f| {
        f.coat(
            &[
                (-4.0, -52.0),
                (-14.0, -94.0),
                (-52.0, -96.0),
                (-122.0, -82.0),
                (-184.0, -80.0),
                (-208.0, -60.0),
                (-196.0, -48.0),
                (-132.0, -52.0),
                (-60.0, -56.0),
            ],
            IVORY,
        );
    });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-292.0, 346.0),
            (-240.0, 318.0),
            (-196.0, 270.0),
            (-100.0, 236.0),
        ],
        66.0,
        154.0,
        coat,
    );
    r.skin(Skull).turned(at, 0.16, |f| {
        f.coat(
            &[
                (26.0, 26.0),
                (-20.0, 60.0),
                (-104.0, 52.0),
                (-200.0, 14.0),
                (-228.0, -32.0),
                (-212.0, -78.0),
                (-110.0, -100.0),
                (-10.0, -108.0),
                (24.0, -50.0),
            ],
            coat,
        );
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-190.0, 280.0),
            (-100.0, 326.0),
            (20.0, 344.0),
            (140.0, 324.0),
            (220.0, 284.0),
            (200.0, 196.0),
            (100.0, 128.0),
            (-30.0, 116.0),
            (-140.0, 138.0),
            (-196.0, 206.0),
        ],
        coat,
    );
    for k in 0..7 {
        let x = -110.0 + 40.0 * k as f32;
        f.mark(
            &[
                (x, 318.0 + 12.0 * hump(k as f32 / 6.0)),
                (x + 14.0, 290.0),
                (x + 6.0, 262.0),
            ],
            9.0,
            mix(coat, hot, 0.62),
        );
    }
    r.skin(Tail).rope(
        &[(120.0, 250.0), (220.0, 246.0), (316.0, 250.0)],
        146.0,
        62.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(306.0, 251.0), (390.0, 250.0), (500.0, 262.0)],
        64.0,
        6.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [62.0, 40.0, 25.0]);
    r.haunch(Leg, &leg, [72.0, 46.0, 27.0]);
    r.skin(FarArm).limb(
        (-108.0, 200.0),
        (-84.0, 134.0),
        30.0,
        23.0,
        mix(coat, INK, 0.45),
    );
    r.skin(FarArm).limb(
        (-84.0, 134.0),
        (-128.0, 30.0),
        23.0,
        19.0,
        mix(coat, INK, 0.45),
    );
    r.skin(Arm)
        .limb((-140.0, 206.0), (-112.0, 132.0), 37.0, 26.0, coat);
    r.skin(Hand)
        .limb((-112.0, 132.0), (-166.0, 22.0), 26.0, 23.0, coat);
}

fn ankylosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    let back: [P; 4] = [
        (-176.0, 176.0),
        (-80.0, 204.0),
        (30.0, 212.0),
        (130.0, 190.0),
    ];
    r.hang(Back, (0.0, 180.0));
    r.spine(Back, &back, 12, (&|_| 22.0, &|_| 16.0, &|_| 0.0));
    r.pelvis((130.0, 178.0), 116.0, true);
    r.ribs(
        &[(-168.0, 174.0), (-70.0, 202.0), (90.0, 202.0)],
        12,
        &|t| 62.0 + 58.0 * hump(0.12 + t * 0.76),
        11.0,
    );
    // Plates of armour set in its back, in rows, the lowest in front.
    let scute = |f: &mut Figure, at: P, size: f32, lean: f32, paint: Color| {
        f.turned(at, -lean, |f| {
            f.coat(
                &[
                    (-size, 0.0),
                    (-size * 0.66, size * 0.5),
                    (size * 0.12, size * 1.06),
                    (size * 0.72, size * 0.52),
                    (size, 0.0),
                    (size * 0.5, -size * 0.34),
                    (-size * 0.5, -size * 0.34),
                ],
                paint,
            );
            f.chip(
                &[
                    (-size * 0.5, size * 0.1),
                    (size * 0.1, size * 0.8),
                    (size * 0.12, size * 0.08),
                ],
                mix(paint, IVORY, 0.6),
            );
        });
    };
    let rows: &[(f32, usize, f32)] = if fine {
        &[(30.0, 10, 20.0), (4.0, 9, 21.0), (-26.0, 8, 19.0)]
    } else {
        &[(24.0, 6, 32.0)]
    };
    for &(out, count, size) in rows {
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let (at, way) = along(&back, t);
            let lean = -way.y * 0.9;
            let paint = mix(IVORY, hot, if out > 10.0 { 0.72 } else { 0.5 });
            scute(r.on(Ribs), (at.x + 8.0, at.y + out), size, lean, paint);
        }
    }
    let tail: [P; 3] = [(140.0, 190.0), (220.0, 172.0), (300.0, 160.0)];
    r.hang(Tail, (150.0, 186.0));
    r.spine(
        Tail,
        &tail,
        9,
        (&blend(23.0, 17.0), &blend(16.0, 8.0), &blend(18.0, 9.0)),
    );
    for (t, size) in [(0.12, 18.0), (0.42, 17.0), (0.72, 15.0)] {
        let (at, _) = along(&tail, t);
        scute(
            r.on(Tail),
            (at.x, at.y + 24.0),
            size,
            0.2,
            mix(IVORY, hot, 0.72),
        );
    }
    // The end of the tail is stiff, as a handle is, and the club is solid bone.
    r.hang(Whip, (300.0, 160.0));
    r.spine(
        Whip,
        &[(300.0, 160.0), (360.0, 154.0), (420.0, 152.0)],
        8,
        (&blend(19.0, 21.0), &|_| 0.0, &|_| 0.0),
    );
    let f = r.on(Whip);
    f.coat(
        &[
            (404.0, 160.0),
            (420.0, 196.0),
            (456.0, 208.0),
            (492.0, 192.0),
            (506.0, 156.0),
            (492.0, 118.0),
            (454.0, 104.0),
            (418.0, 118.0),
        ],
        mix(IVORY, hot, 0.34),
    );
    f.ball((432.0, 178.0), 24.0, 22.0, mix(IVORY, hot, 0.62));
    f.ball((434.0, 134.0), 23.0, 21.0, mix(IVORY, hot, 0.62));
    f.ball((482.0, 156.0), 20.0, 24.0, mix(IVORY, hot, 0.5));
    r.hang(Neck, (-176.0, 176.0));
    r.spine(
        Neck,
        &[(-262.0, 150.0), (-220.0, 160.0), (-172.0, 178.0)],
        5,
        (&|_| 21.0, &|_| 8.0, &|_| 0.0),
    );
    // Half rings of armour round the neck.
    for (x, y, size) in [(-236.0, 178.0, 19.0), (-196.0, 194.0, 22.0)] {
        scute(r.on(Neck), (x, y), size, -0.3, mix(IVORY, hot, 0.72));
        scute(
            r.on(Neck),
            (x + 5.0, y - 36.0),
            size * 0.8,
            -0.3,
            mix(IVORY, hot, 0.5),
        );
    }
    let far_leg = [(160.0, 172.0), (134.0, 106.0), (170.0, 38.0), (158.0, 6.0)];
    let leg = [(130.0, 176.0), (92.0, 108.0), (128.0, 36.0), (114.0, 0.0)];
    let far_arm = [
        (-134.0, 142.0),
        (-98.0, 88.0),
        (-122.0, 34.0),
        (-132.0, 6.0),
    ];
    let arm = [
        (-166.0, 142.0),
        (-124.0, 88.0),
        (-158.0, 34.0),
        (-170.0, 0.0),
    ];
    r.leg(FarLeg, far_leg[0], &far_leg, 19.0, Foot::Pillar);
    r.leg(Leg, leg[0], &leg, 21.0, Foot::Pillar);
    r.leg(FarArm, far_arm[0], &far_arm, 18.0, Foot::Pillar);
    r.leg(Arm, arm[0], &arm, 20.0, Foot::Pillar);
    r.shoulder(Arm, (-160.0, 146.0), 84.0, 0.5);

    // Broad and low, tiled all over, with a horn at each corner behind.
    let at = (-262.0, 146.0);
    r.hang(Skull, at).within(at, 0.1, Vec2::splat(1.14), |f| {
        f.coat(
            &[
                (-22.0, 34.0),
                (6.0, 40.0),
                (40.0, 62.0),
                (22.0, 14.0),
                (-4.0, 6.0),
            ],
            mix(IVORY, hot, 0.62),
        );
        f.coat(
            &[
                (12.0, 10.0),
                (-8.0, 40.0),
                (-50.0, 48.0),
                (-94.0, 36.0),
                (-128.0, 14.0),
                (-144.0, -14.0),
                (-138.0, -42.0),
                (-112.0, -28.0),
                (-62.0, -28.0),
                (-24.0, -30.0),
                (8.0, -24.0),
            ],
            IVORY,
        );
        f.coat(
            &[
                (-34.0, -18.0),
                (-14.0, -30.0),
                (12.0, -66.0),
                (14.0, -24.0),
                (-6.0, -8.0),
            ],
            mix(IVORY, hot, 0.62),
        );
        if fine {
            let paint = mix(IVORY, hex(0x8c3c94), 0.5);
            for line in [
                [(-104.0, 28.0), (-98.0, 8.0), (-112.0, -8.0)],
                [(-78.0, 40.0), (-76.0, 24.0), (-98.0, 8.0)],
                [(-48.0, 45.0), (-46.0, 32.0), (-20.0, 28.0)],
                [(-14.0, 38.0), (-20.0, 28.0), (-12.0, 8.0)],
            ] {
                f.mark(&line, 3.0, paint);
            }
        }
        hole(f, (-56.0, 11.0), 13.0, 11.0);
        hole(f, (-126.0, -6.0), 7.0, 6.0);
    });
    r.eye = ((-327.0, 152.0), 8.5);
    r.hang(Jaw, (-278.0, 110.0))
        .within(at, 0.1, Vec2::splat(1.14), |f| {
            f.coat(
                &[
                    (-12.0, -34.0),
                    (-26.0, -58.0),
                    (-72.0, -58.0),
                    (-116.0, -52.0),
                    (-136.0, -44.0),
                    (-110.0, -36.0),
                    (-60.0, -36.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    let f = r.skin(Back);
    f.coat(
        &[
            (-236.0, 186.0),
            (-150.0, 230.0),
            (-20.0, 254.0),
            (110.0, 238.0),
            (212.0, 196.0),
            (200.0, 120.0),
            (90.0, 74.0),
            (-60.0, 66.0),
            (-190.0, 86.0),
            (-240.0, 132.0),
        ],
        coat,
    );
    // Spikes along its side.
    for k in 0..7 {
        let x = -150.0 + 42.0 * k as f32;
        f.coat(
            &[
                (x - 18.0, 118.0),
                (x + 6.0, 126.0),
                (x + 22.0, 112.0),
                (x + 12.0, 84.0),
            ],
            mix(coat, hot, 0.7),
        );
    }
    r.skin(Neck).rope(
        &[(-276.0, 146.0), (-222.0, 152.0), (-160.0, 158.0)],
        78.0,
        124.0,
        coat,
    );
    r.skin(Skull).within(at, 0.1, Vec2::splat(1.14), |f| {
        f.coat(
            &[
                (28.0, 24.0),
                (-30.0, 58.0),
                (-100.0, 46.0),
                (-152.0, 0.0),
                (-150.0, -50.0),
                (-70.0, -70.0),
                (16.0, -52.0),
            ],
            coat,
        );
    });
    r.skin(Tail).rope(
        &[(140.0, 172.0), (220.0, 166.0), (306.0, 159.0)],
        124.0,
        50.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(298.0, 160.0), (360.0, 155.0), (420.0, 153.0)],
        52.0,
        44.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [46.0, 34.0, 25.0]);
    r.haunch(Leg, &leg, [54.0, 38.0, 27.0]);
    r.haunch(FarArm, &far_arm, [38.0, 30.0, 23.0]);
    r.haunch(Arm, &arm, [43.0, 33.0, 25.0]);
}

fn spinosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    let back: [P; 4] = [
        (-160.0, 212.0),
        (-70.0, 226.0),
        (20.0, 224.0),
        (116.0, 202.0),
    ];
    let sail = |t: f32| 34.0 + 154.0 * hump(0.06 + t * 0.9).powf(0.7);
    r.hang(Back, (90.0, 200.0));
    r.spine(Back, &back, 15, (&|_| 22.0, &sail, &|_| 0.0));
    r.pelvis((112.0, 186.0), 88.0, false);
    // The tail is a paddle.
    let tail: [P; 3] = [(116.0, 202.0), (210.0, 186.0), (310.0, 184.0)];
    let whip: [P; 3] = [(310.0, 184.0), (400.0, 190.0), (490.0, 208.0)];
    r.hang(Tail, (120.0, 200.0));
    r.spine(
        Tail,
        &tail,
        12,
        (&blend(21.0, 14.0), &blend(34.0, 66.0), &blend(28.0, 38.0)),
    );
    r.hang(Whip, (310.0, 184.0));
    r.spine(
        Whip,
        &whip,
        13,
        (&blend(14.0, 6.0), &blend(66.0, 24.0), &blend(38.0, 14.0)),
    );
    r.ribs(
        &[(-150.0, 208.0), (-60.0, 218.0), (80.0, 206.0)],
        13,
        &|t| 70.0 + 46.0 * hump(0.1 + t * 0.74),
        9.0,
    );
    r.hang(Neck, (-160.0, 212.0));
    r.spine(
        Neck,
        &[
            (-276.0, 292.0),
            (-246.0, 262.0),
            (-216.0, 222.0),
            (-160.0, 212.0),
        ],
        9,
        (&blend(17.0, 22.0), &blend(9.0, 24.0), &|_| 0.0),
    );
    // Short legs behind.
    let far_leg = [(134.0, 184.0), (92.0, 124.0), (142.0, 60.0), (116.0, 6.0)];
    let leg = [(110.0, 186.0), (62.0, 126.0), (108.0, 58.0), (78.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 16.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 17.0, Foot::Talons);
    let hand = |f: &mut Figure, at: P, paint: Color| {
        for (x, y, long) in [
            (-24.0, -30.0, 40.0),
            (-6.0, -38.0, 28.0),
            (12.0, -36.0, 24.0),
        ] {
            let tip = (at.0 + x, at.1 + y);
            f.rope(&[at, tip], 10.0, 8.0, paint);
            f.turned(tip, 0.9, |f| {
                claw(f, (0.0, 0.0), long, 0.45, mix(paint, hot, 0.5))
            });
        }
    };
    let f = r.hang(FarArm, (-126.0, 164.0));
    hand(f, (-150.0, 88.0), FAR);
    f.bone((-96.0, 122.0), (-148.0, 90.0), 11.0, FAR);
    f.bone((-126.0, 164.0), (-96.0, 122.0), 13.0, FAR);
    r.shoulder(Arm, (-156.0, 168.0), 96.0, 0.34);
    r.hang(Arm, (-160.0, 164.0))
        .bone((-160.0, 164.0), (-126.0, 112.0), 15.0, IVORY);
    let f = r.hang(Hand, (-126.0, 106.0));
    hand(f, (-186.0, 82.0), IVORY);
    f.bone((-126.0, 112.0), (-184.0, 84.0), 12.0, IVORY);

    // As long and narrow as a crocodile's.
    let at = (-274.0, 294.0);
    r.hang(Skull, at).within(at, 0.1, Vec2::splat(1.06), |f| {
        if fine {
            teeth(f, (-206.0, -16.0), (-176.0, -11.0), 5, 17.0, IVORY);
            teeth(f, (-156.0, -14.0), (-64.0, -18.0), 10, 15.0, IVORY);
        }
        f.coat(
            &[
                (4.0, 12.0),
                (-20.0, 36.0),
                (-54.0, 42.0),
                (-78.0, 58.0),
                (-96.0, 36.0),
                (-140.0, 20.0),
                (-186.0, 14.0),
                (-214.0, 6.0),
                (-222.0, -10.0),
                (-206.0, -22.0),
                (-184.0, -16.0),
                (-168.0, -8.0),
                (-150.0, -17.0),
                (-100.0, -20.0),
                (-52.0, -20.0),
                (-24.0, -42.0),
                (0.0, -36.0),
                (10.0, -10.0),
            ],
            IVORY,
        );
        hole(f, (-48.0, 16.0), 11.0, 13.0);
        f.patch(
            &[(-74.0, 18.0), (-92.0, 14.0), (-116.0, -4.0), (-78.0, -4.0)],
            INK,
        );
        hole(f, (-128.0, 8.0), 9.0, 4.0);
        hole(f, (-16.0, -4.0), 8.0, 16.0);
    });
    r.eye = ((-326.0, 306.0), 9.0);
    r.hang(Jaw, (-280.0, 254.0))
        .within(at, 0.1, Vec2::splat(1.06), |f| {
            if fine {
                teeth(f, (-210.0, -32.0), (-150.0, -34.0), 6, -15.0, IVORY);
                teeth(f, (-140.0, -36.0), (-70.0, -38.0), 7, -11.0, IVORY);
            }
            f.coat(
                &[
                    (-4.0, -40.0),
                    (-14.0, -62.0),
                    (-70.0, -56.0),
                    (-140.0, -50.0),
                    (-194.0, -52.0),
                    (-218.0, -36.0),
                    (-196.0, -30.0),
                    (-140.0, -36.0),
                    (-60.0, -38.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    // The sail, and the fin of the tail, are skin between the spines.
    let fin = |f: &mut Figure, path: &[P], up: &dyn Fn(f32) -> f32, paint: Color| {
        let mut edge: Vec<P> = Vec::new();
        for k in 0..=10 {
            let t = k as f32 / 10.0;
            let (at, _) = along(path, t);
            edge.push((at.x + up(t) * 0.22, at.y + up(t) + 16.0));
        }
        for k in (0..=5).rev() {
            let (at, _) = along(path, k as f32 / 5.0);
            edge.push((at.x, at.y - 14.0));
        }
        f.coat(&edge, paint);
    };
    fin(
        r.skin(Back),
        &[
            (-160.0, 212.0),
            (-70.0, 226.0),
            (20.0, 224.0),
            (130.0, 200.0),
        ],
        &sail,
        hot,
    );
    let f = r.skin(Back);
    for k in 1..8 {
        let t = k as f32 / 8.0;
        let (at, _) = along(&back, t);
        f.dot(
            (at.x + sail(t) * 0.18, at.y + sail(t) * 0.82),
            9.0,
            12.0,
            GOLD,
        );
        if sail(t) > 110.0 {
            f.dot((at.x + sail(t) * 0.1, at.y + sail(t) * 0.5), 6.0, 9.0, GOLD);
        }
    }
    f.coat(
        &[
            (-206.0, 224.0),
            (-120.0, 252.0),
            (20.0, 252.0),
            (150.0, 224.0),
            (170.0, 170.0),
            (90.0, 116.0),
            (-40.0, 88.0),
            (-150.0, 100.0),
            (-206.0, 160.0),
        ],
        coat,
    );
    let shrink = |up: f32, down: f32| move |t: f32| up + (down - up) * t;
    fin(r.skin(Tail), &tail, &shrink(32.0, 74.0), hot);
    r.skin(Tail).rope(
        &[(110.0, 190.0), (210.0, 180.0), (316.0, 180.0)],
        104.0,
        60.0,
        coat,
    );
    fin(r.skin(Whip), &whip, &shrink(74.0, 26.0), hot);
    r.skin(Whip).rope(
        &[(306.0, 180.0), (400.0, 184.0), (500.0, 208.0)],
        78.0,
        12.0,
        coat,
    );
    r.skin(Neck).rope(
        &[
            (-300.0, 296.0),
            (-252.0, 268.0),
            (-208.0, 226.0),
            (-130.0, 194.0),
        ],
        54.0,
        122.0,
        coat,
    );
    r.skin(Skull).within(at, 0.1, Vec2::splat(1.06), |f| {
        f.coat(
            &[
                (24.0, 16.0),
                (-20.0, 50.0),
                (-76.0, 68.0),
                (-104.0, 44.0),
                (-190.0, 26.0),
                (-232.0, 4.0),
                (-226.0, -50.0),
                (-140.0, -62.0),
                (-10.0, -72.0),
                (22.0, -40.0),
            ],
            coat,
        );
    });
    r.haunch(FarLeg, &far_leg, [42.0, 26.0, 15.0]);
    r.haunch(Leg, &leg, [48.0, 29.0, 16.0]);
    let dark = mix(coat, INK, 0.45);
    r.skin(FarArm)
        .limb((-126.0, 164.0), (-96.0, 114.0), 28.0, 20.0, dark);
    r.skin(FarArm)
        .limb((-96.0, 114.0), (-156.0, 62.0), 20.0, 16.0, dark);
    r.skin(Arm)
        .limb((-160.0, 164.0), (-126.0, 106.0), 33.0, 23.0, coat);
    r.skin(Hand)
        .limb((-126.0, 112.0), (-192.0, 72.0), 23.0, 18.0, coat);
}

fn diplodocus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (40.0, 236.0));
    r.spine(
        Back,
        &[(-84.0, 226.0), (-10.0, 246.0), (70.0, 246.0)],
        9,
        (&|_| 21.0, &|t| 18.0 + 14.0 * t, &|_| 0.0),
    );
    r.pelvis((60.0, 230.0), 86.0, false);
    let tail: [P; 4] = [
        (70.0, 246.0),
        (150.0, 236.0),
        (230.0, 206.0),
        (300.0, 180.0),
    ];
    let whip: [P; 5] = [
        (300.0, 180.0),
        (360.0, 166.0),
        (420.0, 172.0),
        (468.0, 206.0),
        (486.0, 262.0),
    ];
    r.hang(Tail, (76.0, 244.0));
    r.spine(
        Tail,
        &tail,
        14,
        (&blend(20.0, 13.0), &blend(26.0, 6.0), &blend(18.0, 10.0)),
    );
    if fine {
        // The double beams that it is named after: each runs both forward and back.
        for k in 4..14 {
            let t = (k as f32 + 0.5) / 14.0;
            let (at, way) = along(&tail, t);
            let low = at - vec2(-way.y, way.x) * (24.0 - 9.0 * t);
            let (a, b) = (low - way * 9.0, low + way * 11.0);
            r.on(Tail)
                .limb((a.x, a.y), (b.x, b.y), 3.0, 3.0, mix(IVORY, hot, 0.62));
        }
    }
    r.hang(Whip, (300.0, 180.0));
    r.spine(
        Whip,
        &whip,
        24,
        (&blend(12.0, 4.0), &|_| 0.0, &|t| {
            if t < 0.3 { 5.0 } else { 0.0 }
        }),
    );
    r.ribs(
        &[(-78.0, 222.0), (0.0, 238.0), (44.0, 238.0)],
        9,
        &|t| 84.0 + 34.0 * hump(0.1 + t * 0.8),
        8.5,
    );
    // Fifteen bones in its neck.
    r.hang(Neck, (-84.0, 226.0));
    r.spine(
        Neck,
        &[
            (-438.0, 376.0),
            (-370.0, 362.0),
            (-280.0, 316.0),
            (-180.0, 258.0),
            (-84.0, 226.0),
        ],
        15,
        (&blend(12.0, 23.0), &blend(4.0, 17.0), &blend(3.0, 6.0)),
    );
    let far_leg = [(84.0, 226.0), (70.0, 126.0), (92.0, 36.0), (82.0, 6.0)];
    let leg = [(56.0, 230.0), (34.0, 126.0), (54.0, 34.0), (42.0, 0.0)];
    let far_arm = [(-54.0, 176.0), (-34.0, 106.0), (-50.0, 32.0), (-56.0, 6.0)];
    let arm = [(-82.0, 176.0), (-56.0, 104.0), (-80.0, 30.0), (-88.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 16.0, Foot::Pillar);
    r.leg(Leg, leg[0], &leg, 18.0, Foot::Pillar);
    r.leg(FarArm, far_arm[0], &far_arm, 14.0, Foot::Pillar);
    r.leg(Arm, arm[0], &arm, 16.0, Foot::Pillar);
    r.shoulder(Arm, (-82.0, 180.0), 84.0, 0.86);

    let at = (-436.0, 378.0);
    r.hang(Skull, at).within(at, 0.34, Vec2::splat(0.84), |f| {
        if fine {
            for k in 0..5 {
                let x = -88.0 + 6.0 * k as f32;
                f.block(
                    &[
                        (x - 2.0, -20.0),
                        (x + 2.0, -20.0),
                        (x - 1.0, -34.0),
                        (x - 4.0, -34.0),
                    ],
                    IVORY,
                );
            }
        }
        f.coat(
            &[
                (4.0, 6.0),
                (-10.0, 25.0),
                (-34.0, 29.0),
                (-58.0, 17.0),
                (-82.0, 1.0),
                (-95.0, -14.0),
                (-88.0, -24.0),
                (-58.0, -20.0),
                (-26.0, -26.0),
                (-4.0, -30.0),
                (8.0, -10.0),
            ],
            IVORY,
        );
        hole(f, (-27.0, 7.0), 9.0, 9.0);
        hole(f, (-46.0, 14.0), 5.0, 4.0);
        hole(f, (-52.0, -3.0), 9.0, 5.0);
        hole(f, (-9.0, -4.0), 4.0, 8.0);
    });
    r.eye = ((-459.5, 375.5), 5.4);
    r.hang(Jaw, (-436.0, 354.0))
        .within(at, 0.34, Vec2::splat(0.84), |f| {
            f.coat(
                &[
                    (-4.0, -28.0),
                    (-12.0, -44.0),
                    (-46.0, -40.0),
                    (-80.0, -46.0),
                    (-94.0, -34.0),
                    (-60.0, -30.0),
                    (-30.0, -32.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-440.0, 378.0),
            (-370.0, 360.0),
            (-280.0, 312.0),
            (-180.0, 252.0),
            (-60.0, 200.0),
        ],
        36.0,
        122.0,
        coat,
    );
    let f = r.skin(Back);
    f.coat(
        &[
            (-124.0, 240.0),
            (-40.0, 278.0),
            (60.0, 288.0),
            (140.0, 262.0),
            (146.0, 180.0),
            (70.0, 118.0),
            (-30.0, 100.0),
            (-110.0, 124.0),
            (-140.0, 180.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-70.0, 262.0), (110.0, 264.0), 8, 6.0),
            ((-60.0, 118.0), (50.0, 126.0), 6, 5.0),
        ],
        hot,
    );
    let f = r.skin(Neck);
    for (x, y) in [
        (-390.0, 372.0),
        (-344.0, 354.0),
        (-298.0, 332.0),
        (-252.0, 306.0),
        (-206.0, 280.0),
        (-160.0, 262.0),
    ] {
        f.dot((x + 6.0, y), 5.0, 5.0, hot);
    }
    r.skin(Skull).within(at, 0.34, Vec2::splat(0.84), |f| {
        f.coat(
            &[
                (18.0, 14.0),
                (-20.0, 38.0),
                (-66.0, 22.0),
                (-104.0, -14.0),
                (-100.0, -48.0),
                (-40.0, -52.0),
                (10.0, -42.0),
            ],
            coat,
        );
    });
    r.skin(Tail).rope(
        &[
            (64.0, 224.0),
            (150.0, 222.0),
            (230.0, 200.0),
            (306.0, 178.0),
        ],
        118.0,
        32.0,
        coat,
    );
    r.skin(Whip).rope(&whip, 34.0, 5.0, coat);
    r.haunch(FarLeg, &far_leg, [44.0, 30.0, 21.0]);
    r.haunch(Leg, &leg, [52.0, 33.0, 23.0]);
    r.haunch(FarArm, &far_arm, [32.0, 24.0, 18.0]);
    r.haunch(Arm, &arm, [36.0, 26.0, 20.0]);
}

fn tyrannosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (70.0, 270.0));
    r.spine(
        Back,
        &[(-116.0, 276.0), (-30.0, 288.0), (80.0, 278.0)],
        13,
        (&blend(26.0, 28.0), &|t| 24.0 + 8.0 * hump(t), &|_| 0.0),
    );
    r.pelvis((70.0, 260.0), 128.0, false);
    r.hang(Tail, (100.0, 272.0));
    r.spine(
        Tail,
        &[(84.0, 278.0), (190.0, 270.0), (290.0, 272.0)],
        11,
        (&blend(27.0, 17.0), &blend(28.0, 14.0), &blend(32.0, 17.0)),
    );
    r.hang(Whip, (290.0, 272.0));
    r.spine(
        Whip,
        &[(290.0, 272.0), (380.0, 280.0), (476.0, 302.0)],
        13,
        (&blend(17.0, 7.0), &blend(12.0, 2.0), &blend(14.0, 2.0)),
    );
    r.ribs(
        &[(-108.0, 268.0), (-30.0, 280.0), (40.0, 274.0)],
        11,
        &|t| 82.0 + 58.0 * hump(0.08 + t * 0.76),
        10.5,
    );
    r.hang(Neck, (-116.0, 276.0));
    r.spine(
        Neck,
        &[
            (-216.0, 334.0),
            (-190.0, 316.0),
            (-164.0, 284.0),
            (-116.0, 276.0),
        ],
        8,
        (&blend(23.0, 27.0), &blend(14.0, 20.0), &|_| 0.0),
    );
    let far_leg = [(94.0, 254.0), (28.0, 172.0), (104.0, 86.0), (66.0, 6.0)];
    let leg = [(66.0, 258.0), (-8.0, 176.0), (64.0, 84.0), (20.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 22.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 24.0, Foot::Talons);
    // Two fingers on each short arm.
    let hand = |f: &mut Figure, at: P, paint: Color| {
        for (x, y) in [(-22.0, -4.0), (-16.0, -20.0)] {
            let tip = (at.0 + x, at.1 + y);
            f.rope(&[at, tip], 8.0, 7.0, paint);
            claw(f, tip, 17.0, 0.6, mix(paint, hot, 0.5));
        }
    };
    let f = r.hang(FarArm, (-92.0, 188.0));
    hand(f, (-106.0, 134.0), FAR);
    f.bone((-72.0, 154.0), (-104.0, 136.0), 7.0, FAR);
    f.bone((-92.0, 188.0), (-72.0, 154.0), 9.0, FAR);
    r.shoulder(Arm, (-120.0, 192.0), 116.0, 0.56);
    r.hang(Arm, (-122.0, 188.0))
        .bone((-122.0, 188.0), (-98.0, 150.0), 10.5, IVORY);
    let f = r.hang(Hand, (-98.0, 150.0));
    hand(f, (-138.0, 128.0), IVORY);
    f.bone((-98.0, 150.0), (-136.0, 130.0), 8.0, IVORY);

    // A huge, deep skull, with teeth the size of bananas.
    let at = (-206.0, 336.0);
    r.hang(Skull, at).within(at, 0.08, Vec2::splat(1.12), |f| {
        if fine {
            teeth(f, (-222.0, -22.0), (-94.0, -34.0), 10, 33.0, IVORY);
        } else {
            teeth(f, (-222.0, -22.0), (-94.0, -34.0), 5, 36.0, IVORY);
        }
        f.coat(
            &[
                (6.0, 22.0),
                (-16.0, 54.0),
                (-60.0, 58.0),
                (-84.0, 66.0),
                (-104.0, 52.0),
                (-150.0, 46.0),
                (-198.0, 36.0),
                (-228.0, 10.0),
                (-236.0, -20.0),
                (-212.0, -34.0),
                (-150.0, -36.0),
                (-90.0, -36.0),
                (-46.0, -40.0),
                (-30.0, -64.0),
                (-4.0, -60.0),
                (12.0, -16.0),
            ],
            IVORY,
        );
        f.patch(
            &[
                (-58.0, 42.0),
                (-80.0, 38.0),
                (-84.0, 18.0),
                (-68.0, -8.0),
                (-60.0, 12.0),
                (-50.0, 26.0),
            ],
            INK,
        );
        f.patch(
            &[
                (-104.0, 34.0),
                (-134.0, 28.0),
                (-160.0, 2.0),
                (-152.0, -16.0),
                (-106.0, -14.0),
                (-98.0, 8.0),
            ],
            INK,
        );
        hole(f, (-172.0, 8.0), 7.0, 6.0);
        f.patch(
            &[(-196.0, 24.0), (-216.0, 14.0), (-220.0, 2.0), (-202.0, 6.0)],
            INK,
        );
        f.patch(
            &[
                (-18.0, 34.0),
                (-36.0, 28.0),
                (-32.0, 4.0),
                (-44.0, -22.0),
                (-18.0, -32.0),
                (-12.0, 0.0),
            ],
            INK,
        );
    });
    r.eye = ((-284.0, 361.0), 10.5);
    r.hang(Jaw, (-216.0, 272.0))
        .within(at, 0.08, Vec2::splat(1.12), |f| {
            teeth(
                f,
                (-206.0, -78.0),
                (-96.0, -84.0),
                if fine { 9 } else { 5 },
                -22.0,
                IVORY,
            );
            f.coat(
                &[
                    (-4.0, -58.0),
                    (-12.0, -88.0),
                    (-56.0, -112.0),
                    (-130.0, -112.0),
                    (-198.0, -104.0),
                    (-222.0, -82.0),
                    (-206.0, -74.0),
                    (-140.0, -80.0),
                    (-80.0, -78.0),
                    (-44.0, -64.0),
                ],
                IVORY,
            );
            hole(f, (-52.0, -84.0), 11.0, 6.0);
        });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-236.0, 338.0),
            (-190.0, 314.0),
            (-150.0, 280.0),
            (-80.0, 250.0),
        ],
        96.0,
        172.0,
        coat,
    );
    r.skin(Skull).within(at, 0.08, Vec2::splat(1.12), |f| {
        f.coat(
            &[
                (28.0, 24.0),
                (-16.0, 68.0),
                (-84.0, 80.0),
                (-150.0, 60.0),
                (-212.0, 46.0),
                (-248.0, 8.0),
                (-244.0, -60.0),
                (-226.0, -108.0),
                (-130.0, -126.0),
                (-20.0, -112.0),
                (28.0, -60.0),
            ],
            coat,
        );
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-172.0, 290.0),
            (-90.0, 326.0),
            (40.0, 332.0),
            (150.0, 310.0),
            (180.0, 244.0),
            (90.0, 170.0),
            (-20.0, 124.0),
            (-110.0, 130.0),
            (-170.0, 200.0),
        ],
        coat,
    );
    for k in 0..7 {
        let x = -110.0 + 38.0 * k as f32;
        f.mark(
            &[
                (x, 316.0 + 6.0 * hump(k as f32 / 6.0)),
                (x + 14.0, 288.0),
                (x + 4.0, 258.0),
            ],
            9.0,
            mix(coat, hot, 0.62),
        );
    }
    r.skin(Tail).rope(
        &[(80.0, 256.0), (190.0, 260.0), (296.0, 270.0)],
        144.0,
        68.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(286.0, 270.0), (380.0, 280.0), (500.0, 306.0)],
        70.0,
        6.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [64.0, 38.0, 20.0]);
    r.haunch(Leg, &leg, [74.0, 43.0, 22.0]);
    let dark = mix(coat, INK, 0.45);
    r.skin(FarArm)
        .limb((-92.0, 188.0), (-72.0, 154.0), 20.0, 14.0, dark);
    r.skin(FarArm)
        .limb((-72.0, 154.0), (-106.0, 134.0), 14.0, 11.0, dark);
    r.skin(Arm)
        .limb((-122.0, 188.0), (-98.0, 150.0), 23.0, 16.0, coat);
    r.skin(Hand)
        .limb((-98.0, 150.0), (-138.0, 128.0), 16.0, 12.0, coat);
}
