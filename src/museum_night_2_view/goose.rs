//! The goose. It wears a museum lanyard, and it means it.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DANGER, DARK, GOLD, brush};
use crate::shared::ink::{Ink, hex};

const WHITE: Color = hex(0xfdf8ff);
const BILL: Color = hex(0xff8a18);

/// How tall the drawing is.
const TALL: f32 = 64.0;

#[derive(Debug, Clone, Copy)]
pub struct Goose {
    pub facing: f32,
    pub time: f32,
    /// How far its bill is open, from 0 to 1.
    pub honk: f32,
    /// Standing still, but no calmer.
    pub stands: bool,
}

impl Goose {
    pub fn draw(&self, ink: &mut Ink, at: Vec2, tall: f32) {
        brush(ink, at, tall / TALL)
            .facing(self.facing)
            .outlined(&[(2.6, DANGER), (1.2, DARK)], |b| self.figure(b));
    }

    fn figure(&self, b: &mut Brush) {
        let time = self.time;
        let flap = (time * if self.stands { 7.0 } else { 30.0 }).sin();
        let run = time * 26.0;
        for (k, x) in [-6.0, 5.0].into_iter().enumerate() {
            let (dx, dy) = if self.stands {
                (0.0, 0.0)
            } else {
                let angle = run + k as f32 * std::f32::consts::PI;
                (9.0 * angle.cos(), 5.0 * angle.sin().max(0.0))
            };
            b.limb((x, 14.0), (x + dx, 3.0 + dy), 2.2, 2.0, BILL);
            b.block(
                &[
                    (x + dx - 3.0, dy),
                    (x + dx - 1.0, dy + 4.0),
                    (x + dx + 8.0, dy),
                ],
                BILL,
            );
        }
        b.coat(
            &[
                (-38.0, 30.0),
                (-22.0, 31.0),
                (-4.0, 34.0),
                (14.0, 31.0),
                (20.0, 22.0),
                (12.0, 11.0),
                (-6.0, 8.0),
                (-22.0, 14.0),
            ],
            WHITE,
        );
        // Out in front, as a goose that has made up its mind.
        let (hx, hy) = if self.stands {
            (20.0, 56.0)
        } else {
            (31.0, 40.0)
        };
        b.tube(
            &[
                (10.0, 22.0),
                (18.0, (22.0 + hy) / 2.0 + 2.0),
                (hx - 3.0, hy),
            ],
            13.0,
            9.0,
            WHITE,
        );
        b.within((-4.0, 25.0), 0.5 + 0.5 * flap, (1.0, 1.0), |b| {
            b.coat(
                &[
                    (6.0, -4.0),
                    (4.0, 7.0),
                    (-14.0, 16.0),
                    (-34.0, 18.0),
                    (-26.0, 9.0),
                    (-30.0, 6.0),
                    (-18.0, 0.0),
                    (-8.0, -7.0),
                ],
                WHITE,
            );
            b.line(&[(-26.0, 9.0), (-6.0, 3.0)], 1.8, hex(0xa890c8));
            b.line(&[(-20.0, 1.0), (-6.0, -2.0)], 1.8, hex(0xa890c8));
        });
        self.lanyard(b, flap);
        b.within(
            (hx, hy),
            if self.stands { -0.1 } else { 0.1 * flap },
            (1.0, 1.0),
            |b| {
                b.ball((0.0, 1.0), 9.0, 7.6, WHITE);
                let gape = 0.1 + 0.42 * self.honk;
                b.within((6.0, 0.0), -gape, (1.0, 1.0), |b| {
                    b.block(
                        &[(-2.0, 1.0), (-2.0, -4.0), (15.0, -2.0), (14.0, 1.0)],
                        BILL,
                    );
                    b.mark(&[(0.0, 0.4), (12.0, 0.4), (8.0, -1.4)], hex(0xd01848));
                });
                b.within((6.0, 0.0), gape, (1.0, 1.0), |b| {
                    b.block(&[(-2.0, -1.0), (-2.0, 6.0), (8.0, 4.0), (16.0, 0.0)], BILL);
                });
                b.dot((2.4, 3.0), 3.2, 3.2, DANGER);
                b.dot((3.0, 2.8), 1.7, 1.9, DARK);
                // A brow, of a sort that geese do not have and this one does.
                b.line(&[(-3.4, 8.4), (6.4, 4.4)], 2.8, DARK);
            },
        );
    }

    fn lanyard(&self, b: &mut Brush, flap: f32) {
        let swing = if self.stands { 0.0 } else { -12.0 + 3.0 * flap };
        b.line(
            &[(11.0, 34.0), (18.0, 27.0), (21.0 + swing * 0.3, 21.0)],
            2.4,
            hex(0x2468e8),
        );
        b.within((21.0 + swing * 0.3, 20.0), swing * 0.05, (1.0, 1.0), |b| {
            b.block(
                &[(-5.0, 0.0), (5.0, 0.0), (5.0, -13.0), (-5.0, -13.0)],
                CREAM,
            );
            b.mark(
                &[(-5.0, 0.0), (5.0, 0.0), (5.0, -3.0), (-5.0, -3.0)],
                hex(0x2468e8),
            );
            // Its photograph is also cross.
            b.dot((0.0, -6.6), 2.6, 2.4, GOLD);
            b.line(&[(-2.0, -5.0), (2.0, -6.0)], 1.0, DARK);
        });
    }
}
