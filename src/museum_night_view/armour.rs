//! A suit of armour that walks in its sleep, in a nightcap, with its teddy bear.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DANGER, DARK, GOLD, P, brush};
use crate::shared::ink::{Ink, hex, mix};

const STEEL: Color = hex(0xb4c8ec);
const CAP: Color = hex(0xf0284c);
const FUR: Color = hex(0xc07a3c);

/// How tall the drawing is.
const TALL: f32 = 112.0;

#[derive(Debug, Clone, Copy)]
pub struct Sleeper {
    pub facing: f32,
    /// How far through a pair of steps, in turns.
    pub turn: f32,
    pub snoring: bool,
    /// Whether it was just walked into, which nearly wakes it.
    pub rattled: f32,
    pub time: f32,
}

impl Sleeper {
    /// `at` is the middle of the feet.
    pub fn draw(&self, ink: &mut Ink, at: Vec2, tall: f32) {
        let scale = tall / TALL;
        let shiver = self.rattled * 2.0 * (self.time * 70.0).sin();
        let at = at + vec2(shiver, 0.0);
        let behind = if self.snoring {
            0.0
        } else {
            2.0 * (self.turn * TAU * 2.0).sin()
        };
        // The bear has a line round it like everything else, but not a red one: it is soft.
        let bear = at + vec2(-31.0 * self.facing, -4.0 + behind * 0.4) * scale;
        brush(ink, bear, scale)
            .facing(self.facing)
            .turned(-1.25 + behind * 0.03)
            .outlined(&[(1.2, DARK)], teddy);
        brush(ink, at, scale)
            .facing(self.facing)
            .outlined(&[(2.6, DANGER), (1.2, DARK)], |b| self.figure(b));
    }

    fn figure(&self, b: &mut Brush) {
        let far = mix(STEEL, DARK, 0.34);
        let snore = (self.time * 2.4).sin();
        let bob = if self.snoring {
            0.9 * snore
        } else {
            1.8 * (self.turn * TAU * 2.0).sin()
        };
        let foot = |turn: f32| -> P {
            if self.snoring {
                return (if turn == 0.0 { -7.0 } else { 6.0 }, 0.0);
            }
            let angle = (self.turn + turn) * TAU;
            (-13.0 * angle.cos(), 8.0 * angle.sin().max(0.0))
        };
        for (turn, x, paint) in [(0.5, -3.0, far), (0.0, 4.0, STEEL)] {
            let (fx, fy) = foot(turn);
            b.limb(
                (x, 38.0 + bob),
                ((x + fx) / 2.0 + 3.0, 21.0 + fy * 0.6),
                7.4,
                6.4,
                paint,
            );
            b.limb(
                ((x + fx) / 2.0 + 3.0, 21.0 + fy * 0.6),
                (fx, 7.0 + fy),
                6.4,
                5.6,
                paint,
            );
            b.block(
                &[
                    (fx - 6.0, fy),
                    (fx - 6.0, fy + 8.0),
                    (fx + 3.0, fy + 9.0),
                    (fx + 14.0, fy + 2.0),
                    (fx + 14.0, fy),
                ],
                paint,
            );
        }
        b.within(
            (0.0, 36.0 + bob),
            if self.snoring { 0.02 * snore } else { -0.05 },
            (1.0, 1.0),
            |b| {
                // One arm trails behind it with the bear, and one feels the way.
                b.limb((-9.0, 30.0), (-19.0, 12.0), 6.0, 5.0, far);
                b.limb((-19.0, 12.0), (-25.0, -8.0), 5.0, 4.8, far);
                b.coat(
                    &[
                        (-13.0, 0.0),
                        (-16.0, 20.0),
                        (-12.0, 36.0),
                        (0.0, 40.0),
                        (13.0, 36.0),
                        (17.0, 20.0),
                        (13.0, 0.0),
                        (0.0, -4.0),
                    ],
                    STEEL,
                );
                b.line(
                    &[(2.0, 38.0), (4.0, 18.0), (2.0, -2.0)],
                    2.0,
                    mix(STEEL, DARK, 0.45),
                );
                for y in [2.0, 8.0] {
                    b.line(
                        &[(-13.0, y), (0.0, y - 3.0), (13.0, y)],
                        1.8,
                        mix(STEEL, DARK, 0.5),
                    );
                }
                b.dot((9.0, 24.0), 4.4, 4.6, CAP);
                let up = if self.snoring { -13.0 } else { 3.0 };
                b.limb((9.0, 31.0), (19.0, 27.0 + up * 0.6), 6.4, 5.4, STEEL);
                b.limb(
                    (19.0, 27.0 + up * 0.6),
                    (25.0, 27.0 + up * 1.5),
                    5.0,
                    5.2,
                    STEEL,
                );
                b.ball((-9.0, 34.0), 8.0, 7.0, mix(STEEL, DARK, 0.12));
                let nod = if self.snoring {
                    -0.2 + 0.07 * snore
                } else {
                    0.02
                };
                b.within((1.0, 38.0), nod, (1.0, 1.0), |b| self.helmet(b, snore));
            },
        );
    }

