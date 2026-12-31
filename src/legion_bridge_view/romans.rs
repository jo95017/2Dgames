//! The legion: big chests, big crests, and shields that flash in the sun.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::folk::{Gait, Pose, fist, leg};
use super::palette::{BLUSH, BRONZE, CLOTH, CRIMSON, EYE, GILT, LEATHER, LIPS, SKIN, STEEL, WHITE};
use crate::shared::ink::mix;
use crate::shared::model::{Pen, curve, joint, limb};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Legionary,
    /// Carries the eagle and the banner.
    Eagle,
}

/// Where his hip, his shoulders and the middle of his head are, before he moves.
const HIP: f32 = 62.0;
const SHOULDER: Vec2 = vec2(-18.0, 113.0);
const HEAD: Vec2 = vec2(4.0, 152.0);

pub fn draw(pen: &mut Pen, pose: &Pose, gait: &Gait, kind: Kind) {
    let body = vec2(0.0, -gait.dip);
    let puff = pose.breath() * 0.8;

    cloak(pen, body, pose, gait);
    limbs(pen, body, gait);
    skirt(pen, body, gait);
    chest(pen, body, puff);
    pen.small(
        &limb(
            body + vec2(-1.0, 116.0),
            body + vec2(1.0, 132.0),
            13.0,
            13.0,
        ),
        SKIN,
    );
    head(pen, body + HEAD + vec2(0.0, puff), pose);
    if kind == Kind::Eagle {
        let fist = body + vec2(33.0, 76.0 + 6.0 * gait.swing);
        arm(pen, body + vec2(19.0, 108.0), fist, 0.8);
    } else {
        shield(pen, body + vec2(35.0, 67.0 + puff), pose);
    }
    let hand = if kind == Kind::Eagle {
        standard(pen, body, pose);
        body + vec2(-31.0, 96.0)
    } else if pose.cheers {
        body + vec2(-30.0, 172.0)
    } else {
        body + vec2(-19.0 + 25.0 * gait.swing, 68.0 + 6.0 * gait.swing.abs())
    };
    arm(pen, body + SHOULDER, hand, 1.0);
    pauldron(pen, body + SHOULDER + vec2(0.0, puff));
}

/// Three folds of red that lift behind him as he goes.
fn cloak(pen: &mut Pen, body: Vec2, pose: &Pose, gait: &Gait) {
    let blown = if pose.walks { 24.0 } else { 6.0 };
    let folds = [(0.0, 0.0), (1.0, 11.0), (2.0, 22.0)];
    for (k, inward) in folds {
        let wave = |high: f32| 4.0 * (pose.time * 5.0 - high * 3.0 + k).sin() * high;
        let top = body + vec2(-26.0 + inward, 118.0);
        let points: Vec<Vec2> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let back = (18.0 - inward * 0.7 + blown) * t * t;
                top + vec2(
                    -back + wave(t),
                    -86.0 * t + gait.dip * t + blown * 0.4 * t * t,
                )
            })
            .collect();
        let tones = pen.lamp.tones(CLOTH);
        let colour = [tones.deep, tones.shade, tones.base][k as usize];
        pen.ribbon(&points, |t| 15.0 + 13.0 * t, colour);
    }
}

fn limbs(pen: &mut Pen, body: Vec2, gait: &Gait) {
    let shaded = mix(SKIN, pen.lamp.tones(SKIN).deep, 0.45);
    for (k, foot) in gait.feet.into_iter().enumerate() {
        let hip = body + vec2(if k == 0 { 9.0 } else { -9.0 }, HIP);
        let skin = if k == 0 { shaded } else { SKIN };
        leg(pen, hip, foot, 29.0, (11.0, 8.5), skin);
        let ankle = foot + vec2(-3.0, 9.0);
        let knee = joint(hip, ankle, 29.0, 29.0, 1.0);
        // A bronze greave over the shin, then the boot.
        let shin = [
            knee + vec2(0.0, -1.0),
            knee + vec2(6.5, 4.0),
            knee + vec2(10.5, -2.0),
            ankle + vec2(8.0, 4.0),
            ankle + vec2(-1.0, 3.0),
        ];
        pen.small(&shin, BRONZE);
        let boot = [
            foot + vec2(-11.0, 0.0),
            foot + vec2(-11.0, 10.0),
            foot + vec2(-3.0, 13.0),
            foot + vec2(6.0, 11.0),
            foot + vec2(16.0, 5.5),
            foot + vec2(18.0, 0.0),
        ];
        pen.small(&boot, LEATHER);
    }
}

