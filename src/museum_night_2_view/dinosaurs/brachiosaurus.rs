//! As tall as a house: front legs longer than the back ones, and a neck like a crane.

use super::Side;
use super::tools::{Bones, Hips, Spines};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;

const HIP: P = (330.0, 186.0);

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => s.backbone(
            &[
                HIP,
                (262.0, 178.0),
                (172.0, 146.0),
                (84.0, 116.0),
                (20.0, 106.0),
            ],
            26,
            (27.0, 6.0),
            Spines {
                up: &|t| 24.0 * (1.0 - t),
                down: &|t| if t > 0.08 { 26.0 * (1.0 - t) } else { 0.0 },
                lean: 0.4,
            },
        ),
        // It slopes down to the tail.
        (Part::Back, _) => s.backbone(
            &[HIP, (400.0, 206.0), (480.0, 236.0), (560.0, 266.0)],
            11,
            (27.0, 29.0),
            Spines {
                up: &|t| 22.0 + 10.0 * t,
                down: &|_| 0.0,
                lean: 0.0,
            },
        ),
        (Part::Neck, _) => s.backbone(
            &[
                (558.0, 266.0),
                (622.0, 312.0),
                (684.0, 392.0),
                (742.0, 476.0),
                (790.0, 536.0),
                (830.0, 556.0),
            ],
            13,
            (29.0, 15.0),
            Spines {
                up: &|t| 13.0 - 7.0 * t,
                down: &|t| 10.0 - 6.0 * t,
                lean: 0.1,
            },
        ),
        (Part::Ribs, _) => s.ribs(
            &[(374.0, 198.0), (470.0, 232.0), (576.0, 268.0)],
            12,
            8.0,
            |t| 82.0 + 66.0 * (0.2 + t * 2.4).sin().max(0.0),
            0.16,
        ),
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(336.0, 172.0), (330.0, 92.0), (306.0, 30.0)],
                &[28.0, 22.0],
            );
            s.pillar((306.0, 16.0), 1.12);
        }
        (Part::BackLegs, Side::Near) => {
            s.hips(HIP, 1.02, Hips::Pillar);
            s.leg(
                &[(344.0, 176.0), (364.0, 92.0), (352.0, 30.0)],
                &[35.0, 27.0],
            );
            s.pillar((352.0, 16.0), 1.2);
        }
        (Part::FrontLegs, _) => {
            let near = side == Side::Near;
            let (dx, bend) = if near { (0.0, -14.0) } else { (38.0, 10.0) };
            if near {
                s.shoulder((596.0, 214.0), 0.22, 1.05);
            }
            // It stands on the ends of its long hands.
            s.leg(
                &[
                    (592.0 + dx, 212.0),
                    (590.0 + dx + bend, 116.0),
                    (596.0 + dx, 48.0),
                    (598.0 + dx, 14.0),
                ],
                &[33.0, 25.0, 23.0],
            );
            s.pillar((598.0 + dx, 13.0), 0.94);
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((826.0, 560.0), -0.4, 0.62, skull),
    }
}

fn skull(s: &mut Bones) {
    s.plate(&[
        (0.0, -12.0),
        (30.0, -17.0),
        (70.0, -15.0),
        (100.0, -14.0),
        (100.0, -26.0),
        (62.0, -31.0),
        (14.0, -28.0),
    ]);
    s.teeth((46.0, -9.0), (102.0, -9.0), 10, 10.0, 5.0, 0.05);
    // Its nose goes up in an arch over its eyes.
    s.plate(&[
        (-8.0, 4.0),
        (-2.0, 24.0),
        (12.0, 36.0),
        (26.0, 54.0),
        (42.0, 60.0),
        (56.0, 50.0),
        (64.0, 28.0),
        (86.0, 18.0),
        (105.0, 8.0),
        (106.0, -9.0),
        (72.0, -9.0),
        (36.0, -10.0),
        (10.0, -21.0),
        (-4.0, -12.0),
    ]);
    s.hole(&[
        (32.0, 34.0),
        (32.0, 48.0),
        (44.0, 52.0),
        (53.0, 42.0),
        (54.0, 30.0),
    ]);
    s.socket((23.0, 16.0), 9.0, 9.5);
    s.hole(&[(2.0, -4.0), (3.0, 14.0), (9.0, 14.0), (10.0, -7.0)]);
    s.hole(&[(42.0, 0.0), (46.0, 14.0), (60.0, 12.0), (64.0, 0.0)]);
}
