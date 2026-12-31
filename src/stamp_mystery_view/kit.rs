//! Tools for drawing the pictures on the stamps: smooth outlines with hard-edged planes of light on them.
//!
//! A drawing is made in its own space, with y up. Every outline is thinned to what can be seen
//! at the size it is drawn, so the same few lines make a poster and a stamp.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::{Ink, Place, Shape, hex, mix};

pub const WHITE: Color = hex(0xfffaf0);
/// The darkest lines, and the black of an eye.
pub const INK: Color = hex(0x1c1030);

/// From a picture towards its light.
const LIGHT: Vec2 = vec2(-0.6, -0.8);
/// What shade does to a colour. It warms it.
const SHADE: Color = hex(0x9a5a92);
const SUN: Color = hex(0xffe8a0);
const MOON: Color = hex(0xc8f0ff);

/// How much of a drawing there is, at one size. All are in units of the finished picture.
#[derive(Debug, Clone, Copy)]
pub struct Detail {
    /// How far an outline may stray from the true curve.
    pub fine: f32,
    /// Smaller things are left out,
    pub speck: f32,
    /// have no soft edge,
    pub soft: f32,
    /// no shaded side,
    pub shaded: f32,
    /// and no lit rim.
    pub rimmed: f32,
}

pub fn shaded(colour: Color, share: f32) -> Color {
    let dark = Color::new(
        colour.r * SHADE.r,
        colour.g * SHADE.g,
        colour.b * SHADE.b,
        colour.a,
    );
    mix(colour, dark, share)
}

/// The edge that catches the light. Cool colours stay cool.
fn rim(colour: Color) -> Color {
    let sun = if colour.b > colour.r { MOON } else { SUN };
    let share = 0.24 + 0.3 * colour.g;
    mix(colour, Color { a: colour.a, ..sun }, share)
}

/// Draws one picture.
pub struct Art<'a> {
    pub ink: &'a mut Ink,
    pub place: Place,
    pub detail: Detail,
    /// What it has been drawn on so far. An edge in the middle of a shape needs no softening.
    pub under: Vec<Vec<Vec2>>,
    /// The corners of the paper that it is on. Whatever goes over the edge is cut off.
    pub paper: (Vec2, Vec2),
}

type Points<'p> = &'p [(f32, f32)];

fn spots(points: Points) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

impl<'a> Art<'a> {
    /// For a figure that moves about, which is drawn afresh in every frame.
    pub fn moving(ink: &'a mut Ink, at: Vec2, scale: f32) -> Self {
        Self {
            ink,
            place: Place::new(at).scaled(scale, scale),
            detail: Detail {
                fine: 0.6,
                speck: 1.6,
                soft: 7.0,
                shaded: 11.0,
                rimmed: 40.0,
            },
            under: Vec::new(),
            paper: (Vec2::splat(-9_999.0), Vec2::splat(9_999.0)),
        }
    }
}