/// The tunic, and leather straps with gilt ends that swing over it.
fn skirt(pen: &mut Pen, body: Vec2, gait: &Gait) {
    let tunic = [
        body + vec2(-22.0, 70.0),
        body + vec2(22.0, 70.0),
        body + vec2(28.0, 41.0),
        body + vec2(0.0, 37.0),
        body + vec2(-29.0, 41.0),
    ];
    pen.small(&tunic, CRIMSON);
    for k in 0..5 {
        let x = -20.0 + 10.0 * k as f32;
        let sway = 3.0 * gait.swing + 0.16 * x;
        let strap = [
            body + vec2(x - 4.2, 69.0),
            body + vec2(x + 4.2, 69.0),
            body + vec2(x + 4.4 + sway, 47.0),
            body + vec2(x + sway, 44.0),
            body + vec2(x - 4.4 + sway, 47.0),
        ];
        // One half of each strap is turned to the sun.
        let half = [strap[0].lerp(strap[1], 0.5), strap[1], strap[2], strap[3]];
        let tones = pen.lamp.tones(LEATHER);
        let facing = pen.lamp.way.x * pen.place.scale.x > 0.0;
        let paints = if facing {
            [tones.shade, tones.light]
        } else {
            [tones.light, tones.shade]
        };
        pen.flat(&strap, paints[0]);
        pen.ink.hard = true;
        pen.flat(&half, paints[1]);
        let stud = body + vec2(x + sway, 50.0);
        let glint = pen.lamp.tones(GILT).light;
        let round = [
            stud + vec2(-3.0, 0.0),
            stud + vec2(0.0, 3.0),
            stud + vec2(3.0, 0.0),
            stud + vec2(0.0, -3.0),
        ];
        pen.flat(&round, glint);
        pen.ink.hard = false;
    }
}

/// A barrel of a chest in steel hoops.
fn chest(pen: &mut Pen, body: Vec2, puff: f32) {
    let wide = 1.0 + puff * 0.012;
    let barrel: Vec<Vec2> = [
        (-14.0, 124.0),
        (10.0, 125.0),
        (28.0, 118.0),
        (38.0, 104.0),
        (36.0, 88.0),
        (24.0, 72.0),
        (20.0, 66.0),
        (-20.0, 66.0),
        (-24.0, 73.0),
        (-33.0, 90.0),
        (-35.0, 106.0),
        (-28.0, 119.0),
    ]
    .map(|(x, y)| body + vec2(x * wide, y))
    .to_vec();
    pen.solid(&barrel, STEEL);

    // Each hoop overhangs the next: a dark line, with a bright lip above it.
    let tones = pen.lamp.tones(STEEL);
    for (y, half) in [(104.0, 36.0), (93.0, 35.0), (82.0, 30.0)] {
        let hoop = |drop: f32| {
            curve(
                body + vec2(-half * wide, y + 2.0 - drop),
                body + vec2(4.0, y - 6.0 - drop),
                body + vec2(half * wide, y + 3.0 - drop),
                6,
            )
        };
        pen.ribbon(&hoop(0.0), |_| 2.6, tones.deep);
        pen.ribbon(&hoop(-2.2), |t| 1.8 * t, tones.rim);
    }
    let belt = [
        body + vec2(-23.0, 73.0),
        body + vec2(23.0, 73.0),
        body + vec2(22.0, 64.0),
        body + vec2(-22.0, 64.0),
    ];
    pen.small(&belt, LEATHER);
    pen.solid(&pen.oval(body + vec2(3.0, 68.5), vec2(6.0, 6.0)), GILT);
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, size: f32) {
    let elbow = joint(shoulder, hand, 27.0 * size, 25.0 * size, -1.0);
    pen.small(&limb(shoulder, elbow, 10.5, 9.0), SKIN);
    pen.small(&limb(elbow, hand, 9.0, 7.0), SKIN);
    let cuff = elbow.lerp(hand, 0.45);
    pen.small(&limb(cuff, elbow.lerp(hand, 0.78), 9.2, 8.6), BRONZE);
    fist(pen, hand, 8.8, SKIN);
}

/// Steel plates over the shoulder, the lowest first.
fn pauldron(pen: &mut Pen, at: Vec2) {
    for k in 0..2 {
        let up = 7.5 * k as f32;
        let half = 18.0 - 2.0 * k as f32;
        let plate = [
            at + vec2(-half, -8.0 + up),
            at + vec2(-half + 1.0, 1.0 + up),
            at + vec2(-half * 0.5, 6.0 + up),
            at + vec2(half * 0.5, 6.0 + up),
            at + vec2(half - 1.0, 1.0 + up),
            at + vec2(half, -8.0 + up),
            at + vec2(0.0, -11.0 + up),
        ];
        pen.small(&plate, STEEL);
    }
}

