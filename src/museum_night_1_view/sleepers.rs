//! What can bump the guard: armour that walks in its sleep, and a goose that never sleeps.
//! Both have a hot edge, which nothing else in the museum has.

use std::f32::consts::TAU;

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::kit::{Brush, CREAM, DARK, P, Paint};
use crate::shared::ink::{Ink, hex, mix};

const STEEL: Color = hex(0xa4bce8);
const FAR_STEEL: Color = hex(0x5c68a8);
const SLIPPER: Color = hex(0xff7cb4);
const BEAK: Color = hex(0xff8420);
/// The edge of whatever costs a torch.
pub const HOT: Color = hex(0xff5038);

/// The stripes of nightcaps.
const STRIPES: [Color; 3] = [hex(0x18c8b8), hex(0xb050e8), hex(0x8cd838)];

/// Draws something with a dark edge, and a hot one outside that.
fn hot(brush: &mut Brush, edge: f32, draw: impl Fn(&mut Brush)) {
    if edge > 0.0 {
        brush.paint = Paint::Edge(edge * 2.3, HOT);
        draw(brush);
        brush.paint = Paint::Whole;
    }
    brush.edged(edge, draw);
}

/// A suit of armour 120 high, which faces right.
#[derive(Debug, Clone, Copy)]
pub struct Sleeper {
    pub time: f32,
    /// How far along its walk it is, in turns. It stands and snores without one.
    pub stride: Option<f32>,
    pub which: usize,
}

impl Sleeper {
    pub fn draw(&self, ink: &mut Ink, at: Vec2, size: Vec2, edge: f32) {
        let mut brush = Brush::new(ink, at, size);
        hot(&mut brush, edge, |brush| self.figure(brush));
        if self.stride.is_none() {
            self.snore(&mut brush);
        }
    }

    fn figure(&self, brush: &mut Brush) {
        let turn = self.stride.unwrap_or(0.0) * TAU;
        let walks = self.stride.is_some();
        let breath = (self.time * 3.4).sin();
        let (near, far): (P, P) = if walks {
            (
                (11.0 * turn.cos(), (8.0 * turn.sin()).max(0.0)),
                (-11.0 * turn.cos(), (-8.0 * turn.sin()).max(0.0)),
            )
        } else {
            ((-8.0, 0.0), (8.0, 0.0))
        };
        self.leg(brush, far, true);
        let up = if walks {
            2.0 * (turn * 2.0).cos().abs()
        } else {
            0.0
        };
        let lean = if walks { 0.0 } else { -0.05 - 0.02 * breath };
        // The arms go in front, as they do on anybody who walks in their sleep.
        let hands: [P; 2] = if walks {
            let swing = 2.5 * turn.sin();
            [(29.0, 74.0 + swing), (31.0, 66.0 - swing)]
        } else {
            [(12.0, 36.0), (-8.0, 34.0)]
        };
        brush.turned((0.0, up), lean, |brush| {
            self.arm(brush, (7.0, 78.0), hands[0], true);
        });
        self.leg(brush, near, false);
        brush.turned((0.0, up), lean, |brush| {
            // A skirt of plates, a round breastplate, and a neck.
            brush.block(
                &[
                    (-13.0, 50.0),
                    (14.0, 50.0),
                    (19.0, 32.0),
                    (0.0, 28.0),
                    (-18.0, 32.0),
                ],
                mix(STEEL, FAR_STEEL, 0.45),
            );
            brush.form(
                &[
                    (-14.0, 48.0),
                    (-19.0, 66.0),
                    (-14.0, 84.0),
                    (3.0, 88.0),
                    (17.0, 82.0),
                    (22.0, 66.0),
                    (15.0, 48.0),
                ],
                STEEL,
            );
            brush.line(
                &[(7.0, 85.0), (12.0, 66.0), (7.0, 49.0)],
                2.0,
                2.0,
                FAR_STEEL,
            );
            brush.mark(
                &[(-15.0, 53.0), (17.0, 53.0), (16.0, 47.0), (-14.0, 47.0)],
                hex(0xe8a83c),
            );
            let nod = if walks {
                0.04 * turn.sin()
            } else {
                -0.26 + 0.07 * breath
            };
            brush.turned((2.0, 84.0), nod, |brush| self.helmet(brush, breath));
            self.arm(brush, (-8.0, 78.0), hands[1], false);
            brush.oval((-8.0, 78.0), 10.0, 9.0, STEEL);
        });
    }

