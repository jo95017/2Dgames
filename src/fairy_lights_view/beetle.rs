//! Ambrose Volt, electrician to the garden: a beetle with four arms, a fine moustache and a
//! hat that has saved his life more than once.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, EMERALD, GILT, GLOW, GOLD, LINEN, MINT, MOUTH, Nest, PAPER, RUBY, SAPPHIRE, SOOT,
    STEEL, TEAL, WHITE, WOOD,
};
use super::plants::dome;
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, joint, limb};

/// Where his near hands hang.
pub const REST: [Vec2; 2] = [vec2(58.0, 74.0), vec2(-46.0, 58.0)];

const SKIN: Color = hex(0x4c58c4);
const BELLY: Color = hex(0xf8c878);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Well,
    /// He has had a shock, and is covered in soot.
    Singed,
    /// In flight, with his back open.
    Flying,
}

/// All of him. His feet are at the origin, and he is about 170 tall.
pub fn beetle(pen: &mut Pen, pose: &Pose, state: State) {
    let soot = if state == State::Singed { 0.62 } else { 0.0 };
    let dark = |colour: Color| mix(colour, SOOT, soot);
    let bob = match pose.mood {
        Mood::Laugh | Mood::Glad => 2.0 * (pose.time * 13.0).sin(),
        _ => 1.1 * (pose.time * 2.3).sin(),
    };
    if state == State::Flying {
        for (k, lift) in [(0.0, 0.5), (1.0, -0.1)] {
            let beat = 0.5 * (pose.time * 42.0 + k).sin();
            pen.within(vec2(-26.0, 84.0), 2.3 + lift + beat, Vec2::ONE, |pen| {
                let wing = pen.oval(vec2(52.0, 0.0), vec2(54.0, 17.0));
                pen.flat(&wing, fade(WHITE, 0.6));
            });
        }
    }
    for (x, lift) in [(-16.0, 0.0), (20.0, 0.0)] {
        let hang = if state == State::Flying {
            9.0 * (pose.time * 8.0 + x).sin()
        } else {
            lift
        };
        pen.form(
            &limb(vec2(x, 30.0), vec2(x + hang * 0.4, 10.0), 8.0, 7.0),
            dark(SKIN),
        );
        pen.bold(
            &[
                vec2(x - 11.0 + hang, 0.0),
                vec2(x + 20.0 + hang, 0.0),
                vec2(x + 21.0 + hang, 8.0),
                vec2(x + 9.0 + hang, 16.0),
                vec2(x - 9.0 + hang, 16.0),
            ],
            dark(AMBER),
        );
    }
    pen.within(vec2(0.0, bob), 0.0, Vec2::ONE, |pen| {
        // The far pair of arms: pliers, and a cup of tea that he never puts down.
        let sip = 3.0 * (pose.time * 1.7).sin();
        arm(
            pen,
            vec2(24.0, 58.0),
            vec2(62.0, 40.0 + sip),
            1.0,
            dark(SKIN),
        );
        pen.within(vec2(66.0, 42.0 + sip), 0.06 * sip, Vec2::ONE, |pen| {
            cup(pen, dark(PAPER))
        });

        let open = if state == State::Flying { 0.55 } else { 0.0 };
        pen.within(vec2(-6.0, 104.0), -open, Vec2::ONE, |pen| {
            let shell = [
                (10.0, 4.0),
                (-14.0, 2.0),
                (-34.0, -12.0),
                (-46.0, -40.0),
                (-43.0, -68.0),
                (-28.0, -90.0),
                (0.0, -96.0),
                (16.0, -60.0),
            ]
            .map(|(x, y)| vec2(x, y));
            pen.solid(&shell, dark(EMERALD));
            let seam = curve(vec2(-4.0, 0.0), vec2(-30.0, -36.0), vec2(-10.0, -92.0), 7);
            pen.ribbon(&seam, |_| 2.6, dark(mix(EMERALD, SOOT, 0.55)));
            for (x, y, size) in [
                (-31.0, -30.0, 6.0),
                (-36.0, -56.0, 7.5),
                (-27.0, -78.0, 5.0),
            ] {
                pen.dot(vec2(x, y), vec2(size, size), dark(MINT));
            }
        });
        pen.bold(&pen.oval(vec2(9.0, 56.0), vec2(33.0, 44.0)), dark(BELLY));
        for (y, wide) in [(72.0, 27.0), (38.0, 26.0), (24.0, 18.0)] {
            let fold = curve(
                vec2(9.0 - wide, y),
                vec2(12.0, y - 9.0),
                vec2(9.0 + wide, y),
                6,
            );
            pen.ribbon(&fold, |_| 2.2, dark(mix(BELLY, MOUTH, 0.45)));
        }
        belt(pen, soot);
        arm(pen, vec2(32.0, 80.0), pose.hands[0], 1.0, dark(SKIN));
        screwdriver(pen, pose.hands[0]);

        let tilt = match pose.mood {
            Mood::Laugh | Mood::Glad => 0.12 + 0.05 * (pose.time * 8.0).sin(),
            Mood::Wince => -0.14,
            _ => 0.05 * pose.look.y,
        };
        pen.within(vec2(10.0, 112.0), tilt, Vec2::ONE, |pen| {
            head(pen, pose, state, soot)
        });
        arm(pen, vec2(-22.0, 82.0), pose.hands[1], -1.0, dark(SKIN));
        pliers(pen, pose.hands[1]);
    });
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32, colour: Color) {
    let elbow = joint(shoulder, hand, 27.0, 27.0, -bend);
    pen.form(&limb(shoulder, elbow, 8.5, 7.5), colour);
    pen.form(&limb(elbow, hand, 7.5, 6.5), colour);
    // Gloves that are too big, since a shock that he would rather not talk about.
    pen.ball(hand, vec2(11.5, 11.0), CORAL);
    let back = (elbow - hand).normalize_or_zero();
    let side = back.perp() * 10.0;
    let cuff = hand + back * 9.0;
    pen.form(
        &[
            cuff - side,
            cuff + side,
            cuff + side * 1.1 + back * 7.0,
            cuff - side * 1.1 + back * 7.0,
        ],
        RUBY,
    );
}