fn head(pen: &mut Pen, at: Vec2, pose: &Pose) {
    crest(pen, at, pose);
    // The guard that flares over his neck.
    let guard = [
        at + vec2(-24.0, 6.0),
        at + vec2(-10.0, 6.0),
        at + vec2(-12.0, -18.0),
        at + vec2(-28.0, -23.0),
        at + vec2(-33.0, -19.0),
    ];
    pen.small(&guard, STEEL);

    let tones = pen.lamp.tones(SKIN);
    // A jaw as square as his shield.
    let face: Vec<Vec2> = [
        (-15.0, 14.0),
        (24.0, 14.0),
        (27.0, 4.0),
        (26.5, -6.0),
        (28.0, -15.0),
        (30.0, -22.0),
        (29.0, -29.0),
        (24.0, -33.5),
        (15.0, -35.0),
        (4.0, -33.0),
        (-8.0, -25.0),
        (-14.0, -12.0),
    ]
    .map(|(x, y)| at + vec2(x, y))
    .to_vec();
    pen.small(&face, SKIN);
    // The helmet's shadow lies across his brow.
    pen.flat(
        &[
            at + vec2(-13.0, 12.0),
            at + vec2(24.0, 12.0),
            at + vec2(25.5, 7.0),
            at + vec2(-13.0, 3.0),
        ],
        tones.shade,
    );

    // Eight of him stand in a row, so what lies inside his face is drawn plainly.
    pen.ink.hard = true;
    let glad = pose.cheers;
    for (x, wide) in [(4.5, 7.4), (20.0, 5.8)] {
        let eye = at + vec2(x, -0.5);
        let open = pose.eyes();
        pen.flat(&pen.oval(eye, vec2(wide, 8.6 * open)), WHITE);
        if open > 0.5 {
            pen.flat(&pen.oval(eye + vec2(2.0, -0.6), vec2(4.2, 5.6)), EYE);
            pen.flat(&pen.oval(eye + vec2(3.4, 1.8), vec2(1.6, 1.8)), WHITE);
        }
        let inward = if x < 10.0 { 1.0 } else { -1.0 };
        let tilt = if glad { -0.8 } else { 2.0 } * inward;
        let brow = [
            eye + vec2(-wide - 0.5, 9.0 + tilt),
            eye + vec2(wide + 0.5, 9.0 - tilt),
        ];
        pen.ribbon(&brow, |_| 4.2, LEATHER);
    }
    pen.ink.hard = false;
    // A Roman nose: a high bridge and a good round end.
    let bridge = [
        at + vec2(12.5, 4.0),
        at + vec2(17.5, 5.0),
        at + vec2(26.0, -1.0),
        at + vec2(32.0, -7.5),
        at + vec2(28.0, -11.5),
        at + vec2(18.0, -12.0),
        at + vec2(12.0, -8.5),
    ];
    pen.small(&bridge, mix(SKIN, BLUSH, 0.35));
    pen.ink.hard = true;
    if glad {
        let mouth = [
            at + vec2(2.0, -16.5),
            at + vec2(26.0, -16.5),
            at + vec2(23.0, -25.0),
            at + vec2(15.0, -28.5),
            at + vec2(6.0, -25.5),
        ];
        pen.flat(&mouth, LIPS);
        let teeth = [
            mouth[0],
            mouth[1],
            at + vec2(24.5, -20.0),
            at + vec2(4.0, -20.0),
        ];
        pen.flat(&teeth, WHITE);
    } else {
        let mouth = curve(
            at + vec2(4.0, -18.5),
            at + vec2(14.0, -26.0),
            at + vec2(25.0, -18.5),
            6,
        );
        pen.ribbon(&mouth, |_| 2.6, LIPS);
        // The cleft in his chin.
        let cleft = [at + vec2(19.0, -28.0), at + vec2(18.5, -31.5)];
        pen.ribbon(&cleft, |_| 1.8, tones.shade);
    }

    pen.ink.hard = false;
    let cheek = [
        at + vec2(-19.0, 10.0),
        at + vec2(-5.0, 10.0),
        at + vec2(-4.5, -4.0),
        at + vec2(-1.0, -17.0),
        at + vec2(-4.0, -27.0),
        at + vec2(-11.0, -23.0),
        at + vec2(-17.0, -8.0),
    ];
    pen.small(&cheek, STEEL);
    let edge = [cheek[1], cheek[2], cheek[3], cheek[4]];
    pen.ribbon(&edge, |_| 2.6, pen.lamp.tones(GILT).base);

    let mut dome: Vec<Vec2> = (0..=11)
        .map(|i| at + vec2(0.0, 8.0) + Vec2::from_angle(i as f32 / 11.0 * PI) * vec2(28.0, 26.0))
        .collect();
    dome.push(at + vec2(-26.0, 4.0));
    dome.push(at + vec2(26.0, 5.0));
    pen.solid(&dome, STEEL);
    // A gilt brow that juts over the face.
    let tones = pen.lamp.tones(GILT);
    let peak = curve(
        at + vec2(-28.0, 9.0),
        at + vec2(4.0, 12.0),
        at + vec2(33.0, 10.0),
        8,
    );
    pen.ribbon(&peak, |t| 7.0 + 2.0 * t, tones.shade);
    pen.ribbon(&peak[4..], |_| 8.0, tones.light);
}

