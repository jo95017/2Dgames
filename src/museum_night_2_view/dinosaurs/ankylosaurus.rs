//! Low and wide, in armour from its horned head to the club on its tail.

use super::Side;
use super::tools::{Bones, HORN, Spines, along};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;
use crate::shared::ink::mix;

const HIP: P = (380.0, 214.0);
const TAIL: [P; 5] = [
    HIP,
    (300.0, 196.0),
    (200.0, 150.0),
    (110.0, 122.0),
    (30.0, 122.0),
];
const BACK: [P; 4] = [HIP, (470.0, 224.0), (570.0, 218.0), (668.0, 194.0)];
const NECK: [P; 3] = [(666.0, 194.0), (716.0, 184.0), (770.0, 184.0)];

/// Plates of armour with a keel, along a line. `high` is negative for those that point down.
fn armour(s: &mut Bones, line: &[P], lift: f32, count: usize, wide: (f32, f32), high: f32) {
    let count = if s.is_chunky() { 4 } else { count };
    let places = along(line, count * 2);
    let base = mix(s.colour(), HORN, 0.55);
    for k in 0..count {
        let (at, way) = places[k * 2 + 1];
        let way = if way.x < 0.0 { -way } else { way };
        let t = (k as f32 + 0.5) / count as f32;
        let wide = wide.0 + (wide.1 - wide.0) * t;
        let root = at + way.perp() * lift;
        s.b.within((root.x, root.y), way.to_angle(), (wide, wide), |b| {
            b.coat(
                &[
                    (-0.54, -0.1),
                    (-0.4, 0.2),
                    (-0.16, high),
                    (0.14, high * 0.62),
                    (0.52, 0.1),
                    (0.5, -0.16),
                    (0.0, -0.26),
                ],
                base,
            );
            b.line(
                &[(-0.44, 0.04), (-0.08, high * 0.5), (0.44, 0.0)],
                0.06,
                mix(base, super::tools::HOLE, 0.34),
            );
        });
    }
}

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => {
            s.backbone(
                &TAIL,
                24,
                (30.0, 16.0),
                Spines {
                    up: &|t| 26.0 * (1.0 - t),
                    down: &|t| if t > 0.08 { 24.0 * (1.0 - t) } else { 0.0 },
                    lean: 0.4,
                },
            );
            armour(s, &TAIL[..4], 24.0, 5, (50.0, 30.0), 0.62);
            // The club: two great lumps, and two small ones at the end.
            let club = mix(s.colour(), HORN, 0.5);
            s.b.ball((-8.0, 128.0), 22.0, 20.0, club);
            s.b.coat(
                &[
                    (66.0, 136.0),
                    (52.0, 162.0),
                    (18.0, 168.0),
                    (-8.0, 152.0),
                    (-10.0, 130.0),
                    (30.0, 118.0),
                    (62.0, 122.0),
                ],
                club,
            );
            s.b.coat(
                &[
                    (62.0, 122.0),
                    (44.0, 90.0),
                    (10.0, 82.0),
                    (-14.0, 98.0),
                    (-14.0, 120.0),
                    (24.0, 130.0),
                ],
                club,
            );
            let crease = mix(club, super::tools::HOLE, 0.4);
            s.b.line(&[(64.0, 128.0), (24.0, 125.0), (-22.0, 126.0)], 4.0, crease);
        }
        (Part::Back, _) => {
            s.backbone(
                &BACK,
                14,
                (28.0, 28.0),
                Spines {
                    up: &|_| 26.0,
                    down: &|_| 0.0,
                    lean: 0.1,
                },
            );
            if !s.is_chunky() {
                let low = [(390.0, 182.0), (520.0, 190.0), (650.0, 162.0)];
                armour(s, &low, 0.0, 6, (44.0, 44.0), 0.5);
            }
            armour(
                s,
                &[(360.0, 218.0), (520.0, 228.0), (676.0, 196.0)],
                0.0,
                7,
                (50.0, 48.0),
                0.6,
            );
            armour(s, &BACK, 40.0, 7, (52.0, 46.0), 0.76);
        }
        (Part::Neck, _) => {
            s.backbone(
                &NECK,
                7,
                (26.0, 24.0),
                Spines {
                    up: &|_| 12.0,
                    down: &|_| 0.0,
                    lean: 0.1,
                },
            );
            // Two half collars.
            for x in [704.0, 744.0] {
                s.within((x, 184.0), 0.1, 1.0, |s| {
                    let paint = mix(s.colour(), HORN, 0.55);
                    s.b.coat(
                        &[
                            (-15.0, -20.0),
                            (-20.0, 10.0),
                            (-10.0, 34.0),
                            (-6.0, 46.0),
                            (4.0, 32.0),
                            (12.0, 8.0),
                            (10.0, -20.0),
                        ],
                        paint,
                    );
                    s.b.line(
                        &[(-6.0, 38.0), (-6.0, 8.0), (-3.0, -16.0)],
                        3.0,
                        mix(paint, super::tools::HOLE, 0.36),
                    );
                });
            }
        }
        (Part::Ribs, _) => {
            let line = [(420.0, 214.0), (560.0, 214.0), (680.0, 188.0)];
            s.ribs(
                &line,
                13,
                9.0,
                |t| 76.0 + 48.0 * (0.4 + t * 2.4).sin().max(0.0),
                0.3,
            );
        }
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(386.0, 190.0), (374.0, 104.0), (324.0, 48.0), (328.0, 20.0)],
                &[32.0, 28.0, 24.0],
            );
            s.hooves((328.0, 20.0), &[(358.0, 7.0), (344.0, 4.0)], 15.0);
        }
        (Part::BackLegs, Side::Near) => {
            s.plate(&[
                (292.0, 220.0),
                (340.0, 236.0),
                (420.0, 240.0),
                (490.0, 232.0),
                (500.0, 220.0),
                (430.0, 206.0),
                (390.0, 186.0),
                (350.0, 192.0),
            ]);
            s.plate(&[
                (374.0, 200.0),
                (340.0, 164.0),
                (312.0, 124.0),
                (302.0, 130.0),
                (322.0, 172.0),
                (350.0, 208.0),
            ]);
            s.leg(
                &[(392.0, 196.0), (434.0, 108.0), (400.0, 48.0), (412.0, 22.0)],
                &[44.0, 34.0, 28.0],
            );
            s.hooves(
                (412.0, 23.0),
                &[(452.0, 9.0), (440.0, 5.0), (426.0, 3.0)],
                17.0,
            );
        }
        (Part::FrontLegs, Side::Far) => {
            s.leg(
                &[(704.0, 150.0), (724.0, 90.0), (724.0, 38.0), (734.0, 18.0)],
                &[30.0, 25.0, 22.0],
            );
            s.hooves((734.0, 19.0), &[(762.0, 6.0), (748.0, 4.0)], 13.0);
        }
        (Part::FrontLegs, Side::Near) => {
            s.plate(&[
                (696.0, 162.0),
                (694.0, 136.0),
                (668.0, 134.0),
                (640.0, 162.0),
                (590.0, 196.0),
                (598.0, 212.0),
                (652.0, 190.0),
            ]);
            s.leg(
                &[(680.0, 152.0), (640.0, 88.0), (656.0, 38.0), (670.0, 18.0)],
                &[40.0, 30.0, 24.0],
            );
            s.hooves((669.0, 20.0), &[(704.0, 8.0), (690.0, 5.0)], 15.0);
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((772.0, 188.0), -0.2, 1.5, skull),
    }
}

