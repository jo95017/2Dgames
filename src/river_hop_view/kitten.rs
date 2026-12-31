//! The kittens: five coats, seen from behind, from the front and from the side, and curled up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, PINK, SOOT, WHITE};
use crate::river_hop::{BASKETS, Hop};
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::model::{Pen, curve, limb};

#[derive(Debug, Clone, Copy)]
pub struct Coat {
    pub fur: Color,
    pub belly: Color,
    pub stripe: Color,
    pub eye: Color,
}

const fn coat(fur: u32, belly: u32, stripe: u32, eye: u32) -> Coat {
    Coat {
        fur: hex(fur),
        belly: hex(belly),
        stripe: hex(stripe),
        eye: hex(eye),
    }
}

const COATS: [Coat; BASKETS] = [
    coat(0xff9430, 0xfff0d2, 0xd0561c, 0x2ca86a),
    coat(0x8698d4, 0xf0f4ff, 0x4e5ea8, 0xffb020),
    coat(0xffe8c4, 0xffffff, 0xf0a468, 0x2f7ce0),
    coat(0x473c8c, 0xfff2e0, 0x2c2262, 0xffd23c),
    coat(0xb0643c, 0xffe4c0, 0x64302c, 0x3cb878),
];

/// The coat of the kitten that sets out `turn`th.
pub fn coat_of(turn: usize) -> &'static Coat {
    &COATS[turn % BASKETS]
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    Calm,
    Glad,
    Dizzy,
    Cross,
    Asleep,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub faces: Hop,
    /// How far through a hop, from 0 to 1, if in the air.
    pub hop: Option<f32>,
    pub mood: Mood,
    pub time: f32,
}

impl Pose {
    pub fn sitting(mood: Mood, time: f32) -> Self {
        Self {
            faces: Hop::Down,
            hop: None,
            mood,
            time,
        }
    }
}

/// A kitten with its feet at the pen's place, about 70 units tall. The pen faces the way the
/// kitten does.
pub fn kitten(pen: &mut Pen, coat: &Coat, pose: &Pose) {
    // One seen close to is clear enough without.
    if pen.place.scale.y < 1.5 {
        edge(pen, coat, pose);
    }
    match pose.faces {
        Hop::Up => back(pen, coat, pose),
        Hop::Down => front(pen, coat, pose),
        Hop::Left | Hop::Right => side(pen, coat, pose),
    }
}

/// A rim right round, dark or pale, whichever shows. It keeps a kitten clear of any ground.
fn edge(pen: &mut Pen, coat: &Coat, pose: &Pose) {
    const RIM: f32 = 3.0;
    let sideways = matches!(pose.faces, Hop::Left | Hop::Right);
    let (head, body, size) = if sideways {
        (vec2(17.0, 41.0), vec2(-3.0, 19.0), vec2(24.0, 16.5))
    } else {
        (vec2(0.0, 46.0), vec2(0.0, 17.0), vec2(18.0, 18.5))
    };
    let pale = coat.fur.r + coat.fur.g + coat.fur.b < 1.2;
    let colour = if pale { coat.belly } else { SOOT };
    let rim = Vec2::splat(RIM);
    pen.flat(&pen.oval(body, size + rim), colour);
    pen.flat(&pen.oval(head, vec2(25.0, 19.5) + rim), colour);
    let ears: [[Vec2; 3]; 2] = if sideways {
        [
            [vec2(-1.0, 49.0), vec2(6.5, 74.0), vec2(24.0, 54.0)],
            [vec2(17.0, 53.0), vec2(31.0, 73.0), vec2(37.0, 47.0)],
        ]
    } else {
        [1.0, -1.0].map(|side| {
            [
                vec2(-27.0 * side, 49.0),
                vec2(-21.0 * side, 78.0),
                vec2(1.0 * side, 60.0),
            ]
        })
    };
    for ear in &ears {
        pen.flat(ear, colour);
    }
}

/// Fur in the light. Its shaded side takes the colour of the stripes, which keeps it warm.
fn fur(pen: &mut Pen, points: &[Vec2], coat: &Coat) {
    let points = pen.all(points);
    let way = pen.lamp.way;
    let tones = pen.lamp.tones(coat.fur);
    let shade = mix(coat.fur, coat.stripe, 0.5);
    pen.ink.convex(&points, coat.fur);
    pen.ink.crescent(&points, -way, 0.3, f32::MAX, shade);
    pen.ink.crescent(&points, way, 0.2, f32::MAX, tones.light);
    pen.ink.crescent(&points, way, 0.3, 2.6, tones.rim);
}

