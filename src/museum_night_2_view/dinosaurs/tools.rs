//! What a skeleton is made of: long bones, backbones, ribs, claws and teeth.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::Side;
use crate::museum_night_2_view::brush::{Brush, P, curve, spot};
use crate::shared::ink::{hex, mix};
use crate::shared::model::curve as bow;

const IVORY: Color = hex(0xffeec6);
const DUSK: Color = hex(0x9a76a8);
pub const TOOTH: Color = hex(0xfffef6);
/// Horns, claws and spikes, which are a little darker than bone.
pub const HORN: Color = hex(0xf5c87c);
/// Whatever is a hole in a skull.
pub const HOLE: Color = hex(0x3c1748);

pub struct Bones<'a> {
    pub b: Brush<'a>,
    /// The colour of bone just now.
    bone: Color,
    /// How thick a bone is at least, in units of the picture.
    least: f32,
}

/// Evenly spaced places along a smooth curve, and the way it goes at each.
pub fn along(points: &[P], count: usize) -> Vec<(Vec2, Vec2)> {
    let line = curve(points, 8, false);
    let long: f32 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let mut places = Vec::with_capacity(count + 1);
    let (mut i, mut gone) = (0, 0.0);
    for k in 0..=count {
        let want = long * k as f32 / count as f32;
        while i + 2 < line.len() && gone + line[i].distance(line[i + 1]) < want {
            gone += line[i].distance(line[i + 1]);
            i += 1;
        }
        let way = (line[i + 1] - line[i]).normalize_or(Vec2::X);
        places.push((line[i] + way * (want - gone), way));
    }
    places
}

fn pair(at: Vec2) -> P {
    (at.x, at.y)
}

/// The spines above a backbone, and what hangs under it.
#[derive(Clone, Copy)]
pub struct Spines<'a> {
    pub up: &'a dyn Fn(f32) -> f32,
    pub down: &'a dyn Fn(f32) -> f32,
    /// How far the spines lean back.
    pub lean: f32,
}

/// How the bones of a hip hang.
#[derive(Clone, Copy)]
pub enum Hips {
    /// The front one points forward, and ends in a boot: the meat-eaters.
    Lizard,
    /// The front one lies back beside the rear one: the plant-eaters with beaks.
    Bird,
    /// Short and strong, under a very great weight.
    Pillar,
}

impl<'a> Bones<'a> {
    pub fn new(b: Brush<'a>) -> Self {
        Self {
            least: if b.size() < 0.36 { 3.4 } else { 2.6 },
            b,
            bone: IVORY,
        }
    }

    /// Fewer and thicker bones, for a part that must be known at a glance.
    pub fn chunky(b: Brush<'a>) -> Self {
        Self {
            least: 5.2,
            ..Self::new(b)
        }
    }

    /// Whether this is one of the bones that lie about in a hall.
    pub fn is_chunky(&self) -> bool {
        self.least > 4.0
    }

    pub fn side(&mut self, side: Side) {
        self.bone = match side {
            Side::Far => mix(IVORY, DUSK, 0.72),
            Side::Near => IVORY,
        };
    }

    pub fn colour(&self) -> Color {
        self.bone
    }

    /// The same colour of horn, on this side.
    pub fn horn(&self) -> Color {
        if self.bone == IVORY {
            HORN
        } else {
            mix(HORN, DUSK, 0.6)
        }
    }

    pub fn within(&mut self, at: P, angle: f32, size: f32, draw: impl FnOnce(&mut Bones)) {
        let (bone, least) = (self.bone, self.least);
        self.b.within(at, angle, (size, size), |b| {
            draw(&mut Bones {
                b: b.again(),
                bone,
                least,
            });
        });
    }

    /// Whether this is too small a picture for whatever is this long.
    pub fn is_tiny(&self, long: f32) -> bool {
        long * self.b.size() < 2.4
    }

    /// Bones are never too thin to be seen.
    fn thick(&self, wide: f32) -> f32 {
        wide.max(self.least / self.b.size())
    }

