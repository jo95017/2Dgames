//! Mr Mudge, tiler to the palace: a mole in an apron.

use macroquad::math::{Vec2, vec2};

use super::palette::{
    AMBER, BLUSH, CORAL, GILT, GOLD, LINEN, MAUVE, MOUTH, Nest, PAPER, PINK, PLASTER, SKY, SOOT,
    STEEL, TEAL, VELVET, WHITE, WOOD,
};
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::{fade, mix};
use crate::shared::model::{Pen, curve, joint, limb};

/// Where his hands hang.
pub const REST: [Vec2; 2] = [vec2(56.0, 62.0), vec2(-40.0, 46.0)];

/// What he wears and carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kit {
    Trowel,
    /// Bent like a banana.
    Bent,
    Nothing,
    /// A crown in place of his paper hat.
    Crown,
}

/// All of him. His feet are at the origin, and he is about 165 tall.
pub fn mole(pen: &mut Pen, pose: &Pose, kit: Kit) {
    let shakes = match pose.mood {
        Mood::Laugh => 3.0 * (pose.time * 19.0).sin(),
        _ => 0.8 * (pose.time * 2.5).sin(),
    };
    for x in [-19.0, 21.0] {
        foot(pen, vec2(x, 0.0));
    }
    pen.within(vec2(0.0, shakes), 0.0, Vec2::ONE, |pen| {
        if matches!(kit, Kit::Trowel | Kit::Bent) {
            let lean = -0.4;
            pen.within(pose.hands[0], lean, Vec2::ONE, |pen| {
                trowel(pen, kit == Kit::Bent)
            });
        }
        arm(pen, vec2(27.0, 78.0), pose.hands[0], 1.0);
        pen.bold(
            &[
                vec2(-20.0, 108.0),
                vec2(22.0, 108.0),
                vec2(35.0, 82.0),
                vec2(41.0, 48.0),
                vec2(36.0, 18.0),
                vec2(22.0, 5.0),
                vec2(-24.0, 5.0),
                vec2(-38.0, 18.0),
                vec2(-43.0, 48.0),
                vec2(-36.0, 82.0),
            ],
            VELVET,
        );
        apron(pen);
        let tilt = match pose.mood {
            Mood::Laugh => 0.22 + 0.06 * (pose.time * 9.5).sin(),
            Mood::Glad => 0.12,
            Mood::Wince => -0.1,
            _ => 0.05 * pose.look.y,
        };
        pen.within(vec2(4.0, 112.0), tilt, Vec2::ONE, |pen| {
            head(pen, pose, kit)
        });
        arm(pen, vec2(-30.0, 80.0), pose.hands[1], -1.0);
    });
}

fn foot(pen: &mut Pen, at: Vec2) {
    pen.within(at, 0.0, Vec2::ONE, |pen| {
        for x in [-9.0, 0.0, 9.0] {
            pen.ball(vec2(x + 5.0, 3.0), vec2(7.0, 4.5), PINK);
        }
        pen.ball(vec2(0.0, 6.0), vec2(17.0, 8.0), PINK);
    });
}

/// A hand made for digging.
fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32) {
    let elbow = joint(shoulder, hand, 25.0, 25.0, bend);
    pen.form(&limb(shoulder, elbow, 13.0, 11.0), VELVET);
    pen.form(&limb(elbow, hand, 11.0, 9.0), VELVET);
    let along = (hand - elbow).normalize_or(vec2(0.0, -1.0));
    let across = along.perp();
    for k in 0..4 {
        let side = (k as f32 - 1.5) * 5.6;
        let root = hand + across * side + along * 5.0;
        let tip = root + along * (14.0 - side.abs() * 0.5) + across * side * 0.3;
        pen.form(&limb(root, tip, 4.4, 2.0), LINEN);
    }
    pen.ball(hand + along * 2.0, vec2(13.0, 12.5), PINK);
}