fn swish(time: f32) -> f32 {
    (time * 3.1).sin()
}

fn ear(pen: &mut Pen, coat: &Coat, side: f32, head: Vec2, lined: bool) {
    let at = |x: f32, y: f32| head + vec2(x * side, y);
    fur(
        pen,
        &[at(-23.0, 5.0), at(-19.0, 27.0), at(-3.0, 16.0)],
        coat,
    );
    if lined {
        pen.flat(&[at(-18.5, 10.0), at(-16.8, 21.0), at(-8.5, 15.0)], PINK);
    }
}

/// Three stripes, down from the top of the head.
fn brow(pen: &mut Pen, coat: &Coat, head: Vec2) {
    for (x, y, long) in [(-7.5, 16.2, 6.5), (0.0, 18.0, 9.0), (7.5, 16.2, 6.5)] {
        let top = head + vec2(x, y);
        let points = [
            top + vec2(-2.4, 0.0),
            top + vec2(2.4, 0.0),
            top + vec2(-x * 0.1, -long),
        ];
        pen.flat(&points, coat.stripe);
    }
}

fn eye(pen: &mut Pen, coat: &Coat, at: Vec2, pose: &Pose) {
    let arc = |up: f32| {
        curve(
            at - vec2(5.5, 0.0),
            at + vec2(0.0, up),
            at + vec2(5.5, 0.0),
            6,
        )
    };
    match pose.mood {
        Mood::Asleep => pen.ribbon(&arc(-7.0), |_| 2.3, SOOT),
        Mood::Glad => pen.ribbon(&arc(9.0), |_| 2.6, SOOT),
        Mood::Dizzy => {
            for way in [-1.0, 1.0] {
                let arm = vec2(4.4, 4.4 * way);
                pen.ribbon(&[at - arm, at + arm], |_| 2.6, SOOT);
            }
        }
        Mood::Calm | Mood::Cross => {
            let blink = if (pose.time * 0.29).fract() < 0.03 {
                0.12
            } else {
                1.0
            };
            pen.flat(&pen.oval(at, vec2(6.4, 7.6 * blink)), SOOT);
            if blink < 1.0 {
                return;
            }
            pen.flat(&pen.oval(at - vec2(0.0, 0.8), vec2(5.0, 6.0)), coat.eye);
            pen.flat(&pen.oval(at, vec2(2.7, 5.2)), SOOT);
            pen.flat(&pen.oval(at + vec2(-2.0, 3.0), vec2(1.9, 2.1)), WHITE);
            if pose.mood == Mood::Cross {
                let inner = if at.x < 0.0 { 1.0 } else { -1.0 };
                let lid = [
                    at + vec2(-7.5 * inner, 9.0),
                    at + vec2(-7.5 * inner, 5.0),
                    at + vec2(7.5 * inner, 1.0),
                    at + vec2(7.5 * inner, 9.0),
                ];
                pen.flat(&lid, coat.stripe);
            }
        }
    }
}

/// A whole face, with its ears, around `head`.
pub fn face(pen: &mut Pen, coat: &Coat, head: Vec2, pose: &Pose) {
    ear(pen, coat, 1.0, head, true);
    ear(pen, coat, -1.0, head, true);
    fur(pen, &pen.oval(head, vec2(25.0, 19.5)), coat);
    // Four may be asleep in their baskets at once.
    pen.ink.hard = pose.mood == Mood::Asleep;
    brow(pen, coat, head);
    for side in [-1.0, 1.0] {
        let cheek = head + vec2(5.2 * side, -8.0);
        pen.flat(&pen.oval(cheek, vec2(7.6, 6.2)), coat.belly);
        eye(pen, coat, head + vec2(11.0 * side, 1.0), pose);
        for (rise, tip) in [(-6.0, -3.5), (-9.0, -10.5)] {
            // Too fine to see on a face that is asleep in its basket.
            if pose.mood == Mood::Asleep {
                break;
            }
            let whisker = [
                head + vec2(13.0 * side, rise),
                head + vec2(30.0 * side, tip),
            ];
            pen.ribbon(&whisker, |_| 1.1, mix(coat.belly, coat.stripe, 0.25));
        }
    }
    let mouth = [
        (-6.4, -9.6),
        (-4.6, -11.6),
        (-2.2, -11.4),
        (0.0, -9.0),
        (2.2, -11.4),
        (4.6, -11.6),
        (6.4, -9.6),
    ]
    .map(|(x, y)| head + vec2(x, y));
    pen.ribbon(&mouth, |_| 1.5, SOOT);
    let nose = [vec2(-3.6, -4.2), vec2(3.6, -4.2), vec2(0.0, -8.6)].map(|at| head + at);
    pen.flat(&nose, CORAL);
    pen.ink.hard = false;
}

