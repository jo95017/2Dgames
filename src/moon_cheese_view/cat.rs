//! Baron von Whiskers, his moustache, and a saucer with more gold on it than sense.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, hex, mix};
use crate::shared::model::{Lamp, Pen, curve, joint, limb};
use crate::shared::poster::{GOLD, SOOT, WHITE};
use crate::tile_palace_view::face::{Mood, Pose, eye, mouth};
use crate::tile_palace_view::palette::Nest;

use super::lands::brush;

const FUR: Color = hex(0xe4d8f8);
const STRIPE: Color = hex(0xa890d8);
const IRIS: Color = hex(0x58f080);
const HAT: Color = hex(0x342060);
const CAPE: Color = hex(0xd01850);
const LINING: Color = hex(0x7828b8);
const HULL: Color = hex(0xc838b0);
const GILT: Color = hex(0xf8b830);
const WOOLLY: Color = hex(0xff4090);

/// His head, about 60 wide without the moustache. `twirl` winds that up.
pub fn head(pen: &mut Pen, pose: &Pose, twirl: f32) {
    let time = pose.time;
    for side in [-1.0, 1.0] {
        pen.cut(
            &[(side * 28.0, 8.0), (side * 27.0, 40.0), (side * 6.0, 22.0)],
            FUR,
        );
        pen.plain(
            &[
                (side * 24.0, 14.0),
                (side * 24.0, 33.0),
                (side * 12.0, 21.0),
            ],
            hex(0xff94a8),
        );
    }
    pen.form(
        &[
            vec2(-24.0, 20.0),
            vec2(0.0, 27.0),
            vec2(24.0, 20.0),
            vec2(33.0, 2.0),
            vec2(36.0, -14.0),
            vec2(24.0, -19.0),
            vec2(12.0, -27.0),
            vec2(-12.0, -27.0),
            vec2(-24.0, -19.0),
            vec2(-36.0, -14.0),
            vec2(-33.0, 2.0),
        ],
        FUR,
    );
    for side in [-1.0, 1.0] {
        for y in [-2.0, -9.0] {
            pen.plain(
                &[
                    (side * 34.0, y + 2.0),
                    (side * 34.5, y - 3.0),
                    (side * 22.0, y - 1.0),
                ],
                STRIPE,
            );
        }
    }
    for x in [-13.0, 13.0] {
        glare(pen, vec2(x, 3.0), pose);
        let slant = match pose.mood {
            Mood::Shock => 3.0,
            _ => -4.0,
        } * x.signum();
        pen.line(
            &[(x - 9.0, 15.0 - slant), (x + 9.0, 15.0 + slant)],
            3.6,
            HAT,
        );
    }
    pen.ball(vec2(0.0, -12.0), vec2(14.0, 8.5), WHITE);
    let lips = hex(0x7c1848);
    mouth(pen, vec2(0.0, -17.0), 7.0, pose, lips);
    for x in [-4.5, 4.5] {
        if pose.mood != Mood::Shock {
            pen.plain(&[(x - 1.8, -16.5), (x + 1.8, -16.5), (x, -23.0)], WHITE);
        }
    }
    // It has its own barber.
    for side in [-1.0, 1.0] {
        let wind = twirl * 0.7 + 0.08 * (time * 3.0).sin();
        let droop = if pose.mood == Mood::Shock { -10.0 } else { 0.0 };
        let mut whisker = curve(
            vec2(side * 1.0, -9.0),
            vec2(side * 20.0, -21.0),
            vec2(side * 36.0, -8.0 + droop),
            6,
        );
        let hub = vec2(side * 36.0, 0.0 + droop);
        whisker.extend((1..=6).map(|k| {
            let turn = -PI / 2.0 + side * k as f32 * (0.75 + 0.12 * wind);
            hub + Vec2::from_angle(turn) * 8.0 * (1.0 - 0.1 * k as f32)
        }));
        pen.ribbon(&whisker, |t| 1.6 + 7.0 * (1.0 - t).powf(0.8), HAT);
    }
    pen.plain(&[(-4.0, -4.0), (4.0, -4.0), (0.0, -9.0)], hex(0xff6088));
    // A monocle, on a chain.
    let glass: Vec<Vec2> = (0..=12)
        .map(|k| vec2(13.0, 3.0) + Vec2::from_angle(k as f32 / 12.0 * TAU) * 12.0)
        .collect();
    pen.ribbon(&glass, |_| 2.6, GOLD);
    pen.ribbon(
        &curve(vec2(25.0, 1.0), vec2(36.0, -20.0), vec2(27.0, -36.0), 6),
        |_| 1.5,
        GOLD,
    );
    pen.within(vec2(-6.0, 24.0), 0.16, Vec2::ONE, |pen| {
        pen.cut(
            &[(-15.0, 2.0), (15.0, 2.0), (18.0, 34.0), (-18.0, 34.0)],
            HAT,
        );
        pen.cut(
            &[(-15.3, 3.0), (15.3, 3.0), (16.0, 11.0), (-16.0, 11.0)],
            CAPE,
        );
        pen.ball(vec2(0.0, 1.0), vec2(27.0, 4.6), HAT);
        pen.dot(vec2(9.0, 7.0), vec2(3.4, 3.4), GOLD);
    });
}

