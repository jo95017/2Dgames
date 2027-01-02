//! The ground: the course, the heaped snow along its edges, ice, and the mountainside in
//! great bands that follow every bend.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::Mountain;
use super::view::View;
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::tea_tray_derby::{BANK, Course, Ice};

/// From one row of corners to the next. Rows keep to the mountain, so that edges do not swim.
const ROW: f32 = 40.0;
/// Where each band of the mountainside ends, from the edge of the course.
const BANDS: [f32; 3] = [BANK + 44.0, BANK + 230.0, BANK + 430.0];
/// From one broad stripe of the course to the next.
const STRIPE: f32 = 190.0;
/// How far the broken edges of the ice go in and out.
const JAG: f32 = 11.0;

/// A long shape down the mountain, given its left and right edges at each row.
fn strip(ink: &mut Ink, rows: &[(Vec2, Vec2)], colour: Color) {
    let points: Vec<Vec2> = rows.iter().flat_map(|&(a, b)| [a, b]).collect();
    let triangles: Vec<[u16; 3]> = (0..rows.len() as u16 - 1)
        .flat_map(|k| {
            let k = k * 2;
            [[k, k + 1, k + 3], [k, k + 3, k + 2]]
        })
        .collect();
    ink.triangles(&points, &triangles, |at| at, colour);
    for side in [0, 1] {
        let edge: Vec<Vec2> = points.iter().skip(side).step_by(2).copied().collect();
        ink.stroke(&edge, 1.4, colour, false);
    }
}

fn rows(from: f32, to: f32) -> impl Iterator<Item = f32> {
    let first = (from / ROW).floor() as i32;
    let last = (to / ROW).ceil() as i32;
    (first..=last).map(|k| k as f32 * ROW)
}

pub fn draw(ink: &mut Ink, view: &View, course: &Course, mountain: &Mountain) {
    ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, mountain.bands[3]);
    let (top, bottom) = view.stretch();
    let places: Vec<f32> = rows(top, bottom).collect();
    for band in (0..3).rev() {
        let wide = |along: f32, side: f32| {
            let wave = (along / 340.0 + band as f32 * 2.1 + side).sin();
            BANDS[band] + 26.0 * wave * band as f32
        };
        let edges: Vec<(Vec2, Vec2)> = places
            .iter()
            .map(|&along| {
                let (left, right) = course.edges(along);
                (
                    view.at(left - wide(along, 0.0), along),
                    view.at(right + wide(along, 1.6), along),
                )
            })
            .collect();
        strip(ink, &edges, mountain.bands[band]);
    }

    let edges = |inset: f32| -> Vec<(Vec2, Vec2)> {
        let edge = |&along: &f32| {
            let (left, right) = course.edges(along);
            (view.at(left + inset, along), view.at(right - inset, along))
        };
        places.iter().map(edge).collect()
    };
    strip(
        ink,
        &edges(0.0),
        mix(mountain.piste[1], mountain.bands[0], 0.45),
    );
    strip(ink, &edges(9.0), mountain.piste[0]);
    stripes(ink, view, course, mountain, (top, bottom));
    for ice in &course.ice {
        if ice.to > top && ice.from < bottom {
            frozen(ink, view, course, mountain, ice);
        }
    }
}

/// Broad bowed stripes across the course, which show how fast it goes by.
fn stripes(
    ink: &mut Ink,
    view: &View,
    course: &Course,
    mountain: &Mountain,
    (top, bottom): (f32, f32),
) {
    const COLUMNS: usize = 10;
    let first = (top / STRIPE).floor() as i32 - 1;
    let last = (bottom / STRIPE).ceil() as i32;
    for k in first..=last {
        let start = k as f32 * STRIPE;
        let edge = |from: f32| -> Vec<Vec2> {
            (0..=COLUMNS)
                .map(|n| {
                    let share = n as f32 / COLUMNS as f32;
                    let bow = 70.0 * (1.0 - (2.0 * share - 1.0).powi(2));
                    let along = from + bow;
                    let (left, right) = course.edges(along);
                    view.at(left + 9.0 + (right - left - 18.0) * share, along)
                })
                .collect()
        };
        let pairs: Vec<(Vec2, Vec2)> = edge(start)
            .into_iter()
            .zip(edge(start + STRIPE / 2.0))
            .collect();
        strip(ink, &pairs, mountain.piste[1]);
    }
}

/// The rows of a stretch of ice that lie between its broken edges.
fn between(ice: &Ice) -> Vec<f32> {
    rows(ice.from + ROW * 1.6, ice.to - ROW * 1.6).collect()
}

