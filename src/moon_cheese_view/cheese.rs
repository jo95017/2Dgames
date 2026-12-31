//! Lumps of cheese, cut like jewels so that the low sun catches them, and the crumbs.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::lands::{Kind, Land, brush};
use crate::moon_cheese::Size;
use crate::shared::ink::{Ink, Place, Shape, fade, hex, mix};
use crate::shared::model::{Lamp, Tones};
use crate::shared::nest::Nest;
use crate::shared::poster::{GOLD, SOOT, WHITE};
use crate::shared::random::hash;

/// How much of a lump its flat face takes up.
const FACE: f32 = 0.68;

/// A lump as it is at one moment.
#[derive(Debug, Clone, Copy)]
pub struct Cut {
    pub at: Vec2,
    pub radius: f32,
    pub size: Size,
    pub angle: f32,
    pub id: u32,
}

/// A corner of the outline, and the place on the face that it slopes up to.
#[derive(Debug, Clone, Copy)]
struct Corner {
    rim: Vec2,
    face: Vec2,
    waxed: bool,
}

struct Solid {
    corners: Vec<Corner>,
    face: Vec<Vec2>,
}

impl Cut {
    fn chance(&self, k: i64) -> f32 {
        hash(900 + u64::from(self.id), k)
    }

    fn on(&self, turn: f32, far: f32) -> Vec2 {
        self.at + Vec2::from_angle(self.angle + turn) * far * self.radius
    }

    fn solid(&self, kind: Kind) -> Solid {
        let count = match self.size {
            Size::Big => 11,
            Size::Middling => 9,
            Size::Small => 7,
        };
        // Wedges, blocks and plain lumps.
        let sides = [3.0, 4.0, 2.0, 5.0][self.id as usize % 4];
        let bulge = if self.size == Size::Small {
            0.05
        } else {
            0.085
        };
        let off = Vec2::from_angle(self.angle + self.chance(1) * TAU) * 0.07 * self.radius;
        let spots: Vec<(Vec2, Vec2)> = (0..count)
            .map(|k| {
                let turn = (k as f32 + 0.6 * (self.chance(10 + k) - 0.5)) / count as f32 * TAU;
                let far = 0.97
                    + bulge * (turn * sides + self.chance(2) * TAU).cos()
                    + 0.07 * (self.chance(40 + k) - 0.5);
                let rim = self.on(turn, far);
                (rim, self.at + (rim - self.at) * FACE + off)
            })
            .collect();

        let bites: &[i64] = match (kind, self.size) {
            (_, Size::Small) => &[],
            (Kind::Emmental, Size::Big) => &[1, 4, 8],
            (Kind::Emmental, _) => &[2, 6],
            (Kind::Golden | Kind::Edam | Kind::Brie, _) => &[],
            (_, Size::Big) => &[3],
            _ => &[],
        };
        // The rind goes some of the way round. The rest was cut with a knife.
        let share = match kind {
            Kind::Emmental => 0.45,
            Kind::Stilton => 0.55,
            Kind::Cheddar => 0.4,
            _ => 0.72,
        };
        let waxed = |k: i64| (k as f32) < count as f32 * share;
        let mut corners = Vec::new();
        for k in 0..count {
            let (rim, face) = spots[k as usize];
            let (next, beyond) = spots[(k + 1) as usize % spots.len()];
            corners.push(Corner {
                rim,
                face,
                waxed: waxed(k),
            });
            if bites.contains(&k) {
                let along = (next - rim).normalize_or_zero();
                let wide = ((next - rim).length() * 0.42).min(self.radius * 0.2);
                let middle = (rim + next) / 2.0;
                let inward = (self.at - middle).normalize_or_zero();
                for step in 0..=4 {
                    let turn = PI * step as f32 / 4.0;
                    let at = middle - along * wide * turn.cos() + inward * wide * turn.sin();
                    let t = 0.5 - 0.5 * wide / (next - rim).length().max(1.0) * 2.0 * turn.cos();
                    corners.push(Corner {
                        rim: at,
                        face: face.lerp(beyond, t),
                        waxed: false,
                    });
                }
            }
        }
        Solid {
            corners,
            face: spots.into_iter().map(|(_, face)| face).collect(),
        }
    }