/// A fan of bristles from his brow to his neck, each clump in its own light.
fn crest(pen: &mut Pen, at: Vec2, pose: &Pose) {
    const CLUMPS: usize = 9;
    let tones = pen.lamp.tones(CRIMSON);
    let heart = at + vec2(-1.0, 8.0);
    let sway = |share: f32| {
        let blown = if pose.walks { 0.10 } else { 0.03 };
        blown * share * (1.0 + (pose.time * 7.0 - share * 4.0).sin())
    };
    pen.ink.hard = true;
    for k in (0..CLUMPS).rev() {
        let edge = |i: usize| {
            let share = i as f32 / CLUMPS as f32;
            Vec2::from_angle(0.30 * PI + 0.80 * PI * share + sway(share))
        };
        let (near, far) = (edge(k), edge(k + 1));
        let middle = (near + far).normalize();
        let long = 51.0 - 5.0 * ((k as f32 - 3.0) / 6.0).powi(2);
        let clump = [
            heart + near * 25.0,
            heart + near * long,
            heart + middle * (long + 3.5),
            heart + far * (long - 1.0),
            heart + far * 24.0,
        ];
        let facing = vec2(middle.x * pen.place.scale.x.signum(), -middle.y).dot(pen.lamp.way);
        let colour = if facing > 0.86 {
            tones.rim
        } else if facing > 0.55 {
            tones.light
        } else if facing > 0.1 {
            tones.base
        } else if facing > -0.4 {
            tones.shade
        } else {
            tones.deep
        };
        pen.flat(&clump, colour);
    }
    pen.ink.hard = false;
    // The gilt comb it grows from.
    let comb: Vec<Vec2> = (0..=7)
        .map(|i| {
            let turn = Vec2::from_angle(PI * (0.30 + 0.114 * i as f32));
            heart + turn * 27.5
        })
        .collect();
    let gilt = pen.lamp.tones(GILT);
    pen.ribbon(&comb, |_| 4.5, gilt.base);
}

/// A tall curved shield, bright where it turns to the sun.
fn shield(pen: &mut Pen, at: Vec2, pose: &Pose) {
    let at = at
        + if pose.cheers {
            vec2(3.0, 6.0)
        } else {
            Vec2::ZERO
        };
    // Across it, from -1 to 1, as places on a half-round.
    let place = |u: f32, v: f32, size: f32| {
        let bulge = (1.0 - u * u) * 4.0;
        at + vec2(
            31.0 * size * (u * 1.25).sin() / 1.25_f32.sin(),
            v * (47.0 * size + bulge),
        )
    };
    let edges = [-1.0, -0.62, -0.2, 0.3, 0.74, 1.0];
    let lit_from_right = pen.lamp.way.x * pen.place.scale.x.signum();
    for (size, colour) in [(1.0, GILT), (0.9, CRIMSON)] {
        let tones = pen.lamp.tones(colour);
        // The red lies inside the gilt.
        pen.ink.hard = size < 1.0;
        for k in 0..edges.len() - 1 {
            let (a, b) = (edges[k], edges[k + 1]);
            let middle = (a + b) / 2.0;
            let facing = middle * lit_from_right + 0.25 * (1.0 - lit_from_right.abs());
            let paint = match facing {
                f if f > 0.8 => tones.rim,
                f if f > 0.4 => tones.light,
                f if f > -0.1 => tones.base,
                f if f > -0.7 => tones.shade,
                _ => tones.deep,
            };
            let strip = [
                place(a, 1.0, size),
                place(middle, 1.0, size),
                place(b, 1.0, size),
                place(b, -1.0, size),
                place(middle, -1.0, size),
                place(a, -1.0, size),
            ];
            pen.flat(&strip, paint);
        }
    }

    // Gilt wings and lightning round the boss.
    let gilt = pen.lamp.tones(GILT);
    let ways = [(-1.0, gilt.shade), (1.0, gilt.light)];
    for (side, paint) in ways {
        for k in 0..3 {
            let tilt = k as f32 - 1.0;
            let feather = [
                place(0.22 * side, 0.05 + 0.13 * tilt, 0.9),
                place(0.74 * side, 0.12 + 0.30 * tilt, 0.9),
                place(0.70 * side, 0.02 + 0.28 * tilt, 0.9),
                place(0.22 * side, -0.05 + 0.13 * tilt, 0.9),
            ];
            pen.flat(&feather, paint);
        }
    }
    for up in [-1.0, 1.0] {
        let bolt = [
            place(0.0, 0.2 * up, 0.9),
            place(0.22, 0.48 * up, 0.9),
            place(-0.12, 0.52 * up, 0.9),
            place(0.08, 0.88 * up, 0.9),
        ];
        pen.ribbon(&bolt, |t| 5.5 - 4.5 * t, gilt.base);
    }
    pen.solid(&pen.oval(at + vec2(1.0, 0.0), vec2(11.0, 12.0)), BRONZE);

    // Now and then the sun runs across it.
    let sweep = (pose.time * 0.27).rem_euclid(1.0) * 9.0 - 1.2;
    if (-0.9..0.75).contains(&sweep) {
        let far = sweep + 0.2;
        let band = [
            place(sweep, 0.98, 1.0),
            place(far, 0.98, 1.0),
            place(far, -0.98, 1.0),
            place(sweep, -0.98, 1.0),
        ];
        pen.gleam(&band, 0.75);
    }
    pen.ink.hard = false;
}

