//! What is behind the lumps: a low sun in rings of sky, a huge planet, and ruins of cheese
//! along the bottom. Each is printed once. Every world's own colours are dark
//! enough for a lump to stand out from the brightest of them.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::lands::{Kind, LANDS, Land};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::model::Lamp;
use crate::shared::options::RENDER_SCALE;
use crate::shared::poster::WHITE;
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

/// Every sky, in the order of the patches.
pub fn all() -> Vec<Print> {
    LANDS
        .iter()
        .map(|land| Print::new(RENDER_SCALE, |ink| view(ink, land)))
        .collect()
}

fn view(ink: &mut Ink, land: &Land) {
    let mut far = Far {
        ink,
        land,
        lamp: land.lamp(),
    };
    far.sky();
    match land.kind {
        Kind::Emmental => far.emmental(),
        Kind::Edam => far.edam(),
        Kind::Stilton => far.stilton(),
        Kind::Brie => far.brie(),
        Kind::Cheddar => far.cheddar(),
        Kind::Smoked => far.smoked(),
        Kind::Goat => far.goat(),
        Kind::Golden => far.golden(),
    }
}

/// Draws whatever is so far off that the sky has got into its colours.
struct Far<'a> {
    ink: &'a mut Ink,
    land: &'a Land,
    lamp: Lamp,
}

fn round(at: Vec2, radii: Vec2, count: usize) -> Vec<Vec2> {
    (0..count)
        .map(|k| at + Vec2::from_angle(k as f32 / count as f32 * TAU) * radii)
        .collect()
}

