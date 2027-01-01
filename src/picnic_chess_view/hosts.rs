//! The two who sit at the board: the barbarian chief, all beard and appetite, and the Roman
//! general, all chin and crest. Each is seen from the chest up, about 200 units tall.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::looks::{eye, mouth};
use super::palette::{
    BLUSH, BRONZE, CHESTNUT, CREAM, CRIMSON, EYE, GILT, GINGER, INDIGO, IVORY, Nest, PEACOCK,
    SILVER, SKINS, SOOT, SWEAT, WHITE, disc, ease, spots,
};
use crate::picnic_chess::Side;
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::mix;
use crate::shared::model::{Pen, joint, limb};

/// Where the hands are when there is nothing to do with them.
pub const IDLE: [Vec2; 2] = [vec2(80.0, 24.0), vec2(-80.0, 24.0)];
/// One hand in the beard, or under the chin.
pub const PONDERS: [Vec2; 2] = [vec2(40.0, 40.0), vec2(-84.0, 18.0)];
pub const CHEERS: [Vec2; 2] = [vec2(104.0, 150.0), vec2(-104.0, 150.0)];
pub const HOLDS: [Vec2; 2] = [vec2(104.0, 150.0), vec2(-84.0, 18.0)];

pub fn host(pen: &mut Pen, side: Side, pose: &Pose, steam: f32) {
    match side {
        Side::Romans => general(pen, pose),
        Side::Barbarians => chief(pen, pose, steam),
    }
}

fn arms(pen: &mut Pen, pose: &Pose, sleeve: Color, skin: Color) {
    for (hand, side) in pose.hands.into_iter().zip([1.0, -1.0]) {
        let shoulder = vec2(60.0 * side, 54.0);
        let elbow = joint(shoulder, hand, 46.0, 46.0, side);
        pen.form(&limb(shoulder, elbow, 19.0, 16.0), sleeve);
        pen.form(&limb(elbow, hand, 15.0, 12.0), skin);
        cutlery(pen, hand, side);
        pen.form(&disc(hand, vec2(17.0, 16.0), 12), skin);
        let crease = pen.lamp.tones(skin).deep;
        for k in [-1.0, 0.0, 1.0] {
            let knuckle = hand + vec2(5.0 * k, 10.0);
            pen.ribbon(&[knuckle, knuckle - vec2(0.0, 9.0)], |_| 1.8, crease);
        }
    }
}

/// A fork in one fist and a knife in the other, all through the game.
fn cutlery(pen: &mut Pen, hand: Vec2, side: f32) {
    let at = |x: f32, y: f32| (hand.x + x - 3.0 * side, hand.y + y);
    pen.line(&[at(0.0, -24.0), at(0.0, 40.0)], 6.0, SILVER);
    if side < 0.0 {
        let blade = [
            at(-4.0, 24.0),
            at(5.0, 24.0),
            at(7.0, 50.0),
            at(-1.0, 62.0),
            at(-4.0, 58.0),
        ];
        pen.cut(&blade, SILVER);
        return;
    }
    pen.cut(
        &[
            at(-10.0, 38.0),
            at(10.0, 38.0),
            at(6.0, 30.0),
            at(-6.0, 30.0),
        ],
        SILVER,
    );
    for x in [-8.0, 0.0, 8.0] {
        pen.line(&[at(x, 37.0), at(x, 60.0)], 4.4, SILVER);
    }
}