    /// Draws it in the light of its world. Nothing of its light turns with it.
    pub fn draw(&self, ink: &mut Ink, land: &Land, lamp: &Lamp) {
        let solid = self.solid(land.kind);
        let rim: Vec<Vec2> = solid.corners.iter().map(|corner| corner.rim).collect();
        let flesh = lamp.tones(land.flesh);
        let rind = lamp.tones(land.rind);

        // Whatever can hurt has a dark edge, and whatever is a friend has a pale one.
        ink.stroke(&rim, 6.5, SOOT, true);
        let spots: Vec<(f32, f32)> = rim.iter().map(|at| (at.x, at.y)).collect();
        let flat = Place::new(Vec2::ZERO).scaled(1.0, -1.0);
        ink.shape(&Shape::new(&spots), &flat, flesh.shade);

        let count = solid.corners.len();
        for k in 0..count {
            let (a, b) = (solid.corners[k], solid.corners[(k + 1) % count]);
            // The corners go clockwise on the screen.
            let out = -(b.rim - a.rim).normalize_or_zero().perp();
            let tones = if a.waxed { &rind } else { &flesh };
            let facing = out.dot(lamp.way);
            ink.convex(&[a.rim, b.rim, b.face, a.face], plane(tones, facing));
        }

        let small = self.size == Size::Small;
        ink.convex(&solid.face, face(&flesh));
        if land.kind == Kind::Golden {
            self.gem(ink, &solid.face, &flesh, lamp);
        } else {
            ink.facet(
                &solid.face,
                -lamp.way,
                0.3,
                f32::MAX,
                mix(flesh.base, flesh.shade, 0.45),
            );
            ink.facet(&solid.face, lamp.way, 0.3, f32::MAX, flesh.light);
            if !small {
                ink.facet(&solid.face, lamp.way, 0.3, 2.4, flesh.rim);
            }
        }
        self.marks(ink, land, lamp, &flesh);
    }

    /// What tells one cheese from another.
    fn marks(&self, ink: &mut Ink, land: &Land, lamp: &Lamp, flesh: &Tones) {
        let scale = match self.size {
            Size::Big => 1.0,
            Size::Middling => 1.1,
            Size::Small => 1.35,
        };
        let some = |big: i64, middling: i64, small: i64| match self.size {
            Size::Big => big,
            Size::Middling => middling,
            Size::Small => small,
        };
        match land.kind {
            Kind::Emmental => {
                let count = some(5, 3, 2);
                self.hole(ink, land, lamp, 0.0, 0.05, 0.17 * scale);
                for k in 0..count {
                    let turn = (k as f32 + 0.5 * self.chance(60 + k)) / count as f32 * TAU;
                    let wide = (0.09 + 0.07 * self.chance(70 + k)) * scale;
                    self.hole(ink, land, lamp, turn, 0.43, wide);
                }
            }
            Kind::Edam => {
                for k in 0..some(6, 4, 2) {
                    let turn = k as f32 * 2.4 + self.chance(60 + k);
                    let far = 0.14 + 0.3 * self.chance(70 + k);
                    self.hole(ink, land, lamp, turn, far, 0.055 * scale);
                }
            }
            Kind::Stilton => {
                // Marbling, from one side to the other.
                for k in 0..some(3, 2, 2) {
                    let turn = k as f32 * 1.15 + 0.5 * self.chance(60 + k);
                    let bend = |j: i64| 1.1 * (self.chance(70 + k * 5 + j) - 0.5);
                    let aside = 0.3 * (k as f32 - 1.0);
                    let vein = [
                        self.on(turn + 0.15 * bend(0), 0.6),
                        self.on(turn + bend(1), 0.36),
                        self.on(turn + 1.57, aside),
                        self.on(turn + PI + bend(2), 0.3),
                        self.on(turn + PI + 0.3 * bend(3), 0.58),
                    ];
                    let wide = self.radius * 0.09 * scale;
                    ink.ribbon(&vein, |j| (wide * [0.4, 1.1, 0.6, 1.2, 0.3][j], land.mark));
                }
            }
            Kind::Brie => {
                // It is running, a little, and always downhill.
                let foot = self.at + vec2(0.0, self.radius * 0.3);
                for (x, long) in [(-0.3, 0.3), (0.02, 0.5), (0.28, 0.22)] {
                    if self.size == Size::Small && x != 0.02 {
                        continue;
                    }
                    let from = foot + vec2(x * self.radius, 0.0);
                    let to = from + vec2(0.0, long * self.radius);
                    ink.line(from, to, self.radius * 0.17, land.mark);
                    ink.circle(to, self.radius * 0.11, land.mark);
                    let lit = vec2(-self.radius * 0.03, 0.0);
                    ink.line(from + lit, to + lit, self.radius * 0.05, flesh.rim);
                }
                for k in 0..some(4, 2, 0) {
                    let at = self.on(k as f32 * 1.7 + self.chance(60), 0.2 + 0.05 * k as f32);
                    ink.ellipse(at, vec2(0.06, 0.035) * self.radius, land.mark);
                }
            }
            Kind::Cheddar => {
                for k in 0..some(3, 2, 1) {
                    let turn = k as f32 * 2.1 + self.chance(60 + k);
                    let crack = [
                        self.on(turn, 0.6),
                        self.on(turn + 0.35, 0.36),
                        self.on(turn - 0.1, 0.22),
                    ];
                    let wide = self.radius * 0.06 * scale;
                    ink.ribbon(&crack, |j| (wide * [1.0, 0.8, 0.2][j], land.mark));
                    // Where a piece has crumbled off, a new face shows.
                    let chip = [
                        self.on(turn + 1.0, 0.5),
                        self.on(turn + 1.5, 0.42),
                        self.on(turn + 1.25, 0.2),
                    ];
                    ink.convex(&chip, mix(flesh.base, flesh.shade, 0.35));
                    ink.stroke(&chip[..2], wide * 0.5, flesh.rim, false);
                }
            }
            Kind::Smoked => {
                for (k, far) in [0.5, 0.33, 0.16].into_iter().enumerate() {
                    if self.size == Size::Small && k == 1 {
                        continue;
                    }
                    let count = some(14, 11, 8);
                    let ring: Vec<Vec2> = (0..count)
                        .map(|j| {
                            let turn = j as f32 / count as f32 * TAU;
                            self.on(turn, far + 0.03 * (j % 2) as f32)
                        })
                        .collect();
                    ink.stroke(&ring, self.radius * 0.055 * scale, land.mark, true);
                }
            }
            Kind::Goat => {
                for k in 0..some(12, 7, 4) {
                    let at = self.on(k as f32 * 2.4, 0.1 + 0.46 * self.chance(60 + k));
                    let size = self.radius * (0.03 + 0.03 * self.chance(80 + k)) * scale;
                    ink.circle(at, size, land.mark);
                }
                for k in 0..some(3, 2, 0) {
                    let from = self.on(k as f32 * 2.0 + 1.0, 0.35);
                    let to = self.on(k as f32 * 2.0 + 1.5, 0.5);
                    ink.line(from, to, self.radius * 0.03, mix(land.mark, WHITE, 0.4));
                }
            }
            Kind::Golden => {}
        }
    }