fn apron(pen: &mut Pen) {
    for (from, to) in [
        ((-10.0, 88.0), (-20.0, 106.0)),
        ((24.0, 88.0), (26.0, 106.0)),
    ] {
        pen.line(&[from, to], 5.0, mix(TEAL, SOOT, 0.25));
    }
    pen.bold(
        &[
            vec2(-12.0, 90.0),
            vec2(27.0, 90.0),
            vec2(32.0, 62.0),
            vec2(38.0, 30.0),
            vec2(28.0, 10.0),
            vec2(-18.0, 10.0),
            vec2(-28.0, 30.0),
            vec2(-22.0, 62.0),
        ],
        TEAL,
    );
    // A pocket with a rule, a pencil and a spare tile in it.
    pen.within(vec2(6.0, 40.0), 0.0, Vec2::ONE, |pen| {
        pen.cut(
            &[(-14.0, 26.0), (-8.0, 28.0), (-6.0, 0.0), (-12.0, 0.0)],
            GOLD,
        );
        pen.cut(
            &[(-1.0, 20.0), (15.0, 23.0), (17.0, 0.0), (0.0, 0.0)],
            CORAL,
        );
        pen.plain(&[(3.0, 17.0), (8.0, 21.0), (12.0, 13.0), (7.0, 9.0)], PAPER);
        pen.cut(
            &[(-18.0, 10.0), (22.0, 10.0), (20.0, -14.0), (-15.0, -14.0)],
            mix(TEAL, WHITE, 0.22),
        );
    });
    for (x, y, size) in [(-14.0, 74.0, 4.0), (24.0, 72.0, 3.0), (-18.0, 24.0, 3.5)] {
        pen.dot(vec2(x, y), vec2(size, size * 0.8), PLASTER);
    }
}

/// Its handle is at the origin, and its blade points up.
pub fn trowel(pen: &mut Pen, bent: bool) {
    pen.form(&limb(vec2(0.0, -16.0), vec2(0.0, 8.0), 6.0, 4.6), AMBER);
    let sag = |t: f32| if bent { 26.0 * t * t } else { 0.0 };
    let along = |t: f32| vec2(sag(t), 10.0 + 58.0 * t - 0.8 * sag(t));
    pen.rope(&[along(0.0), along(0.12), along(0.28)], |_| 5.0, STEEL);
    let tones = pen.lamp.tones(STEEL);
    let steps = [
        (0.28, 5.0),
        (0.36, 15.0),
        (0.6, 12.0),
        (0.82, 6.5),
        (1.0, 0.8),
    ];
    let edge = |side: f32| steps.map(|(t, wide)| along(t) + vec2(wide * side, 0.0));
    let (left, right) = (edge(-1.0), edge(1.0));
    for k in 0..4 {
        let (low, high) = (steps[k].0, steps[k + 1].0);
        let (a, b) = (along(low), along(high));
        pen.flat(&[left[k], a, b, left[k + 1]], tones.rim);
        pen.flat(&[a, right[k], right[k + 1], b], tones.shade);
    }
}

