//! The robot, from the front, the back and the side.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GLOW, GOLD, IRON, MINT, ORANGE, RUBY, SCREEN, SOOT, STEEL, WHITE};
use crate::robot_orders::Way;
use crate::shared::ink::{fade, mix};
use crate::shared::model::{Pen, limb};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Calm,
    Glad,
    Dizzy,
    /// It does not know what to do next.
    Puzzled,
    Asleep,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub way: Way,
    pub mood: Mood,
    pub time: f32,
    /// How far its tracks have rolled.
    pub gone: f32,
    /// From 0 standing to 1 sat down.
    pub sat: f32,
    /// Whether it is at work, with its lamp lit.
    pub works: bool,
}

impl Pose {
    pub fn facing(way: Way, mood: Mood, time: f32) -> Self {
        Self {
            way,
            mood,
            time,
            gone: 0.0,
            sat: 0.0,
            works: false,
        }
    }
}

fn boxed(low: Vec2, high: Vec2, cut: f32) -> [Vec2; 8] {
    [
        vec2(low.x + cut, low.y),
        vec2(high.x - cut, low.y),
        vec2(high.x, low.y + cut),
        vec2(high.x, high.y - cut),
        vec2(high.x - cut, high.y),
        vec2(low.x + cut, high.y),
        vec2(low.x, high.y - cut),
        vec2(low.x, low.y + cut),
    ]
}

/// Its orange body. The shaded side goes red, and not brown, which would look like dirt.
fn body(pen: &mut Pen, points: &[Vec2]) {
    let points = pen.all(points);
    let way = pen.lamp.way;
    let tones = pen.lamp.tones(ORANGE);
    pen.ink.convex(&points, ORANGE);
    pen.ink
        .crescent(&points, -way, 0.42, f32::MAX, mix(ORANGE, RUBY, 0.45));
    pen.ink
        .crescent(&points, -way, 0.18, f32::MAX, mix(ORANGE, RUBY, 0.85));
    pen.ink.crescent(&points, way, 0.27, f32::MAX, tones.light);
    pen.ink.crescent(&points, way, 0.3, 3.4, tones.rim);
}

/// The robot with its tracks on the ground at the pen's place, about 108 units tall. The pen
/// must face left for a robot that does.
pub fn robot(pen: &mut Pen, pose: &Pose) {
    let down = -11.0 * pose.sat;
    let bob = if pose.sat > 0.0 {
        0.0
    } else {
        0.9 * (pose.time * 3.0).sin()
    };
    match pose.way {
        Way::Down => front(pen, pose, down, bob),
        Way::Up => back(pen, pose, down, bob),
        Way::Left | Way::Right => side(pen, pose, down, bob),
    }
}

fn track(pen: &mut Pen, low: Vec2, high: Vec2, gone: f32) {
    pen.solid(&boxed(low, high, 5.0), IRON);
    let tread = mix(IRON, SOOT, 0.6);
    let tall = high.y - low.y;
    for k in 0..3 {
        let y = low.y + (tall / 3.0 * k as f32 - gone * 0.4).rem_euclid(tall - 3.0) + 1.5;
        pen.flat(
            &[
                vec2(low.x + 2.0, y),
                vec2(high.x - 2.0, y),
                vec2(high.x - 2.0, y + 2.4),
                vec2(low.x + 2.0, y + 2.4),
            ],
            tread,
        );
    }
}

fn aerial(pen: &mut Pen, foot: Vec2, pose: &Pose) {
    let lean = if pose.mood == Mood::Asleep {
        9.0
    } else {
        1.5 * (pose.time * 5.0).sin()
    };
    let top = foot + vec2(lean, 14.0);
    pen.ribbon(&[foot, top], |_| 3.4, IRON);
    let lit = pose.works && (pose.time * 6.0).sin() > -0.3;
    if lit {
        pen.flat(&pen.oval(top, Vec2::splat(10.0)), fade(GOLD, 0.45));
    }
    pen.small(
        &pen.oval(top, Vec2::splat(5.6)),
        if lit { GOLD } else { RUBY },
    );
}

