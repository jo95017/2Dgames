//! The barbarians: a walking haystack of a beard, a beanpole with his hair on end, and a round
//! one in a cooking pot. All have forks, and none has had lunch.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::folk::{Gait, Pose, fist, leg};
use super::palette::{
    BLUSH, BRONZE, CHECK, COPPER, EYE, FUR, GINGER, HORN, LEATHER, LINEN, LIPS, MOSS, PLAID,
    SILVER, SKIN, SLATE, SOOT, STRAW, TAR, WHITE, WOAD,
};
use crate::shared::ink::mix;
use crate::shared::model::{Pen, curve, joint, limb};

/// How many kinds there are. A fourth is the first again, gone grey.
const KINDS: usize = 4;

pub fn draw(pen: &mut Pen, pose: &Pose, gait: &Gait, kind: usize) {
    let body = vec2(0.0, -gait.dip * 1.3);
    match kind % KINDS {
        0 => haystack(pen, body, pose, gait, GINGER, FUR),
        1 => beanpole(pen, body, pose, gait),
        2 => pot(pen, body, pose, gait),
        _ => haystack(pen, body, pose, gait, SLATE, MOSS),
    }
}

/// Up and down with rage, or with joy.
fn shaken(pose: &Pose) -> f32 {
    if pose.cheers {
        9.0 * (pose.time * 15.0).sin()
    } else {
        2.0 * pose.breath()
    }
}

/// One lock of hair, with a lit side: from `root` to `tip`, bowed to one side.
fn lock(pen: &mut Pen, root: Vec2, tip: Vec2, wide: f32, bow: f32, colour: Color) {
    // There are many, and most lie on other hair.
    pen.ink.hard = true;
    let side = (tip - root).normalize_or(vec2(0.0, -1.0)).perp();
    let middle = root.lerp(tip, 0.45) + side * bow;
    let points = [
        root + side * wide * 0.42,
        middle + side * wide * 0.5,
        tip,
        middle - side * wide * 0.5,
        root - side * wide * 0.42,
    ];
    pen.small(&points, colour);
    pen.ink.hard = false;
}

fn boots(pen: &mut Pen, body: Vec2, gait: &Gait, hip: f32, colours: (Color, Color)) {
    let (cloth, boot) = colours;
    for (k, foot) in gait.feet.into_iter().enumerate() {
        let from = body + vec2(if k == 0 { 13.0 } else { -13.0 }, hip);
        let dark = mix(
            cloth,
            pen.lamp.tones(cloth).deep,
            if k == 0 { 0.5 } else { 0.0 },
        );
        leg(pen, from, foot, hip * 0.5, (15.0, 11.5), dark);
        let shoe = [
            foot + vec2(-14.0, 0.0),
            foot + vec2(-15.0, 13.0),
            foot + vec2(-9.0, 21.0),
            foot + vec2(8.0, 20.0),
            foot + vec2(13.0, 10.0),
            foot + vec2(23.0, 7.0),
            foot + vec2(24.0, 0.0),
        ];
        pen.small(&shoe, boot);
        let cuff = foot + vec2(-1.0, 19.0);
        lock(
            pen,
            cuff + vec2(-6.0, 5.0),
            cuff + vec2(-9.0, -9.0),
            17.0,
            0.0,
            boot,
        );
        lock(
            pen,
            cuff + vec2(6.0, 5.0),
            cuff + vec2(5.0, -9.0),
            17.0,
            0.0,
            boot,
        );
    }
}

/// A fork as tall as a man. `at` is where it is held.
fn fork(pen: &mut Pen, at: Vec2, lean: f32, long: f32) {
    let up = Vec2::from_angle(PI / 2.0 + lean);
    let side = -up.perp();
    let foot = at - up * long * 0.42;
    let neck = at + up * long * 0.36;
    pen.cord(&[foot, neck], |t| 6.5 - 1.5 * t, SILVER);
    pen.small(&pen.oval(foot, vec2(5.0, 5.0)), SILVER);
    let head = [
        neck - side * 3.0,
        neck - side * 14.0 + up * 15.0,
        neck - side * 14.5 + up * 26.0,
        neck + side * 14.5 + up * 26.0,
        neck + side * 14.0 + up * 15.0,
        neck + side * 3.0,
    ];
    pen.solid(&head, SILVER);
    for k in 0..4 {
        let x = -12.0 + 8.0 * k as f32;
        let root = neck + side * x + up * 24.0;
        let tine = [
            root - side * 2.5,
            root - side * 2.5 + up * 22.0,
            root + up * 28.0,
            root + side * 2.5 + up * 22.0,
            root + side * 2.5,
        ];
        pen.small(&tine, SILVER);
    }
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, size: f32, sleeve: Color, thick: f32) {
    let elbow = joint(shoulder, hand, size, size, -1.0);
    pen.small(&limb(shoulder, elbow, thick, thick * 0.86), sleeve);
    pen.small(&limb(elbow, hand, thick * 0.8, thick * 0.66), SKIN);
    let cuff = elbow.lerp(hand, 0.62);
    pen.small(
        &limb(cuff, elbow.lerp(hand, 0.84), thick * 0.84, thick * 0.8),
        LEATHER,
    );
    fist(pen, hand, thick * 0.86, SKIN);
}