impl Far<'_> {
    fn sky(&mut self) {
        let Land { sky, sun, .. } = *self.land;
        let from = vec2(-20.0, -20.0);
        self.ink
            .rect(from.x, from.y, WIDTH + 40.0, HEIGHT + 40.0, sky[5]);
        for (k, reach) in [(4, 830.0), (3, 620.0), (2, 430.0), (1, 270.0), (0, 150.0)] {
            let rings = round(sun, Vec2::splat(reach), 56);
            self.ink.convex(&rings, sky[k]);
        }
        for k in 0..9 {
            let turn = k as f32 / 9.0 * TAU + 0.2;
            let far = |t: f32| sun + Vec2::from_angle(t) * 1_500.0;
            let ray = [sun, far(turn), far(turn + 0.17)];
            self.ink.convex(&ray, fade(sky[0], 0.1));
        }
        for k in 0..70 {
            let at = vec2(WIDTH * hash(5, k), 560.0 * hash(6, k));
            if (at - sun).length() < 300.0 {
                continue;
            }
            let size = 0.8 + 1.5 * hash(7, k).powi(2);
            let paint = mix(sky[2], self.land.disc, 0.4 + 0.5 * hash(8, k));
            let star = |r: f32| [vec2(0., -r), vec2(r, 0.), vec2(0., r), vec2(-r, 0.)];
            self.ink.convex(&star(size * 1.3).map(|p| at + p), paint);
        }
        let disc = round(sun, Vec2::splat(62.0), 32);
        self.ink.convex(&disc, mix(sky[0], self.land.disc, 0.5));
        let core = round(sun, Vec2::splat(46.0), 32);
        self.ink.convex(&core, self.land.disc);
    }

    /// A round thing of the planet's stuff, or of what is inside it.
    fn solid(&mut self, points: &[Vec2], paint: [Color; 4]) {
        let way = self.lamp.way;
        self.ink.convex(points, paint[1]);
        self.ink.crescent(points, -way, 0.55, f32::MAX, paint[2]);
        self.ink.crescent(points, -way, 0.26, f32::MAX, paint[3]);
        self.ink.crescent(points, way, 0.2, f32::MAX, paint[0]);
        let rim = mix(paint[0], self.land.glow, 0.04);
        self.ink.crescent(points, way, 0.3, 4.0, rim);
    }

    fn globe(&mut self, at: Vec2, radius: f32, paint: [Color; 4]) {
        let edge = round(at, Vec2::splat(radius), (radius.sqrt() * 4.0) as usize);
        self.solid(&edge, paint);
    }

    /// A pit in a planet, dark near the sun and lit beyond.
    fn pit(&mut self, at: Vec2, radii: Vec2) {
        let [bright, light, base, dark] = self.land.planet;
        let edge = round(at, radii, 24);
        let way = self.lamp.way;
        self.ink.convex(&edge, dark);
        self.ink
            .crescent(&edge, -way, 0.4, f32::MAX, mix(base, light, 0.4));
        self.ink.crescent(&edge, -way, 0.3, 2.6, bright);
    }

    /// The part of a ring round a planet that is behind it, or in front.
    fn ring(&mut self, at: Vec2, reach: f32, tilt: f32, front: bool, colour: Color) {
        let start = if front { 0.0 } else { TAU / 2.0 };
        for (share, wide, dark) in [(1.0, 0.075, 0.0), (0.86, 0.035, 0.3), (1.13, 0.02, 0.45)] {
            let points: Vec<Vec2> = (-1..=37)
                .map(|k| {
                    let turn = start + k as f32 / 36.0 * TAU / 2.0;
                    let flat = vec2(turn.cos(), turn.sin() * 0.2) * reach * share;
                    at + Vec2::from_angle(tilt).rotate(flat)
                })
                .collect();
            let air = self.land.sky[4];
            let paint = mix(colour, air, dark);
            self.ink.ribbon(&points, |k| {
                let near = ((k as f32 - 1.0) / 36.0 * TAU / 2.0).sin();
                let near = if front { near } else { -near * 0.5 };
                (reach * wide * (0.8 + 0.5 * near), paint)
            });
        }
    }

    /// A peak with a side in the sun and a side out of it.
    fn peak(&mut self, x: f32, top: f32, half: (f32, f32), layer: usize) {
        let ground = self.land.ground[layer];
        let foot = HEIGHT + 20.0;
        let lit = mix(ground, self.land.sky[0], 0.28);
        let left_lit = self.lamp.way.x < 0.0;
        let tip = vec2(x, top);
        let fold = vec2(x + half.1 * 0.15, foot);
        let (left, right) = if left_lit {
            (lit, ground)
        } else {
            (ground, lit)
        };
        self.ink.convex(&[tip, fold, vec2(x - half.0, foot)], left);
        self.ink.convex(&[tip, vec2(x + half.1, foot), fold], right);
    }

    /// The nearest ground, right along the bottom, with a bright edge.
    fn shore(&mut self, seed: u64, y: f32, size: f32, layer: usize) {
        let ground = self.land.ground[layer];
        let tops: Vec<f32> = (0..=22)
            .map(|k| y - size * hash(seed, k / 2) * if k % 2 == 0 { 1.0 } else { 0.7 })
            .collect();
        let low = mix(ground, self.land.sky[5], 0.6);
        self.ink
            .skyline(-20.0, 60.0, &tops, |_| (HEIGHT + 20.0, ground, low));
        let edge: Vec<Vec2> = tops
            .iter()
            .enumerate()
            .map(|(k, &top)| vec2(-20.0 + 60.0 * k as f32, top + 1.5))
            .collect();
        let bright = mix(ground, self.land.sky[0], 0.4);
        self.ink.stroke(&edge, 3.0, bright, false);
    }

    /// A wall with a hole through it, which was once somebody's front door.
    fn arch(&mut self, x: f32, foot: f32, wide: f32, high: f32, layer: usize) {
        let ground = self.land.ground[layer];
        let lit = mix(ground, self.land.sky[0], 0.3);
        let side = -self.lamp.way.x.signum();
        let leg = wide * 0.24;
        for (from, paint) in [
            (x - wide / 2.0, side > 0.0),
            (x + wide / 2.0 - leg, side < 0.0),
        ] {
            let paint = if paint { lit } else { ground };
            self.ink.rect(from, foot - high, leg, high + 60.0, paint);
        }
        let (inner, outer) = (wide / 2.0 - leg, wide / 2.0);
        let points: Vec<Vec2> = (0..=10)
            .map(|k| {
                let turn = TAU / 2.0 + k as f32 / 10.0 * TAU / 2.0;
                vec2(x, foot - high) + Vec2::from_angle(turn) * (inner + outer) / 2.0
            })
            .collect();
        self.ink.stroke(&points, leg + 1.0, ground, false);
        let crown: Vec<Vec2> = points
            .iter()
            .map(|&at| vec2(x, foot - high) + (at - vec2(x, foot - high)) * 1.26)
            .collect();
        self.ink.stroke(&crown, 3.0, lit, false);
    }

    fn emmental(&mut self) {
        let at = vec2(930.0, 300.0);
        let band = self.land.planet[0];
        self.ring(at, 370.0, -0.22, false, band);
        self.globe(at, 215.0, self.land.planet);
        for (x, y, rx, ry) in [
            (-90.0, -80.0, 42.0, 40.0),
            (20.0, -20.0, 56.0, 54.0),
            (-120.0, 50.0, 26.0, 30.0),
            (100.0, -110.0, 30.0, 24.0),
            (-20.0, 120.0, 40.0, 30.0),
            (128.0, 60.0, 26.0, 36.0),
            (-30.0, -150.0, 26.0, 14.0),
        ] {
            self.pit(at + vec2(x, y), vec2(rx, ry));
        }
        self.ring(at, 370.0, -0.22, true, band);
        self.globe(vec2(420.0, 170.0), 38.0, self.land.planet);
        self.pit(vec2(412.0, 162.0), vec2(11.0, 11.0));
        self.peak(520.0, 560.0, (190.0, 240.0), 0);
        self.peak(1_130.0, 575.0, (220.0, 200.0), 0);
        self.arch(330.0, 660.0, 150.0, 60.0, 1);
        self.arch(800.0, 670.0, 110.0, 40.0, 1);
        self.shore(21, 668.0, 34.0, 1);
        self.shore(22, 706.0, 24.0, 2);
    }

    fn edam(&mut self) {
        for (at, radius) in [
            (vec2(330.0, 280.0), 210.0),
            (vec2(720.0, 150.0), 74.0),
            (vec2(905.0, 270.0), 34.0),
        ] {
            self.globe(at, radius, self.land.planet);
            // Somebody has been here before, with a knife.
            let slice = [
                at + vec2(radius * 0.02, -radius * 0.08),
                at + vec2(radius * 0.62, -radius * 0.42),
                at + vec2(radius * 0.7, radius * 0.24),
            ];
            let flesh = self.land.core;
            let deep = [
                slice[0],
                slice[2],
                at + vec2(radius * 0.52, radius * 0.52),
                at + vec2(-radius * 0.05, radius * 0.22),
            ];
            self.ink.convex(&slice, flesh[0]);
            self.ink.convex(&deep, flesh[2]);
            self.ink.stroke(
                &[slice[1], slice[0], slice[2]],
                radius * 0.02,
                mix(flesh[0], self.land.glow, 0.04),
                false,
            );
            let band = mix(self.land.planet[0], self.land.glow, 0.04);
            let label: Vec<Vec2> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    let turn = 2.2 + 1.6 * t;
                    at + Vec2::from_angle(turn) * vec2(radius * 0.86, radius * 0.8)
                })
                .collect();
            self.ink.stroke(&label, radius * 0.025, band, false);
        }
        self.shore(31, 640.0, 30.0, 0);
        for (x, size) in [(90.0, 60.0), (560.0, 74.0), (690.0, 42.0), (1_010.0, 58.0)] {
            self.dome(vec2(x, 668.0), size, 1);
        }
        self.shore(32, 690.0, 22.0, 1);
        self.dome(vec2(330.0, 712.0), 62.0, 2);
        self.dome(vec2(1_190.0, 712.0), 80.0, 2);
        self.shore(33, 712.0, 18.0, 2);
    }

    /// A house of wax, with a light on.
    fn dome(&mut self, foot: Vec2, size: f32, layer: usize) {
        let ground = self.land.ground[layer];
        let lit = mix(ground, self.land.sky[0], 0.35);
        let low = foot.y + 20.0;
        self.ink.disc_above(foot, Vec2::splat(size), low, lit);
        let off = vec2(-self.lamp.way.x.signum() * size * 0.16, size * 0.06);
        self.ink
            .disc_above(foot + off, Vec2::splat(size * 0.88), low, ground);
        self.ink
            .rect(foot.x - 2.0, foot.y - size * 1.4, 4.0, size * 0.5, lit);
        let glow = mix(self.land.disc, self.land.core[0], 0.5);
        for k in -1..=1 {
            let x = foot.x + k as f32 * size * 0.32 - 4.0;
            self.ink.rect(x, foot.y - size * 0.5, 8.0, 12.0, glow);
        }
    }

    fn stilton(&mut self) {
        let at = vec2(900.0, 250.0);
        self.globe(at, 205.0, self.land.planet);
        // Blue veins, like canals seen from very far away.
        let vein = self.land.core[1];
        for k in 0..5 {
            // They wander across, and end short of the edge.
            let high = -128.0 + 64.0 * k as f32;
            let half = (190.0_f32.powi(2) - high * high).sqrt();
            let points: Vec<Vec2> = (0..=8)
                .map(|j| {
                    let t = j as f32 / 4.0 - 1.0;
                    let stray = 46.0 * (hash(43, k * 11 + j) - 0.5);
                    at + Vec2::from_angle(-0.5).rotate(vec2(t * half, high + stray))
                })
                .collect();
            self.ink.ribbon(&points, |j| {
                let wide = if j % 2 == 0 { 5.0 } else { 12.0 };
                (if j % 8 == 0 { 1.5 } else { wide }, vein)
            });
            let fork = points[3 + (k % 3) as usize];
            let twig = [fork, fork + vec2(26.0, 20.0), fork + vec2(34.0, 46.0)];
            self.ink.ribbon(&twig, |j| ([9.0, 6.0, 1.5][j], vein));
        }
        self.globe(vec2(560.0, 130.0), 30.0, self.land.planet);
        for (x, high, lean, wide) in [
            (70.0, 210.0, 24.0, 54.0),
            (150.0, 130.0, -22.0, 40.0),
            (430.0, 110.0, 20.0, 40.0),
            (620.0, 170.0, -34.0, 48.0),
            (700.0, 100.0, 26.0, 36.0),
            (1_020.0, 120.0, -20.0, 40.0),
            (1_180.0, 240.0, 34.0, 62.0),
            (1_110.0, 150.0, -30.0, 44.0),
        ] {
            self.crystal(vec2(x, 700.0), high, lean, wide);
        }
        self.shore(44, 690.0, 30.0, 1);
        self.shore(45, 712.0, 20.0, 2);
    }

    fn crystal(&mut self, foot: Vec2, high: f32, lean: f32, wide: f32) {
        let vein = self.land.mark;
        let air = self.land.sky[3];
        let half = wide / 2.0;
        let top = foot + vec2(lean, -high);
        let ridge = foot + vec2(half * 0.2, 20.0);
        let knee = top + vec2(half * 0.2, high * 0.26);
        let (left, right) = (top + vec2(-half, high * 0.2), top + vec2(half, high * 0.22));
        let (a, b) = (foot + vec2(-half, 20.0), foot + vec2(half, 20.0));
        let paint = |t: f32| mix(vein, air, t);
        self.ink.convex(&[left, knee, ridge, a], paint(0.25));
        self.ink.convex(&[knee, right, b, ridge], paint(0.65));
        let bright = mix(paint(0.1), self.land.sky[0], 0.55);
        self.ink.convex(&[left, top, knee], bright);
        self.ink.convex(&[top, right, knee], paint(0.4));
        self.ink.line(knee, ridge, 1.8, bright);
    }

    fn brie(&mut self) {
        // A whole Brie, lying on its side in space, with a slice drawn out of it.
        let at = vec2(390.0, 250.0);
        let [bright, light, shade, _] = self.land.planet;
        let cream = self.land.core;
        let deep = vec2(0.0, 62.0);
        let radii = vec2(270.0, 118.0);
        let edge = |turn: f32| at + Vec2::from_angle(turn) * radii;
        let mut side: Vec<Vec2> = (0..=24)
            .map(|k| edge(k as f32 / 24.0 * TAU / 2.0) + deep)
            .collect();
        side.push(edge(TAU / 2.0));
        side.extend((1..24).map(|k| edge(TAU / 2.0 - k as f32 / 24.0 * TAU / 2.0)));
        side.push(edge(0.0));
        let whole: Vec<Vec2> = [&side[..25], &[edge(TAU / 2.0), edge(0.0)]].concat();
        self.ink.convex(&whole, shade);
        let top = round(at, radii, 52);
        self.ink.convex(&top, light);
        self.ink.crescent(&top, self.lamp.way, 0.4, 14.0, bright);
        self.ink.crescent(
            &top,
            self.lamp.way,
            0.3,
            4.0,
            mix(bright, self.land.glow, 0.05),
        );
        // The gap shows the inside, which is runny.
        let (a, b) = (edge(0.45), edge(1.2));
        self.ink.convex(&[at, a, a + deep, at + deep], cream[2]);
        self.ink.convex(&[at, at + deep, b + deep, b], cream[0]);
        self.ink
            .convex(&[at + deep, a + deep, b + deep], self.land.sky[3]);
        let out = vec2(120.0, 92.0);
        let slice = [at + out, a + out, b + out];
        self.ink.convex(
            &[slice[0], slice[2], slice[2] + deep, slice[0] + deep],
            cream[0],
        );
        self.ink.convex(
            &[slice[2], slice[1], slice[1] + deep, slice[2] + deep],
            shade,
        );
        self.ink.convex(&slice, bright);
        self.globe(vec2(820.0, 120.0), 40.0, self.land.planet);

        for (x, top, left, right) in [
            (180.0, 560.0, 200.0, 180.0),
            (640.0, 590.0, 220.0, 200.0),
            (980.0, 575.0, 200.0, 260.0),
        ] {
            self.snowy(x, top, (left, right), 0);
        }
        for (x, top, left, right) in [(20.0, 620.0, 160.0, 200.0), (420.0, 640.0, 180.0, 200.0)] {
            self.snowy(x, top, (left, right), 1);
        }
        self.snowy(1_200.0, 610.0, (210.0, 160.0), 1);
        self.shore(52, 710.0, 22.0, 2);
    }

    /// A peak with a soft white rind that has run.
    fn snowy(&mut self, x: f32, top: f32, half: (f32, f32), layer: usize) {
        self.peak(x, top, half, layer);
        let foot = HEIGHT + 20.0;
        let share = 0.34;
        let deep = (foot - top) * share;
        let white = mix(self.land.ground[layer], self.land.rind, 0.16);
        let dim = mix(self.land.ground[layer], self.land.rind, 0.08);
        let left_lit = self.lamp.way.x < 0.0;
        let tip = vec2(x, top);
        let low = |t: f32, drip: f32| {
            let across = if t < 0.0 { half.0 } else { half.1 };
            vec2(x + across * share * t, top + deep + drip)
        };
        let fold = vec2(x + half.1 * 0.05, top + deep * 1.35);
        let (left, right) = if left_lit { (white, dim) } else { (dim, white) };
        self.ink
            .convex(&[tip, fold, low(-0.55, -4.0), low(-1.0, 0.0)], left);
        self.ink
            .convex(&[tip, low(1.0, 0.0), low(0.5, -6.0), fold], right);
    }

    fn cheddar(&mut self) {
        let at = vec2(860.0, 330.0);
        self.globe(at, 250.0, self.land.planet);
        // Strata, which bend round it.
        let strata = self.land.core[1];
        for (k, y) in [-0.62, -0.3, 0.05, 0.36].into_iter().enumerate() {
            let half = (1.0_f32 - y * y).sqrt() * 250.0;
            let band: Vec<Vec2> = (0..=16)
                .map(|j| {
                    let t = j as f32 / 8.0 - 1.0;
                    let bow = 30.0 * (1.0 - t * t);
                    at + vec2(t * half * 0.985, y * 250.0 + bow)
                })
                .collect();
            let wide = [12.0, 22.0, 14.0, 24.0][k];
            self.ink.ribbon(&band, |j| {
                let t = j as f32 / 16.0;
                (wide * (TAU / 2.0 * t).sin().max(0.1), strata)
            });
        }
        self.globe(vec2(480.0, 150.0), 26.0, self.land.planet);
        for (x, top, wide, layer) in [
            (640.0, 600.0, 190.0, 0),
            (1_010.0, 585.0, 150.0, 0),
            (-20.0, 470.0, 200.0, 1),
            (170.0, 580.0, 120.0, 1),
            (1_180.0, 500.0, 170.0, 1),
            (420.0, 640.0, 130.0, 1),
        ] {
            self.mesa(x, top, wide, layer);
        }
        self.shore(61, 700.0, 26.0, 2);
    }

    /// A cliff with a flat top, cut in steps.
    fn mesa(&mut self, x: f32, top: f32, wide: f32, layer: usize) {
        let ground = self.land.ground[layer];
        let lit = mix(self.land.planet[1], ground, [0.45, 0.2][layer.min(1)]);
        let foot = HEIGHT + 20.0;
        let side = self.lamp.way.x.signum();
        let half = wide / 2.0;
        let middle = x + half;
        let corners = |grow: f32, y: f32| {
            [
                vec2(middle - half - grow, y),
                vec2(middle + half + grow, y),
                vec2(middle + half + grow + 14.0, foot),
                vec2(middle - half - grow - 14.0, foot),
            ]
        };
        for (grow, down) in [(34.0, 0.62), (16.0, 0.3), (0.0, 0.0)] {
            let y = top + (foot - top) * down;
            let block = corners(grow, y);
            self.ink.convex(&block, ground);
            let split = middle + side * half * 0.35;
            let face = if side < 0.0 {
                [block[0], vec2(split, y), vec2(split - 8.0, foot), block[3]]
            } else {
                [vec2(split, y), block[1], block[2], vec2(split + 8.0, foot)]
            };
            self.ink.convex(&face, lit);
            let edge = mix(lit, self.land.glow, 0.06);
            self.ink
                .rect(block[0].x, y, block[1].x - block[0].x, 4.0, edge);
        }
    }

    fn smoked(&mut self) {
        let at = vec2(360.0, 270.0);
        self.globe(at, 200.0, self.land.planet);
        let inside = round(at, Vec2::splat(168.0), 44);
        self.solid(&inside, self.land.core);
        let line = self.land.planet[2];
        for reach in [138.0, 106.0, 74.0, 40.0] {
            let ring = round(at, Vec2::splat(reach), 40);
            self.ink.stroke(&ring, 7.0, line, true);
        }
        // Rings of smoke, blown by nobody knows whom.
        let smoke = mix(self.land.sky[2], WHITE, 0.08);
        for (x, y, reach, tilt) in [
            (790.0, 170.0, 120.0, 0.3),
            (960.0, 100.0, 70.0, 0.4),
            (640.0, 420.0, 90.0, -0.25),
        ] {
            let ring: Vec<Vec2> = (0..44)
                .map(|k| {
                    let turn = Vec2::from_angle(k as f32 / 44.0 * TAU);
                    vec2(x, y) + Vec2::from_angle(tilt).rotate(turn * vec2(1.0, 0.4)) * reach
                })
                .collect();
            self.ink.stroke(&ring, reach * 0.2, fade(smoke, 0.55), true);
            let lit: Vec<Vec2> = ring
                .iter()
                .map(|&p| p + self.lamp.way * reach * 0.05)
                .collect();
            let bright = mix(smoke, self.land.sky[0], 0.4);
            self.ink.stroke(&lit, reach * 0.06, fade(bright, 0.6), true);
        }
        self.peak(700.0, 590.0, (260.0, 240.0), 0);
        self.peak(180.0, 610.0, (260.0, 200.0), 0);
        for (x, top, wide) in [
            (70.0, 540.0, 44.0),
            (250.0, 590.0, 34.0),
            (560.0, 570.0, 40.0),
            (880.0, 550.0, 46.0),
            (960.0, 600.0, 34.0),
            (1_220.0, 560.0, 48.0),
        ] {
            self.chimney(x, top, wide);
        }
        self.shore(71, 690.0, 26.0, 1);
        self.shore(72, 712.0, 18.0, 2);
    }

    fn chimney(&mut self, x: f32, top: f32, wide: f32) {
        let ground = self.land.ground[1];
        let lit = mix(ground, self.land.sky[0], 0.4);
        let foot = HEIGHT;
        let shaft = [
            vec2(x - wide * 0.4, top),
            vec2(x + wide * 0.4, top),
            vec2(x + wide * 0.62, foot),
            vec2(x - wide * 0.62, foot),
        ];
        self.ink.convex(&shaft, ground);
        self.ink
            .crescent(&shaft, self.lamp.way, 0.35, f32::MAX, lit);
        self.ink
            .rect(x - wide * 0.52, top - 8.0, wide * 1.04, 12.0, lit);
        for k in 0..4 {
            let up = k as f32;
            let at = vec2(x - 14.0 * up * self.lamp.way.x, top - 26.0 - 24.0 * up);
            let puff = mix(self.land.sky[3], WHITE, 0.1);
            self.ink
                .ellipse(at, vec2(13.0 + 6.0 * up, 11.0 + 3.0 * up), fade(puff, 0.75));
        }
    }

    fn goat(&mut self) {
        // A log of goat's cheese, rolled in ash, tumbling end over end.
        let (from, to) = (vec2(650.0, 330.0), vec2(1_010.0, 170.0));
        let [bright, light, shade, dark] = self.land.planet;
        let along = (to - from).normalize();
        let radius = 122.0;
        let up = along.perp() * radius;
        let log = [from + up, from - up, to - up, to + up];
        let far = self.oblique(to, along, radius);
        self.ink.convex(&far, shade);
        self.ink.convex(&log, light);
        self.ink.convex(
            &[from - up, to - up, to - up * 0.45, from - up * 0.45],
            bright,
        );
        self.ink.convex(
            &[from + up, to + up, to + up * 0.35, from + up * 0.35],
            shade,
        );
        for k in 0..46 {
            let t = hash(81, k);
            let at = from.lerp(to, t) + up * (1.7 * hash(82, k) - 0.85);
            self.ink
                .ellipse(at, vec2(3.0 + 7.0 * hash(83, k), 4.0), dark);
        }
        let end = self.oblique(from, along, radius);
        self.ink.convex(&end, mix(bright, self.land.glow, 0.06));
        let face = self.oblique(from, along, radius * 0.9);
        self.solid(&face, self.land.core);
        self.globe(vec2(420.0, 130.0), 34.0, self.land.planet);
        for (x, top, left, right) in [
            (330.0, 570.0, 210.0, 230.0),
            (800.0, 560.0, 260.0, 220.0),
            (1_140.0, 590.0, 200.0, 220.0),
        ] {
            self.peak(x, top, (left, right), 0);
        }
        // Whoever they belonged to was very big.
        for (x, size) in [(230.0, 1.0), (1_060.0, 1.25)] {
            self.horn(vec2(x - 16.0 * size, 690.0), size, -1.0);
            self.horn(vec2(x + 16.0 * size, 690.0), size, 1.0);
        }
        self.shore(84, 680.0, 24.0, 1);
        self.shore(85, 710.0, 20.0, 2);
    }

    /// One of a pair, which curls out to a side.
    fn horn(&mut self, foot: Vec2, size: f32, side: f32) {
        let ground = self.land.ground[1];
        let lit = mix(ground, self.land.sky[0], 0.45);
        let points: Vec<Vec2> = (0..=16)
            .map(|k| {
                let turn = 2.7 * k as f32 / 16.0;
                foot + vec2(side * 44.0 * (1.0 - turn.cos()), -120.0 * turn.sin()) * size
            })
            .collect();
        let wide = |k: usize| 34.0 * size * (1.0 - k as f32 / 17.0);
        self.ink.ribbon(&points, |k| (wide(k), ground));
        for k in (1..14).step_by(2) {
            let across = (points[k + 1] - points[k - 1]).normalize_or_zero().perp();
            let half = across * wide(k) * 0.42;
            self.ink
                .line(points[k] - half, points[k] + half, 3.0 * size, lit);
        }
    }

    /// The round end of a log that goes off along a way.
    fn oblique(&self, at: Vec2, along: Vec2, radius: f32) -> Vec<Vec2> {
        round(Vec2::ZERO, vec2(radius * 0.42, radius), 36)
            .into_iter()
            .map(|p| at + along.rotate(p))
            .collect()
    }

    fn golden(&mut self) {
        self.heart(self.land.sun + vec2(0.0, 10.0), 250.0);
        for (x, y, size) in [
            (330.0, 150.0, 26.0),
            (990.0, 120.0, 34.0),
            (1_090.0, 330.0, 18.0),
        ] {
            self.globe(vec2(x, y), size, self.land.planet);
        }
        self.shore(92, 650.0, 24.0, 0);
        for (k, x) in [70.0, 150.0, 230.0, 1_050.0, 1_130.0, 1_210.0]
            .into_iter()
            .enumerate()
        {
            self.column(x, 560.0 + 40.0 * hash(93, k as i64));
        }
        self.shore(94, 700.0, 26.0, 1);
        self.shore(95, 714.0, 16.0, 2);
    }

    /// The moon has a heart, and the sun is behind it.
    fn heart(&mut self, at: Vec2, size: f32) {
        let curve = |t: f32| {
            let turn = t * TAU;
            let x = 16.0 * turn.sin().powi(3);
            let y = 13.0 * turn.cos()
                - 5.0 * (2.0 * turn).cos()
                - 2.0 * (3.0 * turn).cos()
                - (4.0 * turn).cos();
            vec2(x, -y) / 16.0 * size
        };
        let count = 22;
        let edge: Vec<Vec2> = (0..count)
            .map(|k| at + curve(k as f32 / count as f32))
            .collect();
        let middle = at - vec2(0.0, 30.0);
        let way = vec2(-0.6, -0.8);
        for k in 0..count {
            let (a, b) = (edge[k], edge[(k + 1) % count]);
            let (c, d) = (a.lerp(middle, 0.42), b.lerp(middle, 0.42));
            let out = (a + b) / 2.0 - middle;
            let facing = out.normalize_or_zero().dot(way) + 0.4 * (hash(91, k as i64) - 0.5);
            let paint = |lights: [Color; 4], facing: f32| match facing {
                f if f > 0.7 => lights[0],
                f if f > 0.1 => lights[1],
                f if f > -0.4 => mix(lights[1], lights[2], 0.5),
                _ => lights[2],
            };
            self.ink
                .convex(&[a, b, d, c], paint(self.land.planet, facing));
            let inner = paint(self.land.core, 0.2 - facing * 0.6);
            self.ink.convex(&[c, d, middle], inner);
        }
        let mut rim = edge.clone();
        rim.push(edge[0]);
        self.ink.stroke(
            &rim,
            4.0,
            mix(self.land.core[0], self.land.glow, 0.06),
            false,
        );
    }

    /// All that is left of a temple to supper.
    fn column(&mut self, x: f32, top: f32) {
        let ground = self.land.ground[1];
        let lit = mix(ground, self.land.sky[0], 0.5);
        let toward = if x < self.land.sun.x { 1.0 } else { -1.0 };
        self.ink.rect(x - 17.0, top, 34.0, 200.0, ground);
        let from = if toward > 0.0 { x + 5.0 } else { x - 17.0 };
        self.ink.rect(from, top, 12.0, 200.0, lit);
        for off in [-9.0, 0.0] {
            self.ink
                .rect(x + off - toward, top, 2.0, 200.0, mix(ground, lit, 0.4));
        }
        self.ink.rect(x - 24.0, top - 12.0, 48.0, 13.0, lit);
        self.ink.rect(x - 24.0, top - 2.0, 48.0, 5.0, ground);
    }
}