fn eye(pen: &mut Pen, at: Vec2, pose: &Pose, inner: f32) {
    let flat = |pen: &mut Pen, half: Vec2| {
        pen.flat(&boxed(at - half, at + half, half.min_element() * 0.6), GLOW);
    };
    match pose.mood {
        Mood::Calm => {
            let blink = (pose.time * 0.27).fract() < 0.03;
            flat(pen, vec2(5.0, if blink { 1.0 } else { 7.0 }));
            if !blink {
                pen.flat(&pen.oval(at + vec2(-1.6, 3.2), vec2(1.7, 2.0)), WHITE);
            }
        }
        Mood::Puzzled => {
            flat(pen, vec2(5.0, if inner > 0.0 { 7.0 } else { 4.0 }));
        }
        Mood::Asleep => flat(pen, vec2(6.0, 1.2)),
        Mood::Glad => {
            let arc = [
                at + vec2(-6.5, -3.0),
                at + vec2(-3.0, 3.5),
                at + vec2(3.0, 3.5),
                at + vec2(6.5, -3.0),
            ];
            pen.ribbon(&arc, |_| 3.6, MINT);
        }
        Mood::Dizzy => {
            for way in [-1.0, 1.0] {
                let arm = vec2(5.0, 5.0 * way);
                pen.ribbon(&[at - arm, at + arm], |_| 3.4, CORAL);
            }
        }
    }
}

fn mouth(pen: &mut Pen, at: Vec2, mood: Mood) {
    let line = |points: [(f32, f32); 4]| points.map(|(x, y)| at + vec2(x, y));
    let (points, colour) = match mood {
        Mood::Calm => (
            line([(-5.0, 1.0), (-2.0, -0.6), (2.0, -0.6), (5.0, 1.0)]),
            GLOW,
        ),
        Mood::Glad => (
            line([(-8.0, 2.5), (-3.5, -2.0), (3.5, -2.0), (8.0, 2.5)]),
            MINT,
        ),
        Mood::Dizzy => (
            line([(-7.0, -1.5), (-2.4, 1.5), (2.4, -1.5), (7.0, 1.5)]),
            CORAL,
        ),
        Mood::Puzzled => (
            line([(-5.0, -1.0), (-1.0, 0.0), (2.0, 0.5), (5.0, 1.0)]),
            GLOW,
        ),
        Mood::Asleep => (
            line([(-2.5, 0.0), (-1.0, 0.0), (1.0, 0.0), (2.5, 0.0)]),
            GLOW,
        ),
    };
    pen.ribbon(&points, |_| 2.4, colour);
}

fn arm(pen: &mut Pen, from: Vec2, to: Vec2) {
    pen.small(&limb(from, to, 5.4, 4.8), STEEL);
    pen.small(&pen.oval(to, Vec2::splat(7.4)), ORANGE);
}

/// The hand of an arm at one side: up in the air if glad, and otherwise hanging.
fn hand(pose: &Pose, side: f32, shoulder: Vec2) -> Vec2 {
    if pose.mood == Mood::Glad {
        return shoulder + vec2(14.0 * side, 24.0 + 5.0 * (pose.time * 9.0 + side).sin());
    }
    shoulder + vec2(9.0 * side, -20.0 + 7.0 * pose.sat)
}

fn front(pen: &mut Pen, pose: &Pose, down: f32, bob: f32) {
    let splay = 6.0 * pose.sat;
    track(
        pen,
        vec2(-31.0 - splay, 0.0),
        vec2(-9.0 - splay, 20.0),
        pose.gone,
    );
    track(
        pen,
        vec2(9.0 + splay, 0.0),
        vec2(31.0 + splay, 20.0),
        pose.gone,
    );
    let up = |x: f32, y: f32| vec2(x, y + down + bob);
    for side in [-1.0, 1.0] {
        let shoulder = up(27.0 * side, 42.0);
        arm(pen, shoulder, hand(pose, side, shoulder));
    }
    body(pen, &boxed(up(-26.0, 14.0), up(26.0, 52.0), 8.0));
    pen.flat(
        &boxed(up(-15.0, 20.0), up(15.0, 40.0), 5.0),
        mix(ORANGE, RUBY, 0.6),
    );
    bolt(pen, up(0.0, 30.0), 9.0, GOLD);
    aerial(pen, up(0.0, 95.0), pose);
    pen.solid(&boxed(up(-34.0, 50.0), up(34.0, 96.0), 11.0), STEEL);
    pen.flat(&boxed(up(-27.0, 56.0), up(27.0, 89.0), 8.0), SCREEN);
    pen.flat(
        &[
            up(-19.0, 89.0),
            up(-9.0, 89.0),
            up(-20.0, 72.0),
            up(-27.0, 81.0),
        ],
        fade(WHITE, 0.14),
    );
    eye(pen, up(-12.0, 76.0), pose, -1.0);
    eye(pen, up(12.0, 76.0), pose, 1.0);
    mouth(pen, up(0.0, 63.0), pose.mood);
}