fn cup(pen: &mut Pen, china: Color) {
    let ear = curve(vec2(12.0, 14.0), vec2(26.0, 11.0), vec2(11.0, 3.0), 5);
    pen.ribbon(&ear, |_| 3.6, china);
    pen.bold(
        &[
            vec2(-14.0, 20.0),
            vec2(14.0, 20.0),
            vec2(10.0, 0.0),
            vec2(-10.0, 0.0),
        ],
        china,
    );
    pen.dot(vec2(0.0, 20.0), vec2(14.0, 4.0), WOOD);
}

fn screwdriver(pen: &mut Pen, hand: Vec2) {
    pen.within(hand, -0.5, Vec2::ONE, |pen| {
        pen.rope(&[vec2(0.0, 12.0), vec2(0.0, 42.0)], |_| 5.4, STEEL);
        pen.cut(
            &[(-4.5, 40.0), (4.5, 40.0), (3.0, 50.0), (-3.0, 50.0)],
            STEEL,
        );
        pen.form(&limb(vec2(0.0, -14.0), vec2(0.0, 12.0), 6.5, 7.5), SAPPHIRE);
    });
}

fn pliers(pen: &mut Pen, hand: Vec2) {
    pen.within(hand, 0.5, Vec2::ONE, |pen| {
        for side in [-1.0, 1.0] {
            pen.form(
                &limb(vec2(-4.0 * side, -20.0), vec2(-2.0 * side, 6.0), 3.6, 4.4),
                TEAL,
            );
            pen.cut(
                &[
                    (0.0, 8.0),
                    (7.0 * side, 13.0),
                    (6.0 * side, 24.0),
                    (1.4 * side, 31.0),
                ],
                STEEL,
            );
        }
        pen.dot(vec2(0.0, 9.0), vec2(4.0, 4.0), SOOT);
    });
}

fn belt(pen: &mut Pen, soot: f32) {
    let strap = mix(WOOD, SOOT, 0.2 + soot * 0.6);
    pen.cut(
        &[(-25.0, 52.0), (43.0, 50.0), (43.0, 40.0), (-23.0, 42.0)],
        strap,
    );
    pen.cut(
        &[(2.0, 54.0), (18.0, 54.0), (18.0, 37.0), (2.0, 37.0)],
        GOLD,
    );
    // A coil of wire that he means to put away.
    for size in [13.0, 8.0] {
        let coil: Vec<Vec2> = pen.oval(vec2(-20.0, 34.0), vec2(size, size * 1.15));
        let coil: Vec<Vec2> = coil.iter().chain([&coil[0]]).copied().collect();
        pen.ribbon(&coil, |_| 3.8, mix(RUBY, SOOT, soot));
    }
}