/// A green eye with a slit in it.
fn glare(pen: &mut Pen, at: Vec2, pose: &Pose) {
    if matches!(pose.mood, Mood::Glad | Mood::Laugh | Mood::Wince) {
        eye(pen, at, vec2(9.0, 9.0), pose, FUR);
        return;
    }
    let wide = if pose.mood == Mood::Shock { 10.5 } else { 9.0 };
    pen.dot(at, Vec2::splat(wide + 1.4), HAT);
    pen.dot(at, Vec2::splat(wide), IRIS);
    let slit = if pose.mood == Mood::Shock { 5.0 } else { 2.6 };
    pen.dot(at + pose.look * vec2(4.0, 2.5), vec2(slit, wide * 0.8), HAT);
    pen.dot(
        at + pose.look * vec2(4.0, 2.5) + vec2(-3.0, 3.5),
        vec2(1.8, 1.8),
        WHITE,
    );
    if pose.mood != Mood::Shock {
        // Lids that slope down to the nose.
        let side = at.x.signum();
        let lid = [
            (at.x - side * 11.0, at.y + 1.5),
            (at.x + side * 11.0, at.y + 8.0),
            (at.x + side * 9.0, at.y + 13.0),
            (at.x - side * 11.0, at.y + 13.0),
        ];
        pen.plain(&lid, STRIPE);
    }
}

/// All that shows above the rim of a saucer. The head is 62 up.
pub fn bust(pen: &mut Pen, pose: &Pose, twirl: f32) {
    for side in [-1.0, 1.0] {
        pen.form(
            &[
                vec2(side * 8.0, 12.0),
                vec2(side * 34.0, 8.0),
                vec2(side * 50.0, 62.0),
                vec2(side * 30.0, 48.0),
            ],
            LINING,
        );
    }
    pen.form(
        &[
            vec2(-24.0, 38.0),
            vec2(24.0, 38.0),
            vec2(38.0, 6.0),
            vec2(38.0, -6.0),
            vec2(-38.0, -6.0),
            vec2(-38.0, 6.0),
        ],
        CAPE,
    );
    pen.cut(
        &[(-12.0, 38.0), (12.0, 38.0), (9.0, -4.0), (-9.0, -4.0)],
        WHITE,
    );
    pen.within(
        vec2(0.0, 62.0),
        0.05 * (pose.time * 2.0).sin(),
        Vec2::ONE,
        |pen| {
            head(pen, pose, twirl);
        },
    );
    pen.cut(&[(0.0, 32.0), (-13.0, 38.0), (-13.0, 25.0)], GOLD);
    pen.cut(&[(0.0, 32.0), (13.0, 38.0), (13.0, 25.0)], GOLD);
    for (side, hand) in [(1.0, pose.hands[0]), (-1.0, pose.hands[1])] {
        let shoulder = vec2(side * 28.0, 26.0);
        let elbow = joint(shoulder, hand, 25.0, 25.0, side);
        pen.form(&limb(shoulder, elbow, 9.5, 8.0), CAPE);
        pen.form(&limb(elbow, hand, 7.5, 6.5), CAPE);
        pen.ball(hand, vec2(9.0, 8.5), WHITE);
    }
}

/// One hand at the moustache, and one ready to throw.
pub fn plotting(time: f32) -> [Vec2; 2] {
    [
        vec2(
            44.0 + 4.0 * (time * 7.0).cos(),
            58.0 + 4.0 * (time * 7.0).sin(),
        ),
        vec2(-46.0, 14.0),
    ]
}

