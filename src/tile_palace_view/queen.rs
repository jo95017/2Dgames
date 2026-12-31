//! Queen Ottoline: four feet tall, and another three of wig.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    BLUSH, EMERALD, EYE, GILT, GOLD, LILAC, LINEN, LIPS, Nest, POWDER, RUBY, SAPPHIRE, SKIN, SKY,
    SOOT, STEEL, VIOLET, WHITE,
};
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::mix;
use crate::shared::model::{Pen, curve, joint, limb};

/// Where her hands hang when she has nothing to say.
pub const REST: [Vec2; 2] = [vec2(38.0, 104.0), vec2(-34.0, 88.0)];

/// Where her shoulders and the middle of her head are.
const SHOULDER: Vec2 = vec2(-22.0, 124.0);
const HEAD: Vec2 = vec2(3.0, 165.0);

/// What she has in her far hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    Nothing,
    Mirror,
}

/// All of her, in a gown of any colour. Her feet are at the origin.
pub fn queen(pen: &mut Pen, pose: &Pose, gown: Color, holds: Holds) {
    cape(pen, pose);
    skirt(pen, pose, gown);
    bust(pen, pose, gown, holds);
}

fn cape(pen: &mut Pen, pose: &Pose) {
    let sway = 3.0 * (pose.time * 1.7).sin();
    pen.cut(
        &[
            (-22.0, 134.0),
            (12.0, 134.0),
            (40.0, 60.0),
            (52.0, -2.0),
            (-84.0 + sway, -4.0),
            (-78.0 + sway, 20.0),
            (-52.0, 80.0),
        ],
        VIOLET,
    );
    // Ermine down its edge.
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let at =
            vec2(-36.0, 112.0).lerp(vec2(-82.0 + sway, 4.0), t) + vec2(-6.0 * (t * PI).sin(), 0.0);
        pen.ball(at, vec2(11.0, 13.0), LINEN);
        pen.plain(
            &[
                (at.x - 2.5, at.y - 5.0),
                (at.x + 1.0, at.y + 4.0),
                (at.x + 3.0, at.y - 5.0),
            ],
            SOOT,
        );
    }
}

/// A bell of silk over a cream petticoat, with pearls.
pub fn skirt(pen: &mut Pen, pose: &Pose, gown: Color) {
    let sway = 2.0 * (pose.time * 1.7 + 0.6).sin();
    for x in [-20.0, 24.0] {
        pen.ball(vec2(x, 0.0), vec2(16.0, 7.0), GILT);
    }
    let bell: Vec<Vec2> = [
        (-24.0, 104.0),
        (24.0, 104.0),
        (44.0, 82.0),
        (58.0, 48.0),
        (64.0 + sway, 6.0),
        (0.0, 1.0),
        (-64.0 + sway, 6.0),
        (-58.0, 48.0),
        (-44.0, 82.0),
    ]
    .map(|(x, y)| vec2(x, y))
    .to_vec();
    pen.bold(&bell, gown);
    let front = [
        (4.0, 102.0),
        (17.0, 102.0),
        (36.0, 50.0),
        (44.0 + sway, 4.0),
        (4.0 + sway, 1.0),
        (-9.0 + sway, 2.0),
        (-4.0, 50.0),
    ];
    pen.cut(&front, LINEN);
    // Swags across the petticoat, each held by a bow.
    let tones = pen.lamp.tones(gown);
    for (k, y) in [80.0, 56.0, 30.0].into_iter().enumerate() {
        let wide = 9.0 + 6.0 * k as f32;
        let middle = vec2(12.0 + 3.0 * k as f32, y);
        let swag = curve(
            middle + vec2(-wide, 3.0),
            middle + vec2(0.0, -9.0),
            middle + vec2(wide, 3.0),
            6,
        );
        pen.ribbon(&swag, |t| 2.0 + 4.0 * (t * PI).sin(), tones.base);
        pen.dot(middle + vec2(0.0, -2.0), vec2(3.6, 3.6), GOLD);
    }
    let folds = [(-20.0, -40.0), (-10.0, -16.0), (22.0, 54.0)];
    for (top, foot) in folds {
        let fold = curve(
            vec2(top, 98.0),
            vec2(foot, 60.0),
            vec2(foot * 1.12 + sway, 10.0),
            6,
        );
        pen.ribbon(&fold, |t| 1.0 + 3.0 * t, tones.deep);
    }
    let hem = curve(
        vec2(-65.0 + sway, 10.0),
        vec2(0.0, 1.0),
        vec2(65.0 + sway, 10.0),
        7,
    );
    pen.rope(&hem, |_| 9.0, GILT);
}