    fn leg(&self, brush: &mut Brush, foot: P, far: bool) {
        let steel = if far { FAR_STEEL } else { STEEL };
        let (x, y) = foot;
        brush.limb((x * 0.3, 38.0), (x * 0.75 + 2.0, y + 22.0), 8.0, 6.5, steel);
        brush.limb((x * 0.75 + 2.0, y + 22.0), (x, y + 8.0), 7.0, 5.5, steel);
        // Fluffy slippers, with ears.
        let fluff = if far {
            mix(SLIPPER, DARK, 0.35)
        } else {
            SLIPPER
        };
        brush.form(
            &[
                (x - 9.0, y),
                (x - 9.0, y + 9.0),
                (x + 4.0, y + 11.0),
                (x + 15.0, y + 8.0),
                (x + 17.0, y),
            ],
            fluff,
        );
        brush.form(
            &[
                (x + 5.0, y + 9.0),
                (x - 3.0, y + 19.0),
                (x + 2.0, y + 21.0),
                (x + 10.0, y + 10.0),
            ],
            fluff,
        );
        brush.dot((x + 13.0, y + 5.0), 1.8, 2.0, DARK);
    }

    fn arm(&self, brush: &mut Brush, shoulder: P, hand: P, far: bool) {
        let steel = if far { FAR_STEEL } else { STEEL };
        let elbow = (
            (shoulder.0 + hand.0) / 2.0 + 1.0,
            (shoulder.1 + hand.1) / 2.0 - 6.0,
        );
        brush.limb(shoulder, elbow, 7.5, 6.0, steel);
        brush.limb(elbow, hand, 6.5, 5.5, steel);
        brush.oval(
            (hand.0 + 3.0, hand.1 - 2.0),
            6.0,
            5.0,
            mix(steel, CREAM, 0.2),
        );
    }

    fn helmet(&self, brush: &mut Brush, breath: f32) {
        brush.form(
            &[
                (-14.0, 0.0),
                (-17.0, 14.0),
                (-12.0, 28.0),
                (4.0, 32.0),
                (17.0, 25.0),
                (22.0, 12.0),
                (14.0, 0.0),
            ],
            STEEL,
        );
        // Behind the slit, two eyes are shut.
        brush.mark(
            &[(2.0, 20.0), (20.0, 18.0), (21.0, 12.0), (2.0, 13.0)],
            DARK,
        );
        for x in [6.0, 14.5] {
            brush.line(&[(x - 3.4, 15.6), (x + 3.4, 15.2)], 2.2, 2.2, hex(0xffe070));
        }
        for x in [6.0, 10.5, 15.0] {
            brush.mark(&[(x, 9.0), (x + 2.0, 9.0), (x + 2.0, 3.0), (x, 3.0)], DARK);
        }
        // The nightcap, whose end swings.
        let paint = STRIPES[self.which % STRIPES.len()];
        let swing = 3.0 * (self.time * 5.0).sin() + breath;
        brush.form(
            &[
                (18.0, 25.0),
                (8.0, 42.0),
                (-12.0, 46.0),
                (-30.0, 30.0 + swing),
                (-24.0, 25.0 + swing),
                (-12.0, 32.0),
                (-15.0, 22.0),
                (0.0, 27.0),
            ],
            paint,
        );
        brush.patch(
            &[(9.0, 41.0), (1.0, 45.5), (-6.0, 27.0), (3.0, 27.5)],
            CREAM,
        );
        brush.patch(
            &[(-13.0, 45.0), (-20.0, 41.0), (-14.0, 31.0), (-10.0, 33.0)],
            CREAM,
        );
        brush.form(
            &[
                (-16.0, 20.0),
                (-16.0, 27.0),
                (0.0, 32.0),
                (19.0, 28.0),
                (19.0, 21.0),
                (0.0, 25.0),
            ],
            CREAM,
        );
        brush.oval((-29.0, 25.0 + swing), 7.0, 7.0, CREAM);
    }

