//! The Petrel: a cranked-wing, twin-tail jump jet with a rust-orange tail band.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{AMBER, INK, PAPER, PAPER_SHADE, RUST, RUST_SHADE, WHITE_HOT};
use crate::shared::ink::{Ink, Place, Shape, fade, hex, mix};

const GLASS: Color = hex(0x2f6f8f);
const STEEL: Color = hex(0x8c8f9c);
const FAR: Color = hex(0xbfae96);

/// How the aircraft is flying, as far as a picture of it needs to know.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    pub pitch: f32,
    pub roll: f32,
    /// 1 with the nozzles pointing down.
    pub hover: f32,
    /// Strength of the jet, 0 to 1.
    pub thrust: f32,
    /// How far the wheels are down, 0 to 1.
    pub wheels: f32,
    pub scorched: bool,
}

pub struct Petrel {
    body: Shape,
    belly: Shape,
    canopy: Shape,
    glint: Shape,
    intake: Shape,
    fin: Shape,
    band: Shape,
    stripe: Shape,
}

impl Default for Petrel {
    fn default() -> Self {
        Self::new()
    }
}

impl Petrel {
    pub fn new() -> Self {
        Self {
            body: Shape::new(&[
                (54., -1.),
                (47., 4.),
                (34., 8.),
                (20., 11.),
                (2., 12.),
                (-18., 10.),
                (-36., 7.),
                (-48., 5.),
                (-50., -2.),
                (-34., -6.),
                (-10., -9.),
                (14., -9.),
                (34., -7.),
                (47., -4.),
            ]),
            belly: Shape::new(&[
                (54., -1.),
                (47., -4.),
                (34., -7.),
                (14., -9.),
                (-10., -9.),
                (-34., -6.),
                (-50., -2.),
                (-49., 1.),
                (-24., -2.),
                (8., -3.),
                (36., -2.),
            ]),
            canopy: Shape::new(&[
                (37., 7.),
                (31., 13.),
                (22., 16.),
                (12., 15.),
                (4., 11.5),
                (20., 10.),
            ]),
            glint: Shape::new(&[(33., 10.), (29., 13.), (22., 15.), (19., 14.4), (27., 11.5)]),
            intake: Shape::new(&[(14., 5.), (8., 6.), (1., 5.), (1., -4.), (9., -4.)]),
            fin: Shape::new(&[
                (-22., 9.),
                (-33., 21.),
                (-39., 33.),
                (-49., 34.),
                (-48., 20.),
                (-47., 5.),
            ]),
            band: Shape::new(&[
                (-30.8, 18.5),
                (-33., 21.),
                (-36.8, 28.5),
                (-48.6, 28.5),
                (-48., 18.5),
            ]),
            stripe: Shape::new(&[(-26., 9.3), (-36., 7.), (-37., -5.4), (-27., -7.)]),
        }
    }

    pub fn draw(&self, ink: &mut Ink, at: Vec2, scale: f32, pose: &Pose, time: f32) {
        let place = Place::new(at).turned(pose.pitch).scaled(scale, scale);
        let keyline = 2.2 * scale;

        // Rolling shows the top or the belly, so the fins lean apart and the wings open.
        let lean = pose.roll * 9.0;
        let far_fin = Place {
            at: place.apply(vec2(8.0, 1.0 - lean.abs() * 0.2)),
            scale: vec2(scale, scale * (0.92 - pose.roll.abs() * 0.15)),
            ..place
        };
        let near_fin = Place {
            scale: vec2(scale, scale * (1.0 - pose.roll.abs() * 0.22)),
            ..place
        };

        self.jets(ink, &place, pose, time);
        if pose.wheels > 0.02 {
            wheels(ink, &place, pose.wheels, scale);
        }

        let far_wing = wing(&place, -0.16 + pose.roll, true);
        ink.stroke(&far_wing, keyline * 2.0, INK, true);
        ink.outline(&self.fin, &far_fin, keyline * 2.0, INK);
        ink.outline(&self.body, &place, keyline * 2.0, INK);
        ink.outline(&self.canopy, &place, keyline * 2.0, INK);
        ink.outline(&self.fin, &near_fin, keyline * 2.0, INK);

        let (light, shade) = if pose.scorched {
            (mix(PAPER, INK, 0.28), mix(PAPER_SHADE, INK, 0.4))
        } else {
            (PAPER, PAPER_SHADE)
        };

        fill(ink, &far_wing, FAR);
        ink.shape(&self.fin, &far_fin, FAR);
        ink.shape(&self.band, &far_fin, RUST_SHADE);
        ink.shape(&self.body, &place, light);
        ink.shape(&self.belly, &place, mix(shade, FAR, 0.5));
        ink.shape(&self.stripe, &place, RUST);
        ink.shape(&self.canopy, &place, GLASS);
        ink.shape(&self.glint, &place, mix(GLASS, WHITE_HOT, 0.7));
        ink.shape(&self.intake, &place, INK);
        ink.shape(&self.fin, &near_fin, light);
        ink.shape(&self.band, &near_fin, RUST);

        let near_wing = wing(&place, 0.24 + pose.roll, false);
        ink.stroke(&near_wing, keyline * 1.6, INK, true);
        fill(ink, &near_wing, mix(light, shade, 0.35));
        let tip = [
            near_wing[2],
            near_wing[3],
            near_wing[4].lerp(near_wing[3], 0.72),
            near_wing[1].lerp(near_wing[2], 0.72),
        ];
        ink.convex(&tip, RUST);
    }

