//! A sail, a snout like a crocodile's, short back legs, and a tail like a paddle.

use macroquad::prelude::Color;

use super::Side;
use super::tools::{Bones, Spines, along};
use crate::museum_night::Part;
use crate::museum_night_2_view::brush::P;
use crate::shared::ink::{fade, hex, mix};

const HIP: P = (420.0, 212.0);
const TAIL: [P; 5] = [
    HIP,
    (320.0, 208.0),
    (200.0, 196.0),
    (90.0, 192.0),
    (0.0, 206.0),
];
const BACK: [P; 4] = [HIP, (500.0, 222.0), (600.0, 228.0), (700.0, 226.0)];

/// The skin between the spines, which nobody has ever dug up.
const SKIN: Color = hex(0xf0603c);

fn sail(t: f32) -> f32 {
    46.0 + 116.0
        * (std::f32::consts::PI * (0.1 + 0.86 * t))
            .sin()
            .max(0.0)
            .powf(0.7)
}

fn paddle(t: f32) -> f32 {
    76.0 * (std::f32::consts::PI * (0.14 + 0.85 * t))
        .sin()
        .max(0.0)
        .powf(0.8)
        + 2.0
}

/// Skin from a backbone out to the ends of its spines.
fn skin(s: &mut Bones, line: &[P], lift: f32, high: impl Fn(f32) -> f32, lean: f32) {
    if s.b.is_edge() {
        return;
    }
    let mut edge = Vec::new();
    let places = along(line, 14);
    for (k, &(at, way)) in places.iter().enumerate() {
        let way = if way.x < 0.0 { -way } else { way };
        let up = way.perp() * lift.signum();
        let high = high(k as f32 / 14.0) * 0.95;
        let tip = at + up * (high + lift.abs()) - way * high * lean;
        edge.push((tip.x, tip.y));
    }
    edge.extend(places.iter().rev().map(|(at, _)| (at.x, at.y)));
    s.b.mark(&edge, fade(SKIN, 0.62));
    // Bands across it.
    for share in [0.42, 0.72] {
        let band: Vec<P> = places
            .iter()
            .enumerate()
            .map(|(k, &(at, way))| {
                let way = if way.x < 0.0 { -way } else { way };
                let up = way.perp() * lift.signum();
                let high = high(k as f32 / 14.0) * share;
                let at = at + up * (high + lift.abs()) - way * high * lean;
                (at.x, at.y)
            })
            .collect();
        s.b.line(&band, 7.0, fade(hex(0xffc53d), 0.5));
    }
}