/// The colours of the title's own sunset, which no world in the game has.
const SUNSET: Land = Land {
    kind: Kind::Emmental,
    name: "",
    promise: "",
    farewell: "",
    sky: [
        hex(0xffc860),
        hex(0xff8450),
        hex(0xe0406c),
        hex(0x90287c),
        hex(0x4a2088),
        hex(0x22185e),
    ],
    sun: vec2(850.0, 190.0),
    disc: hex(0xffeba6),
    glow: hex(0xfff4c0),
    ground: [hex(0x6c2880), hex(0x40206c), hex(0x1c1040)],
    planet: LANDS[0].planet,
    core: LANDS[0].core,
    rind: hex(0xe8a020),
    flesh: hex(0xffd24a),
    mark: hex(0xc06c1c),
    shade: hex(0xb0586c),
};

/// The top of a cheese moon, for the captain to stand on.
pub fn title() -> Print {
    Print::new(RENDER_SCALE, |ink| {
        let mut far = Far {
            ink,
            land: &SUNSET,
            lamp: Lamp {
                way: vec2(-0.6, -0.8),
                ..SUNSET.lamp()
            },
        };
        far.sky();
        let small = vec2(1_176.0, 74.0);
        far.ring(small, 96.0, -0.3, false, hex(0xf07090));
        let red = [0xc43040, 0xa01c3c, 0x6c1440, 0x34123c].map(hex);
        far.globe(small, 46.0, red);
        far.ring(small, 96.0, -0.3, true, hex(0xf07090));
        far.moon(vec2(930.0, 880.0), 480.0);
    })
}