impl Art<'_> {
    /// Draws in a space of its own. `angle` is anticlockwise, and a negative width faces the
    /// other way.
    pub fn within(&mut self, at: (f32, f32), angle: f32, scale: Vec2, draw: impl FnOnce(&mut Art)) {
        let outer = self.place;
        let mut inner = Art {
            ink: self.ink,
            place: Place {
                at: outer.apply(at.into()),
                angle: outer.angle + angle * outer.scale.x.signum(),
                scale: outer.scale * scale,
            },
            detail: self.detail,
            under: std::mem::take(&mut self.under),
            paper: self.paper,
        };
        draw(&mut inner);
        self.under = inner.under;
    }

    pub fn turned(&mut self, at: (f32, f32), angle: f32, draw: impl FnOnce(&mut Art)) {
        self.within(at, angle, Vec2::ONE, draw);
    }

    /// Draws something on both sides, for an animal that faces us.
    pub fn both(&mut self, mut draw: impl FnMut(&mut Art)) {
        for side in [1.0, -1.0] {
            self.within((0.0, 0.0), 0.0, vec2(side, 1.0), &mut draw);
        }
    }

    fn scale(&self) -> f32 {
        self.place.scale.y.abs()
    }

    /// A smooth solid through these points. A point given twice is a sharp corner.
    pub fn blob(&mut self, points: Points, colour: Color) {
        let outline = self.outline(&smooth(&spots(points), true));
        self.solid(&outline, colour);
    }

    /// The same for something that faces us. The points are those of its right side, from the
    /// top to the bottom. One in the middle, at 0 across, is not repeated.
    pub fn whole(&mut self, half: Points, colour: Color) {
        let left = half.iter().rev().filter(|&&(x, _)| x != 0.0);
        let points: Vec<(f32, f32)> = half
            .iter()
            .copied()
            .chain(left.map(|&(x, y)| (-x, y)))
            .collect();
        self.blob(&points, colour);
    }

    /// A solid with straight edges.
    pub fn cut(&mut self, points: Points, colour: Color) {
        let outline = self.outline(&spots(points));
        self.solid(&outline, colour);
    }

    /// A smooth marking, with no light on it.
    pub fn mark(&mut self, points: Points, colour: Color) {
        let outline = self.outline(&smooth(&spots(points), true));
        self.paint(&outline, colour);
    }

    /// A marking with straight edges.
    pub fn flat(&mut self, points: Points, colour: Color) {
        let outline = self.outline(&spots(points));
        self.paint(&outline, colour);
    }

    /// A round solid.
    pub fn ball(&mut self, at: (f32, f32), radii: (f32, f32), colour: Color) {
        let outline = self.outline(&round(at.into(), radii.into()));
        self.solid(&outline, colour);
    }

    /// A round marking.
    pub fn dot(&mut self, at: (f32, f32), radii: (f32, f32), colour: Color) {
        let outline = self.outline(&round(at.into(), radii.into()));
        self.paint(&outline, colour);
    }

    /// The same, leaning.
    pub fn spot(&mut self, at: (f32, f32), radii: (f32, f32), lean: f32, colour: Color) {
        self.turned(at, lean, |art| art.dot((0.0, 0.0), radii, colour));
    }

    /// A smooth line.
    pub fn line(&mut self, points: Points, width: f32, colour: Color) {
        let points = self.thinned(&smooth(&spots(points), false), false);
        let width = width * self.scale();
        let size = extent(&points);
        if width < 0.35 || size < self.detail.speck * 1.5 {
            return;
        }
        if size > self.detail.soft {
            self.ink.stroke(&points, width, colour, false);
            return;
        }
        let last = points.len() - 1;
        let side = |i: usize| {
            let along = points[(i + 1).min(last)] - points[i.saturating_sub(1)];
            along.normalize_or_zero().perp() * width / 2.0
        };
        let edge =
            |way: f32| -> Vec<Vec2> { (0..=last).map(|i| points[i] + side(i) * way).collect() };
        strip(self.ink, &edge(1.0), &edge(-1.0), colour);
    }

    /// A leg, a tail, a neck: a smooth solid along these points, each with its width there.
    pub fn limb(&mut self, points: &[(f32, f32, f32)], colour: Color) {
        let outline = self.outline(&tube(points));
        self.solid(&outline, colour);
    }

    /// The same as a marking.
    pub fn stripe(&mut self, points: &[(f32, f32, f32)], colour: Color) {
        let outline = self.outline(&tube(points));
        self.paint(&outline, colour);
    }

    /// An eye: its white or iris, a rim, and a pupil that looks somewhere, with a glint.
    /// `look` goes from -1 to 1 each way.
    pub fn eye(&mut self, at: (f32, f32), size: f32, iris: Color, look: (f32, f32)) {
        self.disc(at, size * 1.2, INK);
        self.disc(at, size, iris);
        let pupil = (at.0 + look.0 * size * 0.4, at.1 + look.1 * size * 0.4);
        self.disc(pupil, size * 0.6, INK);
        self.glint((pupil.0, pupil.1), size * 0.62);
    }

    /// A small dark eye.
    pub fn bead(&mut self, at: (f32, f32), size: f32) {
        self.disc(at, size, INK);
        self.glint(at, size);
    }

    /// Part of an eye, which stays round and is never left out, however small.
    fn disc(&mut self, at: (f32, f32), size: f32, colour: Color) {
        let shown = size * self.scale();
        let count = ((shown.sqrt() * 5.0) as usize).clamp(6, 28);
        let middle = self.place.apply(at.into());
        let outline: Vec<Vec2> = (0..count)
            .map(|k| middle + Vec2::from_angle((k as f32 + 0.5) / count as f32 * TAU) * shown)
            .collect();
        if shown * 2.0 > self.detail.soft {
            self.ink.convex(&outline, colour);
        } else {
            let half = count / 2;
            let back: Vec<Vec2> = (0..=half).map(|k| outline[(count - k) % count]).collect();
            strip(self.ink, &outline[..=half], &back, colour);
        }
    }

    /// The light in a dark eye of this size.
    pub fn glint(&mut self, at: (f32, f32), size: f32) {
        let side = self.place.scale.x.signum();
        let at = (at.0 - side * size * 0.32, at.1 + size * 0.36);
        self.dot(at, (size * 0.32, size * 0.32), WHITE);
    }

    /// A lid over the top of an eye, which slopes down by `slant` towards the middle.
    pub fn lid(&mut self, at: (f32, f32), size: f32, open: f32, slant: f32, colour: Color) {
        let (r, y) = (size * 1.32, at.1 + size * (open * 2.0 - 1.0));
        let mut points = vec![(at.0 - r, y - slant), (at.0 + r, y + slant)];
        points.extend((0..=8).map(|k| {
            let turn = PI * k as f32 / 8.0;
            (
                at.0 + turn.cos() * r,
                (at.1 + turn.sin() * r).max(y - slant),
            )
        }));
        self.flat(&points, colour);
        self.line(
            &[(at.0 - r, y - slant), (at.0 + r, y + slant)],
            size * 0.24,
            INK,
        );
    }

    /// From the drawing's space to the picture's, with no more points than can be seen.
    fn outline(&self, points: &[Vec2]) -> Vec<Vec2> {
        self.thinned(points, true)
    }

    fn thinned(&self, points: &[Vec2], closed: bool) -> Vec<Vec2> {
        let placed: Vec<Vec2> = points.iter().map(|&at| self.place.apply(at)).collect();
        thin(&placed, self.detail.fine, closed)
    }

    fn paint(&mut self, outline: &[Vec2], colour: Color) {
        let soft = extent(outline) > self.detail.soft && !self.is_inside(outline);
        self.fill(outline, colour, soft);
    }

    fn fill(&mut self, outline: &[Vec2], colour: Color, soft: bool) {
        let outline = self.trimmed(outline);
        if outline.len() < 3 || extent(&outline) < self.detail.speck {
            return;
        }
        let flipped: Vec<(f32, f32)> = outline.iter().map(|at| (at.x, -at.y)).collect();
        let (shape, whole) = (Shape::new(&flipped), Place::new(Vec2::ZERO));
        if soft {
            self.ink.shape(&shape, &whole, colour);
        } else {
            self.ink.hard = true;
            self.ink.shape(&shape, &whole, colour);
            self.ink.hard = false;
        }
    }

    /// Whether all of an outline lies on what has been drawn.
    fn is_inside(&self, outline: &[Vec2]) -> bool {
        outline
            .iter()
            .all(|&at| self.under.iter().any(|shape| holds(shape, at)))
    }

    /// Cuts an outline off at the edges of the paper.
    fn trimmed(&self, outline: &[Vec2]) -> Vec<Vec2> {
        let (low, high) = self.paper;
        let mut outline = outline.to_vec();
        for (axis, sign, limit) in [
            (0, 1.0, low.x),
            (0, -1.0, -high.x),
            (1, 1.0, low.y),
            (1, -1.0, -high.y),
        ] {
            let side = |at: Vec2| at[axis] * sign - limit;
            if outline.iter().all(|&at| side(at) >= 0.0) {
                continue;
            }
            let count = outline.len();
            let mut left = Vec::with_capacity(count + 2);
            for i in 0..count {
                let (a, b) = (outline[i], outline[(i + 1) % count]);
                let (from, to) = (side(a), side(b));
                if from >= 0.0 {
                    left.push(a);
                }
                if (from > 0.0 && to < 0.0) || (from < 0.0 && to > 0.0) {
                    left.push(a.lerp(b, from / (from - to)));
                }
            }
            outline = left;
        }
        outline
    }

    fn solid(&mut self, outline: &[Vec2], colour: Color) {
        self.paint(outline, colour);
        let outline = &self.trimmed(outline);
        self.under.push(outline.clone());
        let size = extent(outline);
        if size > self.detail.shaded {
            self.side(outline, -LIGHT, 0.36, f32::MAX, shaded(colour, 0.6));
        }
        if size > self.detail.rimmed {
            self.side(outline, LIGHT, 0.2, 0.03 * size + 0.8, rim(colour));
        }
    }

    /// Paints the side that faces `way`, up to a hard edge, in a share of what is there. The
    /// outline may have hollows.
    fn side(&mut self, outline: &[Vec2], way: Vec2, share: f32, most: f32, colour: Color) {
        let count = outline.len();
        if count < 3 {
            return;
        }
        let area: f32 = (0..count)
            .map(|i| outline[i].perp_dot(outline[(i + 1) % count]))
            .sum();
        let deep: Vec<f32> = (0..count)
            .map(|i| {
                let (before, after) = (outline[(i + count - 1) % count], outline[(i + 1) % count]);
                let along = (outline[i] - before).normalize_or_zero()
                    + (after - outline[i]).normalize_or_zero();
                let out = -along.normalize_or_zero().perp() * area.signum();
                let facing = out.dot(way);
                if facing < 0.05 {
                    return 0.0;
                }
                (through(outline, i, -way) * share).min(most * facing)
            })
            .collect();
        let Some(start) = (0..count).find(|&i| deep[i] <= 0.0) else {
            return;
        };
        let mut run: Vec<usize> = vec![start];
        for k in 1..=count {
            let i = (start + k) % count;
            run.push(i);
            if deep[i] > 0.0 {
                continue;
            }
            if run.len() > 2 {
                let edge: Vec<Vec2> = run.iter().map(|&i| outline[i]).collect();
                let inner: Vec<Vec2> = run.iter().map(|&i| outline[i] - way * deep[i]).collect();
                strip(self.ink, &edge, &inner, colour);
            }
            run = vec![i];
        }
    }
}