/// Ice from side to side, with a broken edge at each end and hard light across it.
fn frozen(ink: &mut Ink, view: &View, course: &Course, mountain: &Mountain, ice: &Ice) {
    const TEETH: usize = 12;
    let [deep, shine] = mountain.ice;
    let end = |along: f32, way: f32| -> Vec<Vec2> {
        let (left, right) = course.edges(along);
        (0..=TEETH)
            .map(|k| {
                let jag = way * JAG * (k % 2) as f32;
                view.at(left + (right - left) * k as f32 / TEETH as f32, along + jag)
            })
            .collect()
    };
    let inner = between(ice);
    let mut body: Vec<(Vec2, Vec2)> = Vec::new();
    let (first, last) = (inner[0], inner[inner.len() - 1]);
    for &along in &inner {
        let (left, right) = course.edges(along);
        body.push((view.at(left, along), view.at(right, along)));
    }
    let cap = |from: f32, way: f32, to: f32| -> Vec<(Vec2, Vec2)> {
        let flat = |t: f32| {
            let (left, right) = course.edges(to);
            view.at(left + (right - left) * t, to)
        };
        end(from, way)
            .into_iter()
            .enumerate()
            .map(|(k, at)| (at, flat(k as f32 / TEETH as f32)))
            .collect()
    };
    for (from, way, to) in [(ice.from, 1.0, first), (ice.to, -1.0, last)] {
        strip(ink, &cap(from, way, to), deep);
        ink.stroke(&end(from, way), 4.0, shine, false);
    }
    strip(ink, &body, deep);

    // Long slanting gleams, and a crack.
    for k in 0..4 {
        let along = ice.from + 50.0 + 72.0 * k as f32;
        let (left, right) = course.edges(along);
        let wide = right - left;
        let x = left + wide * (0.12 + 0.58 * hash(71, along as i64));
        let (long, thick) = (wide * 0.2, 15.0 + 9.0 * (k % 2) as f32);
        let gleam = [
            view.at(x, along + 34.0),
            view.at(x + long, along - 24.0),
            view.at(x + long + thick, along - 24.0),
            view.at(x + thick, along + 34.0),
        ];
        ink.convex(&gleam, mix(deep, shine, 0.7));
    }
    let middle = (ice.from + ice.to) / 2.0;
    let crack: Vec<Vec2> = (0..7)
        .map(|k| {
            let along = middle - 50.0 + 18.0 * k as f32;
            let (left, right) = course.edges(along);
            view.at(
                left + (right - left) * (0.56 + 0.05 * (k % 2) as f32 + 0.03 * k as f32),
                along,
            )
        })
        .collect();
    ink.stroke(&crack, 2.4, shine, false);
}

/// The heaps along both edges of the course, like cream round a cake, and the deep snow
/// beyond them.
pub fn heaps(ink: &mut Ink, view: &View, course: &Course, mountain: &Mountain) {
    const PITCH: f32 = 46.0;
    let (top, bottom) = view.stretch();
    let first = (top / PITCH).floor() as i64 - 1;
    let last = (bottom / PITCH).ceil() as i64 + 1;
    for k in first..=last {
        let along = k as f32 * PITCH;
        let (left, right) = course.edges(along);
        for (side, edge) in [(-1.0, left), (1.0, right)] {
            let chance = |n: i64| hash(83, k * 8 + n + if side > 0.0 { 4 } else { 0 });
            if k.rem_euclid(5) < 2 {
                let wide = 25.0 + 12.0 * chance(2);
                let x = edge + side * (48.0 + 24.0 * chance(3));
                heap(ink, view.at(x, along + 20.0 * chance(1)), wide, mountain);
            }
            let wide = 27.0 + 7.0 * chance(0);
            heap(
                ink,
                view.at(edge + side * wide * 0.86, along),
                wide,
                mountain,
            );
        }
    }
}

/// One heap of soft snow, `wide` from its middle in the mountain's units.
pub fn heap(ink: &mut Ink, at: Vec2, wide: f32, mountain: &Mountain) {
    let [snow, shade] = mountain.heap;
    let radii = View::flat(wide) * vec2(1.0, 1.12);
    let ring: Vec<Vec2> = (0..11)
        .map(|k| at + Vec2::from_angle(k as f32 / 11.0 * TAU) * radii)
        .collect();
    ink.convex(&ring, snow);
    ink.facet(&ring, vec2(0.5, 0.86), 0.34, f32::MAX, shade);
}

/// Warm light from a lantern on the snow, in rings.
pub fn pool(ink: &mut Ink, at: Vec2, size: f32) {
    const RINGS: [(f32, Color); 3] = [
        (1.0, hex(0x6a3ab8)),
        (0.74, hex(0xb0489c)),
        (0.46, hex(0xff9a58)),
    ];
    for (share, colour) in RINGS {
        let radii = View::flat(size * share);
        let ring: Vec<Vec2> = (0..26)
            .map(|k| at + Vec2::from_angle(k as f32 / 26.0 * TAU) * radii)
            .collect();
        ink.convex(&ring, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middle of the ice is painted last, so it must not reach them.
    #[test]
    fn both_broken_edges_of_the_ice_show_wherever_it_lies() {
        for k in 0..40 {
            let from = 500.0 + k as f32;
            let ice = Ice {
                from,
                to: from + 340.0,
            };
            let rows = between(&ice);
            assert!(rows[0] > ice.from + JAG, "{ice:?}: {rows:?}");
            assert!(rows[rows.len() - 1] < ice.to - JAG, "{ice:?}: {rows:?}");
        }
    }
}