    fn snore(&self, brush: &mut Brush) {
        for k in 0..3 {
            let t = (self.time * 0.7 + k as f32 / 3.0).fract();
            let size = 5.0 + 9.0 * t;
            let (x, y) = (22.0 + 26.0 * t + 4.0 * (t * 9.0).sin(), 108.0 + 34.0 * t);
            let strength = (1.0 - t).min(t * 5.0);
            let paint = Color {
                a: strength,
                ..CREAM
            };
            let wide = 0.24 * size;
            brush.line(
                &[
                    (x - size / 2.0, y + size / 2.0),
                    (x + size / 2.0, y + size / 2.0),
                ],
                wide,
                wide,
                paint,
            );
            brush.line(
                &[
                    (x + size / 2.0, y + size / 2.0),
                    (x - size / 2.0, y - size / 2.0),
                ],
                wide,
                wide,
                paint,
            );
            brush.line(
                &[
                    (x - size / 2.0, y - size / 2.0),
                    (x + size / 2.0, y - size / 2.0),
                ],
                wide,
                wide,
                paint,
            );
        }
    }
}

/// A goose 60 high and 72 long, which goes right. `honks` is how wide its beak is open.
pub fn goose(ink: &mut Ink, at: Vec2, size: Vec2, time: f32, honks: f32, edge: f32) {
    let mut brush = Brush::new(ink, at, size);
    let run = time * 3.4 * TAU;
    hot(&mut brush, edge, |brush| {
        for (turn, far) in [(run + 3.1, true), (run, false)] {
            let (x, y) = (-4.0 + 13.0 * turn.cos(), (9.0 * turn.sin()).max(0.0));
            let paint = if far { mix(BEAK, DARK, 0.35) } else { BEAK };
            brush.tube(
                &[(-4.0, 20.0), (x - 3.0, y + 9.0), (x, y + 3.0)],
                5.0,
                4.0,
                paint,
            );
            brush.block(
                &[
                    (x - 4.0, y),
                    (x - 1.0, y + 5.0),
                    (x + 11.0, y + 1.0),
                    (x + 9.0, y),
                ],
                paint,
            );
        }
        let flap = (time * 26.0).sin();
        wing(
            brush,
            (-6.0, 34.0),
            0.5 + 0.34 * flap,
            mix(CREAM, hex(0x7858b0), 0.45),
        );
        brush.form(
            &[
                (-34.0, 40.0),
                (-26.0, 24.0),
                (-8.0, 14.0),
                (10.0, 17.0),
                (18.0, 28.0),
                (10.0, 38.0),
                (-10.0, 40.0),
                (-24.0, 38.0),
            ],
            CREAM,
        );
        // Neck out, head down: the look of a goose that means it.
        let up = 9.0 * honks;
        brush.tube(
            &[(8.0, 28.0), (17.0, 36.0 + up * 0.5), (26.0, 40.0 + up)],
            15.0,
            11.0,
            CREAM,
        );
        brush.turned((28.0, 42.0 + up), 0.12, |brush| {
            brush.form(
                &[
                    (4.0, -1.0),
                    (6.0, -4.0 - 7.0 * honks),
                    (20.0, -6.0 - 9.0 * honks),
                    (8.0, 1.0),
                ],
                mix(BEAK, DARK, 0.2),
            );
            if honks > 0.2 {
                brush.mark(
                    &[(5.0, 1.0), (15.0, -4.0 * honks), (6.0, -5.0 * honks)],
                    hex(0xd02048),
                );
            }
            brush.oval((0.0, 2.0), 9.5, 8.5, CREAM);
            brush.form(
                &[
                    (6.0, 7.0),
                    (22.0, 0.0 + 3.0 * honks),
                    (20.0, -2.0),
                    (6.0, -2.0),
                ],
                BEAK,
            );
            brush.dot((2.5, 3.0), 3.6, 3.4, hex(0xffd840));
            brush.dot((3.6, 2.6), 1.9, 2.1, DARK);
            brush.line(&[(-4.0, 9.0), (7.0, 4.2)], 3.2, 2.4, DARK);
        });
        wing(brush, (-4.0, 33.0), 0.62 - 0.34 * flap, CREAM);
    });
}

fn wing(brush: &mut Brush, at: P, angle: f32, colour: Color) {
    brush.turned(at, angle, |brush| {
        brush.form(
            &[
                (8.0, 0.0),
                (2.0, 9.0),
                (-14.0, 14.0),
                (-34.0, 12.0),
                (-28.0, 5.0),
                (-32.0, 0.0),
                (-20.0, -3.0),
                (-4.0, -7.0),
            ],
            colour,
        );
        for (from, to) in [((-30.0, 6.0), (-12.0, 5.0)), ((-28.0, 0.5), (-10.0, -0.5))] {
            brush.line(&[from, to], 1.6, 1.0, mix(colour, hex(0x7858b0), 0.5));
        }
    });
}