    fn helmet(&self, b: &mut Brush, snore: f32) {
        b.coat(
            &[
                (-14.0, 0.0),
                (-16.0, 16.0),
                (-10.0, 30.0),
                (4.0, 33.0),
                (15.0, 26.0),
                (17.0, 14.0),
                (22.0, 9.0),
                (13.0, -2.0),
                (0.0, -4.0),
            ],
            STEEL,
        );
        // The visor lifts with each snore.
        let gape = if self.snoring {
            0.18 * snore.max(0.0)
        } else {
            0.0
        };
        b.within((-2.0, 16.0), gape, (1.0, 1.0), |b| {
            b.block(
                &[
                    (0.0, -9.0),
                    (0.0, 7.0),
                    (18.0, 6.0),
                    (25.0, -3.0),
                    (16.0, -10.0),
                ],
                mix(STEEL, CREAM, 0.3),
            );
            b.line(&[(4.0, 2.4), (18.0, 1.6)], 3.0, DARK);
            for x in [7.0, 11.0, 15.0] {
                b.line(&[(x, -3.0), (x + 1.0, -7.0)], 1.5, DARK);
            }
        });
        // A nightcap that has slipped.
        let swing = 5.0 * (self.time * 2.4 + self.turn * TAU).sin();
        b.coat(
            &[
                (-15.0, 20.0),
                (-13.0, 34.0),
                (-22.0 + swing * 0.4, 37.0),
                (-31.0 + swing, 24.0),
                (-22.0, 45.0),
                (-4.0, 48.0),
                (12.0, 37.0),
                (14.0, 25.0),
                (0.0, 29.0),
            ],
            CAP,
        );
        b.line(&[(-12.0, 42.0), (-4.0, 31.0)], 4.0, CREAM);
        b.line(&[(0.0, 45.0), (6.0, 30.0)], 4.0, CREAM);
        b.tube(&[(-16.0, 20.0), (0.0, 28.0), (15.0, 23.0)], 6.0, 6.0, CREAM);
        b.ball((-31.0 + swing, 21.0), 5.6, 5.6, CREAM);
    }
}

/// A bear, with its feet at the origin, held up by one arm.
pub fn teddy(b: &mut Brush) {
    b.limb((-5.0, 8.0), (-11.0, 1.0), 4.6, 4.2, FUR);
    b.limb((5.0, 8.0), (11.0, 1.0), 4.6, 4.2, FUR);
    b.limb((-7.0, 20.0), (-14.0, 13.0), 4.0, 3.6, FUR);
    b.limb((7.0, 20.0), (12.0, 31.0), 4.0, 3.6, FUR);
    b.ball((0.0, 13.0), 9.0, 11.0, FUR);
    b.dot((0.0, 12.0), 5.4, 7.0, hex(0xf0c080));
    for x in [-8.0, 8.0] {
        b.ball((x, 38.0), 4.4, 4.4, FUR);
    }
    b.ball((0.0, 30.0), 10.6, 9.6, FUR);
    b.dot((0.0, 27.0), 5.0, 4.0, hex(0xf0c080));
    b.dot((0.0, 28.6), 2.0, 1.5, DARK);
    b.dot((-4.4, 32.6), 1.5, 1.7, DARK);
    // One eye is a button.
    b.dot((4.4, 32.6), 2.5, 2.5, GOLD);
    b.dot((4.4, 32.6), 1.1, 1.1, DARK);
}