    /// A leg bone: a shaft with a knuckle at each end.
    pub fn long(&mut self, from: P, to: P, wide: f32) {
        let wide = self.thick(wide);
        let (from, to) = (spot(from), spot(to));
        let way = (to - from).normalize_or(Vec2::X);
        let side = way.perp() * wide;
        // The knuckles stick out a little past the joints.
        let (from, to) = (from - way * wide * 0.2, to + way * wide * 0.2);
        let half = [
            (0.0, 0.3),
            (0.05, 0.56),
            (0.13, 0.5),
            (0.26, 0.3),
            (0.5, 0.25),
            (0.74, 0.3),
            (0.87, 0.5),
            (0.95, 0.56),
            (1.0, 0.3),
        ];
        let few = self.b.size() * wide < 9.0;
        let picked = half
            .iter()
            .enumerate()
            .filter(|(i, _)| !few || i % 4 != 2)
            .map(|(_, it)| it);
        let mut points: Vec<Vec2> = picked
            .clone()
            .map(|&(t, out)| from.lerp(to, t) + side * out)
            .collect();
        points.extend(picked.rev().map(|&(t, out)| from.lerp(to, t) - side * out));
        let bone = self.bone;
        self.b.solid(&points, bone);
    }

    /// A chain of long bones.
    pub fn leg(&mut self, joints: &[P], wide: &[f32]) {
        for (k, pair) in joints.windows(2).enumerate() {
            self.long(pair[0], pair[1], wide[k]);
        }
    }

    /// A flat bone, such as a shoulder blade or part of the hip.
    pub fn plate(&mut self, points: &[P]) {
        let bone = self.bone;
        self.b.coat(points, bone);
    }

    /// The bones of a hip round the joint at `at`.
    pub fn hips(&mut self, at: P, size: f32, hips: Hips) {
        let (front, rear, blade): (&[P], &[P], &[P]) = match hips {
            Hips::Lizard => (
                &[
                    (6.0, 4.0),
                    (36.0, -38.0),
                    (62.0, -86.0),
                    (112.0, -90.0),
                    (114.0, -104.0),
                    (44.0, -106.0),
                    (42.0, -88.0),
                    (18.0, -44.0),
                    (-10.0, -8.0),
                ],
                &[
                    (-8.0, -2.0),
                    (-30.0, -38.0),
                    (-70.0, -80.0),
                    (-76.0, -72.0),
                    (-44.0, -30.0),
                    (-24.0, 6.0),
                ],
                &[
                    (-62.0, 18.0),
                    (-48.0, 48.0),
                    (0.0, 60.0),
                    (56.0, 54.0),
                    (76.0, 32.0),
                    (56.0, 10.0),
                    (6.0, -10.0),
                    (-38.0, -2.0),
                ],
            ),
            Hips::Bird => (
                &[
                    (14.0, -16.0),
                    (56.0, -54.0),
                    (120.0, -78.0),
                    (134.0, -62.0),
                    (76.0, -30.0),
                    (36.0, 2.0),
                ],
                &[
                    (2.0, -12.0),
                    (-50.0, -62.0),
                    (-110.0, -100.0),
                    (-118.0, -90.0),
                    (-64.0, -44.0),
                    (-22.0, 2.0),
                ],
                &[
                    (-82.0, 12.0),
                    (-40.0, 30.0),
                    (30.0, 34.0),
                    (90.0, 38.0),
                    (136.0, 18.0),
                    (86.0, 14.0),
                    (40.0, -18.0),
                    (-20.0, -16.0),
                ],
            ),
            Hips::Pillar => (
                &[
                    (8.0, -8.0),
                    (36.0, -42.0),
                    (54.0, -66.0),
                    (68.0, -60.0),
                    (54.0, -36.0),
                    (24.0, 0.0),
                ],
                &[
                    (0.0, -8.0),
                    (-28.0, -42.0),
                    (-56.0, -62.0),
                    (-60.0, -54.0),
                    (-38.0, -30.0),
                    (-16.0, 0.0),
                ],
                &[
                    (-32.0, 10.0),
                    (-12.0, 30.0),
                    (30.0, 34.0),
                    (60.0, 18.0),
                    (48.0, 2.0),
                    (8.0, -18.0),
                    (-18.0, -8.0),
                ],
            ),
        };
        self.within(at, 0.0, size, |s| {
            for bone in [front, rear, blade] {
                s.plate(bone);
            }
        });
    }

    /// A shoulder blade, which slopes up and back from the joint at `at`.
    pub fn shoulder(&mut self, at: P, angle: f32, size: f32) {
        self.within(at, angle, size, |s| {
            s.plate(&[
                (15.0, 16.0),
                (16.0, -10.0),
                (-8.0, -16.0),
                (-38.0, 16.0),
                (-112.0, 48.0),
                (-106.0, 64.0),
                (-30.0, 42.0),
            ]);
        });
    }

