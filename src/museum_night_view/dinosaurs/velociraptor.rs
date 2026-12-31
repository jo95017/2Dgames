//! The size of a turkey: a long low snout that turns up, and a claw like a sickle on each foot.

use super::Side;
use super::tools::{Bones, Spines};
use crate::museum_night::Part;

const HIP: (f32, f32) = (400.0, 262.0);

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => {
            // Rods of bone keep it as straight as a pole.
            let bone = s.colour();
            for y in [16.0, -14.0] {
                s.b.tube(
                    &[
                        (330.0, 268.0 + y),
                        (180.0, 282.0 + y * 0.7),
                        (30.0, 304.0 + y * 0.3),
                    ],
                    4.0,
                    2.0,
                    bone,
                );
            }
            s.backbone(
                &[HIP, (300.0, 270.0), (160.0, 284.0), (0.0, 310.0)],
                26,
                (24.0, 6.0),
                Spines {
                    up: &|t| 26.0 * (0.6 - t).max(0.0),
                    down: &|t| {
                        if t > 0.08 {
                            26.0 * (0.9 - t).max(0.0)
                        } else {
                            0.0
                        }
                    },
                    lean: 0.6,
                },
            );
        }
        (Part::Back, _) => s.backbone(
            &[HIP, (460.0, 272.0), (520.0, 284.0), (580.0, 292.0)],
            13,
            (25.0, 23.0),
            Spines {
                up: &|_| 20.0,
                down: &|_| 0.0,
                lean: 0.1,
            },
        ),
        (Part::Neck, _) => s.backbone(
            &[
                (578.0, 292.0),
                (622.0, 304.0),
                (640.0, 346.0),
                (658.0, 386.0),
                (694.0, 402.0),
            ],
            10,
            (23.0, 19.0),
            Spines {
                up: &|_| 11.0,
                down: &|_| 0.0,
                lean: 0.2,
            },
        ),
        (Part::Ribs, _) => {
            let line = [(448.0, 270.0), (520.0, 282.0), (590.0, 292.0)];
            s.ribs(
                &line,
                11,
                6.5,
                |t| 54.0 + 58.0 * (t * 2.8).sin().max(0.0),
                0.32,
            );
            if side == Side::Near {
                s.plate(&[
                    (618.0, 236.0),
                    (606.0, 204.0),
                    (560.0, 178.0),
                    (540.0, 184.0),
                    (572.0, 212.0),
                    (600.0, 244.0),
                ]);
            }
        }
        (Part::BackLegs, _) => {
            let far = side == Side::Far;
            if far {
                s.leg(
                    &[(406.0, 252.0), (420.0, 164.0), (336.0, 98.0), (330.0, 24.0)],
                    &[23.0, 18.0, 14.0],
                );
                foot(s, (332.0, 22.0));
                return;
            }
            // The front bone of the hip points back, as a bird's does.
            s.plate(&[
                (410.0, 256.0),
                (392.0, 210.0),
                (356.0, 158.0),
                (336.0, 156.0),
                (340.0, 168.0),
                (372.0, 212.0),
                (390.0, 262.0),
            ]);
            s.plate(&[
                (396.0, 258.0),
                (362.0, 222.0),
                (328.0, 206.0),
                (326.0, 216.0),
                (356.0, 238.0),
                (380.0, 266.0),
            ]);
            s.plate(&[
                (346.0, 274.0),
                (370.0, 300.0),
                (420.0, 304.0),
                (462.0, 288.0),
                (456.0, 270.0),
                (412.0, 252.0),
                (376.0, 256.0),
            ]);
            s.leg(
                &[(410.0, 258.0), (474.0, 180.0), (412.0, 92.0), (446.0, 26.0)],
                &[28.0, 22.0, 17.0],
            );
            foot(s, (446.0, 24.0));
        }
        (Part::FrontLegs, _) => {
            let (dx, dy) = if side == Side::Far {
                (24.0, 16.0)
            } else {
                (0.0, 0.0)
            };
            if side == Side::Near {
                s.plate(&[
                    (610.0, 252.0),
                    (612.0, 230.0),
                    (592.0, 226.0),
                    (562.0, 260.0),
                    (490.0, 286.0),
                    (492.0, 298.0),
                    (570.0, 284.0),
                ]);
            }
            s.leg(
                &[(602.0, 240.0), (578.0, 166.0), (648.0 + dx, 144.0 + dy)],
                &[20.0, 15.0],
            );
            // Three long fingers, with hooks.
            let horn = s.horn();
            let wrist = (650.0 + dx, 144.0 + dy);
            for (x, y) in [(62.0, 8.0), (72.0, -14.0), (52.0, -34.0)] {
                let knuckle = (wrist.0 + x * 0.55, wrist.1 + y * 0.5 + 5.0);
                let tip = (wrist.0 + x, wrist.1 + y);
                s.long(wrist, knuckle, 9.0);
                s.long(knuckle, tip, 8.0);
                s.claw(
                    tip,
                    (tip.0 + 26.0, tip.1 + 6.0),
                    (tip.0 + 19.0, tip.1 - 24.0),
                    11.0,
                    horn,
                );
            }
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((694.0, 406.0), -0.1, 1.75, skull),
    }
}

/// Two toes to stand on, and the one that is held up.
fn foot(s: &mut Bones, at: (f32, f32)) {
    let (x, y) = at;
    s.toes(at, &[(x + 62.0, 7.0), (x + 44.0, 4.0)], 11.0);
    let horn = s.horn();
    let knuckle = (x + 18.0, y + 26.0);
    s.long(at, knuckle, 11.0);
    let up = (knuckle.0 + 14.0, knuckle.1 + 14.0);
    s.long(knuckle, up, 11.0);
    // The sickle.
    s.claw(
        up,
        (up.0 + 56.0, up.1 + 26.0),
        (up.0 + 40.0, up.1 - 36.0),
        21.0,
        horn,
    );
}

fn skull(s: &mut Bones) {
    s.within((4.0, -8.0), -0.24, 1.0, |s| {
        s.teeth((42.0, -3.0), (96.0, 0.0), 11, -5.0, 3.2, -0.3);
        s.plate(&[
            (-6.0, 2.0),
            (20.0, 1.0),
            (50.0, -4.0),
            (80.0, -2.0),
            (99.0, 3.0),
            (100.0, -3.0),
            (80.0, -9.0),
            (44.0, -13.0),
            (16.0, -13.0),
            (-2.0, -7.0),
        ]);
    });
    s.teeth((40.0, -5.0), (103.0, 0.0), 13, 9.0, 3.8, -0.35);
    s.plate(&[
        (-8.0, 8.0),
        (-2.0, 24.0),
        (16.0, 30.0),
        (34.0, 27.0),
        (50.0, 16.0),
        (68.0, 11.0),
        (86.0, 14.0),
        (98.0, 18.0),
        (106.0, 12.0),
        (103.0, 1.0),
        (76.0, -4.0),
        (44.0, -7.0),
        (24.0, -7.0),
        (8.0, -16.0),
        (-3.0, -8.0),
    ]);
    s.socket((27.0, 13.0), 9.0, 9.0);
    s.hole(&[(4.0, 0.0), (6.0, 16.0), (13.0, 16.0), (14.0, 0.0)]);
    s.hole(&[(41.0, 1.0), (45.0, 12.0), (56.0, 8.0), (64.0, 1.0)]);
    s.socket((72.0, 4.5), 4.0, 2.4);
    s.hole(&[(84.0, 8.0), (92.0, 12.0), (97.0, 10.0), (90.0, 5.0)]);
}
