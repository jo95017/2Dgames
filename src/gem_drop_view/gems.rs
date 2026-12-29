//! Cut gems, the special ones, and the key. Each colour has its own outline, so that
//! colour is never the only way to tell two gems apart.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, NIGHT, Tones, WHITE, tones};
use crate::gem_drop::board::{Colour, Kind, Line};
use crate::shared::ink::{Ink, Place, Shape, fade, mix};

/// Where the light comes from: above, and a little to the left.
const LIGHT: Vec2 = Vec2::new(-0.5, -0.86);

/// One flat face of a gem, within a circle of radius 1. y points down.
struct Facet {
    points: Vec<Vec2>,
    colour: Color,
    /// Turns the twinkle of each face to its own time.
    phase: f32,
}

struct Cut {
    outline: Shape,
    facets: Vec<Facet>,
    /// The flat top, which reflects the light.
    table: Vec<Vec2>,
    tones: Tones,
}

/// How to place a gem.
#[derive(Clone, Copy)]
pub struct Pose {
    pub at: Vec2,
    pub radius: f32,
    /// Squash and stretch.
    pub stretch: Vec2,
    pub turn: f32,
    /// How far it has turned to white light, from 0 to 1.
    pub flare: f32,
}

impl Pose {
    pub fn new(at: Vec2, radius: f32) -> Self {
        Self {
            at,
            radius,
            stretch: Vec2::ONE,
            turn: 0.0,
            flare: 0.0,
        }
    }

    pub fn turned(self, turn: f32) -> Self {
        Self { turn, ..self }
    }

    fn apply(&self, point: Vec2) -> Vec2 {
        self.at + Vec2::from_angle(self.turn).rotate(point * self.stretch) * self.radius
    }
}

pub struct Gems {
    cuts: Vec<Cut>,
    prism: Vec<Facet>,
    heart: Shape,
}

impl Gems {
    pub fn new() -> Self {
        Self {
            cuts: Colour::ALL.into_iter().map(Cut::new).collect(),
            prism: prism(),
            heart: heart(),
        }
    }

    pub fn draw(&self, ink: &mut Ink, kind: Kind, pose: &Pose, time: f32, seed: u32) {
        let phase = seed as f32 * 1.7;
        match kind {
            Kind::Gem(colour) => self.gem(ink, colour, pose, time + phase),
            Kind::Beam(colour, line) => {
                self.gem(ink, colour, pose, time + phase);
                beam(ink, pose, line, time);
            }
            Kind::Burst(colour) => {
                spikes(ink, pose, tones(colour)[3], time);
                let inner = Pose {
                    radius: pose.radius * 0.84,
                    ..*pose
                };
                self.gem(ink, colour, &inner, time + phase);
                sparkle(
                    ink,
                    pose.at,
                    pose.radius * (0.55 + 0.08 * (time * 5.0).sin()),
                    WHITE,
                );
            }
            Kind::Prism => self.draw_prism(ink, pose, time),
            Kind::Key => key(ink, pose, time),
        }
    }

    pub fn gem(&self, ink: &mut Ink, colour: Colour, pose: &Pose, time: f32) {
        let cut = &self.cuts[colour as usize];
        let shadow = Pose {
            at: pose.at + vec2(0.0, pose.radius * 0.16),
            ..*pose
        };
        let place = |pose: &Pose, size: f32| {
            Place::new(pose.at).turned(-pose.turn).scaled(
                pose.radius * pose.stretch.x * size,
                pose.radius * pose.stretch.y * size,
            )
        };
        ink.shape(&cut.outline, &place(&shadow, 1.05), fade(NIGHT, 0.45));
        let edge = mix(mix(cut.tones[0], NIGHT, 0.35), WHITE, pose.flare);
        ink.shape(&cut.outline, &place(pose, 1.08), edge);

        for facet in &cut.facets {
            let twinkle = (time * 1.1 + facet.phase).sin().max(0.0).powi(16) * 0.55;
            let colour = mix(facet.colour, cut.tones[4], twinkle.max(pose.flare));
            fill(ink, &facet.points, pose, colour);
        }

        if !cut.table.is_empty() {
            let points: Vec<Vec2> = cut.table.iter().map(|&p| pose.apply(p)).collect();
            let reach = pose.radius * 0.5;
            let top = mix(cut.tones[3], WHITE, 0.15 + 0.85 * pose.flare);
            let bottom = mix(cut.tones[1], cut.tones[2], 0.7);
            ink.convex_blend(
                &points,
                (pose.at.y - reach, top),
                (pose.at.y + reach, mix(bottom, WHITE, pose.flare)),
            );
        }
        // A hard glint near the light, and a soft one where the light leaves.
        let glint = [(-0.42, -0.36), (-0.12, -0.44), (-0.2, -0.3), (-0.4, -0.18)];
        let glint = glint.map(|(x, y)| pose.apply(vec2(x, y)));
        ink.convex(&glint, fade(WHITE, 0.85));
    }