/// Tiny determined eyes, close together.
fn eyes(pen: &mut Pen, at: Vec2, apart: f32, size: f32, pose: &Pose) {
    pen.ink.hard = true;
    for side in [-1.0, 1.0] {
        let eye = at + vec2(apart * side, 0.0);
        let open = pose.eyes();
        pen.flat(&pen.oval(eye, vec2(size, size * 1.08 * open)), WHITE);
        if open > 0.5 {
            let pupil = eye + vec2(size * 0.3, -size * 0.05);
            pen.flat(&pen.oval(pupil, vec2(size * 0.52, size * 0.62)), EYE);
            pen.flat(&pen.oval(pupil + vec2(1.0, 1.4), vec2(1.1, 1.1)), WHITE);
        }
    }
    pen.ink.hard = false;
}

fn haystack(pen: &mut Pen, body: Vec2, pose: &Pose, gait: &Gait, hair: Color, fur: Color) {
    let shake = shaken(pose);
    boots(pen, body, gait, 40.0, (PLAID, LEATHER));

    // A pelt with a ragged hem, wider than it is tall.
    for k in 0..5 {
        let x = -48.0 + 24.0 * k as f32;
        let sway = 3.0 * gait.swing;
        lock(
            pen,
            body + vec2(x * 0.92, 56.0),
            body + vec2(x + sway, 20.0 + 5.0 * (k % 2) as f32),
            33.0,
            0.0,
            fur,
        );
    }
    let pelt: Vec<Vec2> = [
        (-50.0, 44.0),
        (50.0, 44.0),
        (58.0, 66.0),
        (56.0, 92.0),
        (44.0, 116.0),
        (22.0, 130.0),
        (-22.0, 131.0),
        (-46.0, 116.0),
        (-58.0, 92.0),
        (-59.0, 66.0),
    ]
    .map(|(x, y)| body + vec2(x, y))
    .to_vec();
    pen.solid(&pelt, fur);

    if pose.cheers {
        arm(
            pen,
            body + vec2(38.0, 108.0),
            body + vec2(62.0, 158.0 + shake),
            32.0,
            fur,
            14.0,
        );
    }
    // Hair down his back.
    for k in 0..4 {
        let y = 150.0 - 13.0 * k as f32;
        lock(
            pen,
            body + vec2(-14.0, y + 6.0),
            body + vec2(-46.0 - 3.0 * k as f32, y - 32.0),
            24.0,
            -5.0,
            hair,
        );
    }

    let head = body + vec2(6.0, 141.0);
    pen.solid(&pen.oval(head, vec2(27.0, 25.0)), SKIN);

    // The beard falls to his knees, in locks that spread from his chin.
    for (k, tip) in [
        (-50.0, 62.0),
        (54.0, 64.0),
        (-34.0, 44.0),
        (42.0, 45.0),
        (-15.0, 33.0),
        (27.0, 33.0),
        (7.0, 24.0),
    ]
    .into_iter()
    .enumerate()
    {
        let sway = 3.5 * (pose.time * 4.0 + k as f32 * 1.4).sin() + 4.0 * gait.swing;
        let root = head + vec2((tip.0 - 6.0) * 0.40, -9.0 - 0.1 * (tip.0 - 6.0).abs());
        let tip = body + vec2(tip.0 + sway * 0.6, tip.1 + shake * 0.3);
        let bow = (tip.x - 6.0) * 0.12;
        lock(pen, root, tip, 29.0, bow, hair);
    }
    if pose.cheers {
        let mouth = pen.oval(head + vec2(6.0, -20.0), vec2(12.0, 8.0 + shake * 0.3));
        pen.flat(&mouth, LIPS);
    }
    // A moustache like two more beards.
    for side in [-1.0, 1.0] {
        let from = head + vec2(8.0 + 2.0 * side, -9.0);
        let to = head + vec2(8.0 + 36.0 * side, -20.0 + shake * 0.4);
        let by = head + vec2(8.0 + 25.0 * side, -1.0);
        pen.cord(
            &curve(from, by, to, 7),
            |t| 13.0 * (1.0 - t * t) + 1.0,
            hair,
        );
    }
    eyes(pen, head + vec2(8.0, 6.0), 8.5, 4.8, pose);
    let nose = head + vec2(10.0, -5.0);
    pen.solid(&pen.oval(nose, vec2(10.0, 8.5)), BLUSH);
    // One eyebrow does for both eyes.
    let brow = [
        head + vec2(-10.0, 15.0),
        head + vec2(8.0, 10.0 + shake * 0.15),
        head + vec2(27.0, 15.0),
    ];
    pen.ribbon(&brow, |_| 7.0, pen.lamp.tones(hair).shade);

    helmet(pen, head + vec2(-1.0, 13.0));
    let hand = body + vec2(-44.0, 82.0 + shake + 6.0 * gait.swing);
    fork(pen, hand, 0.06 - 0.05 * gait.swing, 205.0);
    arm(pen, body + vec2(-34.0, 112.0), hand, 27.0, fur, 15.0);
}

