//! The eight skeletons, each in the seven parts that a hall hides.
//!
//! A dinosaur is drawn from its left side turned to face right, about 1,000 units long, with
//! the ground at 0. One function serves for the finished skeleton, for its outline in the
//! gauges, and for the bones that lie about in the halls.

mod allosaurus;
mod baryonyx;
mod brachiosaurus;
mod compsognathus;
mod kentrosaurus;
mod oviraptor;
mod pachycephalosaurus;
mod parasaurolophus;
mod tools;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DARK, brush};
use crate::museum_night::{HALLS, PARTS, Part};
use crate::shared::ink::{Ink, Print, hex};
use tools::Bones;

/// The limbs on the far side are drawn first, and are darker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Far,
    Near,
}

struct Mount {
    draw: fn(&mut Bones, Part, Side),
    /// The lowest and highest corner of the whole, in its own units.
    low: Vec2,
    high: Vec2,
    /// How long it is from its snout to the end of its tail, along its bones: in its own
    /// units, and in metres when it lived, which Wikipedia says.
    along: f32,
    metres: f32,
}

const MOUNTS: [Mount; HALLS] = [
    Mount {
        draw: compsognathus::draw,
        low: vec2(0.0, 0.0),
        high: vec2(875.0, 372.0),
        along: 915.0,
        metres: 1.25,
    },
    Mount {
        draw: oviraptor::draw,
        low: vec2(-8.0, 0.0),
        high: vec2(765.0, 560.0),
        along: 851.0,
        metres: 1.8,
    },
    Mount {
        draw: pachycephalosaurus::draw,
        low: vec2(0.0, 0.0),
        high: vec2(908.0, 470.0),
        along: 940.0,
        metres: 4.5,
    },
    Mount {
        draw: parasaurolophus::draw,
        low: vec2(0.0, 0.0),
        high: vec2(938.0, 470.0),
        along: 989.0,
        metres: 9.0,
    },
    Mount {
        draw: kentrosaurus::draw,
        low: vec2(-94.0, 0.0),
        high: vec2(910.0, 450.0),
        along: 938.0,
        metres: 4.5,
    },
    Mount {
        draw: baryonyx::draw,
        low: vec2(0.0, 0.0),
        high: vec2(990.0, 385.0),
        along: 1_005.0,
        metres: 9.0,
    },
    Mount {
        draw: allosaurus::draw,
        low: vec2(0.0, 0.0),
        high: vec2(955.0, 450.0),
        along: 983.0,
        metres: 8.5,
    },
    Mount {
        draw: brachiosaurus::draw,
        low: vec2(20.0, 0.0),
        high: vec2(890.0, 600.0),
        along: 1_028.0,
        metres: 20.0,
    },
];

/// Where a skeleton stands: its middle is over `foot`, and it fits in `room`.
#[derive(Debug, Clone, Copy)]
pub struct Stand {
    pub foot: Vec2,
    pub scale: f32,
    offset: f32,
    /// Units of the picture for a metre of the animal.
    pub metre: f32,
}

impl Stand {
    /// `hall` counts from 1.
    pub fn new(hall: usize, foot: Vec2, room: Vec2) -> Self {
        let mount = &MOUNTS[hall - 1];
        let size = mount.high - mount.low;
        let scale = (room.x / size.x).min(room.y / size.y);
        Self {
            foot,
            scale,
            offset: (mount.low.x + mount.high.x) / 2.0 * scale,
            metre: mount.along / mount.metres * scale,
        }
    }

    fn origin(&self) -> Vec2 {
        self.foot - vec2(self.offset, 0.0)
    }

    /// Half of its width in the picture.
    pub fn half(&self, hall: usize) -> f32 {
        let mount = &MOUNTS[hall - 1];
        (mount.high.x - mount.low.x) / 2.0 * self.scale
    }
}

/// The parts from the back to the front, since they overlap.
const ORDER: [(Part, Side); 11] = [
    (Part::FrontLegs, Side::Far),
    (Part::BackLegs, Side::Far),
    (Part::Ribs, Side::Far),
    (Part::Tail, Side::Near),
    (Part::Back, Side::Near),
    (Part::Neck, Side::Near),
    (Part::Ribs, Side::Near),
    (Part::BackLegs, Side::Near),
    (Part::FrontLegs, Side::Near),
    (Part::Skull, Side::Far),
    (Part::Skull, Side::Near),
];

fn number(part: Part) -> usize {
    PARTS.iter().position(|&it| it == part).unwrap_or(0)
}

/// Draws the parts for which `shows` is true, all at once.
pub fn draw(ink: &mut Ink, hall: usize, stand: &Stand, shows: impl Fn(usize) -> bool) {
    for (part, side) in ORDER {
        if shows(number(part)) {
            let brush = brush(ink, stand.origin(), stand.scale);
            (MOUNTS[hall - 1].draw)(&mut Bones::new(brush), part, side);
        }
    }
}

