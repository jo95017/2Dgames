//! Escargot the Great: a snail in a beret, who has never once been wrong.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, CREAM, EMERALD, GOLD, LIME, MOUTH, Nest, RUBY, SAPPHIRE, SKIN, SKY, SLATE, SOOT,
    WHITE, flesh,
};
use crate::shared::face::{Mood, Pose, eye, mouth, wince};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::{Pen, curve, joint, limb};

const MOUSTACHE: Color = hex(0x3a1a3c);

/// Where his hands are when he has nothing to say: the far one, and the one with the brush.
pub const REST: [Vec2; 2] = [vec2(104.0, 84.0), vec2(8.0, 96.0)];

/// What he has with him.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Prop {
    /// It leans back by this much, in radians.
    Brush(f32),
    /// A fork and a napkin. The number is how full his cheeks are.
    Fork(f32),
    /// A napkin, and no room for anything more.
    Stuffed,
}

fn lids() -> Color {
    mix(SKIN, CORAL, 0.35)
}

fn skin(pen: &mut Pen, points: &[Vec2]) {
    flesh(pen, points, SKIN, hex(0xd88c50));
}

/// His house: a coil, painted by himself.
fn shell(pen: &mut Pen, at: Vec2, size: f32) {
    pen.within(at, 0.0, Vec2::splat(size), |pen| {
        pen.bold(&pen.oval(Vec2::ZERO, vec2(62.0, 60.0)), SAPPHIRE);
        // Panes of light round the coil.
        for k in 0..5 {
            let turn = 1.0 + 0.62 * k as f32;
            let edge = |turn: f32, out: f32| Vec2::from_angle(turn) * out;
            pen.flat(
                &[
                    edge(turn, 56.0),
                    edge(turn + 0.34, 56.0),
                    edge(turn + 0.3, 41.0),
                    edge(turn + 0.04, 41.0),
                ],
                mix(SAPPHIRE, SKY, 0.75 - 0.13 * k as f32),
            );
        }
        pen.bold(&pen.oval(vec2(6.0, -4.0), vec2(40.0, 38.0)), AMBER);
        pen.bold(&pen.oval(vec2(10.0, -7.0), vec2(24.0, 23.0)), RUBY);
        pen.bold(&pen.oval(vec2(12.0, -8.0), vec2(10.0, 10.0)), GOLD);
        let coil: Vec<Vec2> = (0..26)
            .map(|k| {
                let turn = 3.6 - 0.42 * k as f32;
                let out = 58.0 - 2.05 * k as f32;
                vec2(0.44 * k as f32, -0.3 * k as f32) + Vec2::from_angle(turn) * out
            })
            .collect();
        pen.ribbon(&coil, |t| 5.0 - 3.0 * t, SLATE);
    });
}

fn beret(pen: &mut Pen, at: Vec2, tilt: f32, size: f32) {
    pen.within(at, tilt, Vec2::splat(size), |pen| {
        pen.bold(&pen.oval(vec2(-8.0, 9.0), vec2(46.0, 19.0)), RUBY);
        pen.form(&limb(vec2(-10.0, 24.0), vec2(-6.0, 36.0), 4.5, 3.2), RUBY);
        pen.plain(
            &[(-28.0, -5.0), (20.0, -6.0), (18.0, -12.0), (-25.0, -11.0)],
            mix(RUBY, SOOT, 0.45),
        );
    });
}

fn arm(pen: &mut Pen, shoulder: Vec2, hand: Vec2, bend: f32) {
    let elbow = joint(shoulder, hand, 26.0, 26.0, bend);
    skin(pen, &limb(shoulder, elbow, 8.0, 7.0));
    skin(pen, &limb(elbow, hand, 7.0, 6.5));
    let fist = pen.oval(hand, vec2(10.0, 9.5));
    skin(pen, &fist);
}