    /// Two swivelling nozzles under the wing, and what comes out of them.
    fn jets(&self, ink: &mut Ink, place: &Place, pose: &Pose, time: f32) {
        let swing = pose.hover * 1.5;
        let back = -Vec2::from_angle(swing);
        let side = back.perp();

        for (i, x) in [-14.0, 6.0].into_iter().enumerate() {
            let root = vec2(x, -7.0);
            let end = root + back * 11.0;
            let flicker = 0.85 + 0.15 * (time * 71.0 + i as f32 * 2.0).sin();
            let length = (12.0 + 34.0 * pose.thrust + 20.0 * pose.hover) * flicker;

            if pose.thrust > 0.01 {
                for (reach, wide, colour) in [(1.0, 5.0, fade(AMBER, 0.75)), (0.6, 3.0, WHITE_HOT)]
                {
                    let flame = [
                        end + side * wide,
                        end + back * length * reach,
                        end - side * wide,
                    ];
                    ink.convex(&flame.map(|p| place.apply(p)), colour);
                }
            }

            let pipe = [
                root + side * 5.5,
                end + side * 4.5,
                end - side * 4.5,
                root - side * 5.5,
            ];
            let pipe = pipe.map(|p| place.apply(p));
            ink.stroke(&pipe, 3.0 * place.scale.y, INK, true);
            ink.convex(&pipe, STEEL);
        }

        // The tailpipe's long flame grows with the throttle.
        let strength = (pose.thrust - 0.35).max(0.0) * (1.0 - pose.hover);
        if strength > 0.0 {
            let flicker = 0.88 + 0.12 * (time * 57.0).sin();
            let length = 95.0 * strength * flicker;
            for (reach, wide, colour) in
                [(1.0, 5.5, RUST), (0.72, 4.0, AMBER), (0.4, 2.4, WHITE_HOT)]
            {
                let flame = [
                    vec2(-48.0, 1.5 + wide),
                    vec2(-52.0 - length * reach * 0.4, 1.5 + wide * 0.8),
                    vec2(-52.0 - length * reach, 1.5),
                    vec2(-52.0 - length * reach * 0.4, 1.5 - wide * 0.8),
                    vec2(-48.0, 1.5 - wide),
                ];
                ink.convex(&flame.map(|p| place.apply(p)), colour);
            }
        }
    }
}

/// The cranked wing seen edge-on, opening as it rolls: root, crank and tip.
fn wing(place: &Place, open: f32, far: bool) -> [Vec2; 6] {
    let reach = open.sin() * if far { -44.0 } else { -50.0 };
    // The inner wing droops and the outer wing rises, which makes the crank.
    let crank = reach * 0.42 - 3.0;
    let tip = reach + 2.0;
    let x = if far { 5.0 } else { 0.0 };

    [
        vec2(x + 15.0, -1.0),
        vec2(x - 3.0, crank),
        vec2(x - 20.0, tip),
        vec2(x - 31.0, tip),
        vec2(x - 25.0, crank),
        vec2(x - 24.0, 0.0),
    ]
    .map(|point| place.apply(point))
}

/// The wing has a hollow at its crank, so it is filled in two halves.
fn fill(ink: &mut Ink, wing: &[Vec2; 6], colour: Color) {
    ink.convex(&[wing[0], wing[1], wing[4], wing[5]], colour);
    ink.convex(&[wing[1], wing[2], wing[3], wing[4]], colour);
}

fn wheels(ink: &mut Ink, place: &Place, down: f32, scale: f32) {
    for x in [-22.0, 28.0] {
        let foot = place.apply(vec2(x, -7.0 - 6.5 * down));
        ink.line(place.apply(vec2(x + 2.0, -5.0)), foot, 2.6 * scale, INK);
        ink.circle(foot, 4.4 * scale, INK);
        ink.circle(foot, 1.8 * scale, STEEL);
    }
}