/// The eagle on its staff, over a banner that stirs.
fn standard(pen: &mut Pen, body: Vec2, pose: &Pose) {
    let foot = body + vec2(-32.0, 14.0);
    let top = body + vec2(-32.0, 248.0);
    pen.cord(&[foot, top], |_| 5.0, GILT);

    let tones = pen.lamp.tones(CRIMSON);
    let gilt = pen.lamp.tones(GILT);
    // The banner's cloth in four upright folds, each at its own angle.
    let hem = |k: usize| {
        let wave = (pose.time * 3.0 + k as f32 * 1.3).sin();
        vec2(3.0 * wave, 2.0 * (pose.time * 3.0 + k as f32 * 2.0).cos())
    };
    let left = body + vec2(-56.0, 240.0);
    for k in 0..4 {
        let x = 12.0 * k as f32;
        let fold = [
            left + vec2(x, 0.0),
            left + vec2(x + 12.0, 0.0),
            left + vec2(x + 12.0, -36.0) + hem(k + 1),
            left + vec2(x, -36.0) + hem(k),
        ];
        let paint = [tones.shade, tones.base, tones.shade, tones.light][k];
        pen.flat(&fold, paint);
        let fringe = [
            fold[3],
            fold[2],
            fold[2] - vec2(1.0, 6.0),
            fold[3] - vec2(-1.0, 6.0),
        ];
        pen.flat(&fringe, if k % 2 == 0 { gilt.shade } else { gilt.light });
    }
    let wreath: Vec<Vec2> = (0..=12)
        .map(|i| left + vec2(24.0, -18.0) + Vec2::from_angle(i as f32 / 12.0 * PI * 2.0) * 10.0)
        .collect();
    pen.ribbon(&wreath, |_| 4.0, gilt.light);
    pen.cord(
        &[left + vec2(-5.0, 1.0), left + vec2(53.0, 1.0)],
        |_| 5.5,
        GILT,
    );

    // The eagle, wings up.
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            let spread = k as f32;
            let root = top + vec2(5.0 * side, 12.0 - spread * 1.5);
            let tip = top + vec2((24.0 + 3.0 * spread) * side, 39.0 - 11.0 * spread);
            let across = (tip - root).normalize().perp() * 3.6;
            let feather = [root + across, tip, root - across];
            let facing = side * pen.lamp.way.x * pen.place.scale.x.signum();
            pen.flat(&feather, if facing > 0.0 { gilt.rim } else { gilt.shade });
        }
    }
    pen.solid(&pen.oval(top + vec2(0.0, 9.0), vec2(7.5, 12.0)), GILT);
    pen.solid(&pen.oval(top + vec2(2.0, 24.0), vec2(5.5, 5.5)), GILT);
    let beak = [
        top + vec2(5.0, 27.0),
        top + vec2(14.0, 22.0),
        top + vec2(6.0, 21.0),
    ];
    pen.flat(&beak, gilt.light);
}