/// Fills between two lines of as many points, with no soft edge.
pub fn strip(ink: &mut Ink, a: &[Vec2], b: &[Vec2], colour: Color) {
    let count = a.len().min(b.len());
    let points: Vec<Vec2> = a.iter().zip(b).flat_map(|(&a, &b)| [a, b]).collect();
    let triangles: Vec<[u16; 3]> = (1..count as u16)
        .flat_map(|i| {
            [
                [i * 2 - 2, i * 2, i * 2 + 1],
                [i * 2 - 2, i * 2 + 1, i * 2 - 1],
            ]
        })
        .collect();
    ink.triangles(&points, &triangles, |at| at, colour);
}

fn holds(outline: &[Vec2], at: Vec2) -> bool {
    let count = outline.len();
    let crossed = (0..count).filter(|&i| {
        let (a, b) = (outline[i], outline[(i + 1) % count]);
        (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x)
    });
    crossed.count() % 2 == 1
}

/// How far it is from a corner of an outline to the first edge that way.
fn through(outline: &[Vec2], corner: usize, way: Vec2) -> f32 {
    let count = outline.len();
    let from = outline[corner];
    let far = (0..count)
        .filter(|&i| i != corner && (i + 1) % count != corner)
        .filter_map(|i| {
            let (a, b) = (outline[i] - from, outline[(i + 1) % count] - from);
            let edge = b - a;
            let turn = way.perp_dot(edge);
            let along = a.perp_dot(way) / turn;
            let far = a.perp_dot(edge) / turn;
            (turn != 0.0 && (-0.001..=1.001).contains(&along) && far > 0.01).then_some(far)
        })
        .fold(f32::INFINITY, f32::min);
    if far.is_finite() { far } else { 0.0 }
}

