//! His public: a beetle who reviews, a ladybird who assists, and three lettuces.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::palette::{
    AMBER, CORAL, CREAM, EMERALD, GOLD, HEDGE, LIME, MOUTH, Nest, PINE, PLUM, RUBY, SKY, SOOT,
    SPROUT, VIOLET, WHITE, flesh,
};
use crate::shared::face::{Mood, Pose, eye, mouth};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, joint, limb};

/// A pose with nothing to say.
pub fn at_ease(mood: Mood, look: Vec2, time: f32) -> Pose {
    Pose {
        mood,
        look,
        time,
        hands: [Vec2::ZERO; 2],
    }
}

/// One leaf of a lettuce, growing up from the origin, with a frilled edge.
fn leaf(pen: &mut Pen, long: f32, wide: f32, colour: macroquad::prelude::Color) {
    for (x, y) in [
        (-0.9, 0.52),
        (-0.72, 0.78),
        (-0.3, 0.95),
        (0.3, 0.95),
        (0.72, 0.78),
        (0.9, 0.52),
    ] {
        pen.dot(
            vec2(x * wide, y * long),
            vec2(wide * 0.34, long * 0.13),
            mix(colour, if x < 0.0 { SPROUT } else { PINE }, 0.22),
        );
    }
    pen.bold(
        &[
            vec2(-wide * 0.3, 0.0),
            vec2(-wide, long * 0.5),
            vec2(-wide * 0.78, long * 0.82),
            vec2(0.0, long),
            vec2(wide * 0.78, long * 0.82),
            vec2(wide, long * 0.5),
            vec2(wide * 0.3, 0.0),
        ],
        colour,
    );
    pen.plain(
        &[
            (-wide * 0.12, 0.0),
            (-0.8, long * 0.84),
            (0.8, long * 0.84),
            (wide * 0.12, 0.0),
        ],
        mix(colour, CREAM, 0.6),
    );
}

/// A lettuce with `eaten` of its leaves gone, from 0 to 1. It is about 100 tall.
pub fn lettuce(pen: &mut Pen, which: usize, pose: &Pose, eaten: f32) {
    let shiver = match pose.mood {
        Mood::Shock | Mood::Wince => 1.6 * (pose.time * 18.0).sin(),
        _ => 0.0,
    };
    let breath = 0.03 * (pose.time * 2.0 + which as f32 * 1.7).sin();
    let back = mix(HEDGE, EMERALD, 0.75);
    let leaves = [
        (-0.95, 70.0, back),
        (0.95, 70.0, back),
        (-0.48, 96.0, EMERALD),
        (0.48, 96.0, EMERALD),
        (0.0, 104.0, mix(EMERALD, LIME, 0.5)),
    ];
    let gone = (eaten * 6.0) as usize;
    for (k, &(lean, long, colour)) in leaves.iter().enumerate() {
        if k < gone {
            continue;
        }
        let angle = -lean * (1.0 + breath);
        pen.within(vec2(shiver + 9.0 * lean, 4.0), angle, Vec2::ONE, |pen| {
            leaf(pen, long, 24.0, colour);
        });
    }
    if gone >= 5 {
        stump(pen);
        return;
    }
    pen.within(vec2(shiver, 0.0), 0.0, vec2(1.0, 1.0 + breath), |pen| {
        for side in [-1.0, 1.0] {
            pen.within(vec2(13.0 * side, 2.0), -0.5 * side, Vec2::ONE, |pen| {
                leaf(pen, 62.0, 20.0, LIME);
            });
        }
        let heart = pen.oval(vec2(0.0, 35.0), vec2(31.0, 32.0));
        flesh(pen, &heart, SPROUT, mix(LIME, SPROUT, 0.25));
        // A different hair for each.
        match which {
            0 => {
                for x in [-9.0, 0.0, 9.0] {
                    pen.ball(vec2(x, 68.0), vec2(8.0, 9.0), LIME);
                }
            }
            1 => leaf_bow(pen),
            _ => pen.form(&limb(vec2(2.0, 64.0), vec2(12.0, 84.0), 7.0, 3.0), LIME),
        }
        for x in [-22.0, 22.0] {
            pen.dot(vec2(x, 26.0), vec2(5.5, 3.8), mix(CORAL, SPROUT, 0.3));
        }
        for x in [-10.5, 10.5] {
            eye(pen, vec2(x, 39.0), vec2(8.8, 10.0), pose, LIME);
        }
        mouth(pen, vec2(0.0, 23.0), 7.0, pose, MOUTH);
    });
}

fn leaf_bow(pen: &mut Pen) {
    for side in [-1.0, 1.0] {
        pen.cut(
            &[
                (0.0, 68.0),
                (17.0 * side, 78.0),
                (20.0 * side, 68.0),
                (17.0 * side, 59.0),
            ],
            RUBY,
        );
    }
    pen.ball(vec2(0.0, 68.0), vec2(5.0, 5.0), RUBY);
}