    fn draw_prism(&self, ink: &mut Ink, pose: &Pose, time: f32) {
        let turned = Pose {
            turn: pose.turn + time * 0.6,
            ..*pose
        };
        let shadow = pose.at + vec2(0.0, pose.radius * 0.16);
        ink.circle(shadow, pose.radius * 1.02, fade(NIGHT, 0.45));
        ink.circle(pose.at, pose.radius * 1.08, WHITE);
        for facet in &self.prism {
            let shine = (time * 2.0 + facet.phase).sin().max(0.0).powi(6) * 0.5;
            let colour = mix(facet.colour, WHITE, shine.max(pose.flare));
            fill(ink, &facet.points, &turned, colour);
        }
        let core = pose.radius * (0.62 + 0.08 * (time * 4.0).sin());
        sparkle(ink, pose.at, core, WHITE);
    }

    /// A heart cut from ruby, or an empty setting for one that is lost.
    pub fn heart(&self, ink: &mut Ink, at: Vec2, size: f32, full: bool) {
        let place = Place::new(at).scaled(size, size);
        let red = tones(Colour::Ruby);
        ink.shape(
            &self.heart,
            &place.scaled(size * 1.18, size * 1.18),
            GOLD_DARK,
        );
        if !full {
            ink.shape(&self.heart, &place, mix(NIGHT, red[0], 0.4));
            return;
        }
        ink.shape(&self.heart, &place, red[2]);
        let point = |x: f32, y: f32| at + vec2(x, y) * size;
        let left = [
            point(-0.75, -0.35),
            point(-0.35, -0.6),
            point(0.0, -0.2),
            point(0.0, 0.75),
        ];
        ink.convex(&left, red[3]);
        let low = [point(0.0, -0.2), point(0.85, -0.2), point(0.0, 0.85)];
        ink.convex(&low, red[1]);
        let glint = [point(-0.6, -0.42), point(-0.36, -0.52), point(-0.28, -0.3)];
        ink.convex(&glint, red[4]);
    }
}

impl Cut {
    fn new(colour: Colour) -> Self {
        let tones = tones(colour);
        let rim = rim(colour);
        let facets = if colour == Colour::Amethyst {
            star_facets(&rim, &tones)
        } else {
            brilliant_facets(&rim, &tones)
        };
        let table = if colour == Colour::Amethyst {
            Vec::new()
        } else {
            rim.iter().map(|&point| tabled(point)).collect()
        };
        // Shapes are placed with y up.
        let outline: Vec<(f32, f32)> = rim.iter().map(|p| (p.x, -p.y)).collect();
        Self {
            outline: Shape::new(&outline),
            facets,
            table,
            tones,
        }
    }
}

/// A point of the outline brought in to the flat top.
fn tabled(point: Vec2) -> Vec2 {
    point * 0.54 + vec2(0.0, -0.03)
}

