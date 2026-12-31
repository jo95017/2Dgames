//! Small plates in front, spikes behind, one on each shoulder, and a very small head.

use super::Side;
use super::tools::{Bones, HOLE, HORN, Hips, Spines, along};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;
use crate::shared::ink::mix;

const HIP: P = (430.0, 300.0);
const TAIL: [P; 5] = [
    HIP,
    (330.0, 296.0),
    (210.0, 268.0),
    (100.0, 246.0),
    (10.0, 244.0),
];
const BACK: [P; 4] = [HIP, (510.0, 305.0), (600.0, 274.0), (680.0, 216.0)];
const NECK: [P; 4] = [
    (678.0, 217.0),
    (728.0, 188.0),
    (778.0, 176.0),
    (826.0, 182.0),
];

/// Pairs along a line, as (how far along, how tall, how sharp): 0 for a plate, 1 for a spike.
fn pairs(s: &mut Bones, line: &[P], lift: f32, pairs: &[(f32, f32, f32)]) {
    let places = along(line, 100);
    for far in [true, false] {
        let paint = if far {
            mix(s.colour(), HOLE, 0.34)
        } else {
            mix(s.colour(), HORN, 0.55)
        };
        for &(t, high, sharp) in pairs {
            // Those of the far row stand a little ahead.
            let (at, way) = places[(t * 100.0) as usize];
            let ahead = if way.x < 0.0 { -way } else { way };
            let root = at + ahead.perp() * lift + ahead * if far { 15.0 } else { 0.0 };
            let lean = 0.1 + 0.5 * sharp + if far { -0.12 } else { 0.0 };
            let wide = 0.36 - 0.27 * sharp;
            let turn = ahead.to_angle() + lean;
            s.b.within((root.x, root.y), turn, (high, high), |b| {
                let foot = 0.3 - 0.24 * sharp;
                let outline = [
                    (-wide * 0.6, -0.08),
                    (-wide, foot),
                    (0.0, 1.0),
                    (wide, foot),
                    (wide * 0.6, -0.08),
                ];
                // Small ones look the same with straight edges.
                if b.size() < 30.0 {
                    b.block(&outline, paint);
                } else {
                    let (near, far) = (wide * (0.75 - 0.3 * sharp), 0.62);
                    b.coat(
                        &[
                            outline[0],
                            outline[1],
                            (-near, far),
                            (-0.02, 1.0),
                            (0.02, 1.0),
                            (near, far),
                            outline[3],
                            outline[4],
                        ],
                        paint,
                    );
                }
            });
        }
    }
}

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => {
            pairs(
                s,
                &TAIL,
                24.0,
                &[
                    (0.1, 122.0, 1.0),
                    (0.28, 118.0, 1.0),
                    (0.46, 110.0, 1.0),
                    (0.64, 100.0, 1.0),
                    (0.81, 92.0, 1.0),
                ],
            );
            s.backbone(
                &TAIL,
                28,
                (30.0, 9.0),
                Spines {
                    up: &|t| 32.0 * (1.0 - t),
                    down: &|t| if t > 0.08 { 32.0 * (1.0 - t) } else { 0.0 },
                    lean: 0.4,
                },
            );
            // The last two point out behind.
            let horn = s.horn();
            let far = mix(horn, HOLE, 0.3);
            s.claw((22.0, 248.0), (-24.0, 268.0), (-74.0, 302.0), 17.0, far);
            s.claw((16.0, 242.0), (-34.0, 246.0), (-94.0, 262.0), 19.0, horn);
        }
        (Part::Back, _) => {
            // From plates to spikes, half way along.
            pairs(
                s,
                &BACK,
                32.0,
                &[
                    (0.08, 124.0, 1.0),
                    (0.27, 116.0, 0.9),
                    (0.46, 92.0, 0.5),
                    (0.64, 74.0, 0.0),
                    (0.8, 64.0, 0.0),
                    (0.95, 54.0, 0.0),
                ],
            );
            s.backbone(
                &BACK,
                14,
                (30.0, 26.0),
                Spines {
                    up: &|t| 38.0 - 12.0 * t,
                    down: &|_| 0.0,
                    lean: 0.1,
                },
            );
        }
        (Part::Neck, _) => {
            pairs(
                s,
                &NECK,
                16.0,
                &[
                    (0.1, 48.0, 0.0),
                    (0.32, 42.0, 0.0),
                    (0.54, 35.0, 0.0),
                    (0.76, 28.0, 0.0),
                ],
            );
            s.backbone(
                &NECK,
                11,
                (24.0, 16.0),
                Spines {
                    up: &|_| 12.0,
                    down: &|_| 0.0,
                    lean: 0.2,
                },
            );
        }
        (Part::Ribs, _) => s.ribs(
            &[(478.0, 302.0), (590.0, 276.0), (690.0, 208.0)],
            13,
            8.5,
            |t| 96.0 + 72.0 * (0.3 + t * 2.3).sin().max(0.0) - 56.0 * t,
            0.3,
        ),
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(434.0, 284.0), (430.0, 156.0), (392.0, 54.0), (398.0, 22.0)],
                &[33.0, 27.0, 25.0],
            );
            s.hooves((398.0, 23.0), &[(430.0, 7.0), (416.0, 4.0)], 15.0);
        }
        (Part::BackLegs, Side::Near) => {
            s.hips(HIP, 0.98, Hips::Bird);
            s.leg(
                &[(442.0, 288.0), (470.0, 158.0), (456.0, 54.0), (464.0, 22.0)],
                &[41.0, 31.0, 28.0],
            );
            s.hooves(
                (464.0, 24.0),
                &[(504.0, 9.0), (490.0, 5.0), (476.0, 3.0)],
                17.0,
            );
        }
        (Part::FrontLegs, Side::Far) => {
            s.leg(
                &[(716.0, 156.0), (738.0, 92.0), (742.0, 36.0), (752.0, 18.0)],
                &[28.0, 23.0, 20.0],
            );
            s.hooves((752.0, 18.0), &[(778.0, 6.0), (764.0, 4.0)], 12.0);
        }
        (Part::FrontLegs, Side::Near) => {
            s.shoulder((700.0, 168.0), -0.3, 0.92);
            s.leg(
                &[(696.0, 164.0), (656.0, 100.0), (678.0, 38.0), (690.0, 18.0)],
                &[35.0, 27.0, 23.0],
            );
            s.hooves((689.0, 20.0), &[(722.0, 8.0), (708.0, 5.0)], 14.0);
            // The spike of the shoulder.
            let horn = s.horn();
            s.b.ball((688.0, 176.0), 17.0, 15.0, horn);
            s.claw((690.0, 178.0), (626.0, 176.0), (540.0, 206.0), 25.0, horn);
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((824.0, 184.0), -0.4, 0.84, skull),
    }
}