/// All of him, from the side. His foot is at the origin, and he is about 215 tall.
pub fn artist(pen: &mut Pen, pose: &Pose, prop: Prop) {
    let bob = match pose.mood {
        Mood::Laugh | Mood::Glad => 3.0 * (pose.time * 9.0).sin(),
        _ => 1.5 * (pose.time * 2.1).sin(),
    };
    skin(
        pen,
        &[
            vec2(-136.0, 0.0),
            vec2(-98.0, 17.0),
            vec2(-20.0, 32.0),
            vec2(54.0, 34.0),
            vec2(82.0, 18.0),
            vec2(90.0, 0.0),
        ],
    );
    pen.plain(
        &[(-134.0, 0.0), (-96.0, 6.0), (84.0, 7.0), (89.0, 0.0)],
        mix(SKIN, CREAM, 0.7),
    );
    pen.within(vec2(0.0, bob), 0.0, Vec2::ONE, |pen| {
        arm(pen, vec2(70.0, 82.0), pose.hands[0], 1.0);
        if let Prop::Fork(_) = prop {
            fork(pen, pose.hands[0]);
        }
    });
    let neck = limb(vec2(40.0, 24.0), vec2(56.0, 116.0 + bob), 31.0, 27.0);
    skin(pen, &neck);
    if prop == Prop::Stuffed {
        let belly = pen.oval(vec2(62.0, 50.0), vec2(52.0, 46.0));
        skin(pen, &belly);
        pen.dot(vec2(84.0, 48.0), vec2(4.0, 5.0), hex(0xd88c50));
    }
    for k in 0..3 {
        let y = 42.0 + 17.0 * k as f32;
        let x = 58.0 + 3.0 * k as f32;
        let fold = curve(
            vec2(x - 14.0, y),
            vec2(x, y - 5.0),
            vec2(x + 13.0, y + 2.0),
            4,
        );
        pen.ribbon(&fold, |_| 2.4, mix(SKIN, MOUTH, 0.3));
    }
    shell(pen, vec2(-38.0, 78.0 + bob * 0.4), 1.0);
    pen.within(vec2(0.0, bob), 0.0, Vec2::ONE, |pen| {
        scarf(pen, pose.time, prop);
        let tilt = match pose.mood {
            Mood::Glad | Mood::Laugh => 0.1 + 0.05 * (pose.time * 7.0).sin(),
            Mood::Wince => -0.16,
            Mood::Calm => 0.12,
            _ => 0.04 * pose.look.y,
        };
        pen.within(vec2(60.0, 128.0), tilt, Vec2::ONE, |pen| {
            head(pen, pose, prop)
        });
        arm(pen, vec2(36.0, 84.0), pose.hands[1], -1.0);
        if let Prop::Brush(lean) = prop {
            brush(pen, pose.hands[1], lean);
        }
    });
}

/// His head, and as much of his neck as goes `down`, for a portrait.
pub fn bust(pen: &mut Pen, pose: &Pose, down: f32) {
    skin(
        pen,
        &[
            vec2(-46.0, -down),
            vec2(-28.0, -12.0),
            vec2(27.0, -12.0),
            vec2(32.0, -down),
        ],
    );
    pen.within(vec2(-62.0, -128.0), 0.0, Vec2::ONE, |pen| {
        scarf(pen, pose.time, Prop::Brush(0.0));
    });
    head(pen, pose, Prop::Brush(0.0));
}

fn scarf(pen: &mut Pen, time: f32, prop: Prop) {
    let tail = 3.0 * (time * 2.6).sin();
    if !matches!(prop, Prop::Brush(_)) {
        pen.bold(
            &[
                vec2(34.0, 104.0),
                vec2(88.0, 102.0),
                vec2(92.0, 62.0),
                vec2(66.0, 46.0),
                vec2(44.0, 60.0),
            ],
            WHITE,
        );
        return;
    }
    pen.cut(
        &[
            (40.0, 100.0),
            (56.0, 98.0),
            (48.0 + tail, 56.0),
            (30.0 + tail, 62.0),
        ],
        EMERALD,
    );
    pen.cut(
        &[
            (38.0 + tail * 0.5, 80.0),
            (53.0 + tail * 0.5, 77.0),
            (51.0 + tail * 0.7, 69.0),
            (35.0 + tail * 0.7, 72.0),
        ],
        CREAM,
    );
    pen.bold(
        &[
            vec2(28.0, 106.0),
            vec2(58.0, 110.0),
            vec2(88.0, 104.0),
            vec2(86.0, 91.0),
            vec2(58.0, 92.0),
            vec2(30.0, 92.0),
        ],
        EMERALD,
    );
    pen.ball(vec2(46.0, 98.0), vec2(9.0, 9.0), LIME);
}