fn head(pen: &mut Pen, pose: &Pose, state: State, soot: f32) {
    let singed = state == State::Singed;
    let skin = mix(SKIN, SOOT, soot);
    for side in [-1.0, 1.0] {
        let root = vec2(5.0 + 13.0 * side, 22.0);
        let spring = 3.0 * (pose.time * 5.0 + side).sin();
        let tip = vec2(5.0 + 42.0 * side + spring, 56.0 + spring);
        if singed {
            // Frizzled.
            let zig: Vec<Vec2> = (0..7)
                .map(|k| {
                    root.lerp(tip, k as f32 / 6.0) + vec2(0.0, if k % 2 == 0 { -5.0 } else { 5.0 })
                })
                .collect();
            pen.ribbon(&zig, |_| 3.2, mix(SKIN, SOOT, 0.8));
        } else {
            let whip = curve(root, vec2(5.0 + 15.0 * side, 58.0), tip, 7);
            pen.ribbon(&whip, |_| 3.6, mix(SKIN, SOOT, 0.35));
            pen.ball(tip, vec2(6.5, 6.5), GILT);
        }
    }
    pen.bold(&pen.oval(Vec2::ZERO, vec2(37.0, 30.0)), skin);
    for x in [-20.0, 31.0] {
        pen.dot(
            vec2(x, -8.0),
            vec2(6.5, 4.8),
            mix(CORAL, SKIN, 0.35 + soot * 0.5),
        );
    }
    for x in [-7.0, 20.0] {
        let at = vec2(x, 5.0);
        // Clean where he shut his eyes, or creased up with laughing.
        if singed || matches!(pose.mood, Mood::Glad | Mood::Laugh | Mood::Wince) {
            pen.dot(
                at,
                vec2(13.0, 13.0),
                mix(SKIN, WHITE, if singed { 0.5 } else { 0.78 }),
            );
        }
        eye(pen, at, vec2(11.0, 12.0), pose, mix(skin, SOOT, 0.2));
    }
    let open = matches!(
        pose.mood,
        Mood::Glad | Mood::Laugh | Mood::Shock | Mood::Wince
    );
    mouth(
        pen,
        vec2(8.0, if open { -15.0 } else { -19.0 }),
        if open { 10.0 } else { 6.0 },
        pose,
        MOUTH,
    );
    // His pride and joy.
    let wax = mix(GILT, SOOT, soot);
    for side in [-1.0, 1.0] {
        let droop = if singed {
            -9.0
        } else {
            9.0 + 1.5 * (pose.time * 3.0).sin()
        };
        let hairs = [
            vec2(8.0, -7.0),
            vec2(8.0 + 15.0 * side, -7.5),
            vec2(8.0 + 27.0 * side, -12.0 + droop * 0.5),
            vec2(8.0 + 35.0 * side, -12.0 + droop * 1.6),
            vec2(8.0 + 24.0 * side, -18.0 + droop * 0.3),
            vec2(8.0 + 9.0 * side, -16.0),
        ];
        pen.flat(&[hairs[0], hairs[1], hairs[4], hairs[5]], wax);
        pen.flat(
            &[hairs[1], hairs[2], hairs[3], hairs[4]],
            mix(wax, WHITE, if side < 0.0 { 0.35 } else { 0.0 }),
        );
    }
    pen.ball(
        vec2(8.0, -7.0),
        vec2(8.0, 6.0),
        mix(CORAL, SOOT, soot * 0.7),
    );
    hat(pen, singed, soot);
}

/// It has a lamp on the front. The dent is where the last ladder landed.
fn hat(pen: &mut Pen, singed: bool, soot: f32) {
    let lift = if singed { 8.0 } else { 0.0 };
    let yellow = mix(hex(0xffc020), SOOT, soot * 0.55);
    pen.within(
        vec2(3.0, 15.0 + lift),
        if singed { 0.22 } else { 0.06 },
        Vec2::ONE,
        |pen| {
            pen.solid(&dome(Vec2::ZERO, vec2(35.0, 31.0)), yellow);
            let ridge = curve(vec2(-16.0, 8.0), vec2(-8.0, 30.0), vec2(6.0, 33.0), 5);
            pen.ribbon(&ridge, |_| 4.0, mix(yellow, WHITE, 0.45));
            pen.bold(
                &[
                    vec2(-39.0, 4.0),
                    vec2(40.0, 4.0),
                    vec2(48.0, -3.0),
                    vec2(-41.0, -4.0),
                ],
                mix(yellow, AMBER, 0.35),
            );
            if singed {
                pen.ball(vec2(18.0, 15.0), vec2(9.0, 9.0), STEEL);
            } else {
                pen.dot(vec2(18.0, 15.0), vec2(15.0, 15.0), fade(GLOW, 0.5));
                pen.ball(vec2(18.0, 15.0), vec2(10.0, 10.0), LINEN);
                pen.dot(vec2(18.0, 15.0), vec2(6.0, 6.0), GLOW);
            }
        },
    );
}