/// A bronze cap with a horn on each side.
fn helmet(pen: &mut Pen, at: Vec2) {
    for side in [1.0, -1.0] {
        let horn = curve(
            at + vec2(21.0 * side, 6.0),
            at + vec2(46.0 * side, 6.0),
            at + vec2(43.0 * side, 38.0),
            8,
        );
        pen.cord(&horn, |t| 14.0 * (1.0 - t) + 1.5, HORN);
    }
    let mut cap: Vec<Vec2> = (0..=9)
        .map(|i| at + Vec2::from_angle(i as f32 / 9.0 * PI) * vec2(28.0, 25.0))
        .collect();
    cap.push(at + vec2(0.0, -3.0));
    pen.solid(&cap, BRONZE);
    let band = curve(
        at + vec2(-29.0, 2.0),
        at + vec2(2.0, -5.0),
        at + vec2(30.0, 2.0),
        6,
    );
    pen.cord(&band, |_| 7.0, COPPER);
}

fn beanpole(pen: &mut Pen, body: Vec2, pose: &Pose, gait: &Gait) {
    let shake = shaken(pose);
    let hip = 74.0;
    // Checked trousers, held up by hope.
    for (k, foot) in gait.feet.into_iter().enumerate() {
        let from = body + vec2(if k == 0 { 9.0 } else { -9.0 }, hip);
        let dark = mix(
            CHECK,
            pen.lamp.tones(CHECK).deep,
            if k == 0 { 0.5 } else { 0.0 },
        );
        leg(pen, from, foot, 36.0, (13.0, 11.0), dark);
        let ankle = foot + vec2(-3.0, 9.0);
        let knee = joint(from, ankle, 36.0, 36.0, 1.0);
        let stripe = pen.lamp.tones(LINEN).shade;
        for (a, b) in [(from, knee), (knee, ankle)] {
            let across = (b - a).normalize_or(vec2(0.0, -1.0)).perp() * 9.0;
            for t in [0.35, 0.8] {
                let at = a.lerp(b, t);
                pen.ribbon(&[at - across, at + across], |_| 2.6, stripe);
            }
        }
        let shoe = [
            foot + vec2(-11.0, 0.0),
            foot + vec2(-11.0, 12.0),
            foot + vec2(4.0, 13.0),
            foot + vec2(20.0, 6.0),
            foot + vec2(21.0, 0.0),
        ];
        pen.small(&shoe, LEATHER);
    }
    if pose.cheers {
        arm(
            pen,
            body + vec2(20.0, 128.0),
            body + vec2(44.0, 184.0 + shake),
            32.0,
            SKIN,
            9.5,
        );
    }

    let trunk: Vec<Vec2> = [
        (-19.0, 72.0),
        (19.0, 72.0),
        (22.0, 100.0),
        (25.0, 124.0),
        (16.0, 137.0),
        (-15.0, 137.0),
        (-25.0, 125.0),
        (-22.0, 100.0),
    ]
    .map(|(x, y)| body + vec2(x, y))
    .to_vec();
    pen.solid(&trunk, SKIN);
    // Woad: rings on his chest and stripes on his ribs.
    let paint = pen.lamp.tones(WOAD).base;
    for k in 0..2 {
        let y = 88.0 + 8.0 * k as f32;
        pen.ribbon(
            &curve(
                body + vec2(-19.0, y),
                body + vec2(-8.0, y - 5.0),
                body + vec2(0.0, y),
                4,
            ),
            |_| 3.4,
            paint,
        );
    }
    let belt = [
        body + vec2(-21.0, 80.0),
        body + vec2(21.0, 80.0),
        body + vec2(21.0, 69.0),
        body + vec2(-21.0, 69.0),
    ];
    pen.solid(&belt, LEATHER);
    pen.solid(&pen.oval(body + vec2(4.0, 74.5), vec2(7.0, 7.0)), BRONZE);

    pen.solid(
        &limb(body + vec2(1.0, 132.0), body + vec2(5.0, 154.0), 9.0, 9.0),
        SKIN,
    );
    // He has brought his own napkin.
    let bib = [
        body + vec2(-13.0, 140.0),
        body + vec2(19.0, 141.0),
        body + vec2(24.0, 116.0),
        body + vec2(9.0, 98.0),
        body + vec2(-9.0, 114.0),
    ];
    pen.solid(&bib, LINEN);

    let head = body + vec2(7.0, 164.0);
    // Hair that has been limed until it stands up.
    for k in 0..8 {
        let angle = PI * (0.24 + 0.105 * k as f32);
        let way = Vec2::from_angle(angle + 0.03 * (pose.time * 6.0 + k as f32).sin());
        let long = 48.0 - 1.4 * (k as f32 - 3.0).powi(2);
        let root = head + vec2(-1.0, 4.0) + way * 8.0;
        lock(pen, root, head + way * long, 15.0, 0.0, STRAW);
    }
    let face: Vec<Vec2> = [
        (-15.0, 14.0),
        (0.0, 19.0),
        (16.0, 14.0),
        (19.0, -2.0),
        (16.0, -20.0),
        (7.0, -29.0),
        (-3.0, -27.0),
        (-13.0, -14.0),
    ]
    .map(|(x, y)| head + vec2(x, y))
    .to_vec();
    pen.solid(&face, SKIN);
    let band = curve(
        head + vec2(-15.0, 13.0),
        head + vec2(2.0, 9.0),
        head + vec2(18.0, 13.0),
        5,
    );
    pen.ribbon(&band, |_| 4.5, paint);
    eyes(pen, head + vec2(6.0, 2.0), 7.0, 4.6, pose);
    for (side, drop) in [(-1.0, 3.0), (1.0, 3.0)] {
        let brow = [
            head + vec2(6.0 + 2.0 * side, 6.5),
            head + vec2(6.0 + 13.0 * side, 6.5 + drop),
        ];
        pen.ribbon(&brow, |_| 3.6, pen.lamp.tones(STRAW).shade);
    }
    if pose.cheers {
        pen.flat(&pen.oval(head + vec2(7.0, -20.0), vec2(6.5, 6.0)), LIPS);
    }
    // A moustache in two long tails.
    for side in [-1.0, 1.0] {
        let sway = 4.0 * (pose.time * 4.0 + side).sin() + 5.0 * gait.swing;
        let from = head + vec2(8.0, -12.0);
        let by = head + vec2(8.0 + 23.0 * side, -9.0);
        let to = head + vec2(7.0 + 17.0 * side + sway, -56.0 + shake * 0.4);
        pen.cord(&curve(from, by, to, 8), |t| 8.5 * (1.0 - 0.75 * t), STRAW);
    }
    let nose = [
        head + vec2(7.0, 2.0),
        head + vec2(12.0, 0.0),
        head + vec2(25.0, -9.0),
        head + vec2(15.0, -13.0),
        head + vec2(5.0, -11.0),
    ];
    pen.small(&nose, BLUSH);

    let hand = body + vec2(-33.0, 92.0 + shake + 5.0 * gait.swing);
    fork(pen, hand, 0.03 - 0.05 * gait.swing, 230.0);
    arm(pen, body + vec2(-21.0, 127.0), hand, 25.0, SKIN, 9.5);
}