    /// Tendons that turned to bone, and criss-cross the spines along a line.
    pub fn tendons(&mut self, line: &[P], count: usize, high: f32) {
        let paint = mix(self.bone, HOLE, 0.36);
        for first in [0, 1] {
            let zigzag: Vec<P> = along(line, count)
                .into_iter()
                .enumerate()
                .map(|(k, (at, _))| (at.x, at.y + if k % 2 == first { 0.0 } else { high }))
                .collect();
            self.b.line(&zigzag, 2.6, paint);
        }
    }

    /// Fingers of two bones each from `palm`, as (how far, which way, how thick its claw is).
    pub fn fingers(&mut self, palm: P, fingers: &[(f32, f32, f32)]) {
        let horn = self.horn();
        for &(long, angle, claw) in fingers {
            let wide = claw * 0.72;
            let way = Vec2::from_angle(angle);
            let bend = Vec2::from_angle(angle - 0.35);
            let knuckle = spot(palm) + way * long * 0.55;
            let tip = knuckle + bend * long * 0.45;
            self.long(palm, pair(knuckle), wide);
            self.long(pair(knuckle), pair(tip), wide * 0.9);
            // The claw hooks down.
            let by = tip + bend * claw * 1.9 + vec2(0.0, claw * 0.4);
            let end = tip + bend * claw * 1.7 - vec2(0.0, claw * 1.7);
            self.claw(pair(tip), pair(by), pair(end), claw, horn);
        }
    }

    /// A foot like a pillar, with one claw that matters.
    pub fn pillar(&mut self, at: P, size: f32) {
        let horn = self.horn();
        self.within(at, 0.0, size, |s| {
            s.plate(&[
                (-11.0, -13.0),
                (-10.0, 9.0),
                (0.0, 14.0),
                (11.0, 7.0),
                (17.0, -13.0),
            ]);
            s.claw((11.0, 0.0), (21.0, -3.0), (25.0, -13.0), 9.0, horn);
        });
    }

    /// A claw, a horn or a spike, which bends toward `by` on its way to a point.
    pub fn claw(&mut self, from: P, by: P, to: P, wide: f32, colour: Color) {
        let wide = self.thick(wide);
        let few = wide * self.b.size() < 6.0;
        let line = bow(spot(from), spot(by), spot(to), if few { 3 } else { 7 });
        let last = line.len() - 1;
        let mut near = Vec::new();
        let mut far = Vec::new();
        for (i, &at) in line.iter().enumerate().take(last) {
            let way = (line[i + 1] - at).normalize_or(Vec2::X).perp();
            let t = i as f32 / last as f32;
            let half = wide / 2.0 * (1.0 - t).powf(0.7);
            near.push(at + way * half);
            far.push(at - way * half);
        }
        near.push(line[last]);
        near.extend(far.into_iter().rev());
        self.b.solid(&near, colour);
    }

    /// Toes of two bones each, with a claw, that spread from one place.
    pub fn toes(&mut self, from: P, tips: &[P], wide: f32) {
        let horn = self.horn();
        for &tip in tips {
            let knuckle = spot(from).lerp(spot(tip), 0.55) + vec2(0.0, wide * 0.5);
            self.long(from, pair(knuckle), wide);
            self.long(pair(knuckle), tip, wide * 0.8);
            let end = spot(tip) + (spot(tip) - spot(from)).normalize_or(Vec2::X) * wide * 1.5;
            let by = spot(tip).lerp(end, 0.55) + vec2(0.0, wide * 0.3);
            self.claw(
                tip,
                pair(by),
                (end.x, end.y - wide * 0.35),
                wide * 0.8,
                horn,
            );
        }
    }

    /// Blunt toes, for whoever eats only plants.
    pub fn hooves(&mut self, from: P, tips: &[P], wide: f32) {
        let horn = self.horn();
        for &tip in tips {
            let tip = (tip.0, tip.1.max(wide * 0.62));
            let knuckle = spot(from).lerp(spot(tip), 0.5) + vec2(0.0, wide * 0.3);
            self.long(from, pair(knuckle), wide);
            self.long(pair(knuckle), tip, wide * 0.9);
            let (x, y) = tip;
            let half = wide * 0.62;
            self.b.block(
                &[
                    (x - half * 0.6, y - half),
                    (x - half * 0.7, y + half * 0.7),
                    (x + half * 0.7, y + half * 0.6),
                    (x + half * 1.7, y - half),
                ],
                horn,
            );
        }
    }

