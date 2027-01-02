//! Moods, and the eyes and mouths that show them, for the people and animals of any game.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{hex, mix};
use super::model::{Pen, curve};
use super::nest::Nest;
use super::poster::WHITE;

pub const LIPS: Color = hex(0xc81840);
pub const MOUTH: Color = hex(0x6c1038);
pub const EYE: Color = hex(0x221626);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// At ease, with heavy lids.
    Calm,
    /// Following something with wide eyes.
    Keen,
    Wince,
    Glad,
    Shock,
    /// Helpless with laughter.
    Laugh,
    Cross,
}

/// How someone looks and stands just now.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub mood: Mood,
    /// Where the eyes turn, each way from -1 to 1. Up is 1, and so is the way it faces.
    pub look: Vec2,
    pub time: f32,
    /// Where the hands are: the far one, then the near one.
    pub hands: [Vec2; 2],
}

impl Pose {
    /// True for a moment every few seconds.
    fn blinks(&self) -> bool {
        (self.time + 1.3) % 3.7 < 0.13
    }
}

/// An eye screwed up tight: > where `side` is 1, and < where it is -1.
pub fn wince(pen: &mut Pen, at: Vec2, radii: Vec2, side: f32) {
    let tip = at + vec2(radii.x * 0.8 * side, 0.0);
    let far = |up: f32| at + vec2(-radii.x * 0.9 * side, radii.y * up);
    pen.ribbon(&[far(0.75), tip, far(-0.75)], |_| radii.y * 0.36, EYE);
}

/// An eye. `lid` is the colour of what comes down over it.
pub fn eye(pen: &mut Pen, at: Vec2, radii: Vec2, pose: &Pose, lid: Color) {
    let thick = radii.y * 0.36;
    let bow = |lift: f32| {
        curve(
            at + vec2(-radii.x, 0.0),
            at + vec2(0.0, lift),
            at + vec2(radii.x, 0.0),
            6,
        )
    };
    match pose.mood {
        Mood::Glad | Mood::Laugh => pen.ribbon(&bow(radii.y * 1.9), |_| thick, EYE),
        Mood::Wince => wince(pen, at, radii, if at.x < 8.0 { 1.0 } else { -1.0 }),
        _ if pose.blinks() => pen.ribbon(&bow(-radii.y * 0.8), |_| thick, EYE),
        _ => {
            let wide = match pose.mood {
                Mood::Shock => 1.22,
                Mood::Keen => 1.08,
                _ => 1.0,
            };
            let radii = radii * wide;
            pen.dot(at, radii, WHITE);
            let ball = at + pose.look * radii * vec2(0.4, 0.38);
            let size = if pose.mood == Mood::Shock { 0.36 } else { 0.52 };
            pen.dot(ball, radii * vec2(size * 1.1, size), EYE);
            let glint = ball + radii * vec2(-0.16, 0.2);
            pen.dot(glint, radii * 0.2, WHITE);
            let shut = match pose.mood {
                Mood::Calm => 0.28,
                Mood::Cross => 0.4,
                _ => return,
            };
            // The top of the oval, cut off flat.
            let arc: Vec<Vec2> = (0..=8)
                .map(|k| {
                    let from = shut * 0.9;
                    let turn = from + (std::f32::consts::PI - 2.0 * from) * k as f32 / 8.0;
                    at + Vec2::from_angle(turn) * radii * 1.06
                })
                .collect();
            pen.flat(&arc, lid);
            pen.ribbon(&[arc[8], arc[0]], |_| thick * 0.6, mix(lid, EYE, 0.7));
        }
    }
}

/// A mouth `wide` from its middle to its corners.
pub fn mouth(pen: &mut Pen, at: Vec2, wide: f32, pose: &Pose, lips: Color) {
    let bend = |by: f32| {
        curve(
            at - vec2(wide, 0.0),
            at + vec2(0.0, by * wide),
            at + vec2(wide, 0.0),
            6,
        )
    };
    match pose.mood {
        Mood::Calm | Mood::Keen => pen.ribbon(&bend(-0.8), |_| wide * 0.24, lips),
        Mood::Cross => pen.ribbon(&bend(0.9), |_| wide * 0.26, lips),
        Mood::Shock => {
            pen.dot(at - vec2(0.0, wide * 0.3), vec2(0.6, 0.75) * wide, lips);
            pen.dot(at - vec2(0.0, wide * 0.3), vec2(0.4, 0.55) * wide, MOUTH);
        }
        Mood::Wince => {
            let (w, h) = (wide * 1.05, wide * 0.36);
            let grid = |x: f32, y: f32| at + vec2(x * w, y * h - h * 0.4);
            let teeth = [grid(-1., 1.), grid(1., 1.), grid(0.9, -1.), grid(-0.9, -1.)];
            pen.flat(&teeth, WHITE);
            for x in [-0.5, 0.0, 0.5] {
                pen.ribbon(&[grid(x, 1.0), grid(x, -1.0)], |_| wide * 0.09, MOUTH);
            }
            let rim = [teeth[0], teeth[1], teeth[2], teeth[3], teeth[0]];
            pen.ribbon(&rim, |_| wide * 0.2, lips);
        }
        Mood::Glad | Mood::Laugh => {
            let deep = match pose.mood {
                Mood::Laugh => 1.35 + 0.25 * (pose.time * 17.0).sin(),
                _ => 1.0,
            };
            let mut open = vec![at - vec2(wide, 0.0), at + vec2(wide, 0.0)];
            open.extend((1..8).map(|k| {
                let turn = -std::f32::consts::PI * k as f32 / 8.0;
                at + Vec2::from_angle(turn) * vec2(wide, wide * deep)
            }));
            pen.flat(&open, MOUTH);
            let tongue = at - vec2(0.0, wide * deep * 0.7);
            pen.dot(tongue, vec2(0.5, 0.24 * deep) * wide, LIPS);
            let teeth = [
                open[0],
                open[1],
                at + vec2(wide * 0.88, -wide * 0.3),
                at + vec2(-wide * 0.88, -wide * 0.3),
            ];
            pen.flat(&teeth, WHITE);
        }
    }
}