pub fn draw(s: &mut Bones, part: Part, side: Side) {
    s.side(side);
    match (part, side) {
        (Part::Tail, _) => {
            skin(s, &TAIL, 8.0, paddle, 0.3);
            skin(s, &TAIL, -8.0, |t| paddle(t) * 0.66, 0.45);
            s.backbone(
                &TAIL,
                34,
                (26.0, 7.0),
                Spines {
                    up: &paddle,
                    down: &|t| if t > 0.05 { paddle(t) * 0.66 } else { 0.0 },
                    lean: 0.3,
                },
            );
        }
        (Part::Back, _) => {
            skin(s, &BACK, 12.0, sail, 0.0);
            s.backbone(
                &BACK,
                15,
                (28.0, 28.0),
                Spines {
                    up: &sail,
                    down: &|_| 0.0,
                    lean: 0.0,
                },
            );
        }
        (Part::Neck, _) => s.backbone(
            &[
                (698.0, 226.0),
                (748.0, 232.0),
                (786.0, 266.0),
                (822.0, 292.0),
                (860.0, 292.0),
            ],
            10,
            (28.0, 22.0),
            Spines {
                up: &|t| 34.0 - 22.0 * t,
                down: &|_| 0.0,
                lean: 0.2,
            },
        ),
        (Part::Ribs, _) => {
            let line = [(470.0, 218.0), (590.0, 226.0), (712.0, 224.0)];
            s.ribs(
                &line,
                13,
                8.0,
                |t| 62.0 + 66.0 * (0.2 + t * 2.7).sin().max(0.0),
                0.3,
            );
        }
        (Part::BackLegs, Side::Far) => {
            s.leg(
                &[(428.0, 194.0), (420.0, 122.0), (362.0, 62.0), (352.0, 20.0)],
                &[26.0, 22.0, 17.0],
            );
            s.toes(
                (354.0, 19.0),
                &[(394.0, 7.0), (378.0, 4.0), (364.0, 3.0)],
                12.0,
            );
        }
        (Part::BackLegs, Side::Near) => {
            s.plate(&[
                (430.0, 200.0),
                (468.0, 160.0),
                (500.0, 128.0),
                (518.0, 130.0),
                (512.0, 142.0),
                (478.0, 178.0),
                (450.0, 212.0),
            ]);
            s.plate(&[
                (424.0, 200.0),
                (388.0, 162.0),
                (356.0, 138.0),
                (350.0, 146.0),
                (376.0, 176.0),
                (402.0, 210.0),
            ]);
            s.plate(&[
                (364.0, 220.0),
                (390.0, 240.0),
                (450.0, 246.0),
                (494.0, 232.0),
                (480.0, 214.0),
                (430.0, 190.0),
                (390.0, 200.0),
            ]);
            // Short legs, with long flat toes.
            s.leg(
                &[(434.0, 200.0), (478.0, 128.0), (430.0, 58.0), (452.0, 20.0)],
                &[32.0, 26.0, 20.0],
            );
            s.toes(
                (452.0, 19.0),
                &[(504.0, 7.0), (488.0, 5.0), (470.0, 3.0)],
                13.0,
            );
        }
        (Part::FrontLegs, _) => {
            let dx = if side == Side::Far { 26.0 } else { 0.0 };
            if side == Side::Near {
                s.plate(&[
                    (730.0, 184.0),
                    (730.0, 158.0),
                    (706.0, 154.0),
                    (678.0, 184.0),
                    (606.0, 214.0),
                    (612.0, 230.0),
                    (686.0, 210.0),
                ]);
            }
            s.leg(
                &[(716.0 + dx, 168.0), (698.0 + dx, 104.0), (758.0 + dx, 82.0)],
                &[28.0, 24.0],
            );
            // Hooks for fish.
            let horn = s.horn();
            let palm = (762.0 + dx, 82.0);
            for (x, y, wide) in [(30.0, 14.0, 17.0), (38.0, -4.0, 13.0), (26.0, -20.0, 12.0)] {
                let tip = (palm.0 + x, palm.1 + y);
                s.long(palm, tip, 11.0);
                s.claw(
                    tip,
                    (tip.0 + 34.0, tip.1 + 6.0),
                    (tip.0 + 25.0, tip.1 - 30.0),
                    wide,
                    horn,
                );
            }
        }
        (Part::Skull, Side::Far) => {}
        (Part::Skull, Side::Near) => s.within((858.0, 298.0), -0.14, 1.6, skull),
    }
}

fn skull(s: &mut Bones) {
    s.within((4.0, -8.0), -0.2, 1.0, |s| {
        s.teeth((34.0, -4.0), (98.0, 1.0), 14, -7.0, 3.2, 0.0);
        s.plate(&[
            (-6.0, 2.0),
            (18.0, 0.0),
            (50.0, -5.0),
            (84.0, -3.0),
            (101.0, 3.0),
            (103.0, -5.0),
            (90.0, -12.0),
            (48.0, -15.0),
            (16.0, -16.0),
            (-2.0, -9.0),
        ]);
    });
    // The longest teeth are in the round tip, behind which is a notch.
    s.teeth((36.0, -7.0), (84.0, -5.0), 10, 7.5, 3.6, 0.0);
    s.teeth((88.0, -7.0), (105.0, -7.0), 4, 12.0, 4.4, 0.0);
    s.plate(&[
        (-8.0, 6.0),
        (-2.0, 22.0),
        (14.0, 25.0),
        (25.0, 32.0),
        (34.0, 25.0),
        (54.0, 13.0),
        (78.0, 8.0),
        (98.0, 9.0),
        (108.0, 3.0),
        (107.0, -8.0),
        (94.0, -10.0),
        (85.0, -4.0),
        (60.0, -8.0),
        (30.0, -9.0),
        (8.0, -17.0),
        (-3.0, -9.0),
    ]);
    let crest = mix(super::tools::HORN, SKIN, 0.4);
    s.b.coat(
        &[(14.0, 24.0), (25.0, 36.0), (38.0, 22.0), (26.0, 24.0)],
        crest,
    );
    s.socket((22.0, 13.0), 6.0, 7.0);
    s.hole(&[(3.0, 0.0), (5.0, 15.0), (11.0, 14.0), (12.0, -2.0)]);
    s.hole(&[(33.0, 0.0), (36.0, 13.0), (48.0, 8.0), (54.0, 0.0)]);
    s.socket((62.0, 3.5), 5.0, 2.4);
}