/// The middle of his face is at the origin.
fn head(pen: &mut Pen, pose: &Pose, prop: Prop) {
    let full = match prop {
        Prop::Fork(full) => full,
        _ => 0.0,
    };
    let face = pen.oval(Vec2::ZERO, vec2(36.0, 32.0));
    skin(pen, &face);
    beret(pen, vec2(-9.0, 25.0), 0.2, 1.0);
    if full > 0.0 {
        pen.bold(
            &pen.oval(
                vec2(-4.0, -12.0),
                vec2(20.0 + 15.0 * full, 15.0 + 8.0 * full),
            ),
            mix(SKIN, CORAL, 0.25),
        );
    }
    for x in [-19.0, 31.0] {
        pen.dot(vec2(x, -8.0), vec2(7.0, 5.0), mix(SKIN, CORAL, 0.75));
    }
    // His eyes go where they like.
    let sway = 2.5 * (pose.time * 1.9).sin();
    let start = match pose.mood {
        Mood::Shock => 9.0,
        Mood::Wince => -12.0,
        Mood::Cross => -5.0,
        _ => 0.0,
    };
    for (x, tip) in [(4.0, vec2(-7.0, 60.0)), (19.0, vec2(33.0, 57.0))] {
        let tip = tip + vec2(sway + 3.0 * pose.look.x, start + 2.0 * pose.look.y);
        let stalk = curve(vec2(x, 20.0), vec2(x + 2.0, 42.0), tip, 5);
        pen.rope(&stalk, |t| 12.0 - 2.0 * t, SKIN);
        let socket = pen.oval(tip, vec2(19.0, 19.0));
        skin(pen, &socket);
        eye(pen, tip + vec2(2.0, 0.0), vec2(15.5, 16.0), pose, lids());
    }
    let open = matches!(
        pose.mood,
        Mood::Glad | Mood::Laugh | Mood::Shock | Mood::Wince
    );
    if full == 0.0 {
        let at = vec2(12.0, if open { -14.0 } else { -19.0 });
        mouth(pen, at, if open { 11.0 } else { 7.0 }, pose, MOUTH);
    }
    moustache(pen, vec2(13.0, -5.0), pose, full);
    pen.ball(vec2(14.0, 1.0), vec2(10.0, 8.5), mix(SKIN, CORAL, 0.6));
}

/// He waxes it every morning. It says more than he does.
fn moustache(pen: &mut Pen, at: Vec2, pose: &Pose, full: f32) {
    let lift = match pose.mood {
        Mood::Glad | Mood::Laugh | Mood::Calm => 17.0,
        Mood::Keen => 11.0,
        Mood::Shock => 3.0,
        Mood::Wince | Mood::Cross => -11.0,
    } + 1.6 * (pose.time * 2.7).sin();
    for side in [-1.0, 1.0] {
        let wide = side * (1.0 + 0.2 * full);
        let hairs = [
            vec2(0.0, 0.0),
            vec2(12.0 * wide, -5.0),
            vec2(24.0 * wide, -4.0 + lift * 0.3),
            vec2(31.0 * wide, 2.0 + lift * 0.7),
            vec2(27.0 * wide, 4.0 + lift),
        ]
        .map(|point| at + point);
        pen.ribbon(&hairs, |t| 10.0 - 6.6 * t, MOUSTACHE);
    }
}

fn brush(pen: &mut Pen, hand: Vec2, lean: f32) {
    pen.within(hand, lean, Vec2::ONE, |pen| {
        pen.rope(&[vec2(0.0, -26.0), vec2(0.0, 34.0)], |_| 5.0, AMBER);
        pen.cut(&[(-4.5, 32.0), (4.5, 32.0), (5.0, 42.0), (-5.0, 42.0)], SKY);
        pen.cut(
            &[
                (-5.0, 42.0),
                (5.0, 42.0),
                (6.0, 52.0),
                (0.0, 64.0),
                (-6.0, 52.0),
            ],
            WHITE,
        );
        pen.ball(Vec2::ZERO, vec2(8.5, 7.5), SKIN);
    });
}

fn fork(pen: &mut Pen, hand: Vec2) {
    pen.within(hand, 0.0, Vec2::ONE, |pen| {
        pen.rope(&[vec2(0.0, -16.0), vec2(0.0, 30.0)], |_| 5.0, SKY);
        pen.line(
            &[(-8.0, 48.0), (-8.0, 32.0), (8.0, 32.0), (8.0, 48.0)],
            4.0,
            SKY,
        );
        pen.line(&[(0.0, 30.0), (0.0, 48.0)], 4.0, SKY);
    });
}

/// How he is on the paving just now.
#[derive(Debug, Clone, Copy)]
pub struct Plan {
    /// Degrees clockwise from straight up.
    pub facing: f32,
    /// His eyes, and where on the screen they look, with y down.
    pub mood: Mood,
    pub look: Vec2,
    pub time: f32,
    /// How fast he goes, from 0 to 1, which stretches him.
    pub rush: f32,
}