fn skull(s: &mut Bones) {
    s.plate(&[
        (0.0, -8.0),
        (24.0, -12.0),
        (60.0, -12.0),
        (88.0, -10.0),
        (98.0, -14.0),
        (84.0, -24.0),
        (50.0, -26.0),
        (16.0, -24.0),
    ]);
    s.teeth((30.0, -8.0), (68.0, -8.0), 9, 5.0, 3.6, 0.0);
    s.plate(&[
        (-6.0, 8.0),
        (4.0, 20.0),
        (28.0, 23.0),
        (52.0, 18.0),
        (80.0, 11.0),
        (100.0, 0.0),
        (102.0, -14.0),
        (90.0, -9.0),
        (62.0, -8.0),
        (30.0, -8.0),
        (8.0, -16.0),
        (-4.0, -8.0),
    ]);
    // A beak at the very tip.
    s.b.coat(
        &[(92.0, 5.0), (101.0, 0.0), (102.0, -14.0), (91.0, -9.0)],
        HORN,
    );
    s.socket((32.0, 9.0), 7.5, 7.0);
    s.hole(&[(6.0, 2.0), (12.0, 12.0), (20.0, 8.0), (16.0, -5.0)]);
    s.socket((52.0, 4.0), 3.4, 2.6);
    s.hole(&[(74.0, 6.0), (88.0, 3.0), (86.0, -4.0), (74.0, 0.0)]);
}
