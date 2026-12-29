//! The court's neon edge, the bat, the net and the balls.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{self, NIGHT, Palette, WHITE};
use crate::brick_bounce::{BALL, BAT_TALL, BOTTOM, GiftKind, LEFT, NET_Y, RIGHT, TOP};
use crate::shared::ink::{Ink, fade, mix};

/// A neon tube along the sides and the top.
pub fn edge(ink: &mut Ink, palette: &Palette) {
    let tube = |by: f32| {
        [
            vec2(LEFT - by, BOTTOM + 12.0),
            vec2(LEFT - by, TOP - by),
            vec2(RIGHT + by, TOP - by),
            vec2(RIGHT + by, BOTTOM + 12.0),
        ]
    };
    ink.stroke(&tube(4.0), 30.0, fade(palette.neon, 0.1), false);
    ink.stroke(&tube(4.0), 16.0, fade(palette.neon, 0.2), false);
    ink.stroke(&tube(4.0), 8.0, palette.neon, false);
    ink.stroke(&tube(4.0), 3.0, mix(palette.neon, WHITE, 0.75), false);
}

/// The net: one strand for each ball it will catch.
pub fn net(ink: &mut Ink, count: u32, struck: f32, time: f32) {
    let colour = palette::of_gift(GiftKind::Net);
    for strand in 0..count.min(5) {
        let y = NET_Y + 1.0 + 4.6 * strand as f32;
        let points: Vec<Vec2> = (0..=24)
            .map(|k| {
                let x = LEFT + (RIGHT - LEFT) * k as f32 / 24.0;
                let sway = (k as f32 * 1.3 + time * 3.0 + strand as f32).sin();
                vec2(x, y + sway * (0.8 + 5.0 * struck))
            })
            .collect();
        if strand == 0 {
            ink.stroke(&points, 12.0, fade(colour, 0.18), false);
        }
        ink.stroke(&points, 2.8, mix(colour, WHITE, 0.3 + 0.6 * struck), false);
    }
}

/// How the bat looks just now.
#[derive(Clone, Copy)]
pub struct Pose {
    /// 1 as a ball lands, fading to 0, and where along the bat it landed.
    pub struck: f32,
    pub off: f32,
    pub magnet: bool,
    pub rush: bool,
}

/// A bar with round ends: nine points round each.
fn capsule(at: Vec2, half: f32, tall: f32, tilt: f32) -> Vec<Vec2> {
    let radius = tall / 2.0;
    let along = Vec2::from_angle(tilt);
    let end = |side: f32, from: f32| {
        (0..9).map(move |k| {
            let turn = Vec2::from_angle(from + PI * k as f32 / 8.0);
            at + along.rotate(vec2(side * (half - radius), 0.0) + turn * radius)
        })
    };
    end(1.0, -PI / 2.0).chain(end(-1.0, PI / 2.0)).collect()
}

/// Draws a bat about `x`, with its top at `top`.
pub fn bat(ink: &mut Ink, x: f32, half: f32, top: f32, palette: &Palette, pose: Pose) {
    // It dips and tips a little under a ball, and is pressed thinner.
    let at = vec2(x, top + BAT_TALL / 2.0 + 5.0 * pose.struck);
    let tilt = 0.035 * pose.struck * pose.off;
    let tall = BAT_TALL * (1.0 - 0.18 * pose.struck);
    let half = half + 2.5 * pose.struck;
    let glow = if pose.rush {
        palette::of_gift(GiftKind::Rush)
    } else {
        palette.neon
    };

    let shade = at + vec2(4.0, 9.0);
    ink.convex(&capsule(shade, half, tall, tilt), fade(NIGHT, 0.35));
    let halo = capsule(at, half + 7.0, tall + 14.0, tilt);
    ink.convex(&halo, fade(glow, 0.16 + 0.3 * pose.struck));
    ink.convex(&capsule(at, half, tall, tilt), NIGHT);
    ink.convex_blend(
        &capsule(at, half - 2.0, tall - 4.0, tilt),
        (at.y - tall / 2.0, mix(WHITE, glow, 0.12)),
        (at.y + tall / 2.0, mix(glow, NIGHT, 0.45)),
    );
    let core = mix(glow, WHITE, 0.2 + 0.7 * pose.struck);
    ink.convex(
        &capsule(at, half * 0.62, tall * 0.34, tilt),
        mix(glow, NIGHT, 0.5),
    );
    ink.convex(&capsule(at, half * 0.6, tall * 0.22, tilt), core);

    // The ends: rubber, or the poles of a magnet.
    let red = palette::of_gift(GiftKind::Magnet);
    for side in [-1.0, 1.0] {
        let end = at + Vec2::from_angle(tilt) * side * (half - 15.0);
        let cap = capsule(end, 13.0, tall - 3.0, tilt);
        let colour = if pose.magnet {
            red
        } else {
            mix(glow, NIGHT, 0.35)
        };
        ink.convex(&cap, colour);
        ink.rect(
            end.x - 7.0,
            end.y - tall * 0.32,
            14.0,
            2.2,
            fade(WHITE, 0.7),
        );
        if pose.magnet {
            // Lines of force over each pole.
            for k in 1..=2 {
                let arc: Vec<Vec2> = (0..=8)
                    .map(|i| {
                        let angle = PI * (1.15 + 0.7 * i as f32 / 8.0);
                        end + Vec2::from_angle(angle) * (12.0 + 8.0 * k as f32)
                    })
                    .collect();
                ink.stroke(&arc, 2.4, fade(red, 0.9 - 0.3 * k as f32), false);
            }
        }
    }
}

/// A ball with its tail. `trail` runs from the newest place to the oldest, `squash` is 1
/// just after a bounce off a surface that faces `normal`.
pub fn ball(ink: &mut Ink, at: Vec2, trail: &[Vec2], squash: f32, normal: Vec2, colour: Color) {
    if trail.len() > 1 {
        let count = trail.len() as f32;
        for (width, alpha) in [(BALL * 2.0, 0.3), (BALL * 1.0, 0.5)] {
            ink.ribbon(trail, |i| {
                let left = 1.0 - i as f32 / count;
                (width * left, fade(colour, alpha * left))
            });
        }
    }
    ink.circle(at, BALL * 2.3, fade(colour, 0.14));
    ink.circle(at, BALL * 1.6, fade(colour, 0.24));

    let long = BALL * (1.0 + 0.2 * squash);
    let short = BALL * (1.0 - 0.24 * squash);
    let round: Vec<Vec2> = (0..20)
        .map(|k| {
            let turn = Vec2::from_angle(k as f32 / 20.0 * TAU);
            at + normal * turn.x * short + normal.perp() * turn.y * long
        })
        .collect();
    ink.convex(&round, mix(colour, WHITE, 0.55));
    ink.circle(at - vec2(1.4, 1.8), BALL * 0.68, WHITE);
}