/// Behind the captain when he has won, and when he has run out of rockets.
pub fn won() -> Print {
    Print::new(RENDER_SCALE, |ink| {
        let land = &LANDS[7];
        let mut far = Far {
            ink,
            land,
            lamp: Lamp {
                way: vec2(-0.6, -0.8),
                ..land.lamp()
            },
        };
        far.sky();
        far.heart(vec2(880.0, 260.0), 300.0);
        far.moon(vec2(900.0, 1_280.0), 760.0);
    })
}

pub fn lost() -> Print {
    Print::new(RENDER_SCALE, |ink| {
        let land = &LANDS[0];
        let mut far = Far {
            ink,
            land,
            lamp: land.lamp(),
        };
        far.sky();
        far.globe(vec2(1_120.0, 180.0), 120.0, land.planet);
        far.pit(vec2(1_080.0, 150.0), vec2(26.0, 26.0));
        far.pit(vec2(1_150.0, 210.0), vec2(34.0, 32.0));
        far.peak(620.0, 520.0, (200.0, 190.0), 0);
        far.peak(1_050.0, 500.0, (230.0, 230.0), 0);
        far.moon(vec2(860.0, 1_330.0), 780.0);
    })
}

impl Far<'_> {
    /// Ground close by, in full light, and full of holes.
    fn moon(&mut self, at: Vec2, radius: f32) {
        let tones = self.lamp.tones(self.land.flesh);
        let edge = round(at, Vec2::splat(radius), 80);
        self.ink.convex(&edge, tones.base);
        let way = self.lamp.way;
        self.ink.crescent(&edge, -way, 0.45, f32::MAX, tones.shade);
        self.ink
            .crescent(&edge, vec2(0.0, -1.0), 0.2, 46.0, tones.light);
        self.ink
            .crescent(&edge, vec2(0.0, -1.0), 0.2, 8.0, tones.rim);
        let mark = self.lamp.tones(self.land.mark);
        for k in 0..26 {
            let turn = -TAU / 4.0 + 1.5 * (hash(121, k) - 0.5) * 2.0;
            let deep = 70.0 + 26.0 * (k % 9) as f32;
            let spot = at + Vec2::from_angle(turn) * (radius - deep);
            let wide = 12.0 + 26.0 * hash(122, k);
            let flat = 0.42 + 0.4 * deep / 300.0;
            let hole = round(spot, vec2(wide, wide * flat), 18);
            self.ink.convex(&hole, mark.deep);
            self.ink
                .crescent(&hole, vec2(0.3, 0.95), 0.5, f32::MAX, mark.base);
            self.ink
                .crescent(&hole, vec2(0.3, 0.95), 0.3, 2.6, tones.rim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::cheese;
    use super::*;

    /// How much light a colour gives out, from 0 for black to 1 for white. A screen's numbers
    /// are not in step with its light, so the sRGB curve is undone first.
    fn light_of(colour: Color) -> f32 {
        let part = |part: f32| match part {
            part if part <= 0.040_45 => part / 12.92,
            _ => ((part + 0.055) / 1.055).powf(2.4),
        };
        0.2126 * part(colour.r) + 0.7152 * part(colour.g) + 0.0722 * part(colour.b)
    }

    /// The contrast that web accessibility rules (WCAG 2.1, 1.4.11) ask of a shape that has to
    /// be made out from what is next to it.
    const CONTRAST: f32 = 3.0;

    /// The face is most of a lump. The rind round it is in light and shade, and has a dark edge.
    #[test]
    fn every_lump_is_much_lighter_than_the_brightest_thing_in_its_sky() {
        for (land, sky) in LANDS.iter().zip(all()) {
            let brightest = sky.colours().map(light_of).fold(0.0, f32::max);
            let face = light_of(cheese::face(&land.lamp().tones(land.flesh)));
            let contrast = (face + 0.05) / (brightest + 0.05);
            println!("{}: {contrast:.2}", land.name);
            assert!(contrast >= CONTRAST, "{}: {contrast}", land.name);
        }
    }
}