    /// A hole that the light falls into: dark near the sun, and lit on its far wall.
    fn hole(&self, ink: &mut Ink, land: &Land, lamp: &Lamp, turn: f32, far: f32, wide: f32) {
        let middle = self.on(turn, far);
        let size = wide * self.radius;
        let count = if size > 7.5 { 12 } else { 8 };
        let edge: Vec<Vec2> = (0..count)
            .map(|k| middle + Vec2::from_angle(k as f32 / count as f32 * TAU) * size)
            .collect();
        ink.convex(&edge, mix(land.mark, SOOT, 0.35));
        ink.facet(&edge, -lamp.way, 0.45, f32::MAX, land.mark);
        if size > 7.5 {
            ink.facet(&edge, -lamp.way, 0.3, 1.8, mix(land.flesh, WHITE, 0.5));
        }
    }

    /// The gold of the heart is cut into triangles, each in its own light.
    fn gem(&self, ink: &mut Ink, face: &[Vec2], tones: &Tones, lamp: &Lamp) {
        let table: Vec<Vec2> = face.iter().map(|&at| at.lerp(self.at, 0.5)).collect();
        for k in 0..face.len() {
            let next = (k + 1) % face.len();
            let out = ((face[k] + face[next]) / 2.0 - self.at).normalize_or_zero();
            let facing = out.dot(lamp.way) + 0.5 * (self.chance(60 + k as i64) - 0.5);
            ink.convex(
                &[face[k], face[next], table[next], table[k]],
                plane(tones, facing),
            );
        }
        ink.convex(&table, tones.light);
        ink.facet(&table, lamp.way, 0.45, f32::MAX, tones.rim);
    }
}

/// The colour of most of the flat side of a lump.
pub fn face(flesh: &Tones) -> Color {
    mix(flesh.base, flesh.light, 0.35)
}

fn plane(tones: &Tones, facing: f32) -> Color {
    match facing {
        f if f > 0.72 => tones.rim,
        f if f > 0.2 => tones.light,
        f if f > -0.3 => tones.base,
        f if f > -0.75 => tones.shade,
        _ => tones.deep,
    }
}

/// How much of a crumb shows: it blinks before it goes.
pub fn shows(left: f32) -> bool {
    left > 2.2 || (left * if left > 1.0 { 5.0 } else { 9.0 }).fract() < 0.62
}

/// A morsel in a halo. It is the only small bright thing with a white edge, and never turns.
pub fn crumb(ink: &mut Ink, lamp: Lamp, at: Vec2, time: f32) {
    let beat = (time * 4.0 + at.x * 0.01).sin();
    // There may be dozens, so a halo has no more corners than it needs.
    let halo: Vec<Vec2> = (0..12)
        .map(|k| at + Vec2::from_angle(k as f32 / 12.0 * TAU) * (17.5 + 1.5 * beat))
        .collect();
    ink.convex(&halo, fade(GOLD, 0.2));
    ink.stroke(&halo, 1.6, fade(hex(0xfff0a0), 0.75), true);
    let mut pen = brush(ink, lamp, at + vec2(0.0, 1.5 * beat), 1.0);
    pen.plain(
        &[
            (-13.0, 3.0),
            (6.0, 11.5),
            (12.5, 5.0),
            (12.5, -8.5),
            (-12.0, -7.5),
        ],
        WHITE,
    );
    pen.plain(&[(-9.5, 2.5), (6.0, 9.0), (10.0, 3.5)], hex(0xfff08c));
    pen.plain(
        &[(-9.5, 2.0), (10.0, 3.0), (10.0, -6.2), (-9.5, -5.4)],
        hex(0xffb82c),
    );
    pen.dot(vec2(-3.0, -2.0), vec2(2.4, 2.2), hex(0xc86c14));
    pen.dot(vec2(5.0, -2.6), vec2(2.8, 2.4), hex(0xc86c14));
}
