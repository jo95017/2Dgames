//! As light as a chicken: long back legs, a longer tail, and a thin sharp snout.

use super::Side;
use super::tools::{Bones, Hips, Spines};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;

const HIP: P = (470.0, 226.0);

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => s.backbone(
            &[
                HIP,
                (380.0, 234.0),
                (250.0, 246.0),
                (110.0, 264.0),
                (0.0, 290.0),
            ],
            38,
            (18.0, 4.0),
            Spines {
                up: &|t| 20.0 * (0.6 - t).max(0.0),
                down: &|t| {
                    if t > 0.06 {
                        24.0 * (0.8 - t).max(0.0)
                    } else {
                        0.0
                    }
                },
                lean: 0.5,
            },
        ),
        (Part::Back, _) => s.backbone(
            &[HIP, (530.0, 235.0), (590.0, 241.0), (640.0, 237.0)],
            13,
            (18.0, 16.0),
            Spines {
                up: &|_| 14.0,
                down: &|_| 0.0,
                lean: 0.1,
            },
        ),
        (Part::Neck, _) => s.backbone(
            &[
                (638.0, 237.0),
                (678.0, 242.0),
                (702.0, 272.0),
                (722.0, 308.0),
                (756.0, 322.0),
            ],
            10,
            (17.0, 13.0),
            Spines {
                up: &|_| 7.0,
                down: &|_| 0.0,
                lean: 0.2,
            },
        ),
        (Part::Ribs, _) => s.ribs(
            &[(512.0, 232.0), (580.0, 239.0), (648.0, 235.0)],
            11,
            5.0,
            |t| 44.0 + 36.0 * (t * 2.8).sin().max(0.0),
            0.32,
        ),
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(472.0, 220.0), (492.0, 148.0), (404.0, 88.0), (396.0, 20.0)],
                &[17.0, 14.0, 11.0],
            );
            s.toes(
                (397.0, 19.0),
                &[(444.0, 6.0), (430.0, 4.0), (414.0, 3.0)],
                8.0,
            );
        }
        (Part::BackLegs, Side::Near) => {
            s.hips(HIP, 0.62, Hips::Lizard);
            s.leg(
                &[(476.0, 224.0), (532.0, 160.0), (464.0, 82.0), (492.0, 20.0)],
                &[21.0, 17.0, 13.0],
            );
            s.toes(
                (492.0, 19.0),
                &[(544.0, 6.0), (530.0, 4.0), (512.0, 3.0)],
                9.0,
            );
        }
        (Part::FrontLegs, _) => {
            let off = if side == Side::Far { 16.0 } else { 0.0 };
            if side == Side::Near {
                s.shoulder((652.0, 206.0), 0.0, 0.58);
            }
            s.leg(
                &[
                    (650.0 + off, 206.0),
                    (630.0 + off, 162.0),
                    (672.0 + off, 144.0),
                ],
                &[13.0, 10.0],
            );
            // Two fingers that hold, and a small thin one that hardly does.
            let palm = (674.0 + off, 144.0);
            s.long(palm, (palm.0 + 20.0, palm.1 - 18.0), 4.0);
            s.fingers(palm, &[(32.0, 0.1, 10.0), (38.0, -0.3, 10.0)]);
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((754.0, 326.0), -0.12, 1.12, skull),
    }
}

fn skull(s: &mut Bones) {
    s.within((4.0, -8.0), -0.16, 1.0, |s| {
        s.teeth((44.0, 0.0), (94.0, 2.0), 9, -5.0, 2.8, 0.0);
        s.plate(&[
            (-6.0, 2.0),
            (20.0, 0.0),
            (60.0, -1.0),
            (97.0, 3.0),
            (98.0, -2.0),
            (72.0, -7.0),
            (34.0, -9.0),
            (2.0, -8.0),
        ]);
    });
    s.teeth((48.0, -4.0), (102.0, -1.0), 11, 6.0, 3.0, -0.2);
    s.plate(&[
        (-8.0, 8.0),
        (-3.0, 23.0),
        (14.0, 31.0),
        (32.0, 28.0),
        (54.0, 19.0),
        (80.0, 12.0),
        (100.0, 5.0),
        (104.0, -2.0),
        (80.0, -4.0),
        (50.0, -6.0),
        (26.0, -7.0),
        (8.0, -15.0),
        (-3.0, -8.0),
    ]);
    // Its eyes are large for its head.
    s.socket((24.0, 14.0), 10.0, 10.5);
    s.hole(&[(3.0, 0.0), (4.0, 15.0), (10.0, 15.0), (11.0, -3.0)]);
    s.hole(&[(40.0, 1.0), (43.0, 13.0), (56.0, 9.0), (62.0, 0.0)]);
    s.socket((68.0, 5.0), 3.4, 2.4);
    s.socket((88.0, 4.4), 4.6, 2.2);
}