fn back(pen: &mut Pen, pose: &Pose, down: f32, bob: f32) {
    let splay = 6.0 * pose.sat;
    track(
        pen,
        vec2(-31.0 - splay, 0.0),
        vec2(-9.0 - splay, 20.0),
        -pose.gone,
    );
    track(
        pen,
        vec2(9.0 + splay, 0.0),
        vec2(31.0 + splay, 20.0),
        -pose.gone,
    );
    let up = |x: f32, y: f32| vec2(x, y + down + bob);
    for side in [-1.0, 1.0] {
        let shoulder = up(27.0 * side, 42.0);
        arm(pen, shoulder, hand(pose, side, shoulder));
    }
    aerial(pen, up(0.0, 95.0), pose);
    pen.solid(&boxed(up(-34.0, 50.0), up(34.0, 96.0), 11.0), STEEL);
    let slot = pen.lamp.tones(STEEL).shade;
    for k in 0..3 {
        let y = 66.0 + 8.0 * k as f32;
        pen.ribbon(&[up(-14.0, y), up(14.0, y)], |_| 3.4, slot);
    }
    body(pen, &boxed(up(-26.0, 14.0), up(26.0, 52.0), 8.0));
    // Its battery.
    pen.small(&boxed(up(-15.0, 17.0), up(15.0, 47.0), 5.0), RUBY);
    bolt(pen, up(0.0, 32.0), 12.0, GOLD);
}

fn side(pen: &mut Pen, pose: &Pose, down: f32, bob: f32) {
    let up = |x: f32, y: f32| vec2(x, y + down + bob);
    pen.solid(&limb(vec2(-19.0, 10.5), vec2(19.0, 10.5), 10.5, 10.5), IRON);
    for k in 0..3 {
        let at = vec2(-17.0 + 17.0 * k as f32, 10.5);
        pen.flat(&pen.oval(at, Vec2::splat(6.0)), mix(IRON, STEEL, 0.5));
        let spoke = Vec2::from_angle(-pose.gone / 7.0 + k as f32) * 5.0;
        pen.ribbon(&[at - spoke, at + spoke], |_| 2.0, SOOT);
    }
    pen.small(&boxed(up(-29.0, 20.0), up(-14.0, 48.0), 4.0), RUBY);
    body(pen, &boxed(up(-21.0, 15.0), up(20.0, 52.0), 8.0));
    aerial(pen, up(-6.0, 95.0), pose);
    pen.solid(&boxed(up(-30.0, 50.0), up(31.0, 96.0), 11.0), STEEL);
    pen.flat(&boxed(up(0.0, 56.0), up(32.0, 89.0), 7.0), SCREEN);
    eye(pen, up(11.0, 76.0), pose, -1.0);
    eye(pen, up(25.0, 76.0), pose, 1.0);
    mouth(pen, up(19.0, 63.0), pose.mood);
    pen.small(&pen.oval(up(-14.0, 73.0), Vec2::splat(7.0)), ORANGE);
    let shoulder = up(0.0, 42.0);
    arm(pen, shoulder, hand(pose, 1.0, shoulder));
}

/// A flash of lightning, which marks whatever is electric.
pub fn bolt(pen: &mut Pen, at: Vec2, size: f32, colour: Color) {
    let point = |x: f32, y: f32| at + vec2(x, y) * size;
    pen.flat(
        &[point(0.25, 1.0), point(-0.6, -0.15), point(0.1, -0.15)],
        colour,
    );
    pen.flat(
        &[point(-0.25, -1.0), point(0.6, 0.15), point(-0.1, 0.15)],
        colour,
    );
}
