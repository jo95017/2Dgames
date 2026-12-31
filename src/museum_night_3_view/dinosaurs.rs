//! The eight dinosaurs of the third museum, bone by bone. Each is about 950 units long.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::carve::Joint::*;
use super::carve::{FAR, Foot, Rig, claw, teeth};
use super::figure::{Figure, P};
use super::paint::{GOLD, INK, IVORY, LEAF, PINK, SKY, TEAL};
use crate::shared::ink::{hex, mix};

pub struct Breed {
    pub build: fn(&mut Rig),
    /// The paint of the animal, and its markings.
    pub coat: Color,
    pub hot: Color,
    /// How long the real one was from snout to tail tip, in metres, as Wikipedia has it.
    pub metres: f32,
    /// How large it is on its page, against the others.
    pub size: f32,
    /// How far to the left of its middle Bonny stands, on the page.
    pub beside: f32,
    /// Whether bones stand out of the hide all along its back.
    pub plated: bool,
}

/// In the order of the halls.
pub const BREEDS: [Breed; 8] = [
    Breed {
        build: styracosaurus,
        coat: hex(0x0c6c80),
        hot: hex(0xff7a28),
        metres: 5.5,
        size: 0.9,
        beside: 545.0,
        plated: false,
    },
    Breed {
        build: gallimimus,
        coat: hex(0xa83c70),
        hot: TEAL,
        metres: 6.0,
        size: 0.9,
        beside: 470.0,
        plated: false,
    },
    Breed {
        build: deinonychus,
        coat: hex(0xb0501c),
        hot: SKY,
        metres: 3.4,
        size: 0.8,
        beside: 470.0,
        plated: false,
    },
    Breed {
        build: plateosaurus,
        coat: hex(0x4c7c1c),
        hot: PINK,
        metres: 8.0,
        size: 1.0,
        beside: 560.0,
        plated: false,
    },
    Breed {
        build: carnotaurus,
        coat: hex(0x9c2c4c),
        hot: GOLD,
        metres: 7.75,
        size: 0.9,
        beside: 440.0,
        plated: false,
    },
    Breed {
        build: therizinosaurus,
        coat: hex(0x6c48b0),
        hot: hex(0xffa030),
        metres: 9.5,
        size: 0.88,
        beside: 420.0,
        plated: false,
    },
    Breed {
        build: giganotosaurus,
        coat: hex(0x14707c),
        hot: hex(0xff7c30),
        metres: 12.5,
        size: 1.0,
        beside: 530.0,
        plated: false,
    },
    Breed {
        build: argentinosaurus,
        coat: hex(0x2c58b0),
        hot: LEAF,
        metres: 35.0,
        size: 1.05,
        beside: 330.0,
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

/// Fingers from a wrist, each to a place beside it, and each with a claw.
fn fingers(f: &mut Figure, wrist: P, tips: &[P], thick: f32, long: f32, paint: Color, hot: Color) {
    for &(x, y) in tips {
        let tip = (wrist.0 + x, wrist.1 + y);
        let bend = (wrist.0 + x * 0.5, wrist.1 + y * 0.5 + thick * 0.7);
        f.rope(&[wrist, bend, tip], thick, thick * 0.8, paint);
        claw(f, tip, long, 0.6, mix(paint, hot, 0.5));
    }
}

/// An arm and its hand, given by the shoulder, the elbow and the wrist.
struct Reach<'a> {
    far: [P; 3],
    near: [P; 3],
    tips: &'a [P],
    thick: f32,
    claw: f32,
}

impl Reach<'_> {
    fn build(&self, r: &mut Rig) {
        let hot = r.hot;
        let thick = if r.stout {
            self.thick * 1.3
        } else {
            self.thick
        };
        let [shoulder, elbow, wrist] = self.far;
        let f = r.hang(FarArm, shoulder);
        fingers(f, wrist, self.tips, thick * 0.8, self.claw, FAR, hot);
        f.bone(elbow, wrist, thick * 0.75, FAR);
        f.bone(shoulder, elbow, thick * 0.95, FAR);
        let [shoulder, elbow, wrist] = self.near;
        r.hang(Arm, shoulder).bone(shoulder, elbow, thick, IVORY);
        let f = r.hang(Hand, elbow);
        fingers(f, wrist, self.tips, thick * 0.8, self.claw, IVORY, hot);
        f.bone(elbow, wrist, thick * 0.78, IVORY);
    }

    /// The same of the painted animal, with half its width at the shoulder, elbow and wrist.
    fn skin(&self, r: &mut Rig, wide: [f32; 3]) {
        let (coat, dark) = (r.coat, mix(r.coat, INK, 0.45));
        let [shoulder, elbow, wrist] = self.far;
        let f = r.skin(FarArm);
        f.limb(shoulder, elbow, wide[0] * 0.9, wide[1] * 0.9, dark);
        f.limb(elbow, wrist, wide[1] * 0.9, wide[2] * 0.9, dark);
        let [shoulder, elbow, wrist] = self.near;
        r.skin(Arm).limb(shoulder, elbow, wide[0], wide[1], coat);
        r.skin(Hand).limb(elbow, wrist, wide[1], wide[2], coat);
    }
}