fn eyes(pen: &mut Pen, at: Vec2, apart: f32, radii: Vec2, pose: &Pose, skin: Color, hair: Color) {
    let (lift, tilt) = match pose.mood {
        Mood::Shock => (1.9, -0.2),
        Mood::Keen | Mood::Glad | Mood::Laugh => (1.6, 0.05),
        Mood::Cross => (1.05, 0.5),
        Mood::Wince => (1.3, -0.4),
        Mood::Calm => (1.35, 0.1),
    };
    for side in [-1.0, 1.0] {
        let place = at + vec2(apart * side, 0.0);
        eye(pen, place, radii, pose, skin);
        // One brow does the thinking.
        let raised = if side > 0.0 && pose.mood == Mood::Calm {
            radii.y * 0.5 * (0.5 + 0.5 * (pose.time * 1.1).sin())
        } else {
            0.0
        };
        let brow = [
            place + vec2(-radii.x * 1.1 * side, radii.y * (lift - tilt) + raised),
            place + vec2(radii.x * 0.3 * side, radii.y * (lift + 0.25) + raised),
            place + vec2(radii.x * 1.3 * side, radii.y * (lift + tilt) + raised),
        ];
        pen.cord(&brow, |t| radii.y * (0.85 - 0.3 * t), hair);
    }
}

fn chief(pen: &mut Pen, pose: &Pose, steam: f32) {
    let skin = SKINS[0];
    let breath = (pose.time * 1.9).sin();
    // A fur over the shoulders, in tufts.
    let fur = mix(CHESTNUT, INDIGO, 0.25);
    pen.bold(
        &spots(&[
            (-88.0, 0.0),
            (88.0, 0.0),
            (86.0, 48.0),
            (58.0, 78.0),
            (-58.0, 78.0),
            (-86.0, 48.0),
        ]),
        PEACOCK,
    );
    for k in 0..7 {
        let x = -78.0 + 26.0 * k as f32;
        let y = 66.0 - 0.0026 * x * x;
        pen.cut(
            &[
                (x - 17.0, y + 14.0),
                (x + 17.0, y + 14.0),
                (x + 9.0, y - 12.0),
                (x, y - 22.0),
                (x - 9.0, y - 12.0),
            ],
            fur,
        );
    }
    let head = vec2(0.0, 2.0 * breath);
    for side in [-1.0, 1.0] {
        // Horns, which curl up.
        let horn: Vec<Vec2> = (0..=7)
            .map(|k| {
                let t = k as f32 / 7.0;
                head + vec2((46.0 + 40.0 * (t * 2.0).sin()) * side, 146.0 + 50.0 * t * t)
            })
            .collect();
        pen.cord(&horn, |t| 22.0 - 20.0 * t, CREAM);
        pen.form(
            &disc(head + vec2(50.0 * side, 112.0), vec2(11.0, 14.0), 10),
            skin,
        );
    }
    pen.bold(&disc(head + vec2(0.0, 112.0), vec2(50.0, 42.0), 20), skin);
    // The beard has the whole of his front.
    let sway = 2.0 * (pose.time * 1.4).sin();
    for (x, y, wide) in [(-38.0, 42.0, 21.0), (38.0, 42.0, 21.0), (0.0, 18.0, 26.0)] {
        pen.bold(
            &[
                head + vec2(x - wide, 96.0),
                head + vec2(x + wide, 96.0),
                vec2(x + wide * 0.8, y + 18.0),
                vec2(x + sway, y - 8.0),
                vec2(x - wide * 0.8, y + 18.0),
            ],
            GINGER,
        );
    }
    for side in [-1.0, 1.0] {
        let bead = vec2(38.0 * side + sway, 36.0);
        pen.form(&disc(bead, vec2(7.0, 7.0), 9), GILT);
        pen.dot(
            head + vec2(33.0 * side, 104.0),
            vec2(10.0, 7.0),
            mix(skin, BLUSH, 0.7),
        );
    }
    mouth(
        pen,
        head + vec2(0.0, 82.0),
        17.0,
        pose,
        mix(CHESTNUT, EYE, 0.5),
    );
    for side in [-1.0, 1.0] {
        let curl = (pose.time * 1.7).sin() * 2.0;
        let wing = [
            (0.0, 100.0),
            (22.0, 99.0),
            (46.0, 88.0 + curl),
            (54.0, 96.0 + curl),
            (40.0, 78.0),
            (12.0, 86.0),
        ];
        let wing: Vec<Vec2> = wing
            .iter()
            .map(|&(x, y)| head + vec2(x * side, y))
            .collect();
        pen.form(&wing, mix(GINGER, WHITE, 0.25));
    }
    eyes(
        pen,
        head + vec2(0.0, 121.0),
        19.0,
        vec2(15.0, 16.0),
        pose,
        skin,
        GINGER,
    );
    pen.form(
        &disc(head + vec2(0.0, 105.0), vec2(14.0, 11.0), 12),
        mix(skin, BLUSH, 0.6),
    );
    // A helmet like a pudding basin.
    let dome: Vec<Vec2> = (0..=12)
        .map(|k| {
            head + vec2(0.0, 138.0) + Vec2::from_angle(k as f32 / 12.0 * PI) * vec2(51.0, 42.0)
        })
        .collect();
    pen.bold(&dome, INDIGO);
    pen.ribbon(
        &[head + vec2(0.0, 142.0), head + vec2(0.0, 179.0)],
        |_| 10.0,
        BRONZE,
    );
    pen.bold(
        &[
            head + vec2(-54.0, 134.0),
            head + vec2(54.0, 134.0),
            head + vec2(52.0, 147.0),
            head + vec2(-52.0, 147.0),
        ],
        BRONZE,
    );
    for k in -2..=2 {
        pen.dot(
            head + vec2(21.0 * k as f32, 140.5),
            vec2(3.4, 3.4),
            mix(BRONZE, SOOT, 0.6),
        );
    }
    // Thinking is hot work.
    if steam > 0.0 {
        for side in [-1.0, 1.0] {
            for k in 0..2 {
                let t = (pose.time * 1.3 + 0.5 * k as f32).fract();
                let at = head + vec2((64.0 + 30.0 * t) * side, 116.0 + 30.0 * t);
                let size = (5.0 + 9.0 * t) * steam * (1.0 - t * t);
                pen.dot(at, vec2(size, size), WHITE);
            }
        }
    }
    arms(pen, pose, PEACOCK, skin);
}