/// All of him from straight above, so that the way he faces is exact. The middle of his shell
/// is at `at`, which is where the trail comes out.
pub fn from_above(ink: &mut Ink, at: Vec2, size: f32, plan: &Plan) {
    let turn = -plan.facing.to_radians();
    let wave = (plan.time * 10.0).sin() * plan.rush;
    let long = 1.0 + 0.07 * wave;
    for (shift, shade) in [(vec2(7.0, 9.0) * size, true), (Vec2::ZERO, false)] {
        let mut pen = super::palette::pen(ink, at + shift, size);
        pen.within(Vec2::ZERO, turn, vec2(1.0, long), |pen| {
            if shade {
                silhouette(pen);
            } else {
                plan_parts(pen, plan, turn);
            }
        });
    }
}

const FOOT: [(f32, f32); 9] = [
    (0.0, -62.0),
    (-9.0, -46.0),
    (-17.0, -14.0),
    (-15.0, 26.0),
    (-12.0, 46.0),
    (12.0, 46.0),
    (15.0, 26.0),
    (17.0, -14.0),
    (9.0, -46.0),
];

fn silhouette(pen: &mut Pen) {
    pen.plain(
        &[
            (0.0, -62.0),
            (-26.0, -20.0),
            (-29.0, 5.0),
            (-23.0, 44.0),
            (-12.0, 62.0),
            (12.0, 62.0),
            (23.0, 44.0),
            (29.0, 5.0),
            (26.0, -20.0),
        ],
        fade(hex(0x431250), 0.42),
    );
}

fn plan_parts(pen: &mut Pen, plan: &Plan, turn: f32) {
    // A dark rim finds him on any ground.
    let rim: Vec<(f32, f32)> = FOOT.iter().map(|&(x, y)| (x * 1.16, y * 1.04)).collect();
    pen.plain(&rim, SLATE);
    pen.dot(vec2(0.0, 44.0), vec2(20.5, 18.5), SLATE);
    let foot = FOOT.map(|(x, y)| vec2(x, y));
    skin(pen, &foot);

    let reach = match plan.mood {
        Mood::Shock => 7.0,
        Mood::Wince | Mood::Cross => -6.0,
        _ => 0.0,
    };
    for side in [-1.0, 1.0] {
        let root = vec2(8.0 * side, 52.0);
        let tip = vec2(
            15.0 * side,
            75.0 + reach + 1.5 * (plan.time * 2.3 + side).sin(),
        );
        pen.ribbon(&[root, tip], |_| 10.0, SLATE);
        pen.ribbon(&[root, tip], |_| 6.4, SKIN);
        pen.dot(tip, Vec2::splat(13.4), SLATE);
        // Upright on the screen, whichever way he goes.
        pen.within(tip, -turn, Vec2::ONE, |pen| {
            let pose = Pose {
                mood: plan.mood,
                look: vec2(plan.look.x, -plan.look.y),
                time: plan.time,
                hands: REST,
            };
            // Seen when his eyes are shut.
            pen.dot(Vec2::ZERO, Vec2::splat(11.4), mix(SKIN, WHITE, 0.45));
            let radii = Vec2::splat(11.0);
            if plan.mood == Mood::Wince {
                // Each points at the other. Going down the screen, his right eye is on the left.
                let left = (side < 0.0) == (turn.cos() >= 0.0);
                wince(pen, Vec2::ZERO, radii, if left { 1.0 } else { -1.0 });
            } else {
                eye(pen, Vec2::ZERO, radii, &pose, lids());
            }
        });
    }
    // The ends of his moustache show on either side.
    for side in [-1.0, 1.0] {
        let hairs = [
            vec2(6.0 * side, 60.0),
            vec2(20.0 * side, 60.0),
            vec2(30.0 * side, 52.0),
        ];
        pen.ribbon(&hairs, |t| 8.0 - 5.0 * t, MOUSTACHE);
    }
    pen.ball(vec2(0.0, 46.0), vec2(18.0, 16.0), SKIN);
    pen.dot(vec2(-1.0, 38.0), vec2(23.0, 18.5), SLATE);
    pen.ball(vec2(-1.0, 38.0), vec2(20.8, 16.4), RUBY);
    pen.dot(vec2(-1.0, 38.0), vec2(3.6, 3.6), mix(RUBY, SOOT, 0.55));

    pen.dot(Vec2::ZERO, vec2(28.5, 30.0), SLATE);
    pen.bold(&pen.oval(Vec2::ZERO, vec2(26.0, 27.5)), SAPPHIRE);
    pen.ball(vec2(3.0, -1.0), vec2(17.0, 18.0), AMBER);
    pen.ball(vec2(4.0, -2.0), vec2(9.5, 10.0), RUBY);
    pen.dot(vec2(4.5, -2.0), vec2(3.8, 3.8), GOLD);
}