/// All of her from the waist up, which is all that shows in a bath or behind a table.
pub fn bust(pen: &mut Pen, pose: &Pose, gown: Color, holds: Holds) {
    let shakes = match pose.mood {
        Mood::Laugh => 2.5 * (pose.time * 17.0).sin(),
        _ => 0.7 * (pose.time * 2.2).sin(),
    };
    pen.within(vec2(0.0, shakes), 0.0, Vec2::ONE, |pen| {
        if holds == Holds::Mirror {
            mirror(pen, pose.hands[0]);
        }
        arm(pen, vec2(20.0, 122.0), pose.hands[0], 1.0, gown);
        pen.bold(
            &[
                vec2(-20.0, 136.0),
                vec2(22.0, 136.0),
                vec2(31.0, 120.0),
                vec2(24.0, 98.0),
                vec2(-23.0, 98.0),
                vec2(-29.0, 120.0),
            ],
            gown,
        );
        pen.cut(
            &[(3.0, 134.0), (21.0, 134.0), (17.0, 98.0), (6.0, 98.0)],
            LINEN,
        );
        for y in [124.0, 114.0, 104.0] {
            pen.dot(vec2(12.0, y), vec2(3.4, 3.4), SAPPHIRE);
        }
        let tilt = match pose.mood {
            Mood::Calm => 0.05,
            Mood::Laugh => 0.16 + 0.05 * (pose.time * 8.5).sin(),
            Mood::Wince => -0.08,
            _ => 0.0,
        };
        ruff(pen);
        pen.within(HEAD, tilt, Vec2::ONE, |pen| head(pen, pose));
        arm(pen, SHOULDER, pose.hands[1], -1.0, gown);
    });
}

pub fn ruff(pen: &mut Pen) {
    let middle = vec2(2.0, 137.0);
    for k in 0..10 {
        // From the back of her neck round to the front.
        let turn = PI * 0.5 + TAU * [0, 1, 9, 2, 8, 3, 7, 4, 6, 5][k] as f32 / 10.0;
        let at = middle + Vec2::from_angle(turn) * vec2(33.0, 7.5);
        pen.ball(at, vec2(12.0, 8.4), LINEN);
        pen.line(
            &[(at.x, at.y + 2.0), (at.x, at.y - 5.0)],
            1.8,
            mix(LINEN, VIOLET, 0.45),
        );
    }
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32, gown: Color) {
    let elbow = joint(shoulder, hand, 27.0, 26.0, bend);
    pen.form(&limb(shoulder, elbow, 12.0, 9.0), gown);
    pen.form(&limb(elbow, hand, 7.0, 5.5), SKIN);
    pen.ball(elbow.lerp(hand, 0.2), vec2(10.0, 9.0), LINEN);
    pen.ball(shoulder, vec2(15.0, 14.0), gown);
    pen.ball(hand, vec2(8.0, 7.6), SKIN);
    let dark = pen.lamp.tones(SKIN).shade;
    for y in [-1.6, 1.8] {
        let from = hand + vec2(0.5, y);
        pen.ribbon(&[from, from + vec2(5.5, 0.4)], |_| 1.4, dark);
    }
}

/// So that she need never be without company.
fn mirror(pen: &mut Pen, hand: Vec2) {
    let glass = hand + vec2(7.0, 38.0);
    pen.rope(&[hand - vec2(-2.0, 8.0), glass], |_| 6.0, GILT);
    pen.bold(&pen.oval(glass, vec2(20.0, 24.0)), GILT);
    pen.dot(glass, vec2(14.5, 18.5), SAPPHIRE);
    pen.plain(
        &[
            (glass.x - 9.0, glass.y - 6.0),
            (glass.x + 3.0, glass.y + 15.0),
            (glass.x + 9.0, glass.y + 11.0),
            (glass.x - 3.0, glass.y - 13.0),
        ],
        SKY,
    );
}

/// Her head and all that stands on it. The middle of her face is at the origin.
pub fn head(pen: &mut Pen, pose: &Pose) {
    // The wig rocks a little later than she does.
    let rock = match pose.mood {
        Mood::Laugh => 0.09 * (pose.time * 8.5 - 0.9).sin(),
        Mood::Shock => 0.05 * (pose.time * 30.0).sin(),
        _ => 0.018 * (pose.time * 1.9).sin(),
    };
    for k in 0..3 {
        let y = -4.0 - 11.0 * k as f32;
        curl(pen, vec2(-27.0 - k as f32, y), 9.5 - k as f32, 1.0);
    }
    complexion(pen);
    pen.ball(vec2(-21.0, -3.0), vec2(5.5, 7.5), SKIN);
    pen.ball(vec2(-21.0, -14.0), vec2(4.0, 5.0), LINEN);
    face(pen, pose);
    pen.within(vec2(0.0, 18.0), rock, Vec2::ONE, |pen| wig(pen, pose));
}

