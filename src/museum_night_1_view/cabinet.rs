//! Every skeleton, printed once at each size that it is shown: as seven bones to be found, as
//! a small one in the gauges, and as the great one that is the prize.

use std::cell::Cell;
use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::guard::star;
use super::kit::{Brush, CREAM, DARK, Paint, WARM};
use super::skeletons::{LAYERS, SKELETONS, Skeleton};
use crate::museum_night::{PARTS, Part};
use crate::shared::ink::{Ink, Print, fade, hex};

/// The room that a great skeleton has, and where its floor is.
const STAGE: Vec2 = vec2(1_120.0, 400.0);
/// The most room that the guard has, who towers over the smallest.
const HEADROOM: f32 = 514.0;
pub const FLOOR: f32 = 562.0;
/// How many metres high the guard is, in the cap, and how much of that wide.
const GUARD: (f32, f32) = (1.6, 0.86);

/// The room that a small one has in the gauges.
pub const SMALL: Vec2 = vec2(128.0, 44.0);
const MISSING: Color = hex(0x6c64c0);

pub struct Exhibit {
    /// The seven, as large as they are in a hall.
    bones: Vec<Print>,
    /// In the order of the parts, whole and still missing. The origin is the middle.
    small: Vec<(Print, Print)>,
    /// In the order that they are painted, and which part each belongs to.
    great: Vec<(usize, Print)>,
    /// Units of the picture for each unit of the skeleton, on its stage.
    pub scale: f32,
    /// Where the skeleton's own origin goes, and the guard that shows how big it is.
    pub origin: Vec2,
    pub guard: Vec2,
    /// How high the guard is.
    pub high: f32,
}

/// The left, top, right and bottom of a print, as its two corners.
fn bounds(print: &Print) -> (Vec2, Vec2) {
    let reach = Cell::new((Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)));
    Print::new(1.0, |ink| {
        ink.print_by(print, |at| {
            let (low, high) = reach.get();
            reach.set((low.min(at), high.max(at)));
            at
        });
    });
    reach.get()
}

impl Exhibit {
    fn new(render_scale: f32, it: &Skeleton) -> Self {
        let (left, right, top) = it.reach;
        let tall = GUARD.0 * it.metre;
        let gap = 0.12 * it.metre + 20.0;
        let wide = right - left + gap + tall * GUARD.1;
        let scale = (STAGE.x / wide).min(STAGE.y / top).min(HEADROOM / tall);
        let start = 640.0 - wide * scale / 2.0;
        let origin = vec2(start + (tall * GUARD.1 + gap - left) * scale, FLOOR);

        let bones = PARTS.map(|part| bone(render_scale, it, part)).into();
        let size = (SMALL.x / (right - left)).min(SMALL.y / top);
        let at = vec2(-(left + right) / 2.0, top / 2.0) * size;
        let small = PARTS
            .map(|part| {
                let print = |paint: Paint| {
                    Print::new(render_scale, |ink| {
                        let mut brush = Brush::new(ink, at, Vec2::splat(size));
                        brush.paint = paint;
                        for far in [true, false] {
                            if LAYERS.contains(&(part, far)) {
                                (it.draw)(&mut brush, part, far);
                            }
                        }
                    })
                };
                (print(Paint::Whole), print(Paint::Flat(MISSING)))
            })
            .into();
        let great = LAYERS
            .map(|(part, far)| {
                let which = PARTS.iter().position(|&it| it == part).unwrap_or_default();
                let print = Print::new(render_scale, |ink| {
                    let mut brush = Brush::new(ink, Vec2::ZERO, Vec2::splat(scale));
                    (it.draw)(&mut brush, part, far);
                });
                (which, print)
            })
            .into();
        Self {
            bones,
            small,
            great,
            scale,
            origin,
            // Well clear of the curtain, where even the smallest is easy to find.
            guard: vec2((start + tall * GUARD.1 / 2.0 * scale).max(150.0), FLOOR),
            high: tall * scale,
        }
    }

    pub fn all(render_scale: f32) -> Vec<Self> {
        SKELETONS
            .iter()
            .map(|it| Self::new(render_scale, it))
            .collect()
    }