fn pot(pen: &mut Pen, body: Vec2, pose: &Pose, gait: &Gait) {
    let shake = shaken(pose);
    boots(pen, body, gait, 32.0, (SLATE, FUR));
    if pose.cheers {
        arm(
            pen,
            body + vec2(38.0, 76.0),
            body + vec2(58.0, 126.0 + shake),
            28.0,
            MOSS,
            13.0,
        );
    }
    pen.solid(&pen.oval(body + vec2(0.0, 58.0), vec2(50.0, 42.0)), MOSS);
    let hem: Vec<Vec2> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            body + vec2(-46.0 + 92.0 * t, 42.0 - 22.0 * (t * PI).sin())
        })
        .collect();
    let trim = pen.lamp.tones(STRAW);
    pen.ribbon(&hem, |_| 6.0, trim.shade);
    pen.ribbon(&hem[4..], |_| 6.0, trim.light);
    let belt = curve(
        body + vec2(-49.0, 57.0),
        body + vec2(4.0, 41.0),
        body + vec2(49.0, 57.0),
        8,
    );
    pen.cord(&belt, |_| 9.0, LEATHER);
    pen.solid(&pen.oval(body + vec2(6.0, 48.5), vec2(9.0, 8.0)), BRONZE);

    let head = body + vec2(5.0, 106.0);
    // A fur collar under a face as round as the rest.
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let root = body + vec2(-32.0 + 72.0 * t, 90.0 - 7.0 * (t * PI).sin());
        lock(
            pen,
            root + vec2(0.0, 7.0),
            root + vec2(-8.0 + 16.0 * t, -17.0),
            17.0,
            0.0,
            FUR,
        );
    }
    let sway = 5.0 * gait.swing + 3.0 * (pose.time * 3.2).sin();
    let plait = |side: f32| {
        curve(
            head + vec2(25.0 * side, 2.0),
            head + vec2(45.0 * side, -10.0),
            head + vec2(37.0 * side + sway, -58.0 + shake * 0.5),
            8,
        )
    };
    pen.cord(&plait(1.0), |t| 13.0 - 3.0 * t, TAR);
    pen.solid(&pen.oval(head, vec2(31.0, 28.0)), SKIN);
    for (x, wide) in [(-12.0, 7.5), (25.0, 5.0)] {
        pen.flat(&pen.oval(head + vec2(x, -9.0), vec2(wide, 5.5)), BLUSH);
    }
    eyes(pen, head + vec2(8.0, 3.0), 10.0, 5.4, pose);
    for side in [-1.0, 1.0] {
        let brow = [
            head + vec2(8.0 + 3.0 * side, 9.0),
            head + vec2(8.0 + 16.0 * side, 13.5),
        ];
        pen.ribbon(&brow, |_| 4.4, TAR);
    }
    pen.solid(&pen.oval(head + vec2(11.0, -5.0), vec2(6.5, 5.5)), BLUSH);
    if pose.cheers {
        pen.flat(&pen.oval(head + vec2(8.0, -17.5), vec2(11.0, 7.0)), LIPS);
        let teeth = [
            head + vec2(0.0, -13.5),
            head + vec2(16.0, -13.5),
            head + vec2(14.0, -16.0),
            head + vec2(2.0, -16.0),
        ];
        pen.flat(&teeth, WHITE);
    } else {
        // One tooth shows in a set jaw.
        let mouth = curve(
            head + vec2(-3.0, -18.0),
            head + vec2(9.0, -13.0),
            head + vec2(20.0, -17.0),
            5,
        );
        pen.ribbon(&mouth, |_| 3.0, LIPS);
        let tooth = [
            head + vec2(12.0, -15.5),
            head + vec2(17.0, -16.0),
            head + vec2(15.0, -9.5),
        ];
        pen.flat(&tooth, WHITE);
    }
    pen.cord(&plait(-1.0), |t| 13.0 - 3.0 * t, TAR);
    for side in [-1.0, 1.0] {
        let end = head + vec2(37.0 * side + sway, -58.0 + shake * 0.5);
        pen.small(&pen.oval(end + vec2(0.0, 3.0), vec2(8.0, 5.0)), CHECK);
    }

    // The pot, with its handles for ears.
    for side in [-1.0, 1.0] {
        let ear = curve(
            head + vec2(29.0 * side, 27.0),
            head + vec2(47.0 * side, 26.0),
            head + vec2(29.0 * side, 15.0),
            6,
        );
        pen.cord(&ear, |_| 5.5, COPPER);
    }
    let pan = [
        head + vec2(-31.0, 13.0),
        head + vec2(-31.0, 37.0),
        head + vec2(-24.0, 45.0),
        head + vec2(26.0, 45.0),
        head + vec2(33.0, 37.0),
        head + vec2(33.0, 13.0),
        head + vec2(1.0, 8.0),
    ];
    pen.solid(&pan, COPPER);
    let lip = curve(
        head + vec2(-34.0, 14.0),
        head + vec2(1.0, 6.0),
        head + vec2(36.0, 14.0),
        7,
    );
    pen.cord(&lip, |_| 7.0, COPPER);
    pen.flat(&pen.oval(head + vec2(-20.0, 31.0), vec2(2.2, 2.2)), SOOT);

    let hand = body + vec2(-44.0, 66.0 + shake + 5.0 * gait.swing);
    fork(pen, hand, 0.08 - 0.05 * gait.swing, 178.0);
    arm(pen, body + vec2(-32.0, 82.0), hand, 22.0, MOSS, 13.0);
}