/// Powder keeps the shadows off her face.
fn complexion(pen: &mut Pen) {
    let face = pen.all(&pen.oval(Vec2::ZERO, vec2(27.0, 29.0)));
    let (way, size) = (pen.lamp.way, pen.place.scale.y);
    let tones = pen.lamp.tones(SKIN);
    pen.ink.convex(&face, SKIN);
    let (dusk, dark) = (mix(SKIN, BLUSH, 0.45), mix(tones.shade, BLUSH, 0.3));
    pen.ink.facet(&face, -way, 0.24, f32::MAX, dusk);
    pen.ink.facet(&face, -way, 0.09, f32::MAX, dark);
    pen.ink.facet(&face, way, 0.2, f32::MAX, tones.light);
    pen.ink.facet(&face, way, 0.3, 2.6 * size, tones.rim);
}

fn face(pen: &mut Pen, pose: &Pose) {
    pen.dot(vec2(-6.0, -9.0), vec2(8.0, 6.5), BLUSH);
    let lift = match pose.mood {
        Mood::Shock | Mood::Keen => 4.0,
        Mood::Cross | Mood::Wince => -2.5,
        _ => 1.0,
    };
    for (x, wide) in [(1.0, 7.6), (17.5, 6.2)] {
        let at = vec2(x, 3.0);
        // Paint, as far as the brow.
        pen.dot(at + vec2(0.0, 2.5), vec2(wide + 1.6, 9.5), LILAC);
        eye(pen, at, vec2(wide, 8.0), pose, mix(LILAC, VIOLET, 0.4));
        let slant = match pose.mood {
            Mood::Cross => 3.0,
            Mood::Shock => -2.0,
            _ => 0.0,
        } * if x < 8.0 { -1.0 } else { 1.0 };
        let brow = curve(
            vec2(x - wide, 13.0 + lift - slant),
            vec2(x, 19.0 + lift),
            vec2(x + wide, 13.0 + lift + slant),
            5,
        );
        pen.ribbon(&brow, |t| 1.4 + 1.8 * (t * PI).sin(), EYE);
    }
    // A nose to look down.
    pen.cut(
        &[
            (9.0, 1.0),
            (14.0, 2.0),
            (27.0, -1.0),
            (35.0, 0.5),
            (34.0, -5.0),
            (25.0, -10.0),
            (13.0, -9.5),
        ],
        mix(SKIN, BLUSH, 0.28),
    );
    let at = vec2(12.0, -17.0);
    let calm = matches!(pose.mood, Mood::Calm | Mood::Keen);
    if calm {
        // Two bows and a full lower lip.
        pen.plain(
            &[
                (at.x - 7.0, at.y),
                (at.x - 3.0, at.y + 3.6),
                (at.x, at.y + 1.6),
                (at.x + 3.0, at.y + 3.6),
                (at.x + 7.0, at.y),
                (at.x, at.y - 5.0),
            ],
            LIPS,
        );
        pen.line(
            &[
                (at.x - 9.5, at.y + 1.8),
                (at.x, at.y - 1.0),
                (at.x + 9.0, at.y + 2.2),
            ],
            1.7,
            mix(LIPS, SOOT, 0.45),
        );
    } else {
        let wide = if pose.mood == Mood::Laugh { 11.0 } else { 9.0 };
        mouth(pen, at + vec2(-1.0, 2.5), wide, pose, LIPS);
    }
    pen.dot(vec2(-4.0, -18.0), vec2(1.7, 1.7), EYE);
    if pose.mood == Mood::Laugh {
        for (x, way) in [(-10.0, -1.0), (27.0, 1.0)] {
            let t = (pose.time * 1.8 + x).fract();
            pen.ball(
                vec2(x + way * 16.0 * t, 5.0 + 8.0 * t - 34.0 * t * t),
                vec2(3.2, 4.4),
                SKY,
            );
        }
    }
}