fn head(pen: &mut Pen, pose: &Pose, kit: Kit) {
    pen.bold(&pen.oval(Vec2::ZERO, vec2(32.0, 28.0)), VELVET);
    // The mouth is under the snout, so it goes on first.
    let open = matches!(
        pose.mood,
        Mood::Glad | Mood::Laugh | Mood::Shock | Mood::Wince
    );
    if open {
        mouth(pen, vec2(16.0, -11.0), 10.0, pose, mix(MAUVE, MOUTH, 0.5));
    }
    pen.bold(&limb(vec2(14.0, 0.0), vec2(43.0, 5.0), 14.0, 8.0), MAUVE);
    if !open {
        let bend = if pose.mood == Mood::Cross { 5.0 } else { -7.0 };
        let smile = curve(
            vec2(8.0, -12.0),
            vec2(20.0, -13.0 + bend),
            vec2(33.0, -7.0),
            6,
        );
        pen.ribbon(&smile, |_| 2.4, MOUTH);
    }
    pen.dot(vec2(-7.0, -8.0), vec2(7.0, 5.0), mix(VELVET, BLUSH, 0.6));
    let twitch = 1.2 * (pose.time * 9.0).sin().max(0.0);
    for (y, tip) in [(1.0, 5.0), (-2.0, -3.0), (-5.0, -11.0)] {
        pen.line(
            &[(37.0, y + 1.0), (24.0, tip - 6.0 + twitch)],
            1.2,
            fade(WHITE, 0.75),
        );
    }
    pen.bold(&pen.oval(vec2(51.0, 7.0 + twitch), vec2(9.5, 8.5)), PINK);

    // He is as blind as a mole, of course.
    for x in [1.0, 21.0] {
        let at = vec2(x, 11.0);
        pen.dot(at, vec2(10.0, 10.0), mix(SKY, WHITE, 0.55));
        eye(pen, at, vec2(7.4, 7.4), pose, MAUVE);
        let rim: Vec<Vec2> = pen.oval(at, vec2(10.4, 10.4));
        let rim: Vec<Vec2> = rim.iter().chain([&rim[0]]).copied().collect();
        pen.ribbon(&rim, |_| 3.0, GILT);
    }
    pen.line(&[(-9.0, 12.0), (-28.0, 8.0)], 2.6, GILT);
    if kit == Kit::Crown {
        pen.within(vec2(-3.0, 27.0), 0.12, vec2(1.15, 1.0), super::queen::crown);
    } else {
        hat(pen);
    }
}

/// Yesterday's newspaper, folded.
fn hat(pen: &mut Pen) {
    pen.within(vec2(-3.0, 22.0), 0.08, Vec2::ONE, |pen| {
        let tones = pen.lamp.tones(PAPER);
        pen.plain(&[(-30.0, 4.0), (2.0, 38.0), (2.0, 2.0)], tones.light);
        pen.plain(&[(2.0, 38.0), (34.0, 4.0), (2.0, 2.0)], tones.shade);
        for (k, y) in [14.0, 20.0, 26.0].into_iter().enumerate() {
            let left = -16.0 + 5.0 * k as f32;
            pen.line(&[(left, y), (-2.0, y)], 1.5, mix(PAPER, SOOT, 0.55));
        }
        pen.cut(
            &[(-36.0, 9.0), (39.0, 9.0), (34.0, -4.0), (-31.0, -4.0)],
            PAPER,
        );
        for x in [-24.0, -8.0, 8.0, 22.0] {
            pen.line(&[(x, 5.0), (x + 9.0, 5.0)], 1.5, mix(PAPER, SOOT, 0.55));
            pen.line(&[(x, 1.0), (x + 7.0, 1.0)], 1.5, mix(PAPER, SOOT, 0.55));
        }
    });
}

/// His bucket of plaster.
pub fn bucket(pen: &mut Pen) {
    pen.dot(vec2(0.0, 40.0), vec2(26.0, 9.0), mix(STEEL, SOOT, 0.55));
    pen.ball(vec2(-3.0, 43.0), vec2(19.0, 10.0), PLASTER);
    pen.bold(
        &[
            vec2(-27.0, 40.0),
            vec2(0.0, 32.0),
            vec2(27.0, 40.0),
            vec2(20.0, 2.0),
            vec2(0.0, -3.0),
            vec2(-20.0, 2.0),
        ],
        STEEL,
    );
    let drip = [(-14.0, 38.0), (-5.0, 36.0), (-7.0, 20.0), (-11.0, 18.0)];
    pen.cut(&drip, PLASTER);
    let handle = curve(vec2(-25.0, 36.0), vec2(0.0, -2.0), vec2(25.0, 36.0), 6);
    pen.ribbon(&handle, |_| 2.6, WOOD);
}