/// What is left of a lettuce: a stalk, and a flower that somebody has put there.
pub fn stump(pen: &mut Pen) {
    pen.cut(
        &[(-15.0, 0.0), (-12.0, 18.0), (12.0, 20.0), (15.0, 0.0)],
        mix(LIME, CREAM, 0.5),
    );
    pen.dot(vec2(0.0, 19.0), vec2(12.0, 4.0), CREAM);
    pen.line(&[(21.0, 0.0), (23.0, 20.0), (20.0, 36.0)], 2.6, EMERALD);
    for k in 0..5 {
        let way = Vec2::from_angle(1.257 * k as f32 + 0.3) * 7.0;
        pen.dot(vec2(20.0, 38.0) + way, Vec2::splat(5.2), WHITE);
    }
    pen.dot(vec2(20.0, 38.0), Vec2::splat(4.4), GOLD);
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32, colour: macroquad::prelude::Color) {
    let elbow = joint(shoulder, hand, 17.0, 17.0, bend);
    pen.ribbon(&[shoulder, elbow, hand], |_| 7.0, colour);
    pen.ball(hand, vec2(6.5, 6.5), WHITE);
}

/// Where the critic's hands are when he writes: his notebook, and his pencil.
pub const NOTING: [Vec2; 2] = [vec2(30.0, 42.0), vec2(-2.0, 50.0)];

/// The critic, in evening dress at noon. About 125 tall. `popped` is how far his monocle has
/// sprung out.
pub fn critic(pen: &mut Pen, pose: &Pose, popped: f32) {
    let coat = hex(0x3c2a8c);
    let bob = match pose.mood {
        Mood::Glad | Mood::Laugh => 2.0 * (pose.time * 11.0).sin(),
        _ => 0.8 * (pose.time * 1.8).sin(),
    };
    for x in [-11.0, 13.0] {
        pen.form(&limb(vec2(x, 18.0), vec2(x, 6.0), 4.5, 4.0), SOOT);
        pen.cut(
            &[
                (x - 8.0, 0.0),
                (x + 13.0, 0.0),
                (x + 9.0, 8.0),
                (x - 7.0, 9.0),
            ],
            SOOT,
        );
    }
    pen.within(vec2(0.0, bob), 0.0, Vec2::ONE, |pen| {
        arm(pen, vec2(20.0, 56.0), pose.hands[0], 1.0, coat);
        if pose.hands == NOTING {
            pen.cut(
                &[(24.0, 34.0), (46.0, 40.0), (40.0, 62.0), (19.0, 56.0)],
                CREAM,
            );
            pen.line(&[(26.0, 52.0), (38.0, 55.0)], 2.0, PLUM);
            pen.line(&[(27.0, 46.0), (40.0, 49.0)], 2.0, PLUM);
        }
        pen.bold(&pen.oval(vec2(-4.0, 42.0), vec2(31.0, 34.0)), coat);
        pen.cut(
            &[(2.0, 70.0), (20.0, 62.0), (23.0, 38.0), (10.0, 14.0)],
            CREAM,
        );
        for y in [32.0, 44.0] {
            pen.dot(vec2(13.0, y), vec2(2.4, 2.4), PLUM);
        }
        pen.ribbon(
            &curve(vec2(-10.0, 74.0), vec2(-26.0, 44.0), vec2(-8.0, 10.0), 5),
            |_| 2.4,
            mix(coat, SOOT, 0.6),
        );
        // His bow.
        for side in [-1.0, 1.0] {
            pen.cut(
                &[
                    (11.0, 68.0),
                    (11.0 + 13.0 * side, 75.0),
                    (11.0 + 13.0 * side, 61.0),
                ],
                RUBY,
            );
        }
        pen.within(vec2(6.0, 88.0), 0.06 * pose.look.y, Vec2::ONE, |pen| {
            for side in [-1.0, 1.0] {
                let feeler = curve(
                    vec2(7.0 * side, 16.0),
                    vec2(12.0 * side, 40.0),
                    vec2(28.0 * side, 36.0 + 2.0 * (pose.time * 3.0 + side).sin()),
                    5,
                );
                pen.ribbon(&feeler, |_| 2.8, SOOT);
                pen.dot(feeler[5], Vec2::splat(3.6), AMBER);
            }
            let skin = hex(0x7c68d8);
            pen.bold(&pen.oval(Vec2::ZERO, vec2(27.0, 22.0)), skin);
            // Hair, parted with a ruler.
            pen.cut(
                &[
                    (-22.0, 13.0),
                    (-12.0, 21.0),
                    (4.0, 24.0),
                    (-1.0, 15.0),
                    (-20.0, 7.0),
                ],
                SOOT,
            );
            pen.cut(
                &[(6.0, 24.0), (17.0, 19.0), (23.0, 10.0), (4.0, 16.0)],
                SOOT,
            );
            eye(pen, vec2(-5.0, 3.0), vec2(7.0, 8.0), pose, skin);
            let glass = vec2(13.0, 3.0);
            let out = vec2(20.0, 8.0) * popped;
            eye(pen, glass, vec2(8.0, 9.0), pose, skin);
            let ring: Vec<Vec2> = (0..=14)
                .map(|k| glass + out + Vec2::from_angle(k as f32 * PI / 7.0) * 11.5)
                .collect();
            pen.dot(glass + out, Vec2::splat(11.0), fade(SKY, 0.3));
            pen.ribbon(&ring, |_| 3.0, GOLD);
            let chain = curve(
                glass + out - vec2(0.0, 11.0),
                vec2(22.0, -22.0),
                vec2(4.0, -30.0),
                6,
            );
            pen.ribbon(&chain, |_| 1.6, GOLD);
            let open = matches!(pose.mood, Mood::Glad | Mood::Laugh | Mood::Shock);
            let low = if open { -7.0 } else { -11.0 };
            mouth(
                pen,
                vec2(5.0, low),
                if open { 7.0 } else { 5.0 },
                pose,
                MOUTH,
            );
        });
        arm(pen, vec2(-18.0, 54.0), pose.hands[1], -1.0, coat);
        if pose.hands == NOTING {
            let wag = 2.0 * (pose.time * 14.0).sin();
            pen.line(&[(0.0, 48.0), (17.0 + wag, 66.0)], 3.6, AMBER);
        }
    });
}