/// A roll of hair seen from its end.
fn curl(pen: &mut Pen, at: Vec2, size: f32, way: f32) {
    pen.ball(at, vec2(size, size * 0.92), POWDER);
    let shown = size * pen.place.scale.y;
    if shown < 6.0 {
        return;
    }
    let turns = if shown > 13.0 { 6 } else { 4 };
    let coil: Vec<Vec2> = (0..=turns)
        .map(|k| {
            let t = k as f32 / turns as f32;
            at + Vec2::from_angle(way * (0.6 + t * 1.45 * PI)) * size * (0.62 - 0.45 * t)
        })
        .collect();
    let line = mix(POWDER, VIOLET, 0.62);
    pen.ribbon(&coil, |t| size * 0.16 * (1.0 - 0.5 * t), line);
}

/// It rises from the origin, at the top of her brow.
fn wig(pen: &mut Pen, pose: &Pose) {
    pen.bold(
        &[
            vec2(-33.0, -4.0),
            vec2(-38.0, 14.0),
            vec2(-35.0, 42.0),
            vec2(-24.0, 70.0),
            vec2(-6.0, 80.0),
            vec2(14.0, 74.0),
            vec2(30.0, 48.0),
            vec2(35.0, 20.0),
            vec2(31.0, 0.0),
            vec2(18.0, 6.0),
        ],
        POWDER,
    );
    const ROWS: [(f32, &[f32], f32); 4] = [
        (64.0, &[-10.0, 9.0], 10.5),
        (46.0, &[-21.0, 0.0, 19.0], 11.5),
        (26.0, &[-27.0, -5.0, 25.0], 12.5),
        (7.0, &[-27.0, -9.0, 9.0, 26.0], 10.8),
    ];
    for (y, across, size) in ROWS {
        for (k, &x) in across.iter().enumerate() {
            curl(pen, vec2(x, y), size, if k % 2 == 0 { 1.0 } else { -1.0 });
        }
    }
    // A string of pearls, and a bird that has moved in.
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let at = vec2(-34.0 + 66.0 * t, 38.0 - 9.0 * (t * PI).sin());
        pen.dot(at, vec2(3.2, 3.2), WHITE);
    }
    bird(pen, vec2(10.0, 27.0), pose);
    pen.within(vec2(1.0, 76.0), 0.04, Vec2::ONE, crown);
}

fn bird(pen: &mut Pen, at: Vec2, pose: &Pose) {
    let peeps = matches!(pose.mood, Mood::Glad | Mood::Laugh | Mood::Shock);
    let up = if peeps {
        4.0 * (pose.time * 13.0).sin().abs()
    } else {
        1.2 * (pose.time * 2.6).sin()
    };
    pen.within(at + vec2(0.0, up), 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-6.0, 2.0), (-19.0, 11.0), (-16.0, 2.0), (-7.0, -4.0)],
            SAPPHIRE,
        );
        pen.ball(vec2(0.0, 0.0), vec2(9.5, 8.5), SAPPHIRE);
        pen.ball(vec2(5.0, 7.0), vec2(6.8, 6.4), SAPPHIRE);
        pen.dot(vec2(4.0, -2.5), vec2(5.0, 4.5), GOLD);
        let gape = if peeps { 3.0 } else { 0.8 };
        pen.plain(&[(10.0, 8.5), (18.0, 7.0 + gape), (10.5, 6.0)], GILT);
        pen.plain(&[(10.0, 7.5), (17.0, 6.0 - gape), (10.0, 4.5)], GILT);
        pen.dot(vec2(6.5, 8.6), vec2(2.4, 2.6), WHITE);
        pen.dot(vec2(7.2, 8.6), vec2(1.3, 1.6), EYE);
    });
}

/// Its band stands on the origin.
pub fn crown(pen: &mut Pen) {
    let tones = pen.lamp.tones(GILT);
    for (x, tip) in [(-15.0, -22.0), (0.0, 0.0), (15.0, 22.0)] {
        let high = if x == 0.0 { 28.0 } else { 23.0 };
        pen.plain(&[(x - 9.0, 4.0), (tip, high), (x + 9.0, 4.0)], tones.shade);
        pen.plain(&[(x - 9.0, 4.0), (tip, high), (x + 1.0, 4.0)], tones.light);
        pen.ball(
            vec2(tip, high + 2.0),
            vec2(4.0, 4.0),
            if x == 0.0 { RUBY } else { STEEL },
        );
    }
    pen.cut(
        &[(-22.0, 8.0), (22.0, 8.0), (20.0, -3.0), (-20.0, -3.0)],
        GILT,
    );
    for (x, colour) in [(-12.0, EMERALD), (0.0, RUBY), (12.0, EMERALD)] {
        pen.dot(vec2(x, 2.5), vec2(3.4, 3.4), mix(colour, SOOT, 0.4));
        pen.dot(vec2(x - 0.6, 3.0), vec2(2.4, 2.4), colour);
    }
}