/// The outline of the whole, in one colour.
fn shadow(ink: &mut Ink, hall: usize, stand: &Stand, grow: f32, paint: Color) {
    for (part, side) in ORDER {
        let brush = brush(ink, stand.origin(), stand.scale).flat(grow, paint);
        (MOUNTS[hall - 1].draw)(&mut Bones::new(brush), part, side);
    }
}

/// How large a bone is where it lies.
const TOKEN: Vec2 = vec2(46.0, 34.0);

/// One part by itself, as it lies in its hall, with its middle at the origin.
fn token(hall: usize, which: usize) -> Print {
    let mount = &MOUNTS[hall - 1];
    let sides = ORDER.iter().filter(|(part, _)| number(*part) == which);
    // Limbs of the far side would only be in the way.
    let near = |ink: &mut Ink, at: Vec2, scale: f32, edge: Option<(f32, Color)>| {
        for &(part, side) in sides.clone() {
            if side == Side::Far && part != Part::Skull {
                continue;
            }
            let mut brush = Brush::small(ink, at, scale);
            if let Some((grow, paint)) = edge {
                brush = brush.flat(grow, paint);
            }
            (mount.draw)(&mut Bones::chunky(brush), part, side);
        }
    };
    let (low, high) = Print::new(1.0, |ink| near(ink, Vec2::ZERO, 1.0, None)).bounds();
    let size = high - low;
    let scale = (TOKEN / size).min_element().min(0.42);
    let at = -(low + high) / 2.0 * scale;
    Print::new(1.5, |ink| {
        near(ink, at, scale, Some((3.0, CREAM)));
        ink.hard = true;
        near(ink, at, scale, Some((1.8, DARK)));
        ink.hard = false;
        near(ink, at, scale, None);
    })
}

/// Where the gauges show how much of the dinosaur has been found.
pub const GAUGE: Vec2 = vec2(640.0, 46.0);

/// Everything of one hall's dinosaur that is drawn in play.
pub struct Bits {
    pub tokens: Vec<Print>,
    /// The whole of it, not found yet.
    pub missing: Print,
    /// The parts of it, found.
    found: Kit,
}

impl Bits {
    pub fn new(hall: usize) -> Self {
        let stand = Stand::new(hall, GAUGE, vec2(168.0, 41.0));
        Self {
            tokens: (0..PARTS.len()).map(|which| token(hall, which)).collect(),
            missing: Print::new(1.5, |ink| {
                shadow(ink, hall, &stand, 0.0, hex(0x8a5cc8));
            }),
            found: Kit::new(hall, stand),
        }
    }

    pub fn gauge(&self, ink: &mut Ink, found: impl Fn(usize) -> bool) {
        if !(0..PARTS.len()).all(&found) {
            ink.print(&self.missing);
        }
        self.found
            .show(ink, |which| found(which).then_some(|at| at));
    }
}

/// A finished skeleton, printed in its parts, which can fly about.
pub struct Kit {
    pub stand: Stand,
    prints: Vec<(usize, Print)>,
}

impl Kit {
    pub fn new(hall: usize, stand: Stand) -> Self {
        let prints = ORDER
            .into_iter()
            .map(|(part, side)| {
                let print = Print::new(1.5, |ink| {
                    let brush = brush(ink, stand.origin(), stand.scale);
                    (MOUNTS[hall - 1].draw)(&mut Bones::new(brush), part, side);
                });
                (number(part), print)
            })
            .collect();
        Self { stand, prints }
    }

    /// `place` says where each corner of a part goes. A part for which it says nothing is
    /// left out.
    pub fn show<F: Fn(Vec2) -> Vec2>(&self, ink: &mut Ink, place: impl Fn(usize) -> Option<F>) {
        for (which, print) in &self.prints {
            if let Some(place) = place(*which) {
                ink.print_by(print, place);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The figure beside each is as large as these say, so they must fit what is drawn.
    #[test]
    fn every_skeleton_is_as_large_as_it_says() {
        for hall in 1..=HALLS {
            let mount = &MOUNTS[hall - 1];
            let stand = Stand {
                foot: Vec2::ZERO,
                scale: 1.0,
                offset: 0.0,
                metre: 1.0,
            };
            let whole = Print::new(1.0, |ink| draw(ink, hall, &stand, |_| true));
            let (low, high) = whole.bounds();
            let near = |a: f32, b: f32| assert!((a - b).abs() < 18.0, "hall {hall}: {a} not {b}");
            near(low.x, mount.low.x);
            near(high.x, mount.high.x);
            near(-low.y, mount.high.y);
            near(-high.y, mount.low.y);
            // Along its curves it is longer than it is wide, but not by much more than a neck.
            let straight = high.x - low.x;
            assert!(mount.along > straight * 0.88, "hall {hall}");
            assert!(mount.along < straight * 1.35, "hall {hall}");
        }
    }
}