    /// Shows a bone in its hall, with light behind it. It is never still.
    pub fn draw_bone(&self, ink: &mut Ink, which: usize, at: Vec2, time: f32) {
        let time = time + which as f32 * 0.7;
        let at = at + vec2(0.0, 3.0 * (time * 2.6).sin());
        for (reach, strength) in [(31.0, 0.16), (22.0, 0.22)] {
            ink.circle(at, reach + 1.5 * (time * 4.0).sin(), fade(WARM, strength));
        }
        for k in 0..3 {
            // Glints, one after another.
            let shine = (time * 1.1 + k as f32 / 3.0).fract();
            let way =
                Vec2::from_angle(k as f32 * 2.2 + (time * 1.1 + k as f32 / 3.0).floor() * 1.7);
            let mut brush = Brush::new(ink, at + way * 27.0, Vec2::ONE);
            star(&mut brush, (0.0, 0.0), 7.0 * (shine * PI).sin(), CREAM);
        }
        ink.print_at(&self.bones[which], at, 1.0);
    }

    /// The same bone, flying up as it is found. `size` is 1 as it leaves the hall.
    pub fn draw_loose(&self, ink: &mut Ink, which: usize, at: Vec2, size: f32) {
        ink.print_at(&self.bones[which], at, size);
    }

    /// The small skeleton, with this middle. Parts that are not found are only a shape.
    pub fn draw_small(&self, ink: &mut Ink, at: Vec2, found: impl Fn(usize) -> bool) {
        for pass in [false, true] {
            for (which, (whole, missing)) in self.small.iter().enumerate() {
                if found(which) == pass {
                    ink.print_at(if pass { whole } else { missing }, at, 1.0);
                }
            }
        }
    }

    /// The great skeleton. `off` says how far each part is from its place, and how far it is
    /// turned; without that, it is not there yet.
    pub fn draw_great(&self, ink: &mut Ink, off: impl Fn(usize) -> Option<(Vec2, f32)>) {
        for (which, print) in &self.great {
            match off(*which) {
                None => {}
                Some((away, 0.0)) if away == Vec2::ZERO => ink.print_at(print, self.origin, 1.0),
                Some((away, turn)) => {
                    let middle = vec2(0.0, -150.0) * self.scale;
                    let way = Vec2::from_angle(turn);
                    ink.print_by(print, |at| {
                        self.origin + away + middle + way.rotate(at - middle)
                    });
                }
            }
        }
    }

    /// Shows the whole of it anywhere, at a share of its size, and the other way round if
    /// `size` is less than nothing.
    pub fn draw_at(&self, ink: &mut Ink, feet: Vec2, size: f32) {
        for (_, print) in &self.great {
            ink.print_by(print, |at| feet + at * vec2(size, size.abs()));
        }
    }
}

/// Prints a part about as large as the square it lies in, with its middle at the origin. A long
/// one is a little longer, and lies aslant.
fn bone(render_scale: f32, it: &Skeleton, part: Part) -> Print {
    let draw = |ink: &mut Ink, at: Vec2, size: f32, turn: f32, edge: f32| {
        let mut brush = Brush::new(ink, at, Vec2::splat(size));
        brush.place.angle = turn;
        brush.edged(edge, |brush| (it.draw)(brush, part, false));
    };
    let rough = Print::new(1.0, |ink| draw(ink, Vec2::ZERO, 0.4, 0.0, 0.0));
    let (low, high) = bounds(&rough);
    let size = (high - low) / 0.4;
    let turn = if size.x > size.y * 2.2 { 0.32 } else { 0.0 };
    let scale = (60.0 / size.x)
        .min(41.0 / size.y)
        .min(38.0 / size.element_product().sqrt());
    let print = |at: Vec2| Print::new(render_scale, |ink| draw(ink, at, scale, turn, 1.7));
    let (low, high) = bounds(&print(Vec2::ZERO));
    print(-(low + high) / 2.0)
}

/// Behind the small skeleton, so that it is a hole to be filled.
pub fn tray(ink: &mut Ink, at: Vec2) {
    let half = SMALL / 2.0 + vec2(9.0, 4.0);
    ink.rect(
        at.x - half.x,
        at.y - half.y,
        half.x * 2.0,
        half.y * 2.0,
        hex(0x34308c),
    );
    ink.rect(
        at.x - half.x + 2.0,
        at.y - half.y + 2.0,
        half.x * 2.0 - 4.0,
        half.y * 2.0 - 4.0,
        DARK,
    );
}