/// The saucer with him in it. The middle of what can be hit is at the origin, and it is
/// about 80 wide.
pub fn saucer(pen: &mut Pen, pose: &Pose, twirl: f32) {
    let time = pose.time;
    // Little legs, with castors.
    for x in [-20.0, 20.0] {
        pen.line(&[(x * 0.7, -22.0), (x * 1.15, -31.0)], 2.6, GILT);
        pen.ball(vec2(x * 1.15, -32.0), vec2(3.4, 3.4), GILT);
    }
    pen.within(vec2(0.0, -8.0), 0.0, Vec2::splat(0.44), |pen| {
        bust(pen, pose, twirl)
    });
    pen.bold(
        &[
            vec2(-40.0, -9.0),
            vec2(-30.0, -4.0),
            vec2(30.0, -4.0),
            vec2(40.0, -9.0),
            vec2(27.0, -20.0),
            vec2(12.0, -25.0),
            vec2(-12.0, -25.0),
            vec2(-27.0, -20.0),
        ],
        HULL,
    );
    // Swags, tassels and lights, none of them needed.
    for k in 0..4 {
        let x = -24.0 + 16.0 * k as f32;
        let swag = curve(
            vec2(x - 8.0, -10.0),
            vec2(x, -20.0),
            vec2(x + 8.0, -10.0),
            5,
        );
        pen.ribbon(&swag, |_| 2.6, GILT);
        pen.dot(vec2(x, -17.5), vec2(2.4, 2.4), CAPE);
    }
    pen.rope(
        &[
            vec2(-41.0, -9.0),
            vec2(-14.0, -7.5),
            vec2(14.0, -7.5),
            vec2(41.0, -9.0),
        ],
        |_| 6.0,
        GILT,
    );
    for k in 0..7 {
        let x = -33.0 + 11.0 * k as f32;
        let lit = (time * 6.0) as i32 % 3 == k % 3;
        let paint = if lit { hex(0xf0ffff) } else { hex(0x3890f0) };
        pen.dot(
            vec2(x, -8.0 + 0.0011 * (1_000.0 - x * x)),
            vec2(2.5, 2.5),
            paint,
        );
    }
    // A candlestick at each end, for atmosphere.
    for x in [-37.0, 37.0] {
        pen.line(&[(x, -8.0), (x, 3.0)], 3.0, WHITE);
        let lean = 1.2 * (time * 13.0 + x).sin();
        pen.plain(
            &[(x - 2.6, 3.0), (x + lean, 12.0), (x + 2.6, 3.0)],
            hex(0xffa020),
        );
    }
}

/// The dark line round it all, so that it stands out from any sky.
pub fn shadow(pen: &mut Pen) {
    pen.plain(
        &[
            (-44.0, -8.0),
            (-30.0, 0.0),
            (30.0, 0.0),
            (44.0, -8.0),
            (29.0, -23.0),
            (12.0, -29.0),
            (-12.0, -29.0),
            (-29.0, -23.0),
        ],
        SOOT,
    );
    pen.dot(vec2(0.0, 18.0), vec2(21.0, 21.0), SOOT);
}

/// A ball of wool, coming apart as it goes. It is as wide as what it hits with.
pub fn wool(ink: &mut Ink, lamp: Lamp, at: Vec2, velocity: Vec2, time: f32) {
    let back = -velocity.normalize_or_zero();
    let side = back.perp();
    let thread: Vec<Vec2> = (0..=9)
        .map(|k| {
            let t = k as f32;
            at + back * (6.0 + 4.6 * t) + side * (time * 14.0 - t * 1.1).sin() * (1.0 + 0.6 * t)
        })
        .collect();
    ink.stroke(&thread, 4.6, SOOT, false);
    ink.stroke(&thread, 2.4, WOOLLY, false);
    ink.circle(at, 13.0, SOOT);
    let mut pen = brush(ink, lamp, at, 1.0);
    pen.ball(Vec2::ZERO, vec2(10.8, 10.8), WOOLLY);
    let dark = mix(WOOLLY, hex(0x580838), 0.7);
    pen.within(Vec2::ZERO, time * 6.0, Vec2::ONE, |pen| {
        for x in [-4.0, 0.5, 5.0] {
            let strand = curve(
                vec2(x - 3.0, -8.4),
                vec2(x + 5.0, 0.0),
                vec2(x - 3.0, 8.4),
                4,
            );
            pen.ribbon(&strand, |_| 1.7, dark);
        }
    });
}