    /// A backbone through these places. `wide` is the depth of its first and last bones.
    pub fn backbone(&mut self, points: &[P], count: usize, wide: (f32, f32), spines: Spines) {
        // As many as can be told apart.
        let long: f32 = points
            .windows(2)
            .map(|pair| spot(pair[0]).distance(spot(pair[1])))
            .sum();
        let most = (long * self.b.size() / (self.least * 1.4 + 2.0)) as usize;
        let count = count.min(most.max(3));
        let places = along(points, count);
        let bone = self.bone;
        let dim = mix(bone, DUSK, 0.3);
        for (k, pair) in places.windows(2).enumerate() {
            let t = (k as f32 + 0.5) / count as f32;
            let ((a, _), (b, way)) = (pair[0], pair[1]);
            let up = way.perp() * if way.x < 0.0 { -1.0 } else { 1.0 };
            let ahead = if way.x < 0.0 { -way } else { way };
            let depth = self.thick(wide.0 + (wide.1 - wide.0) * t);
            let step = a.distance(b);
            let middle = (a + b) / 2.0;
            let spine = (spines.up)(t);
            if spine > 0.0 && !self.is_tiny(spine) {
                let root = middle + up * depth * 0.3;
                let tip = root + up * spine - ahead * spine * spines.lean;
                let half = ahead * step * 0.27;
                let points = [
                    root - half,
                    root + half,
                    tip + half * 1.15,
                    tip - half * 1.15,
                ];
                self.b.solid(&points, bone);
            }
            let hangs = (spines.down)(t);
            if hangs > 0.0 && !self.is_tiny(hangs) {
                let root = a - up * depth * 0.3;
                let tip = root - up * hangs - ahead * hangs * 0.55;
                let half = ahead * step * 0.17;
                let points = [root - half, root + half, tip + half * 1.5, tip - half * 1.5];
                self.b.solid(&points, dim);
            }
            // A body with a waist, so that the joints show.
            let (left, right) = (a + (b - a) * 0.02, a + (b - a) * 0.98);
            let half = up * depth / 2.0;
            if self.b.is_edge() || step * self.b.size() < 5.0 {
                self.b
                    .solid(&[a - half, b - half, b + half, a + half], bone);
            } else {
                let points = [
                    left - half,
                    middle - half * 0.86,
                    right - half,
                    right + half,
                    middle + half * 0.86,
                    left + half,
                ];
                self.b.solid(&points, bone);
            }
        }
    }

    /// Ribs that hang from a backbone. `long` says how far down each one goes, and `sweep`
    /// how far back.
    pub fn ribs(
        &mut self,
        points: &[P],
        count: usize,
        wide: f32,
        long: impl Fn(f32) -> f32,
        sweep: f32,
    ) {
        let count = match self.b.size() {
            size if self.is_chunky() => count.min((60.0 * size / 0.3) as usize).clamp(4, 6),
            size if size < 0.2 => 6,
            size if size < 0.45 => 8,
            _ => count,
        };
        let bone = self.bone;
        let wide = self.thick(wide);
        for (k, (at, _)) in along(points, count).into_iter().enumerate() {
            let t = k as f32 / count as f32;
            let down = long(t);
            // Out from the backbone, back round the belly, and forward again.
            let line = [
                (at.x + 2.0, at.y - 2.0),
                (at.x - down * sweep * 0.55, at.y - down * 0.3),
                (at.x - down * sweep, at.y - down * 0.68),
                (at.x - down * sweep * 0.55, at.y - down),
            ];
            self.b.tube(&line, wide, wide * 0.62, bone);
        }
    }

    /// Teeth that hang from one line of places, or stand up on it.
    pub fn teeth(&mut self, from: P, to: P, count: usize, long: f32, wide: f32, lean: f32) {
        if self.b.is_edge() || self.is_tiny(long.abs() * 1.4) {
            return;
        }
        let (a, b) = (spot(from), spot(to));
        let way = (b - a).normalize_or(Vec2::X);
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            // No two next to each other are as long.
            let long = long * [1.0, 0.72, 0.9][k % 3];
            let at = a.lerp(b, t);
            let tip = at + vec2(lean * long.abs(), -long);
            let points = [at - way * wide / 2.0, at + way * wide / 2.0, tip];
            self.b.mark(&points.map(pair), TOOTH);
        }
    }

    /// A dark opening in a skull.
    pub fn hole(&mut self, points: &[P]) {
        let across = |axis: fn(&P) -> f32| {
            let places = points.iter().map(axis);
            places.clone().fold(f32::MIN, f32::max) - places.fold(f32::MAX, f32::min)
        };
        if !self.is_tiny(across(|at| at.0).max(across(|at| at.1)) * 0.4) {
            self.b.patch(points, HOLE);
        }
    }

    pub fn socket(&mut self, at: P, wide: f32, high: f32) {
        self.b.dot(at, wide, high, HOLE);
    }
}
