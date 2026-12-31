//! Plates in two rows down its back, four spikes on its tail, and a very small head.

use super::Side;
use super::tools::{Bones, Spines, along};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;
use crate::shared::ink::mix;

const HIP: P = (372.0, 318.0);

const TAIL: [P; 5] = [
    HIP,
    (280.0, 308.0),
    (170.0, 262.0),
    (80.0, 236.0),
    (-6.0, 244.0),
];
const BACK: [P; 4] = [HIP, (450.0, 330.0), (550.0, 300.0), (640.0, 232.0)];
const NECK: [P; 4] = [
    (638.0, 234.0),
    (690.0, 194.0),
    (740.0, 176.0),
    (792.0, 178.0),
];

/// Plates along a line, as (how far along, height, whether it is in the far row).
fn plates(s: &mut Bones, line: &[P], lift: f32, plates: &[(f32, f32, bool)]) {
    let places = along(line, 100);
    for far in [true, false] {
        for &(t, high, _) in plates.iter().filter(|it| it.2 == far) {
            let (at, way) = places[(t * 100.0) as usize];
            let way = if way.x < 0.0 { -way } else { way };
            let turn = way.to_angle() + 0.06;
            let base = s.colour();
            let paint = if far {
                mix(base, super::tools::HOLE, 0.34)
            } else {
                mix(base, super::tools::HORN, 0.4)
            };
            let root = at + way.perp() * lift * high.min(60.0) / 60.0;
            s.b.within((root.x, root.y), turn, (high, high), |b| {
                b.coat(
                    &[
                        (-0.16, -0.06),
                        (-0.42, 0.34),
                        (-0.3, 0.66),
                        (-0.05, 1.0),
                        (0.02, 1.02),
                        (0.26, 0.7),
                        (0.4, 0.36),
                        (0.16, -0.06),
                    ],
                    paint,
                );
                let vein = mix(paint, super::tools::HOLE, 0.22);
                for x in [-0.2, 0.0, 0.18] {
                    b.line(&[(x * 0.5, 0.1), (x, 0.42), (x * 0.7, 0.72)], 0.022, vein);
                }
            });
        }
    }
}

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => {
            // The far pair of spikes, then the near pair.
            let far = mix(s.horn(), super::tools::HOLE, 0.3);
            s.claw((52.0, 238.0), (34.0, 286.0), (-2.0, 332.0), 17.0, far);
            s.claw((14.0, 240.0), (-20.0, 276.0), (-62.0, 306.0), 17.0, far);
            plates(
                s,
                &TAIL,
                26.0,
                &[
                    (0.1, 104.0, false),
                    (0.26, 88.0, true),
                    (0.42, 70.0, false),
                    (0.57, 50.0, true),
                    (0.7, 34.0, false),
                ],
            );
            s.backbone(
                &TAIL,
                26,
                (32.0, 9.0),
                Spines {
                    up: &|t| 34.0 * (1.0 - t),
                    down: &|t| if t > 0.08 { 32.0 * (1.0 - t) } else { 0.0 },
                    lean: 0.4,
                },
            );
            let near = s.horn();
            s.claw((44.0, 236.0), (6.0, 262.0), (-46.0, 276.0), 19.0, near);
            s.claw((6.0, 240.0), (-34.0, 246.0), (-86.0, 240.0), 19.0, near);
        }
        (Part::Back, _) => {
            plates(
                s,
                &BACK,
                40.0,
                &[
                    (0.03, 118.0, true),
                    (0.2, 128.0, false),
                    (0.36, 122.0, true),
                    (0.52, 112.0, false),
                    (0.68, 96.0, true),
                    (0.84, 80.0, false),
                    (0.98, 64.0, true),
                ],
            );
            s.backbone(
                &BACK,
                15,
                (32.0, 28.0),
                Spines {
                    up: &|t| 44.0 - 14.0 * t,
                    down: &|_| 0.0,
                    lean: 0.1,
                },
            );
        }
        (Part::Neck, _) => {
            plates(
                s,
                &NECK,
                22.0,
                &[
                    (0.18, 50.0, false),
                    (0.36, 40.0, true),
                    (0.54, 32.0, false),
                    (0.72, 25.0, true),
                    (0.9, 18.0, false),
                ],
            );
            s.backbone(
                &NECK,
                11,
                (26.0, 17.0),
                Spines {
                    up: &|_| 14.0,
                    down: &|_| 0.0,
                    lean: 0.2,
                },
            );
        }
        (Part::Ribs, _) => {
            let line = [(430.0, 326.0), (550.0, 296.0), (650.0, 224.0)];
            s.ribs(
                &line,
                13,
                9.0,
                |t| 100.0 + 76.0 * (0.3 + t * 2.2).sin().max(0.0) - 70.0 * t,
                0.3,
            );
        }
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(384.0, 300.0), (384.0, 164.0), (336.0, 54.0), (344.0, 20.0)],
                &[34.0, 28.0, 26.0],
            );
            s.hooves((344.0, 22.0), &[(376.0, 7.0), (362.0, 4.0)], 15.0);
        }
        (Part::BackLegs, Side::Near) => {
            s.plate(&[
                (380.0, 300.0),
                (420.0, 262.0),
                (484.0, 236.0),
                (492.0, 248.0),
                (440.0, 280.0),
                (404.0, 312.0),
            ]);
            s.plate(&[
                (372.0, 304.0),
                (330.0, 258.0),
                (276.0, 226.0),
                (270.0, 238.0),
                (314.0, 276.0),
                (350.0, 314.0),
            ]);
            s.plate(&[
                (300.0, 326.0),
                (340.0, 346.0),
                (410.0, 348.0),
                (490.0, 338.0),
                (520.0, 316.0),
                (470.0, 314.0),
                (410.0, 294.0),
                (356.0, 298.0),
            ]);
            // Long and straight as a post.
            s.leg(
                &[(392.0, 306.0), (430.0, 166.0), (416.0, 54.0), (424.0, 22.0)],
                &[42.0, 32.0, 30.0],
            );
            s.hooves(
                (424.0, 24.0),
                &[(464.0, 9.0), (452.0, 5.0), (438.0, 3.0)],
                17.0,
            );
        }
        (Part::FrontLegs, Side::Far) => {
            s.leg(
                &[(684.0, 168.0), (700.0, 100.0), (706.0, 38.0), (718.0, 18.0)],
                &[30.0, 24.0, 22.0],
            );
            s.hooves((718.0, 19.0), &[(746.0, 6.0), (732.0, 4.0)], 13.0);
        }
        (Part::FrontLegs, Side::Near) => {
            s.plate(&[
                (676.0, 188.0),
                (676.0, 160.0),
                (650.0, 158.0),
                (622.0, 194.0),
                (566.0, 246.0),
                (576.0, 266.0),
                (634.0, 226.0),
            ]);
            s.leg(
                &[(662.0, 176.0), (622.0, 108.0), (642.0, 38.0), (654.0, 18.0)],
                &[38.0, 28.0, 24.0],
            );
            s.hooves((653.0, 20.0), &[(688.0, 8.0), (674.0, 5.0)], 14.0);
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((790.0, 180.0), -0.36, 0.98, skull),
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
    s.teeth((30.0, -8.0), (62.0, -8.0), 9, 5.0, 3.6, 0.0);
    s.plate(&[
        (-6.0, 8.0),
        (4.0, 20.0),
        (28.0, 22.0),
        (52.0, 18.0),
        (80.0, 12.0),
        (100.0, 0.0),
        (102.0, -14.0),
        (90.0, -9.0),
        (62.0, -8.0),
        (30.0, -8.0),
        (8.0, -16.0),
        (-4.0, -8.0),
    ]);
    s.socket((32.0, 8.0), 7.5, 6.5);
    s.hole(&[(6.0, 2.0), (12.0, 12.0), (20.0, 8.0), (16.0, -5.0)]);
    s.hole(&[(74.0, 6.0), (88.0, 3.0), (86.0, -4.0), (74.0, 0.0)]);
}