fn front(pen: &mut Pen, coat: &Coat, pose: &Pose) {
    let lift = pose.hop.map_or(0.0, |_| 5.0);
    let tail = curve(
        vec2(10.0, 7.0),
        vec2(42.0, 2.0),
        vec2(29.0 + 4.0 * swish(pose.time), 34.0),
        8,
    );
    pen.cord(&tail, |t| 9.0 - 3.0 * t, coat.fur);
    fur(pen, &pen.oval(vec2(0.0, 18.0), vec2(18.0, 18.5)), coat);
    pen.flat(&pen.oval(vec2(0.0, 18.0), vec2(10.0, 13.0)), coat.belly);
    for side in [-1.0, 1.0] {
        let paw = vec2(8.5 * side, 4.0 - lift);
        pen.small(&pen.oval(paw, vec2(7.4, 5.4)), coat.belly);
    }
    let nod = 0.7 * (pose.time * 2.4).sin();
    face(pen, coat, vec2(0.0, 46.0 + nod), pose);
}

fn back(pen: &mut Pen, coat: &Coat, pose: &Pose) {
    let reach = pose.hop.map_or(0.0, |t| (t * TAU / 2.0).sin());
    for side in [-1.0, 1.0] {
        let hind = limb(
            vec2(10.0 * side, 10.0),
            vec2(12.0 * side, 3.5 - 9.0 * reach),
            7.0,
            5.5,
        );
        fur(pen, &hind, coat);
        if reach > 0.0 {
            let fore = limb(
                vec2(13.0 * side, 28.0),
                vec2(23.0 * side, 34.0 + 20.0 * reach),
                6.0,
                5.4,
            );
            fur(pen, &fore, coat);
        }
    }
    let tall = 18.5 + 2.5 * reach;
    fur(pen, &pen.oval(vec2(0.0, tall), vec2(18.0, tall)), coat);
    for k in 0..2 {
        let y = 17.0 + 9.0 * k as f32;
        for side in [-1.0, 1.0] {
            let stripe = [
                vec2(17.0 * side, y + 1.5),
                vec2(16.0 * side, y - 3.0),
                vec2(5.0 * side, y),
            ];
            pen.flat(&stripe, coat.stripe);
        }
    }
    let head = vec2(0.0, 46.0 + 3.0 * reach);
    ear(pen, coat, 1.0, head, false);
    ear(pen, coat, -1.0, head, false);
    fur(pen, &pen.oval(head, vec2(25.0, 19.5)), coat);
    brow(pen, coat, head);
    let sway = 9.0 * swish(pose.time);
    let tail = curve(
        vec2(0.0, 8.0),
        vec2(17.0 - sway * 0.4, 14.0 - 14.0 * reach),
        vec2(9.0 + sway, 37.0 - 34.0 * reach),
        8,
    );
    pen.cord(&tail, |t| 8.5 - 2.0 * t, coat.stripe);
    let tip = tail[tail.len() - 1];
    pen.small(&pen.oval(tip, vec2(4.6, 4.6)), coat.belly);
}