/// The outline of each colour of gem.
fn rim(colour: Colour) -> Vec<Vec2> {
    let ring = |count: usize, radius: f32, start: f32| {
        (0..count)
            .map(|i| Vec2::from_angle(start + i as f32 / count as f32 * TAU) * radius)
            .collect::<Vec<_>>()
    };
    let list = |points: &[(f32, f32)]| points.iter().map(|&(x, y)| vec2(x, y)).collect();
    match colour {
        Colour::Ruby => ring(10, 0.96, PI / 10.0),
        // A tall emerald cut.
        Colour::Emerald => list(&[
            (-0.42, -1.0),
            (0.42, -1.0),
            (0.74, -0.68),
            (0.74, 0.68),
            (0.42, 1.0),
            (-0.42, 1.0),
            (-0.74, 0.68),
            (-0.74, -0.68),
        ]),
        // A drop.
        Colour::Sapphire => list(&[
            (0.0, -1.1),
            (0.42, -0.42),
            (0.76, 0.2),
            (0.7, 0.62),
            (0.36, 0.94),
            (-0.36, 0.94),
            (-0.7, 0.62),
            (-0.76, 0.2),
            (-0.42, -0.42),
        ]),
        // A triangle with its corners cut.
        Colour::Topaz => list(&[
            (-0.14, -0.98),
            (0.14, -0.98),
            (1.04, 0.56),
            (0.9, 0.8),
            (-0.9, 0.8),
            (-1.04, 0.56),
        ]),
        Colour::Amethyst => (0..10)
            .map(|i| {
                let radius = if i % 2 == 0 { 1.12 } else { 0.58 };
                Vec2::from_angle(i as f32 / 10.0 * TAU - PI / 2.0) * radius + vec2(0.0, 0.05)
            })
            .collect(),
        // A lozenge.
        Colour::Diamond => list(&[
            (0.0, -1.08),
            (0.5, -0.5),
            (0.98, 0.0),
            (0.5, 0.5),
            (0.0, 1.08),
            (-0.5, 0.5),
            (-0.98, 0.0),
            (-0.5, -0.5),
        ]),
    }
}

/// How brightly a face shines: those turned to the light most, and those far from it a
/// little, where the light comes out again.
fn shade(middle: Vec2, tones: &Tones, step: usize) -> Color {
    let facing = middle.normalize_or_zero().dot(LIGHT.normalize());
    let level = 1.5 + 1.35 * facing + if step.is_multiple_of(2) { 0.38 } else { -0.38 };
    let level = if facing < -0.75 { level + 0.9 } else { level };
    let level = level.clamp(0.25, 3.4);
    let low = level as usize;
    mix(tones[low], tones[low + 1], level - low as f32)
}

fn facet(points: Vec<Vec2>, tones: &Tones, step: usize) -> Facet {
    let middle = points.iter().sum::<Vec2>() / points.len() as f32;
    Facet {
        colour: shade(middle, tones, step),
        points,
        phase: step as f32 * 2.4,
    }
}

/// Kites from each corner and triangles from each side, as on a brilliant.
fn brilliant_facets(rim: &[Vec2], tones: &Tones) -> Vec<Facet> {
    let count = rim.len();
    let middle = |i: usize| (rim[i % count] + rim[(i + 1) % count]) / 2.0;
    let mut facets = Vec::with_capacity(count * 2);
    for i in 0..count {
        let next = (i + 1) % count;
        let kite = vec![rim[i], middle(i), tabled(rim[i]), middle(i + count - 1)];
        facets.push(facet(kite, tones, i * 2));
        let side = vec![middle(i), tabled(rim[next]), tabled(rim[i])];
        facets.push(facet(side, tones, i * 2 + 1));
    }
    facets
}

/// Two faces to each arm of a star, one lit and one not.
fn star_facets(rim: &[Vec2], tones: &Tones) -> Vec<Facet> {
    let count = rim.len();
    let heart = vec2(0.0, 0.05);
    (0..count)
        .map(|i| facet(vec![heart, rim[i], rim[(i + 1) % count]], tones, i))
        .collect()
}

fn prism() -> Vec<Facet> {
    let wedge = |i: usize, inner: f32, outer: f32, tone: usize| {
        let turn = |k: usize| Vec2::from_angle(k as f32 / 12.0 * TAU);
        let points = vec![
            turn(i) * inner,
            turn(i) * outer,
            turn(i + 1) * outer,
            turn(i + 1) * inner,
        ];
        let colours = [
            Colour::Ruby,
            Colour::Topaz,
            Colour::Emerald,
            Colour::Diamond,
            Colour::Sapphire,
            Colour::Amethyst,
        ];
        Facet {
            points,
            colour: tones(colours[i / 2])[tone + (i % 2)],
            phase: i as f32 * 1.9,
        }
    };
    (0..12)
        .flat_map(|i| [wedge(i, 0.5, 0.96, 2), wedge(i, 0.02, 0.5, 3)])
        .collect()
}

fn heart() -> Shape {
    let points: Vec<(f32, f32)> = (0..22)
        .map(|i| {
            let t = i as f32 / 22.0 * TAU;
            let x = t.sin().powi(3);
            let y =
                (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())
                    / 16.0;
            (x, y)
        })
        .collect();
    Shape::new(&points)
}