fn general(pen: &mut Pen, pose: &Pose) {
    let skin = SKINS[1];
    let breath = (pose.time * 2.1).sin();
    pen.bold(
        &spots(&[
            (-80.0, 0.0),
            (80.0, 0.0),
            (80.0, 50.0),
            (52.0, 74.0),
            (-52.0, 74.0),
            (-80.0, 50.0),
        ]),
        CRIMSON,
    );
    pen.bold(
        &spots(&[
            (-48.0, 0.0),
            (48.0, 0.0),
            (54.0, 56.0),
            (26.0, 66.0),
            (-26.0, 66.0),
            (-54.0, 56.0),
        ]),
        GILT,
    );
    let line = mix(GILT, SOOT, 0.45);
    pen.line(&[(0.0, 6.0), (0.0, 48.0)], 3.0, line);
    pen.line(&[(-40.0, 36.0), (0.0, 28.0), (40.0, 36.0)], 3.0, line);
    pen.bold(
        &spots(&[(-20.0, 56.0), (20.0, 56.0), (18.0, 84.0), (-18.0, 84.0)]),
        skin,
    );

    let head = vec2(0.0, 2.0 * breath);
    let on = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| head + vec2(x, y)).collect()
    };
    // The crest goes up and over, like a brush.
    for k in 0..9 {
        let turn = PI * (0.08 + 0.84 * k as f32 / 8.0);
        let way = Vec2::from_angle(turn);
        let (low, high) = (way * vec2(40.0, 40.0), way * vec2(64.0, 62.0));
        let side = way.perp() * 11.0;
        let middle = head + vec2(0.0, 142.0);
        pen.form(
            &[
                middle + low - side * 0.7,
                middle + high - side,
                middle + high + side,
                middle + low + side * 0.7,
            ],
            CRIMSON,
        );
    }
    // A chin to be proud of.
    pen.bold(
        &on(&[
            (-36.0, 140.0),
            (36.0, 140.0),
            (42.0, 104.0),
            (36.0, 78.0),
            (20.0, 64.0),
            (-20.0, 64.0),
            (-36.0, 78.0),
            (-42.0, 104.0),
        ]),
        skin,
    );
    pen.ribbon(
        &on(&[(0.0, 66.0), (0.0, 74.0)]),
        |_| 3.0,
        pen.lamp.tones(skin).deep,
    );
    for side in [-1.0, 1.0] {
        pen.dot(
            head + vec2(28.0 * side, 98.0),
            vec2(9.0, 6.0),
            mix(skin, BLUSH, 0.7),
        );
    }
    mouth(pen, head + vec2(0.0, 87.0), 15.0, pose, mix(skin, EYE, 0.7));
    eyes(
        pen,
        head + vec2(0.0, 119.0),
        17.0,
        vec2(13.5, 15.0),
        pose,
        skin,
        CHESTNUT,
    );
    let red = mix(skin, BLUSH, 0.4);
    pen.form(
        &on(&[
            (-5.0, 120.0),
            (5.0, 120.0),
            (14.0, 100.0),
            (6.0, 94.0),
            (-8.0, 95.0),
            (-11.0, 101.0),
        ]),
        red,
    );
    let dome: Vec<Vec2> = (0..=12)
        .map(|k| {
            head + vec2(0.0, 138.0) + Vec2::from_angle(k as f32 / 12.0 * PI) * vec2(45.0, 42.0)
        })
        .collect();
    pen.bold(&dome, IVORY);
    for side in [-1.0, 1.0] {
        let plate = [
            (45.0 * side, 142.0),
            (30.0 * side, 140.0),
            (29.0 * side, 104.0),
            (38.0 * side, 88.0),
            (46.0 * side, 104.0),
        ];
        pen.form(&on(&plate), IVORY);
    }
    pen.bold(
        &on(&[(-49.0, 134.0), (49.0, 134.0), (46.0, 147.0), (-46.0, 147.0)]),
        GILT,
    );
    arms(pen, pose, CRIMSON, skin);
}