pub fn extent(points: &[Vec2]) -> f32 {
    let Some(&first) = points.first() else {
        return 0.0;
    };
    let (low, high) = points.iter().fold((first, first), |(low, high), &at| {
        (low.min(at), high.max(at))
    });
    (high - low).max_element()
}

fn round(at: Vec2, radii: Vec2) -> Vec<Vec2> {
    (0..48)
        .map(|k| at + Vec2::from_angle(k as f32 / 48.0 * TAU) * radii)
        .collect()
}

/// A curve through all the points. Two in the same place make a corner.
fn smooth(points: &[Vec2], closed: bool) -> Vec<Vec2> {
    const PIECES: usize = 10;
    let count = points.len();
    if count < 3 {
        return points.to_vec();
    }
    let at = |i: isize| {
        if closed {
            points[i.rem_euclid(count as isize) as usize]
        } else {
            points[i.clamp(0, count as isize - 1) as usize]
        }
    };
    let mut curve = Vec::with_capacity(count * PIECES);
    let spans = if closed { count } else { count - 1 };
    for i in 0..spans as isize {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        if b == c {
            continue;
        }
        // The pull at each end is no longer than the span, which keeps short spans tidy.
        let reach = (c - b).length();
        let pull = |v: Vec2| v.normalize_or_zero() * (v.length() / 2.0).min(reach);
        let (from, to) = (pull(c - a), pull(d - b));
        for k in 0..PIECES {
            let t = k as f32 / PIECES as f32;
            let (t2, t3) = (t * t, t * t * t);
            curve.push(
                b * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + from * (t3 - 2.0 * t2 + t)
                    + c * (3.0 * t2 - 2.0 * t3)
                    + to * (t3 - t2),
            );
        }
    }
    if !closed {
        curve.push(points[count - 1]);
    }
    curve
}