/// The assistant. About 95 tall, and she faces the way that she points.
pub fn ladybird(pen: &mut Pen, pose: &Pose, flying: bool) {
    let shake = match pose.mood {
        Mood::Shock | Mood::Wince => 0.9 * (pose.time * 20.0).sin(),
        _ => 0.0,
    };
    if flying {
        for lift in [2.3, 2.8] {
            let beat = 0.4 * (pose.time * 40.0).sin();
            pen.within(vec2(-14.0, 52.0), lift + beat, Vec2::ONE, |pen| {
                pen.dot(vec2(26.0, 0.0), vec2(28.0, 9.0), fade(WHITE, 0.75));
            });
        }
    }
    for x in [-9.0, 9.0] {
        let hang = if flying {
            4.0 * (pose.time * 9.0 + x).sin()
        } else {
            0.0
        };
        pen.ribbon(
            &[
                vec2(x, 16.0),
                vec2(x + hang, 4.0),
                vec2(x + 7.0 + hang, 3.0),
            ],
            |_| 6.0,
            SOOT,
        );
    }
    pen.within(vec2(shake, 0.0), 0.0, Vec2::ONE, |pen| {
        pen.bold(&pen.oval(vec2(-5.0, 35.0), vec2(28.0, 28.0)), RUBY);
        for (x, y, size) in [(-20.0, 44.0, 5.5), (-16.0, 24.0, 5.0), (-3.0, 52.0, 4.5)] {
            pen.dot(vec2(x, y), Vec2::splat(size), SOOT);
        }
        pen.bold(&pen.oval(vec2(8.0, 32.0), vec2(15.0, 21.0)), PINE);
        arm(pen, vec2(-4.0, 42.0), pose.hands[1], -1.0, PINE);
        arm(pen, vec2(13.0, 44.0), pose.hands[0], 1.0, PINE);
        pen.within(
            vec2(8.0, 64.0),
            0.05 * (pose.time * 3.0).sin(),
            Vec2::ONE,
            |pen| {
                for side in [-1.0, 1.0] {
                    let tip = vec2(15.0 * side, 33.0);
                    pen.ribbon(&[vec2(6.0 * side, 15.0), tip], |_| 2.8, PINE);
                    pen.dot(tip, Vec2::splat(4.0), RUBY);
                }
                pen.bold(
                    &pen.oval(Vec2::ZERO, vec2(25.0, 20.0)),
                    mix(PINE, VIOLET, 0.25),
                );
                for x in [-16.0, 20.0] {
                    pen.dot(vec2(x, -8.0), vec2(4.6, 3.4), CORAL);
                }
                for x in [-7.0, 11.0] {
                    // Seen when her eyes are shut.
                    pen.dot(vec2(x, 3.0), vec2(8.8, 9.8), mix(PINE, SKY, 0.6));
                    eye(pen, vec2(x, 3.0), vec2(8.6, 9.6), pose, PINE);
                }
                mouth(pen, vec2(3.0, -10.0), 5.0, pose, CORAL);
                // She perspires for both of them.
                let drop = (pose.time * 0.7).fract();
                let at = vec2(-26.0, 12.0 - 20.0 * drop);
                pen.dot(at, vec2(3.6, 5.0), fade(SKY, 1.0 - drop * drop));
            },
        );
    });
}