fn fill(ink: &mut Ink, points: &[Vec2], pose: &Pose, colour: Color) {
    let mut placed = [Vec2::ZERO; 4];
    let count = points.len().min(4);
    for (to, &from) in placed.iter_mut().zip(points) {
        *to = pose.apply(from);
    }
    ink.convex(&placed[..count], colour);
}

/// A four-pointed glint.
pub fn sparkle(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    for turn in [0.0, PI / 2.0] {
        let along = Vec2::from_angle(turn) * size;
        let across = along.perp() * 0.13;
        ink.convex(&[at - along, at + across, at + along, at - across], colour);
    }
}

/// A bright bar with an arrow at each end, the way the beam will go.
fn beam(ink: &mut Ink, pose: &Pose, line: Line, time: f32) {
    let along = match line {
        Line::Across => vec2(1.0, 0.0),
        Line::Down => vec2(0.0, 1.0),
    } * pose.radius
        * pose.stretch;
    let side = along.perp();
    let push = 1.0 + 0.07 * (time * 6.0).sin();
    ink.line(
        pose.at - along * 0.9,
        pose.at + along * 0.9,
        pose.radius * 0.36,
        NIGHT,
    );
    ink.line(
        pose.at - along * 0.86,
        pose.at + along * 0.86,
        pose.radius * 0.2,
        WHITE,
    );
    for way in [-1.0, 1.0] {
        let tip = pose.at + along * way * 1.2 * push;
        let back = pose.at + along * way * 0.7 * push;
        for (size, colour) in [(0.52, NIGHT), (0.36, WHITE)] {
            let grow = along * way * (size - 0.36);
            ink.convex(
                &[
                    tip + grow,
                    back - side * size - grow * 0.4,
                    back + side * size - grow * 0.4,
                ],
                colour,
            );
        }
    }
}

/// Golden points all round, turning slowly.
fn spikes(ink: &mut Ink, pose: &Pose, colour: Color, time: f32) {
    const COUNT: usize = 8;
    let reach = 1.24 + 0.06 * (time * 5.0).sin();
    for i in 0..COUNT {
        let turn = Vec2::from_angle(i as f32 / COUNT as f32 * TAU + time * 0.5);
        let side = turn.perp() * pose.radius * 0.3;
        let at = |far: f32| pose.at + turn * pose.radius * far;
        ink.convex(
            &[
                at(0.5) + side * 1.25,
                at(reach + 0.1),
                at(0.5) - side * 1.25,
            ],
            NIGHT,
        );
        ink.convex(
            &[at(0.5) + side, at(reach), at(0.5) - side],
            mix(GOLD_PALE, colour, 0.3),
        );
    }
}

/// A golden key, teeth down.
pub fn key(ink: &mut Ink, pose: &Pose, time: f32) {
    let sway = Pose {
        turn: pose.turn + 0.08 * (time * 1.6).sin(),
        ..*pose
    };
    let at = |x: f32, y: f32| sway.apply(vec2(x, y));
    let size = pose.radius;
    let passes = [
        (NIGHT, 0.2, vec2(0.0, 0.05)),
        (GOLD_DEEP, 0.1, vec2(0.0, 0.0)),
        (GOLD, 0.0, vec2(0.0, 0.0)),
    ];
    for (colour, grow, off) in passes {
        let at = |x: f32, y: f32| at(x + off.x, y + off.y);
        let width = |w: f32| (w + grow) * size;
        ink.ring(at(0.0, -0.56), size * 0.34, width(0.22), colour);
        ink.line(
            at(0.0, -0.22),
            at(0.0, 0.94 + grow * 0.5),
            width(0.22),
            colour,
        );
        ink.line(
            at(0.0 - grow * 0.5, 0.52),
            at(0.4 + grow * 0.5, 0.52),
            width(0.19),
            colour,
        );
        ink.line(
            at(0.0 - grow * 0.5, 0.83),
            at(0.5 + grow * 0.5, 0.83),
            width(0.19),
            colour,
        );
        ink.line(
            at(-0.24 - grow * 0.5, -0.12),
            at(0.24 + grow * 0.5, -0.12),
            width(0.14),
            colour,
        );
    }
    ink.line(at(-0.05, -0.18), at(-0.05, 0.86), size * 0.06, GOLD_PALE);
    ink.circle(at(0.0, -0.56), size * 0.13, tones(Colour::Ruby)[2]);
    sparkle(
        ink,
        at(-0.24, -0.8),
        size * 0.34 * (time * 2.2).sin().max(0.0),
        WHITE,
    );
}