/// The outline of something long, round at both ends.
fn tube(points: &[(f32, f32, f32)]) -> Vec<Vec2> {
    let middle: Vec<Vec2> = points.iter().map(|&(x, y, _)| vec2(x, y)).collect();
    let line = smooth(&middle, false);
    let last = line.len() - 1;
    let width = |i: usize| {
        let place = i as f32 / last as f32 * (points.len() - 1) as f32;
        let k = (place as usize).min(points.len() - 2);
        let t = place - k as f32;
        let t = t * t * (3.0 - 2.0 * t);
        (points[k].2 + (points[k + 1].2 - points[k].2) * t) / 2.0
    };
    let way =
        |i: usize| (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize_or(Vec2::Y);
    let mut outline: Vec<Vec2> = (0..=last)
        .map(|i| line[i] + way(i).perp() * width(i))
        .collect();
    let cap = |at: Vec2, first: Vec2, wide: f32| {
        (1..8).map(move |k| at + Vec2::from_angle(-PI * k as f32 / 8.0).rotate(first) * wide)
    };
    outline.extend(cap(line[last], way(last).perp(), width(last)));
    outline.extend((0..=last).rev().map(|i| line[i] - way(i).perp() * width(i)));
    outline.extend(cap(line[0], -way(0).perp(), width(0)));
    outline
}

/// Leaves out points that make less than `fine` of difference.
fn thin(points: &[Vec2], fine: f32, closed: bool) -> Vec<Vec2> {
    let count = points.len();
    if count < 4 {
        return points.to_vec();
    }
    let mut keep = vec![false; count];
    keep[0] = true;
    let mut spans = Vec::new();
    if closed {
        let far = (0..count)
            .max_by(|&a, &b| {
                let away = |i: usize| points[i].distance_squared(points[0]);
                away(a).total_cmp(&away(b))
            })
            .unwrap_or(0);
        keep[far] = true;
        spans.extend([(0, far), (far, count)]);
    } else {
        keep[count - 1] = true;
        spans.push((0, count - 1));
    }
    while let Some((from, to)) = spans.pop() {
        let (a, b) = (points[from], points[to % count]);
        let along = b - a;
        let off = |i: usize| {
            let at = points[i] - a;
            let t = (at.dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
            (at - along * t).length()
        };
        let Some(worst) = (from + 1..to).max_by(|&i, &j| off(i).total_cmp(&off(j))) else {
            continue;
        };
        if off(worst) > fine {
            keep[worst] = true;
            spans.extend([(from, worst), (worst, to)]);
        }
    }
    (0..count).filter(|&i| keep[i]).map(|i| points[i]).collect()
}
