//! What is laid out beside a course: the sights of its event, cocoa stalls and the crowd.
//! Nothing here ever stands on the course, or hides any of it.

use super::view::{ACROSS, TILT};
use super::{crowd, props};
use crate::shared::random::hash;
use crate::tea_tray_derby::{BANK, Course, WIDTH};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Prop(usize),
    Fan {
        kind: usize,
        which: usize,
    },
    /// A pole, with a rope of flags to the next one down.
    Pole {
        side: f32,
        which: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    pub x: f32,
    pub along: f32,
    pub kind: Kind,
}

/// Everything beside one course, from the top of the mountain to the bottom.
pub struct Fair {
    pub sights: Vec<Sight>,
}

const POLES: f32 = 170.0;
/// The outer edge of where the crowd stands, from the edge of the course.
const STAND: f32 = BANK + 62.0;

/// Where a pole stands.
pub fn pole(course: &Course, side: f32, which: usize) -> (f32, f32) {
    let along = which as f32 * POLES - 300.0;
    let (left, right) = course.edges(along);
    let edge = if side < 0.0 { left } else { right };
    (edge + side * (BANK + 6.0), along)
}

impl Fair {
    /// `run` is from 1.
    pub fn new(course: &Course, run: usize) -> Self {
        let mut sights = Vec::new();
        let end = course.length + 900.0;
        for side in [-1.0, 1.0] {
            let seed = run as u64 * 2 + u64::from(side > 0.0);
            let chance = |k: i64| hash(97 + seed, k);
            let edge = |along: f32| {
                let (left, right) = course.edges(along);
                if side < 0.0 { left } else { right }
            };

            let mut along = -240.0 + 120.0 * chance(-1);
            let mut turn = if side < 0.0 { 0 } else { 2 };
            while along < end {
                let prop = match turn % 5 {
                    4 => props::STALL,
                    _ => turn % props::EACH,
                };
                // The course may bend under something tall, further up the picture.
                let tall = props::TALL / (ACROSS * TILT);
                let out = (0..=8)
                    .map(|k| edge(along + 30.0 - (tall + 30.0) * k as f32 / 8.0) * side)
                    .fold(f32::MIN, f32::max);
                let half = props::width(run, prop) / ACROSS / 2.0;
                sights.push(Sight {
                    x: (out + STAND + half) * side,
                    along,
                    kind: Kind::Prop(prop),
                });
                along += 330.0 + 90.0 * chance(turn as i64);
                turn += 1;
            }

            for k in 0..((end + 260.0) / 52.0) as i64 {
                let along = k as f32 * 52.0 - 260.0 + 20.0 * chance(1_000 + k);
                // They gather in knots, and all turn out at the start and the finish.
                let keen = along < 260.0 || (along - course.length).abs() < 420.0;
                if chance(3_000 + k / 5) > if keen { 0.68 } else { 0.5 } {
                    continue;
                }
                sights.push(Sight {
                    x: edge(along) + side * (BANK + 20.0 + 34.0 * chance(2_000 + k)),
                    along,
                    kind: Kind::Fan {
                        kind: (chance(4_000 + k) * crowd::KINDS as f32) as usize,
                        which: (chance(5_000 + k) * 97.0) as usize,
                    },
                });
            }

            for which in 0..((end + 300.0) / POLES) as usize {
                let (x, along) = pole(course, side, which);
                sights.push(Sight {
                    x,
                    along,
                    kind: Kind::Pole { side, which },
                });
            }
        }
        sights.retain(|sight| (-700.0..WIDTH + 700.0).contains(&sight.x));
        sights.sort_by(|a, b| a.along.total_cmp(&b.along));
        Self { sights }
    }

    /// Those between two places on the mountain, in the order to draw them.
    pub fn between(&self, top: f32, bottom: f32) -> &[Sight] {
        let first = self.sights.partition_point(|sight| sight.along < top);
        let last = self.sights.partition_point(|sight| sight.along < bottom);
        &self.sights[first..last.max(first)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tea_tray_derby::{RUNS, World};

    /// Nobody in the crowd stands where a tray can go, and no sight hides the course.
    #[test]
    fn the_course_and_its_deep_snow_are_kept_clear() {
        for level in [1, 3, 5] {
            for run in 1..=RUNS {
                let course = World::at_run(level, 1, run).course;
                for sight in &Fair::new(&course, run).sights {
                    let (reach, tall) = match sight.kind {
                        Kind::Prop(prop) => (props::width(run, prop) / 2.0 / ACROSS, props::TALL),
                        _ => (0.0, 0.0),
                    };
                    for k in 0..=6 {
                        let up = sight.along - tall * k as f32 / 6.0 / (ACROSS * TILT);
                        let (left, right) = course.edges(up);
                        let out = (left - sight.x).max(sight.x - right) - reach;
                        assert!(out > BANK, "run {run}: {sight:?}: {out}");
                    }
                }
            }
        }
    }
}