fn side(pen: &mut Pen, coat: &Coat, pose: &Pose) {
    let reach = pose.hop.map_or(0.0, |t| (t * TAU / 2.0).sin());
    let sway = 4.0 * swish(pose.time);
    let tail = curve(
        vec2(-20.0, 20.0),
        vec2(-44.0, 16.0),
        vec2(-36.0 + sway, 46.0 - 18.0 * reach),
        8,
    );
    pen.cord(&tail, |t| 8.5 - 2.5 * t, coat.fur);
    for (x, way) in [(-13.0, -1.0), (-19.0, -1.0), (9.0, 1.0), (14.0, 1.0)] {
        let foot = vec2(x + 17.0 * way * reach, 4.0 + 5.0 * reach);
        fur(pen, &limb(vec2(x, 15.0), foot, 6.0, 5.0), coat);
    }
    fur(pen, &pen.oval(vec2(-3.0, 21.0), vec2(24.0, 14.5)), coat);
    for k in 0..3 {
        let x = -16.0 + 9.0 * k as f32;
        let stripe = [
            vec2(x - 2.6, 33.4),
            vec2(x + 2.6, 34.2),
            vec2(x - 0.4, 22.0),
        ];
        pen.flat(&stripe, coat.stripe);
    }
    let head = vec2(17.0, 41.0 + 2.0 * reach);
    let at = |x: f32, y: f32| head + vec2(x, y);
    fur(pen, &[at(3.0, 15.0), at(13.0, 27.0), at(17.0, 9.0)], coat);
    fur(pen, &pen.oval(head, vec2(21.0, 18.5)), coat);
    fur(pen, &[at(-15.0, 9.0), at(-9.0, 28.0), at(3.0, 16.0)], coat);
    pen.flat(&[at(-10.5, 13.0), at(-7.6, 22.5), at(-0.5, 15.5)], PINK);
    pen.flat(&pen.oval(at(14.0, -7.0), vec2(8.8, 6.4)), coat.belly);
    eye(pen, coat, at(8.5, 1.5), pose);
    pen.flat(&[at(18.5, -2.6), at(23.4, -3.4), at(21.0, -7.4)], CORAL);
    for tip in [-5.0, -12.0] {
        let whisker = [at(10.0, -7.0), at(-6.0, tip)];
        pen.ribbon(&whisker, |_| 1.1, coat.belly);
    }
}

/// A kitten asleep in a ball, about 56 units across.
pub fn curled(pen: &mut Pen, coat: &Coat, time: f32) {
    let breath = 0.8 * (time * 1.9).sin();
    let back = pen.oval(vec2(-3.0, 16.0), vec2(28.0, 16.0 + breath));
    fur(pen, &back, coat);
    for k in 0..3 {
        let x = -20.0 + 9.0 * k as f32;
        let stripe = [
            vec2(x - 2.8, 26.0 + 2.0 * k as f32),
            vec2(x + 2.8, 27.6 + 2.0 * k as f32),
            vec2(x - 1.0, 15.0),
        ];
        pen.flat(&stripe, coat.stripe);
    }
    // The face lies on its paws.
    let shrunk = pen.place;
    pen.place.at = pen.place.apply(vec2(11.0, 13.0));
    pen.place.scale *= 0.66;
    face(pen, coat, Vec2::ZERO, &Pose::sitting(Mood::Asleep, time));
    pen.place = shrunk;
    let tail = curve(vec2(-29.0, 14.0), vec2(-22.0, -4.0), vec2(6.0, 3.0), 8);
    pen.cord(&tail, |t| 8.5 - 2.0 * t, coat.fur);
}

/// The hole that a spent life leaves in the panel.
const SPENT: Color = hex(0x170d48);

/// A head as small as a coin, for counting.
pub fn token(ink: &mut Ink, at: Vec2, coat: &Coat, here: bool) {
    let colour = if here { coat.fur } else { SPENT };
    for side in [-1.0, 1.0] {
        let ear = [vec2(-10.5, -2.0), vec2(-9.0, -13.0), vec2(-1.0, -7.0)]
            .map(|point| at + point * vec2(side, 1.0));
        ink.convex(&ear, colour);
    }
    ink.ellipse(at, vec2(11.5, 9.0), colour);
    if !here {
        return;
    }
    ink.ellipse(at + vec2(0.0, 4.0), vec2(5.4, 3.4), coat.belly);
    for side in [-1.0, 1.0] {
        ink.ellipse(at + vec2(5.0 * side, -0.6), vec2(1.9, 2.5), SOOT);
    }
}

/// Stars that go round a dizzy head.
pub fn stars(ink: &mut Ink, at: Vec2, time: f32) {
    for k in 0..4 {
        let turn = time * 4.4 + TAU * k as f32 / 4.0;
        let place = at + vec2(turn.cos() * 32.0, turn.sin() * 8.0);
        for spin in [0.0, TAU / 8.0] {
            let arm = |quarter: f32, size: f32| {
                place + Vec2::from_angle(spin + time + TAU * quarter) * size
            };
            let square = [arm(0.0, 6.5), arm(0.25, 6.5), arm(0.5, 6.5), arm(0.75, 6.5)];
            ink.convex(&square, GOLD);
        }
    }
}