fn styracosaurus(r: &mut Rig) {
    let fine = r.fine;
    let hot = r.hot;
    r.hang(Back, (30.0, 250.0));
    r.spine(
        Back,
        &[
            (-120.0, 252.0),
            (-30.0, 286.0),
            (60.0, 290.0),
            (150.0, 262.0),
        ],
        13,
        (&blend(25.0, 27.0), &|t| 22.0 + 14.0 * hump(t), &|_| 0.0),
    );
    r.pelvis((144.0, 244.0), 112.0, true);
    // Its tail was rather short.
    r.hang(Tail, (170.0, 252.0));
    r.spine(
        Tail,
        &[(164.0, 254.0), (226.0, 226.0), (286.0, 186.0)],
        8,
        (&blend(25.0, 16.0), &blend(24.0, 13.0), &blend(28.0, 14.0)),
    );
    r.hang(Whip, (286.0, 186.0));
    r.spine(
        Whip,
        &[(286.0, 186.0), (336.0, 152.0), (392.0, 132.0)],
        8,
        (&blend(16.0, 7.0), &blend(11.0, 2.0), &blend(12.0, 2.0)),
    );
    r.ribs(
        &[(-112.0, 244.0), (-20.0, 278.0), (100.0, 274.0)],
        11,
        &|t| 82.0 + 82.0 * hump(0.12 + t * 0.8),
        11.0,
    );
    r.hang(Neck, (-120.0, 248.0));
    r.spine(
        Neck,
        &[(-196.0, 228.0), (-160.0, 236.0), (-120.0, 252.0)],
        5,
        (&|_| 25.0, &|_| 14.0, &|_| 0.0),
    );
    let far_leg = [(172.0, 234.0), (150.0, 146.0), (194.0, 52.0), (182.0, 6.0)];
    let leg = [(140.0, 244.0), (100.0, 150.0), (142.0, 50.0), (126.0, 0.0)];
    let far_arm = [(-72.0, 192.0), (-36.0, 120.0), (-54.0, 46.0), (-64.0, 6.0)];
    let arm = [
        (-104.0, 194.0),
        (-64.0, 118.0),
        (-100.0, 44.0),
        (-112.0, 0.0),
    ];
    r.leg(FarLeg, (170.0, 234.0), &far_leg, 20.0, Foot::Pillar);
    r.leg(Leg, (140.0, 244.0), &leg, 22.0, Foot::Pillar);
    r.leg(FarArm, (-70.0, 190.0), &far_arm, 17.0, Foot::Pillar);
    r.leg(Arm, (-104.0, 192.0), &arm, 19.0, Foot::Pillar);
    r.shoulder(Arm, (-100.0, 200.0), 108.0, 0.72);

    let at = (-194.0, 212.0);
    let behind = mix(r.coat, INK, 0.35);
    let f = r.hang(Skull, at);
    f.within(at, 0.1, Vec2::splat(0.96), |f| {
        // Three long spikes on each side of the frill, the middle ones the longest.
        let spikes: [(P, P, f32); 3] = [
            ((38.0, 118.0), (34.0, 272.0), 31.0),
            ((82.0, 98.0), (158.0, 236.0), 32.0),
            ((100.0, 54.0), (216.0, 128.0), 29.0),
        ];
        for (from, to, wide) in spikes {
            let bend = ((from.0 + to.0) / 2.0 - 4.0, (from.1 + to.1) / 2.0 + 4.0);
            let by = |(x, y): P| (x - 27.0, y + 9.0);
            f.rope(&[by(from), by(bend), by(to)], wide * 0.85, 2.5, FAR);
        }
        for (from, to, wide) in spikes {
            let bend = ((from.0 + to.0) / 2.0 - 4.0, (from.1 + to.1) / 2.0 + 4.0);
            f.rope(&[from, bend, to], wide, 2.5, mix(IVORY, hot, 0.36));
        }
        // Small ones below them, down to the cheek.
        for (x, y, turn) in [
            (104.0, 14.0, -0.1),
            (84.0, -24.0, -0.5),
            (54.0, -52.0, -0.9),
        ] {
            let way = Vec2::from_angle(turn);
            let side = way.perp() * 13.0;
            f.coat(
                &[
                    (x + side.x, y + side.y),
                    (x + way.x * 30.0, y + way.y * 30.0),
                    (x - side.x, y - side.y),
                ],
                mix(IVORY, hot, 0.36),
            );
        }
        f.coat(
            &[
                (-62.0, 32.0),
                (-34.0, 84.0),
                (6.0, 124.0),
                (50.0, 136.0),
                (90.0, 116.0),
                (110.0, 72.0),
                (108.0, 18.0),
                (76.0, -36.0),
                (24.0, -58.0),
                (-24.0, -36.0),
            ],
            IVORY,
        );
        // There is a large opening in the frill.
        f.patch(
            &[
                (14.0, 86.0),
                (50.0, 100.0),
                (76.0, 74.0),
                (76.0, 32.0),
                (50.0, 14.0),
                (24.0, 40.0),
            ],
            if fine { behind } else { INK },
        );
        f.coat(
            &[
                (6.0, 18.0),
                (-34.0, 50.0),
                (-78.0, 52.0),
                (-118.0, 34.0),
                (-176.0, 30.0),
                (-212.0, 8.0),
                (-232.0, -34.0),
                (-230.0, -84.0),
                (-206.0, -68.0),
                (-160.0, -62.0),
                (-104.0, -62.0),
                (-60.0, -56.0),
                (-32.0, -92.0),
                (-10.0, -54.0),
                (14.0, -20.0),
            ],
            IVORY,
        );
        // Only a small lump over the eye.
        f.ball((-78.0, 48.0), 15.0, 10.0, IVORY);
        hole(f, (-78.0, 18.0), 17.0, 16.0);
        f.patch(
            &[
                (-176.0, -4.0),
                (-166.0, -24.0),
                (-188.0, -42.0),
                (-212.0, -36.0),
                (-206.0, -8.0),
            ],
            INK,
        );
        hole(f, (-28.0, -8.0), 8.0, 13.0);
        // One great horn on its nose.
        f.rope(
            &[(-172.0, 14.0), (-184.0, 88.0), (-190.0, 172.0)],
            45.0,
            3.0,
            mix(IVORY, hot, 0.3),
        );
    });
    r.eye = ((-269.0, 221.0), 11.0);
    let hinge = (-216.0, 148.0);
    r.hang(Jaw, hinge).within(at, 0.1, Vec2::splat(0.96), |f| {
        f.coat(
            &[
                (-12.0, -54.0),
                (-16.0, -88.0),
                (-66.0, -110.0),
                (-132.0, -114.0),
                (-186.0, -118.0),
                (-218.0, -92.0),
                (-196.0, -86.0),
                (-144.0, -80.0),
                (-68.0, -74.0),
            ],
            IVORY,
        );
    });

    let coat = r.coat;
    r.skin(Skull).within(at, 0.1, Vec2::splat(0.96), |f| {
        f.coat(
            &[
                (-84.0, 62.0),
                (-48.0, 102.0),
                (0.0, 146.0),
                (52.0, 160.0),
                (108.0, 138.0),
                (134.0, 80.0),
                (130.0, 10.0),
                (90.0, -62.0),
                (20.0, -92.0),
                (-60.0, -122.0),
                (-146.0, -130.0),
                (-212.0, -124.0),
                (-250.0, -76.0),
                (-236.0, 10.0),
                (-180.0, 46.0),
            ],
            coat,
        );
        spots(f, &[((-10.0, 126.0), (96.0, 128.0), 5, 7.0)], hot);
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-190.0, 262.0),
            (-100.0, 306.0),
            (40.0, 334.0),
            (170.0, 308.0),
            (246.0, 254.0),
            (232.0, 184.0),
            (150.0, 134.0),
            (40.0, 96.0),
            (-70.0, 104.0),
            (-160.0, 150.0),
        ],
        coat,
    );
    // Stripes down its sides.
    for k in 0..6 {
        let x = -70.0 + 46.0 * k as f32;
        let top = 306.0 + 14.0 * hump((k as f32 + 0.6) / 6.0);
        f.mark(
            &[(x, top), (x + 15.0, top - 30.0), (x + 4.0, top - 60.0)],
            10.0,
            mix(coat, hot, 0.62),
        );
    }
    r.skin(Tail).rope(
        &[(166.0, 236.0), (230.0, 214.0), (294.0, 180.0)],
        126.0,
        58.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(282.0, 186.0), (340.0, 150.0), (416.0, 126.0)],
        62.0,
        5.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [60.0, 38.0, 26.0]);
    r.haunch(Leg, &leg, [68.0, 44.0, 28.0]);
    r.haunch(FarArm, &far_arm, [40.0, 30.0, 22.0]);
    r.haunch(Arm, &arm, [46.0, 33.0, 24.0]);
}