/// A custard pie that somebody has been given in the face.
pub fn custard(pen: &mut Pen, at: Vec2, age: f32) {
    let spread = ease(age / 0.18);
    for (k, (x, y, size)) in [
        (0.0, 0.0, 44.0),
        (-36.0, 12.0, 17.0),
        (38.0, 8.0, 15.0),
        (-22.0, -32.0, 15.0),
        (26.0, -30.0, 17.0),
        (4.0, 34.0, 18.0),
    ]
    .into_iter()
    .enumerate()
    {
        // It slides down his face, a long way.
        let drip = (4.0 + 3.0 * (k % 3) as f32) * (1.0 - (-age * 0.8).exp());
        let place = at + vec2(x, y) * spread - vec2(0.0, drip);
        pen.bold(&disc(place, vec2(size, size * 0.86) * spread, 14), CREAM);
    }
    // Two eyes come out of it.
    for side in [-1.0, 1.0] {
        let place = at + vec2(17.0 * side, 10.0);
        pen.dot(place, vec2(11.0, 12.0) * spread, WHITE);
        pen.dot(place, vec2(4.5, 5.0) * spread, EYE);
    }
}

/// A great drop of sweat, for a side whose king is in trouble.
pub fn drop(pen: &mut Pen, at: Vec2, time: f32) {
    let t = (time * 0.5).fract();
    let place = at - vec2(0.0, 46.0 * t * t);
    let size = 6.0 * (1.0 - 0.3 * t);
    pen.dot(place, vec2(size + 2.0, size * 1.4 + 2.0), WHITE);
    pen.dot(place, vec2(size, size * 1.4), SWEAT);
}