fn skull(s: &mut Bones) {
    // Horns at the back corners, above and below.
    let horn = s.horn();
    s.claw((8.0, 22.0), (-12.0, 32.0), (-32.0, 46.0), 22.0, horn);
    s.plate(&[
        (2.0, -16.0),
        (30.0, -18.0),
        (64.0, -16.0),
        (88.0, -18.0),
        (82.0, -30.0),
        (50.0, -34.0),
        (16.0, -32.0),
    ]);
    s.teeth((34.0, -14.0), (66.0, -14.0), 8, 4.5, 4.0, 0.0);
    s.plate(&[
        (-8.0, 6.0),
        (0.0, 28.0),
        (26.0, 34.0),
        (52.0, 30.0),
        (78.0, 18.0),
        (96.0, 0.0),
        (98.0, -20.0),
        (86.0, -16.0),
        (60.0, -14.0),
        (30.0, -14.0),
        (8.0, -22.0),
        (-6.0, -10.0),
    ]);
    // Its head is tiled.
    let tile = mix(s.colour(), HORN, 0.7);
    for (x, y, r) in [
        (14.0, 24.0, 10.0),
        (33.0, 26.0, 9.0),
        (51.0, 22.0, 8.5),
        (67.0, 14.0, 8.0),
        (52.0, 6.0, 7.0),
        (66.0, 0.0, 6.0),
    ] {
        s.b.coat(
            &[
                (x - r, y),
                (x - r * 0.4, y + r * 0.7),
                (x + r * 0.7, y + r * 0.5),
                (x + r, y - r * 0.3),
                (x, y - r * 0.8),
            ],
            tile,
        );
    }
    s.socket((33.0, 8.0), 7.0, 6.0);
    s.socket((86.0, 2.0), 5.0, 4.0);
    s.claw((12.0, -6.0), (-6.0, -20.0), (-24.0, -32.0), 20.0, horn);
}
