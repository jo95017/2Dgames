//! A snout like a crocodile's, and on each thumb a claw to hook a fish with.

use super::Side;
use super::tools::{Bones, HORN, Hips, Spines};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;

const HIP: P = (430.0, 262.0);

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => s.backbone(
            &[
                HIP,
                (330.0, 269.0),
                (200.0, 268.0),
                (90.0, 270.0),
                (0.0, 284.0),
            ],
            34,
            (29.0, 6.0),
            Spines {
                up: &|t| 50.0 * (1.0 - t),
                down: &|t| if t > 0.07 { 46.0 * (1.0 - t) } else { 0.0 },
                lean: 0.4,
            },
        ),
        (Part::Back, _) => s.backbone(
            &[HIP, (510.0, 275.0), (600.0, 285.0), (680.0, 284.0)],
            14,
            (30.0, 28.0),
            Spines {
                up: &|t| 44.0 + 10.0 * (t * 3.0).sin(),
                down: &|_| 0.0,
                lean: 0.05,
            },
        ),
        (Part::Neck, _) => s.backbone(
            &[
                (678.0, 284.0),
                (732.0, 288.0),
                (776.0, 312.0),
                (814.0, 332.0),
                (850.0, 334.0),
            ],
            11,
            (28.0, 21.0),
            Spines {
                up: &|t| 24.0 - 12.0 * t,
                down: &|_| 0.0,
                lean: 0.2,
            },
        ),
        (Part::Ribs, _) => s.ribs(
            &[(478.0, 270.0), (590.0, 284.0), (694.0, 283.0)],
            13,
            8.5,
            |t| 80.0 + 68.0 * (0.1 + t * 2.7).sin().max(0.0),
            0.3,
        ),
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(434.0, 250.0), (438.0, 150.0), (350.0, 84.0), (342.0, 24.0)],
                &[31.0, 25.0, 20.0],
            );
            s.toes(
                (344.0, 22.0),
                &[(402.0, 8.0), (386.0, 5.0), (366.0, 3.0)],
                13.0,
            );
        }
        (Part::BackLegs, Side::Near) => {
            s.hips(HIP, 0.98, Hips::Lizard);
            s.leg(
                &[(442.0, 256.0), (504.0, 160.0), (434.0, 78.0), (464.0, 24.0)],
                &[39.0, 31.0, 24.0],
            );
            s.toes(
                (465.0, 22.0),
                &[(530.0, 9.0), (514.0, 6.0), (492.0, 4.0)],
                14.0,
            );
        }
        (Part::FrontLegs, _) => {
            let off = if side == Side::Far { 30.0 } else { 0.0 };
            if side == Side::Near {
                s.shoulder((704.0, 230.0), 0.0, 1.05);
            }
            s.leg(
                &[
                    (700.0 + off, 228.0),
                    (672.0 + off, 152.0),
                    (746.0 + off, 124.0),
                ],
                &[34.0, 28.0],
            );
            let palm = (750.0 + off, 124.0);
            s.fingers(palm, &[(46.0, -0.25, 14.0), (38.0, -0.65, 13.0)]);
            // The claw that it is named for.
            let horn = s.horn();
            let thumb = (palm.0 + 24.0, palm.1 + 14.0);
            s.long(palm, thumb, 17.0);
            s.claw(
                thumb,
                (thumb.0 + 52.0, thumb.1 + 14.0),
                (thumb.0 + 52.0, thumb.1 - 44.0),
                27.0,
                horn,
            );
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((848.0, 340.0), -0.2, 1.3, skull),
    }
}

fn skull(s: &mut Bones) {
    s.within((4.0, -8.0), -0.2, 1.0, |s| {
        s.teeth((34.0, -4.0), (99.0, 2.0), 16, -6.0, 3.0, 0.0);
        s.plate(&[
            (-6.0, 2.0),
            (18.0, 0.0),
            (50.0, -5.0),
            (82.0, -4.0),
            (98.0, 3.0),
            (106.0, 1.0),
            (104.0, -7.0),
            (90.0, -12.0),
            (48.0, -14.0),
            (16.0, -15.0),
            (-2.0, -9.0),
        ]);
    });
    // The tip is a spoon that hooks down, and holds the longest teeth.
    s.teeth((36.0, -7.0), (86.0, -4.0), 14, 6.5, 3.2, 0.0);
    s.teeth((91.0, -8.0), (109.0, -9.0), 5, 9.5, 3.6, 0.0);
    s.plate(&[
        (-8.0, 6.0),
        (-2.0, 21.0),
        (14.0, 24.0),
        (32.0, 23.0),
        (54.0, 13.0),
        (78.0, 7.0),
        (98.0, 7.0),
        (111.0, 1.0),
        (111.0, -10.0),
        (97.0, -11.0),
        (87.0, -3.0),
        (62.0, -7.0),
        (30.0, -9.0),
        (8.0, -17.0),
        (-3.0, -9.0),
    ]);
    // A low crest, and no more than that.
    s.b.coat(
        &[(24.0, 22.0), (31.0, 29.0), (46.0, 18.0), (36.0, 18.0)],
        HORN,
    );
    s.socket((22.0, 13.0), 6.0, 7.0);
    s.hole(&[(3.0, 0.0), (5.0, 15.0), (11.0, 14.0), (12.0, -2.0)]);
    s.hole(&[(33.0, 0.0), (36.0, 12.0), (48.0, 7.0), (54.0, 0.0)]);
    // Its nostrils are far back from the tip.
    s.socket((66.0, 3.6), 7.0, 2.2);
}