fn gallimimus(r: &mut Rig) {
    let hot = r.hot;
    r.hang(Back, (60.0, 300.0));
    r.spine(
        Back,
        &[(-96.0, 300.0), (-10.0, 314.0), (76.0, 304.0)],
        12,
        (&|_| 19.0, &|_| 15.0, &|_| 0.0),
    );
    r.pelvis((66.0, 290.0), 96.0, false);
    r.hang(Tail, (90.0, 300.0));
    r.spine(
        Tail,
        &[(80.0, 304.0), (170.0, 292.0), (270.0, 286.0)],
        12,
        (&blend(18.0, 12.0), &blend(17.0, 8.0), &blend(20.0, 10.0)),
    );
    r.hang(Whip, (270.0, 286.0));
    r.spine(
        Whip,
        &[(270.0, 286.0), (370.0, 290.0), (476.0, 306.0)],
        15,
        (&blend(12.0, 5.0), &blend(7.0, 2.0), &blend(8.0, 2.0)),
    );
    r.ribs(
        &[(-88.0, 294.0), (-10.0, 306.0), (44.0, 302.0)],
        10,
        &|t| 62.0 + 40.0 * hump(0.1 + t * 0.7),
        7.5,
    );
    // A long neck, as an ostrich has.
    r.hang(Neck, (-96.0, 300.0));
    let neck: [P; 5] = [
        (-244.0, 446.0),
        (-206.0, 420.0),
        (-196.0, 364.0),
        (-164.0, 312.0),
        (-96.0, 300.0),
    ];
    r.spine(
        Neck,
        &neck,
        13,
        (&blend(11.0, 18.0), &blend(3.0, 11.0), &|_| 0.0),
    );
    // And legs to match, longest below the knee.
    let far_leg = [(84.0, 286.0), (8.0, 214.0), (84.0, 112.0), (62.0, 6.0)];
    let leg = [(62.0, 288.0), (-24.0, 212.0), (44.0, 108.0), (10.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 14.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 15.5, Foot::Talons);
    let reach = Reach {
        far: [(-76.0, 246.0), (-44.0, 180.0), (-104.0, 146.0)],
        near: [(-104.0, 246.0), (-72.0, 172.0), (-140.0, 138.0)],
        tips: &[(-30.0, 2.0), (-36.0, -14.0), (-28.0, -28.0)],
        thick: 9.0,
        claw: 17.0,
    };
    reach.build(r);
    r.shoulder(Arm, (-102.0, 248.0), 88.0, 0.36);

    // A small head, with a beak and no teeth.
    let at = (-242.0, 448.0);
    r.hang(Skull, at).within(at, 0.12, Vec2::splat(1.06), |f| {
        f.coat(
            &[
                (4.0, 6.0),
                (-8.0, 25.0),
                (-32.0, 31.0),
                (-54.0, 20.0),
                (-80.0, 6.0),
                (-106.0, -7.0),
                (-110.0, -17.0),
                (-80.0, -15.0),
                (-44.0, -13.0),
                (-18.0, -22.0),
                (2.0, -20.0),
                (9.0, -6.0),
            ],
            IVORY,
        );
        // The horny part of the beak.
        f.patch(
            &[
                (-80.0, 6.0),
                (-106.0, -7.0),
                (-112.0, -18.0),
                (-82.0, -14.0),
            ],
            mix(IVORY, hot, 0.55),
        );
        hole(f, (-29.0, 9.0), 14.0, 14.0);
        f.patch(
            &[(-50.0, 9.0), (-68.0, 1.0), (-74.0, -7.0), (-52.0, -7.0)],
            INK,
        );
        hole(f, (-88.0, -5.0), 6.0, 2.6);
        hole(f, (-6.0, 1.0), 4.0, 8.0);
    });
    r.eye = ((-274.0, 454.0), 9.5);
    r.hang(Jaw, (-240.0, 426.0))
        .within(at, 0.12, Vec2::splat(1.06), |f| {
            f.coat(
                &[
                    (0.0, -22.0),
                    (-10.0, -34.0),
                    (-46.0, -31.0),
                    (-84.0, -29.0),
                    (-107.0, -23.0),
                    (-80.0, -20.0),
                    (-40.0, -20.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    let paints = [coat, mix(coat, hot, 0.55)];
    let f = r.skin(Whip);
    feathers(
        f,
        (330.0, 290.0),
        (486.0, 308.0),
        (0.9, 0.42),
        7,
        74.0,
        paints,
    );
    feathers(
        f,
        (330.0, 286.0),
        (486.0, 304.0),
        (0.93, -0.3),
        7,
        74.0,
        paints,
    );
    f.rope(
        &[(262.0, 286.0), (370.0, 290.0), (486.0, 308.0)],
        42.0,
        10.0,
        coat,
    );
    r.skin(Tail).rope(
        &[(76.0, 288.0), (170.0, 284.0), (274.0, 286.0)],
        104.0,
        42.0,
        coat,
    );
    let f = r.skin(Back);
    f.coat(
        &[
            (-150.0, 312.0),
            (-90.0, 336.0),
            (20.0, 348.0),
            (116.0, 332.0),
            (140.0, 274.0),
            (70.0, 214.0),
            (-30.0, 184.0),
            (-116.0, 198.0),
            (-156.0, 252.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-86.0, 322.0), (100.0, 320.0), 9, 6.0),
            ((-60.0, 300.0), (80.0, 300.0), 7, 4.5),
        ],
        hot,
    );
    r.skin(Neck).rope(
        &[
            (-242.0, 448.0),
            (-204.0, 418.0),
            (-192.0, 362.0),
            (-158.0, 306.0),
            (-84.0, 276.0),
        ],
        38.0,
        112.0,
        coat,
    );
    r.skin(Skull).within(at, 0.12, Vec2::splat(1.06), |f| {
        feathers(f, (-30.0, 30.0), (8.0, 12.0), (0.72, 0.72), 5, 34.0, paints);
        f.coat(
            &[
                (18.0, 8.0),
                (-8.0, 37.0),
                (-40.0, 41.0),
                (-70.0, 20.0),
                (-100.0, 2.0),
                (-96.0, -34.0),
                (-40.0, -44.0),
                (10.0, -38.0),
            ],
            coat,
        );
    });
    feathers(
        r.skin(Hand),
        (-74.0, 172.0),
        (-138.0, 138.0),
        (0.62, -0.72),
        7,
        72.0,
        paints,
    );
    reach.skin(r, [27.0, 17.0, 10.0]);
    r.haunch(FarLeg, &far_leg, [44.0, 25.0, 11.0]);
    r.haunch(Leg, &leg, [52.0, 28.0, 12.0]);
}

fn deinonychus(r: &mut Rig) {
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
    r.leg(FarLeg, far_leg[0], &far_leg, 15.5, Foot::Sickle);
    r.leg(Leg, leg[0], &leg, 17.0, Foot::Sickle);
    // Three long fingers on each hand.
    let hand = |f: &mut Figure, at: P, paint: Color| {
        for (x, y) in [(-50.0, -4.0), (-60.0, -28.0), (-42.0, -48.0)] {
            let tip = (at.0 + x, at.1 + y);
            f.rope(
                &[at, (at.0 + x * 0.5, at.1 + y * 0.5 + 6.0), tip],
                8.0,
                6.0,
                paint,
            );
            claw(f, tip, 25.0, 0.6, mix(paint, hot, 0.5));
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

    // A strong skull with a straight nose.
    let at = (-212.0, 366.0);
    r.hang(Skull, at).within(at, 0.08, Vec2::splat(1.12), |f| {
        teeth(
            f,
            (-164.0, -16.0),
            (-70.0, -18.0),
            if fine { 12 } else { 5 },
            13.0,
            IVORY,
        );
        f.coat(
            &[
                (4.0, 10.0),
                (-16.0, 36.0),
                (-46.0, 42.0),
                (-74.0, 38.0),
                (-104.0, 32.0),
                (-138.0, 25.0),
                (-164.0, 14.0),
                (-174.0, -4.0),
                (-168.0, -17.0),
                (-112.0, -18.0),
                (-60.0, -18.0),
                (-30.0, -34.0),
                (-4.0, -30.0),
                (10.0, -8.0),
            ],
            IVORY,
        );
        hole(f, (-44.0, 15.0), 15.0, 16.0);
        f.patch(
            &[(-72.0, 22.0), (-94.0, 19.0), (-116.0, -4.0), (-74.0, -6.0)],
            INK,
        );
        hole(f, (-128.0, 5.0), 8.0, 5.0);
        hole(f, (-153.0, 7.0), 9.0, 5.0);
        hole(f, (-13.0, 0.0), 7.0, 15.0);
    });
    r.eye = ((-262.0, 379.0), 10.0);
    r.hang(Jaw, (-216.0, 334.0))
        .within(at, 0.08, Vec2::splat(1.12), |f| {
            teeth(
                f,
                (-160.0, -36.0),
                (-72.0, -40.0),
                if fine { 10 } else { 5 },
                -9.0,
                IVORY,
            );
            f.coat(
                &[
                    (-4.0, -32.0),
                    (-14.0, -54.0),
                    (-62.0, -56.0),
                    (-122.0, -50.0),
                    (-168.0, -38.0),
                    (-164.0, -31.0),
                    (-110.0, -36.0),
                    (-50.0, -38.0),
                ],
                IVORY,
            );
        });

    // Its family had feathers.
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
    for k in 0..7 {
        let x = -80.0 + 26.0 * k as f32;
        f.mark(&[(x, 302.0), (x + 8.0, 282.0), (x, 262.0)], 6.0, hot);
    }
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

fn plateosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (60.0, 270.0));
    r.spine(
        Back,
        &[(-104.0, 268.0), (-20.0, 290.0), (84.0, 278.0)],
        14,
        (&|_| 24.0, &|_| 17.0, &|_| 0.0),
    );
    r.pelvis((70.0, 260.0), 106.0, false);
    // A long and heavy tail.
    r.hang(Tail, (96.0, 272.0));
    r.spine(
        Tail,
        &[(88.0, 276.0), (190.0, 252.0), (290.0, 232.0)],
        13,
        (&blend(25.0, 17.0), &blend(25.0, 13.0), &blend(32.0, 17.0)),
    );
    r.hang(Whip, (290.0, 232.0));
    r.spine(
        Whip,
        &[(290.0, 232.0), (386.0, 222.0), (486.0, 240.0)],
        15,
        (&blend(17.0, 7.0), &blend(12.0, 2.0), &blend(15.0, 2.0)),
    );
    r.ribs(
        &[(-96.0, 260.0), (-14.0, 282.0), (48.0, 276.0)],
        11,
        &|t| 88.0 + 52.0 * hump(0.12 + t * 0.76),
        9.5,
    );
    r.hang(Neck, (-104.0, 268.0));
    r.spine(
        Neck,
        &[
            (-342.0, 392.0),
            (-300.0, 380.0),
            (-240.0, 330.0),
            (-176.0, 280.0),
            (-104.0, 268.0),
        ],
        10,
        (&blend(13.0, 23.0), &blend(4.0, 13.0), &|_| 0.0),
    );
    let far_leg = [(92.0, 256.0), (30.0, 168.0), (98.0, 74.0), (66.0, 6.0)];
    let leg = [(66.0, 260.0), (-6.0, 170.0), (58.0, 70.0), (20.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 21.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 23.0, Foot::Talons);
    let reach = Reach {
        far: [(-78.0, 206.0), (-46.0, 144.0), (-92.0, 110.0)],
        near: [(-108.0, 206.0), (-78.0, 136.0), (-134.0, 104.0)],
        tips: &[(-26.0, -18.0), (-12.0, -32.0)],
        thick: 14.0,
        claw: 18.0,
    };
    // The claw of the thumb is by far the largest, and points inwards.
    let thumb = |f: &mut Figure, (x, y): P, paint: Color| {
        f.rope(&[(x, y), (x - 20.0, y + 13.0)], 13.0, 12.0, paint);
        claw(f, (x - 20.0, y + 12.0), 46.0, 0.62, mix(paint, hot, 0.62));
    };
    thumb(r.on(FarArm), reach.far[2], FAR);
    reach.build(r);
    thumb(r.on(Hand), reach.near[2], IVORY);
    r.shoulder(Arm, (-108.0, 210.0), 106.0, 0.6);

    // A small head, with leaf-shaped teeth.
    let at = (-340.0, 394.0);
    r.hang(Skull, at).within(at, 0.16, Vec2::splat(1.1), |f| {
        teeth(
            f,
            (-90.0, -13.0),
            (-38.0, -14.0),
            if fine { 9 } else { 4 },
            8.0,
            IVORY,
        );
        f.coat(
            &[
                (4.0, 8.0),
                (-10.0, 27.0),
                (-34.0, 31.0),
                (-58.0, 24.0),
                (-84.0, 17.0),
                (-101.0, 2.0),
                (-98.0, -13.0),
                (-60.0, -14.0),
                (-30.0, -16.0),
                (-4.0, -28.0),
                (10.0, -8.0),
            ],
            IVORY,
        );
        hole(f, (-30.0, 11.0), 12.0, 12.0);
        f.patch(
            &[(-48.0, 12.0), (-62.0, 8.0), (-66.0, -5.0), (-48.0, -5.0)],
            INK,
        );
        hole(f, (-83.0, 5.0), 9.0, 6.0);
        hole(f, (-9.0, 2.0), 5.0, 10.0);
    });
    r.eye = ((-375.0, 402.0), 8.5);
    r.hang(Jaw, (-342.0, 366.0))
        .within(at, 0.16, Vec2::splat(1.1), |f| {
            f.coat(
                &[
                    (-2.0, -26.0),
                    (-14.0, -42.0),
                    (-54.0, -36.0),
                    (-90.0, -34.0),
                    (-98.0, -22.0),
                    (-60.0, -24.0),
                    (-30.0, -26.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-346.0, 394.0),
            (-300.0, 376.0),
            (-238.0, 324.0),
            (-168.0, 264.0),
            (-80.0, 230.0),
        ],
        46.0,
        146.0,
        coat,
    );
    let f = r.skin(Back);
    f.coat(
        &[
            (-154.0, 280.0),
            (-80.0, 314.0),
            (30.0, 326.0),
            (134.0, 304.0),
            (166.0, 236.0),
            (90.0, 166.0),
            (-20.0, 122.0),
            (-110.0, 134.0),
            (-160.0, 200.0),
        ],
        coat,
    );
    for k in 0..7 {
        let x = -100.0 + 36.0 * k as f32;
        let y = 296.0 + 10.0 * hump(k as f32 / 6.0);
        f.dot((x, y), 11.0, 9.0, mix(coat, hot, 0.7));
        f.dot((x, y), 5.0, 4.0, coat);
    }
    r.skin(Tail).rope(
        &[(80.0, 254.0), (190.0, 240.0), (296.0, 230.0)],
        148.0,
        74.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(286.0, 230.0), (386.0, 220.0), (506.0, 242.0)],
        76.0,
        7.0,
        coat,
    );
    r.skin(Skull).within(at, 0.16, Vec2::splat(1.1), |f| {
        f.coat(
            &[
                (20.0, 12.0),
                (-12.0, 40.0),
                (-60.0, 35.0),
                (-98.0, 22.0),
                (-112.0, -6.0),
                (-104.0, -42.0),
                (-40.0, -50.0),
                (12.0, -44.0),
            ],
            coat,
        );
    });
    reach.skin(r, [34.0, 23.0, 17.0]);
    r.haunch(FarLeg, &far_leg, [58.0, 37.0, 20.0]);
    r.haunch(Leg, &leg, [68.0, 42.0, 22.0]);
}

fn carnotaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (66.0, 290.0));
    r.spine(
        Back,
        &[(-112.0, 300.0), (-20.0, 310.0), (80.0, 296.0)],
        13,
        (&blend(25.0, 26.0), &|_| 19.0, &|_| 0.0),
    );
    r.pelvis((68.0, 280.0), 120.0, false);
    r.hang(Tail, (98.0, 290.0));
    r.spine(
        Tail,
        &[(84.0, 296.0), (190.0, 284.0), (294.0, 280.0)],
        12,
        (&blend(26.0, 16.0), &blend(24.0, 12.0), &blend(28.0, 15.0)),
    );
    r.hang(Whip, (294.0, 280.0));
    r.spine(
        Whip,
        &[(294.0, 280.0), (384.0, 284.0), (484.0, 304.0)],
        14,
        (&blend(16.0, 6.0), &blend(10.0, 2.0), &blend(12.0, 2.0)),
    );
    r.ribs(
        &[(-104.0, 292.0), (-20.0, 302.0), (42.0, 294.0)],
        11,
        &|t| 80.0 + 48.0 * hump(0.08 + t * 0.76),
        10.0,
    );
    // Its neck was thick and strong.
    r.hang(Neck, (-112.0, 300.0));
    r.spine(
        Neck,
        &[
            (-222.0, 388.0),
            (-196.0, 362.0),
            (-168.0, 318.0),
            (-112.0, 300.0),
        ],
        9,
        (&blend(23.0, 27.0), &blend(17.0, 21.0), &|_| 0.0),
    );
    let far_leg = [(92.0, 274.0), (26.0, 192.0), (100.0, 94.0), (64.0, 6.0)];
    let leg = [(66.0, 278.0), (-14.0, 194.0), (58.0, 90.0), (16.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 19.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 21.0, Foot::Talons);
    // Tiny arms: hardly anything below the elbow, and four stubs of fingers.
    let stubs = |f: &mut Figure, (x, y): P, paint: Color| {
        for (dx, dy) in [(-13.0, 3.0), (-15.0, -4.0), (-12.0, -11.0), (-5.0, -15.0)] {
            f.rope(&[(x, y), (x + dx, y + dy)], 6.5, 4.5, paint);
        }
    };
    let f = r.hang(FarArm, (-86.0, 214.0));
    stubs(f, (-80.0, 168.0), FAR);
    f.bone((-86.0, 214.0), (-76.0, 176.0), 9.0, FAR);
    r.shoulder(Arm, (-116.0, 218.0), 118.0, 0.54);
    r.hang(Arm, (-118.0, 212.0))
        .bone((-118.0, 212.0), (-108.0, 170.0), 11.0, IVORY);
    let f = r.hang(Hand, (-108.0, 170.0));
    stubs(f, (-116.0, 156.0), IVORY);
    f.rope(&[(-107.0, 170.0), (-116.0, 156.0)], 12.0, 11.0, IVORY);

    // Very short and deep, with a thick horn above each eye.
    let at = (-216.0, 392.0);
    r.hang(Skull, at).within(at, 0.0, Vec2::splat(1.06), |f| {
        teeth(
            f,
            (-124.0, -36.0),
            (-52.0, -40.0),
            if fine { 8 } else { 4 },
            17.0,
            IVORY,
        );
        f.coat(
            &[
                (-80.0, 44.0),
                (-98.0, 66.0),
                (-106.0, 98.0),
                (-78.0, 78.0),
                (-54.0, 48.0),
            ],
            mix(FAR, hot, 0.3),
        );
        f.coat(
            &[
                (6.0, 20.0),
                (-10.0, 46.0),
                (-40.0, 58.0),
                (-70.0, 54.0),
                (-98.0, 45.0),
                (-122.0, 26.0),
                (-134.0, -4.0),
                (-132.0, -34.0),
                (-90.0, -40.0),
                (-50.0, -42.0),
                (-28.0, -62.0),
                (-4.0, -56.0),
                (12.0, -16.0),
            ],
            IVORY,
        );
        f.patch(
            &[
                (-34.0, 36.0),
                (-56.0, 34.0),
                (-58.0, 16.0),
                (-46.0, -6.0),
                (-36.0, 12.0),
            ],
            INK,
        );
        f.patch(
            &[
                (-68.0, 30.0),
                (-92.0, 20.0),
                (-102.0, -4.0),
                (-94.0, -20.0),
                (-66.0, -18.0),
                (-60.0, 4.0),
            ],
            INK,
        );
        hole(f, (-117.0, 6.0), 6.0, 9.0);
        f.patch(
            &[
                (-14.0, 26.0),
                (-26.0, 18.0),
                (-26.0, -20.0),
                (-32.0, -38.0),
                (-12.0, -40.0),
                (-6.0, 0.0),
            ],
            INK,
        );
        // It leans outwards, over the eye.
        f.coat(
            &[
                (-56.0, 46.0),
                (-60.0, 74.0),
                (-52.0, 112.0),
                (-30.0, 84.0),
                (-18.0, 48.0),
                (-36.0, 40.0),
            ],
            mix(IVORY, hot, 0.5),
        );
    });
    r.eye = ((-263.0, 417.0), 8.2);
    r.hang(Jaw, (-226.0, 330.0))
        .within(at, 0.0, Vec2::splat(1.06), |f| {
            teeth(
                f,
                (-118.0, -72.0),
                (-54.0, -80.0),
                if fine { 7 } else { 4 },
                -11.0,
                IVORY,
            );
            // The lower jaw is slender beside the rest.
            f.coat(
                &[
                    (-6.0, -56.0),
                    (-14.0, -86.0),
                    (-54.0, -98.0),
                    (-104.0, -92.0),
                    (-130.0, -72.0),
                    (-118.0, -66.0),
                    (-70.0, -76.0),
                    (-34.0, -66.0),
                ],
                IVORY,
            );
            hole(f, (-42.0, -82.0), 9.0, 4.5);
        });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-236.0, 388.0),
            (-196.0, 358.0),
            (-156.0, 306.0),
            (-76.0, 270.0),
        ],
        106.0,
        166.0,
        coat,
    );
    r.skin(Skull).within(at, 0.0, Vec2::splat(1.06), |f| {
        f.coat(
            &[
                (26.0, 24.0),
                (-8.0, 54.0),
                (-46.0, 65.0),
                (-102.0, 53.0),
                (-132.0, 30.0),
                (-145.0, -6.0),
                (-143.0, -66.0),
                (-126.0, -90.0),
                (-54.0, -106.0),
                (22.0, -78.0),
            ],
            coat,
        );
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-166.0, 316.0),
            (-90.0, 342.0),
            (30.0, 346.0),
            (140.0, 324.0),
            (172.0, 262.0),
            (90.0, 194.0),
            (-20.0, 154.0),
            (-116.0, 160.0),
            (-170.0, 224.0),
        ],
        coat,
    );
    // Rows of large bumps along its sides.
    spots(
        f,
        &[
            ((-110.0, 326.0), (120.0, 322.0), 9, 8.0),
            ((-120.0, 186.0), (60.0, 196.0), 7, 6.5),
        ],
        hot,
    );
    r.skin(Tail).rope(
        &[(76.0, 276.0), (190.0, 274.0), (300.0, 278.0)],
        140.0,
        62.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(288.0, 278.0), (384.0, 284.0), (506.0, 308.0)],
        64.0,
        6.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [60.0, 36.0, 17.0]);
    r.haunch(Leg, &leg, [70.0, 41.0, 19.0]);
    r.skin(FarArm).limb(
        (-86.0, 214.0),
        (-78.0, 172.0),
        20.0,
        12.0,
        mix(coat, INK, 0.45),
    );
    r.skin(Arm)
        .limb((-118.0, 212.0), (-108.0, 170.0), 23.0, 14.0, coat);
    r.skin(Hand)
        .limb((-108.0, 170.0), (-117.0, 154.0), 13.0, 10.0, coat);
}

fn therizinosaurus(r: &mut Rig) {
    let hot = r.hot;
    // It stands almost upright.
    let back: [P; 4] = [
        (-66.0, 330.0),
        (-14.0, 316.0),
        (50.0, 272.0),
        (112.0, 224.0),
    ];
    r.hang(Back, (100.0, 230.0));
    r.spine(Back, &back, 14, (&|_| 24.0, &|_| 15.0, &|_| 0.0));
    r.pelvis((106.0, 214.0), 124.0, true);
    r.hang(Tail, (124.0, 218.0));
    r.spine(
        Tail,
        &[(116.0, 222.0), (188.0, 186.0), (256.0, 162.0)],
        10,
        (&blend(24.0, 15.0), &blend(20.0, 9.0), &blend(24.0, 11.0)),
    );
    r.hang(Whip, (256.0, 162.0));
    r.spine(
        Whip,
        &[(256.0, 162.0), (308.0, 152.0), (368.0, 162.0)],
        9,
        (&blend(15.0, 7.0), &blend(8.0, 2.0), &blend(9.0, 2.0)),
    );
    // Room for a great deal of leaves.
    r.ribs(
        &[(-60.0, 322.0), (-8.0, 306.0), (76.0, 250.0)],
        12,
        &|t| 112.0 + 62.0 * hump(0.16 + t * 0.7),
        9.5,
    );
    r.hang(Neck, (-66.0, 330.0));
    let neck: [P; 5] = [
        (-216.0, 456.0),
        (-184.0, 440.0),
        (-164.0, 392.0),
        (-130.0, 346.0),
        (-66.0, 330.0),
    ];
    r.spine(
        Neck,
        &neck,
        13,
        (&blend(12.0, 22.0), &blend(3.0, 12.0), &|_| 0.0),
    );
    let far_leg = [(126.0, 210.0), (56.0, 146.0), (116.0, 62.0), (88.0, 6.0)];
    let leg = [(100.0, 214.0), (22.0, 146.0), (78.0, 58.0), (42.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 21.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 23.0, Foot::Talons);

    // Three claws like scythes on each hand: long, nearly straight, and curved at the tips.
    let scythes = |f: &mut Figure, (x, y): P, paint: Color| {
        for (k, (turn, long)) in [(0.06, 128.0), (0.36, 146.0), (0.7, 124.0)]
            .into_iter()
            .enumerate()
        {
            let way = Vec2::from_angle(std::f32::consts::PI + turn);
            let knuckle = (x + way.x * 24.0, y + way.y * 24.0);
            f.rope(&[(x, y), knuckle], 13.0, 12.0, paint);
            f.turned(knuckle, turn, |f| {
                f.coat(
                    &[
                        (8.0, 9.0),
                        (-long * 0.42, 12.0),
                        (-long * 0.8, 4.0),
                        (-long, -17.0),
                        (-long * 0.76, -6.0),
                        (-long * 0.4, -1.0),
                        (8.0, -8.0),
                    ],
                    mix(paint, hot, [0.62, 0.5, 0.62][k]),
                );
            });
        }
    };
    let f = r.hang(FarArm, (-34.0, 268.0));
    scythes(f, (-128.0, 234.0), FAR);
    f.bone((-34.0, 268.0), (-52.0, 196.0), 14.0, FAR);
    f.bone((-52.0, 196.0), (-126.0, 232.0), 11.0, FAR);
    r.shoulder(Arm, (-66.0, 264.0), 104.0, 0.36);
    r.hang(Arm, (-68.0, 260.0))
        .bone((-68.0, 260.0), (-66.0, 172.0), 16.0, IVORY);
    let f = r.hang(Hand, (-66.0, 172.0));
    scythes(f, (-144.0, 158.0), IVORY);
    f.bone((-66.0, 172.0), (-142.0, 158.0), 12.0, IVORY);

    // A small head, with a beak.
    let at = (-214.0, 458.0);
    r.hang(Skull, at).within(at, 0.1, Vec2::splat(1.06), |f| {
        teeth(f, (-62.0, -13.0), (-28.0, -14.0), 6, 6.0, IVORY);
        f.coat(
            &[
                (4.0, 6.0),
                (-8.0, 24.0),
                (-32.0, 28.0),
                (-54.0, 19.0),
                (-78.0, 11.0),
                (-93.0, -2.0),
                (-96.0, -20.0),
                (-74.0, -14.0),
                (-40.0, -14.0),
                (-16.0, -23.0),
                (4.0, -20.0),
                (9.0, -6.0),
            ],
            IVORY,
        );
        f.patch(
            &[(-70.0, 8.0), (-93.0, -2.0), (-97.0, -21.0), (-72.0, -13.0)],
            mix(IVORY, hot, 0.62),
        );
        hole(f, (-29.0, 8.0), 11.0, 11.0);
        f.patch(
            &[(-46.0, 8.0), (-58.0, 4.0), (-60.0, -6.0), (-46.0, -6.0)],
            INK,
        );
        hole(f, (-76.0, 2.0), 7.0, 3.4);
        hole(f, (-7.0, 0.0), 4.0, 8.0);
    });
    r.eye = ((-245.0, 463.0), 8.0);
    r.hang(Jaw, (-214.0, 434.0))
        .within(at, 0.1, Vec2::splat(1.06), |f| {
            f.coat(
                &[
                    (0.0, -22.0),
                    (-10.0, -36.0),
                    (-46.0, -34.0),
                    (-80.0, -34.0),
                    (-90.0, -25.0),
                    (-60.0, -22.0),
                    (-30.0, -22.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    let paints = [coat, mix(coat, hot, 0.5)];
    let f = r.skin(Whip);
    feathers(
        f,
        (290.0, 156.0),
        (376.0, 164.0),
        (0.9, 0.42),
        6,
        70.0,
        paints,
    );
    feathers(
        f,
        (290.0, 152.0),
        (376.0, 160.0),
        (0.93, -0.3),
        6,
        60.0,
        paints,
    );
    f.rope(
        &[(248.0, 162.0), (308.0, 152.0), (380.0, 164.0)],
        62.0,
        12.0,
        coat,
    );
    r.skin(Tail).rope(
        &[(106.0, 210.0), (184.0, 178.0), (264.0, 160.0)],
        140.0,
        64.0,
        coat,
    );
    let f = r.skin(Back);
    f.coat(
        &[
            (-110.0, 352.0),
            (-50.0, 366.0),
            (10.0, 344.0),
            (90.0, 284.0),
            (162.0, 234.0),
            (168.0, 170.0),
            (110.0, 116.0),
            (20.0, 96.0),
            (-66.0, 122.0),
            (-116.0, 200.0),
            (-128.0, 290.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-40.0, 346.0), (130.0, 230.0), 8, 7.0),
            ((-70.0, 132.0), (60.0, 112.0), 7, 6.0),
        ],
        hot,
    );
    let f = r.skin(Neck);
    feathers(
        f,
        (-186.0, 462.0),
        (-92.0, 356.0),
        (0.8, 0.5),
        8,
        40.0,
        paints,
    );
    f.rope(
        &[
            (-216.0, 456.0),
            (-182.0, 436.0),
            (-160.0, 388.0),
            (-122.0, 336.0),
            (-50.0, 296.0),
        ],
        42.0,
        140.0,
        coat,
    );
    r.skin(Skull).within(at, 0.1, Vec2::splat(1.06), |f| {
        f.coat(
            &[
                (18.0, 8.0),
                (-8.0, 34.0),
                (-40.0, 37.0),
                (-76.0, 20.0),
                (-86.0, -8.0),
                (-80.0, -40.0),
                (-40.0, -46.0),
                (12.0, -38.0),
            ],
            coat,
        );
    });
    let dark = mix(coat, INK, 0.45);
    r.skin(FarArm)
        .limb((-34.0, 268.0), (-52.0, 196.0), 32.0, 20.0, dark);
    r.skin(FarArm)
        .limb((-52.0, 196.0), (-128.0, 234.0), 20.0, 15.0, dark);
    feathers(
        r.skin(Hand),
        (-66.0, 170.0),
        (-140.0, 156.0),
        (0.5, -0.86),
        7,
        62.0,
        paints,
    );
    r.skin(Hand)
        .limb((-66.0, 172.0), (-144.0, 158.0), 22.0, 16.0, coat);
    r.skin(Arm)
        .limb((-68.0, 260.0), (-66.0, 172.0), 36.0, 23.0, coat);
    r.haunch(FarLeg, &far_leg, [60.0, 36.0, 20.0]);
    r.haunch(Leg, &leg, [70.0, 41.0, 22.0]);
}

fn giganotosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (70.0, 270.0));
    r.spine(
        Back,
        &[(-112.0, 284.0), (-24.0, 296.0), (82.0, 280.0)],
        13,
        (&blend(26.0, 28.0), &|t| 32.0 + 10.0 * hump(t), &|_| 0.0),
    );
    r.pelvis((70.0, 262.0), 124.0, false);
    r.hang(Tail, (100.0, 274.0));
    r.spine(
        Tail,
        &[(84.0, 280.0), (190.0, 268.0), (294.0, 266.0)],
        11,
        (&blend(27.0, 17.0), &blend(32.0, 15.0), &blend(32.0, 17.0)),
    );
    r.hang(Whip, (294.0, 266.0));
    r.spine(
        Whip,
        &[(294.0, 266.0), (386.0, 272.0), (488.0, 296.0)],
        13,
        (&blend(17.0, 7.0), &blend(12.0, 2.0), &blend(14.0, 2.0)),
    );
    r.ribs(
        &[(-104.0, 276.0), (-24.0, 288.0), (42.0, 276.0)],
        11,
        &|t| 80.0 + 54.0 * hump(0.08 + t * 0.76),
        10.5,
    );
    r.hang(Neck, (-112.0, 284.0));
    r.spine(
        Neck,
        &[
            (-222.0, 344.0),
            (-196.0, 328.0),
            (-166.0, 294.0),
            (-112.0, 284.0),
        ],
        8,
        (&blend(22.0, 27.0), &blend(15.0, 24.0), &|_| 0.0),
    );
    let far_leg = [(94.0, 256.0), (28.0, 174.0), (104.0, 86.0), (66.0, 6.0)];
    let leg = [(66.0, 260.0), (-8.0, 178.0), (64.0, 84.0), (20.0, 0.0)];
    r.leg(FarLeg, far_leg[0], &far_leg, 22.0, Foot::Talons);
    r.leg(Leg, leg[0], &leg, 24.0, Foot::Talons);
    // Three fingers on each hand.
    let reach = Reach {
        far: [(-86.0, 200.0), (-62.0, 152.0), (-104.0, 126.0)],
        near: [(-116.0, 200.0), (-90.0, 146.0), (-138.0, 118.0)],
        tips: &[(-26.0, 3.0), (-30.0, -14.0), (-20.0, -28.0)],
        thick: 11.5,
        claw: 21.0,
    };
    reach.build(r);
    r.shoulder(Arm, (-114.0, 204.0), 104.0, 0.56);

    // A long, low skull.
    let at = (-212.0, 346.0);
    r.hang(Skull, at).within(at, 0.06, Vec2::splat(1.12), |f| {
        teeth(
            f,
            (-230.0, -24.0),
            (-90.0, -30.0),
            if fine { 14 } else { 6 },
            23.0,
            IVORY,
        );
        f.coat(
            &[
                (6.0, 16.0),
                (-14.0, 40.0),
                (-46.0, 42.0),
                (-64.0, 56.0),
                (-84.0, 46.0),
                (-112.0, 40.0),
                (-140.0, 40.0),
                (-168.0, 34.0),
                (-198.0, 30.0),
                (-226.0, 14.0),
                (-242.0, -8.0),
                (-240.0, -26.0),
                (-180.0, -28.0),
                (-90.0, -32.0),
                (-46.0, -36.0),
                (-28.0, -56.0),
                (-4.0, -52.0),
                (12.0, -14.0),
            ],
            IVORY,
        );
        // The rough bones along the top of its nose.
        for k in 0..6 {
            f.ball(
                (-106.0 - 19.0 * k as f32, 37.0 - 2.2 * k as f32),
                11.0,
                5.5,
                IVORY,
            );
        }
        f.patch(
            &[
                (-46.0, 30.0),
                (-66.0, 34.0),
                (-72.0, 14.0),
                (-58.0, -8.0),
                (-50.0, 8.0),
                (-42.0, 18.0),
            ],
            INK,
        );
        f.patch(
            &[
                (-90.0, 26.0),
                (-122.0, 24.0),
                (-160.0, 2.0),
                (-162.0, -14.0),
                (-96.0, -14.0),
                (-84.0, 4.0),
            ],
            INK,
        );
        hole(f, (-178.0, 4.0), 7.0, 5.0);
        f.patch(
            &[(-200.0, 18.0), (-222.0, 8.0), (-226.0, -4.0), (-206.0, 0.0)],
            INK,
        );
        f.patch(
            &[
                (-16.0, 24.0),
                (-32.0, 20.0),
                (-30.0, -2.0),
                (-40.0, -22.0),
                (-16.0, -28.0),
                (-10.0, 0.0),
            ],
            INK,
        );
    });
    r.eye = ((-277.0, 368.0), 9.5);
    r.hang(Jaw, (-222.0, 292.0))
        .within(at, 0.06, Vec2::splat(1.12), |f| {
            teeth(
                f,
                (-222.0, -62.0),
                (-92.0, -70.0),
                if fine { 13 } else { 6 },
                -16.0,
                IVORY,
            );
            // It ends in a flat front, and a square chin that points down.
            f.block(
                &[
                    (-4.0, -50.0),
                    (-10.0, -76.0),
                    (-50.0, -98.0),
                    (-120.0, -94.0),
                    (-196.0, -88.0),
                    (-208.0, -106.0),
                    (-238.0, -106.0),
                    (-240.0, -60.0),
                    (-222.0, -58.0),
                    (-140.0, -66.0),
                    (-80.0, -66.0),
                    (-44.0, -56.0),
                ],
                IVORY,
            );
            hole(f, (-52.0, -76.0), 11.0, 5.5);
        });

    let coat = r.coat;
    r.skin(Neck).rope(
        &[
            (-240.0, 348.0),
            (-196.0, 326.0),
            (-152.0, 288.0),
            (-78.0, 256.0),
        ],
        92.0,
        168.0,
        coat,
    );
    r.skin(Skull).within(at, 0.06, Vec2::splat(1.12), |f| {
        f.coat(
            &[
                (28.0, 20.0),
                (-14.0, 54.0),
                (-66.0, 70.0),
                (-150.0, 54.0),
                (-216.0, 40.0),
                (-254.0, 4.0),
                (-254.0, -60.0),
                (-248.0, -118.0),
                (-204.0, -118.0),
                (-130.0, -108.0),
                (-20.0, -106.0),
                (28.0, -56.0),
            ],
            coat,
        );
    });
    let f = r.skin(Back);
    f.coat(
        &[
            (-170.0, 304.0),
            (-90.0, 342.0),
            (40.0, 346.0),
            (150.0, 318.0),
            (180.0, 248.0),
            (90.0, 172.0),
            (-20.0, 130.0),
            (-110.0, 136.0),
            (-168.0, 206.0),
        ],
        coat,
    );
    // Marked like cooling lava.
    for k in 0..6 {
        let x = -116.0 + 44.0 * k as f32;
        let y = 326.0 + 6.0 * hump(k as f32 / 5.0);
        f.mark(
            &[
                (x, y),
                (x + 16.0, y - 24.0),
                (x + 2.0, y - 44.0),
                (x + 18.0, y - 72.0),
            ],
            8.0,
            mix(coat, hot, 0.72),
        );
    }
    r.skin(Tail).rope(
        &[(80.0, 258.0), (190.0, 258.0), (300.0, 264.0)],
        148.0,
        68.0,
        coat,
    );
    r.skin(Whip).rope(
        &[(288.0, 264.0), (386.0, 272.0), (510.0, 300.0)],
        70.0,
        6.0,
        coat,
    );
    reach.skin(r, [26.0, 18.0, 13.0]);
    r.haunch(FarLeg, &far_leg, [62.0, 38.0, 20.0]);
    r.haunch(Leg, &leg, [72.0, 43.0, 22.0]);
}

fn argentinosaurus(r: &mut Rig) {
    let hot = r.hot;
    let fine = r.fine;
    r.hang(Back, (30.0, 226.0));
    r.spine(
        Back,
        &[(-116.0, 232.0), (-30.0, 250.0), (92.0, 230.0)],
        11,
        (&|_| 25.0, &|_| 15.0, &|_| 0.0),
    );
    r.pelvis((84.0, 214.0), 92.0, false);
    let tail: [P; 4] = [
        (92.0, 230.0),
        (180.0, 206.0),
        (260.0, 172.0),
        (330.0, 150.0),
    ];
    r.hang(Tail, (98.0, 228.0));
    r.spine(
        Tail,
        &tail,
        16,
        (&blend(23.0, 13.0), &blend(17.0, 6.0), &blend(20.0, 9.0)),
    );
    let whip: [P; 4] = [
        (330.0, 150.0),
        (400.0, 140.0),
        (460.0, 150.0),
        (512.0, 178.0),
    ];
    r.hang(Whip, (330.0, 150.0));
    r.spine(
        Whip,
        &whip,
        17,
        (&blend(12.0, 4.0), &blend(4.0, 0.0), &blend(6.0, 0.0)),
    );
    r.ribs(
        &[(-108.0, 224.0), (-30.0, 240.0), (56.0, 230.0)],
        11,
        &|t| 98.0 + 42.0 * hump(0.14 + t * 0.76),
        9.5,
    );
    r.hang(Neck, (-116.0, 232.0));
    r.spine(
        Neck,
        &[
            (-478.0, 400.0),
            (-420.0, 396.0),
            (-330.0, 352.0),
            (-230.0, 284.0),
            (-116.0, 232.0),
        ],
        14,
        (&blend(12.0, 27.0), &blend(3.0, 13.0), &blend(3.0, 7.0)),
    );
    // Legs like pillars.
    let far_leg = [(108.0, 208.0), (96.0, 116.0), (112.0, 34.0), (104.0, 6.0)];
    let leg = [(76.0, 212.0), (60.0, 116.0), (74.0, 32.0), (64.0, 0.0)];
    let far_arm = [(-70.0, 180.0), (-54.0, 108.0), (-66.0, 32.0), (-70.0, 6.0)];
    let arm = [
        (-104.0, 180.0),
        (-84.0, 106.0),
        (-102.0, 30.0),
        (-108.0, 0.0),
    ];
    r.leg(FarLeg, far_leg[0], &far_leg, 20.0, Foot::Pillar);
    r.leg(Leg, leg[0], &leg, 22.0, Foot::Pillar);
    r.leg(FarArm, far_arm[0], &far_arm, 18.0, Foot::Pillar);
    r.leg(Arm, arm[0], &arm, 20.0, Foot::Pillar);
    r.shoulder(Arm, (-104.0, 186.0), 86.0, 0.8);

    // The head is hardly longer than one bone of the neck.
    let at = (-476.0, 402.0);
    r.hang(Skull, at).within(at, 0.3, Vec2::splat(0.66), |f| {
        if fine {
            teeth(f, (-92.0, -20.0), (-58.0, -20.0), 6, 11.0, IVORY);
        }
        f.coat(
            &[
                (4.0, 6.0),
                (-8.0, 28.0),
                (-32.0, 36.0),
                (-54.0, 24.0),
                (-76.0, 8.0),
                (-98.0, -4.0),
                (-98.0, -20.0),
                (-60.0, -20.0),
                (-26.0, -26.0),
                (-4.0, -30.0),
                (8.0, -10.0),
            ],
            IVORY,
        );
        hole(f, (-27.0, 9.0), 11.0, 11.0);
        hole(f, (-48.0, 17.0), 7.0, 5.0);
        hole(f, (-56.0, -3.0), 9.0, 5.0);
    });
    r.eye = ((-495.0, 402.0), 5.6);
    r.hang(Jaw, (-474.0, 384.0))
        .within(at, 0.3, Vec2::splat(0.66), |f| {
            f.coat(
                &[
                    (-4.0, -28.0),
                    (-12.0, -44.0),
                    (-46.0, -40.0),
                    (-84.0, -44.0),
                    (-98.0, -30.0),
                    (-60.0, -28.0),
                    (-30.0, -32.0),
                ],
                IVORY,
            );
        });

    let coat = r.coat;
    let f = r.skin(Neck);
    f.rope(
        &[
            (-482.0, 402.0),
            (-420.0, 392.0),
            (-326.0, 342.0),
            (-222.0, 268.0),
            (-84.0, 204.0),
        ],
        32.0,
        138.0,
        coat,
    );
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let at = (-424.0 + 250.0 * t, 396.0 - 116.0 * t - 24.0 * t * t);
        f.dot(at, 4.0 + 4.0 * t, 4.0 + 4.0 * t, hot);
    }
    let f = r.skin(Back);
    f.coat(
        &[
            (-160.0, 252.0),
            (-90.0, 282.0),
            (20.0, 286.0),
            (120.0, 262.0),
            (152.0, 200.0),
            (110.0, 118.0),
            (0.0, 84.0),
            (-100.0, 94.0),
            (-158.0, 156.0),
        ],
        coat,
    );
    spots(
        f,
        &[
            ((-100.0, 266.0), (106.0, 254.0), 8, 8.0),
            ((-90.0, 108.0), (80.0, 110.0), 7, 6.0),
        ],
        hot,
    );
    r.skin(Skull).within(at, 0.3, Vec2::splat(0.66), |f| {
        f.coat(
            &[
                (22.0, 14.0),
                (-12.0, 46.0),
                (-50.0, 40.0),
                (-106.0, 4.0),
                (-108.0, -46.0),
                (-40.0, -54.0),
                (14.0, -44.0),
            ],
            coat,
        );
    });
    r.skin(Tail).rope(
        &[
            (76.0, 208.0),
            (180.0, 192.0),
            (260.0, 166.0),
            (336.0, 148.0),
        ],
        132.0,
        36.0,
        coat,
    );
    r.skin(Whip).rope(
        &[
            (324.0, 150.0),
            (400.0, 138.0),
            (462.0, 148.0),
            (524.0, 182.0),
        ],
        38.0,
        5.0,
        coat,
    );
    r.haunch(FarLeg, &far_leg, [50.0, 35.0, 27.0]);
    r.haunch(Leg, &leg, [58.0, 39.0, 29.0]);
    r.haunch(FarArm, &far_arm, [40.0, 30.0, 24.0]);
    r.haunch(Arm, &arm, [45.0, 33.0, 26.0]);
}
