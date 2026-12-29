//! The gifts' pictures, the same on a falling gift and beside the court.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{self, NIGHT, STEEL, WHITE};
use crate::brick_bounce::GiftKind;
use crate::shared::ink::{Ink, Shape, fade, mix};

/// Radius of a medal at full size.
pub const MEDAL: f32 = 23.0;

pub struct Pictures {
    bolt: Shape,
}

impl Pictures {
    pub fn new() -> Self {
        let bolt = [
            (0.2, 1.0),
            (-0.55, -0.12),
            (-0.05, -0.12),
            (-0.2, -1.0),
            (0.55, 0.22),
            (0.05, 0.22),
        ];
        Self {
            bolt: Shape::new(&bolt),
        }
    }

    /// A medal with a gift's picture on it. A mixed blessing has a pointed edge.
    pub fn medal(&self, ink: &mut Ink, kind: GiftKind, at: Vec2, size: f32) {
        let colour = palette::of_gift(kind);
        let radius = MEDAL * size;
        if kind == GiftKind::Rush {
            for turn in [0.0, std::f32::consts::FRAC_PI_4] {
                let square = [0.0, 1.0, 2.0, 3.0].map(|k| {
                    at + Vec2::from_angle(turn + k * std::f32::consts::FRAC_PI_2) * radius * 1.22
                });
                ink.convex(&square, colour);
            }
        }
        ink.circle(at + vec2(2.0, 5.0) * size, radius, fade(NIGHT, 0.4));
        ink.circle(at, radius, WHITE);
        ink.circle(at, radius - 2.6 * size, colour);
        ink.circle(
            at + vec2(0.0, 2.0 * size),
            radius - 5.0 * size,
            mix(colour, NIGHT, 0.28),
        );
        self.picture(ink, kind, at, size);
    }

    fn picture(&self, ink: &mut Ink, kind: GiftKind, at: Vec2, size: f32) {
        let spot = |x: f32, y: f32| at + vec2(x, y) * size;
        match kind {
            GiftKind::Wide => {
                bat(ink, spot(0.0, 0.0), 5.6 * size, 4.4 * size);
                for side in [-1.0, 1.0] {
                    ink.convex(
                        &[
                            spot(side * 18.5, 0.0),
                            spot(side * 12.0, -7.5),
                            spot(side * 12.0, 7.5),
                        ],
                        palette::EMBER,
                    );
                }
            }
            GiftKind::Three => {
                for (x, y) in [(0.0, -7.0), (-8.0, 5.5), (8.0, 5.5)] {
                    ink.circle(spot(x, y), 6.4 * size, NIGHT);
                    ink.circle(spot(x, y), 5.2 * size, WHITE);
                }
            }
            GiftKind::Slow => {
                // An hourglass.
                for way in [-1.0, 1.0] {
                    ink.convex(
                        &[
                            spot(-8.5, way * 11.0),
                            spot(8.5, way * 11.0),
                            spot(1.2, 0.0),
                            spot(-1.2, 0.0),
                        ],
                        WHITE,
                    );
                    let (from, to) = (spot(-10.0, way * 11.5), spot(10.0, way * 11.5));
                    ink.line(from, to, 3.4 * size, NIGHT);
                }
                let sand = palette::of_gift(GiftKind::Rush);
                ink.convex(&[spot(-5.0, 9.4), spot(5.0, 9.4), spot(0.0, 3.6)], sand);
            }
            GiftKind::Magnet => {
                // A horseshoe with steel tips.
                let arc = |from: usize, to: usize| -> Vec<Vec2> {
                    (from..=to)
                        .map(|k| {
                            let turn = Vec2::from_angle(k as f32 / 10.0 * std::f32::consts::PI);
                            spot(turn.x * 8.0, turn.y * 8.0 + 1.0)
                        })
                        .collect()
                };
                let mut shoe = arc(0, 10);
                shoe.insert(0, spot(8.0, -10.0));
                shoe.push(spot(-8.0, -10.0));
                ink.stroke(&shoe, 7.4 * size, NIGHT, false);
                ink.stroke(&shoe, 5.4 * size, WHITE, false);
                for x in [-8.0, 8.0] {
                    ink.line(spot(x, -11.0), spot(x, -6.0), 6.4 * size, STEEL);
                }
            }
            GiftKind::Net => {
                // A ball kept up by a net stretched from side to side.
                let knots = |down: f32| {
                    [-15.0, -7.5, 0.0, 7.5, 15.0].map(|across| spot(across * 0.95, down))
                };
                let (upper, lower) = (knots(3.5), knots(11.0));
                for k in 0..4 {
                    ink.line(upper[k], lower[k + 1], 1.6 * size, WHITE);
                    ink.line(lower[k], upper[k + 1], 1.6 * size, WHITE);
                }
                ink.stroke(&upper, 2.8 * size, WHITE, false);
                ink.stroke(&lower, 2.8 * size, WHITE, false);
                ink.circle(spot(0.0, -8.0), 5.6 * size, WHITE);
                for side in [-1.0, 1.0] {
                    let arrow = [(6.0, -5.0), (10.0, -10.0), (14.0, -5.0)]
                        .map(|(x, y)| spot(side * x - side * 0.5, y));
                    ink.stroke(&arrow, 2.6 * size, palette::EMBER, false);
                }
            }
            GiftKind::Rush => {
                let place = crate::shared::ink::Place::new(at).scaled(14.0 * size, 14.0 * size);
                ink.outline(&self.bolt, &place, 3.0 * size, NIGHT);
                ink.shape(&self.bolt, &place, palette::EMBER);
            }
        }
    }
}

/// A tiny bat.
fn bat(ink: &mut Ink, at: Vec2, half: f32, tall: f32) {
    let colour: Color = WHITE;
    ink.line(
        at - vec2(half, 0.0),
        at + vec2(half, 0.0),
        tall * 2.0,
        colour,
    );
    ink.circle(at - vec2(half, 0.0), tall, colour);
    ink.circle(at + vec2(half, 0.0), tall, colour);
}
