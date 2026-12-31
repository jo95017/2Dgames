//! What every skeleton is put together from: backbones, ribs, legs and claws.
//!
//! A backbone is given from its front end to its back end, so that its upper side is known.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{Brush, IVORY, P, smooth};
use crate::shared::ink::hex;

/// The legs on the far side, out of the light.
pub const FAR: Color = hex(0x8878c4);
/// Horns, claws, plates and spikes.
pub const HORN: Color = hex(0xf0ac58);
pub const FAR_HORN: Color = hex(0xa0709c);
/// The hollows of a skull.
pub const HOLLOW: Color = hex(0x241248);
pub const TOOTH: Color = hex(0xfffaf0);

fn pair(at: Vec2) -> P {
    (at.x, at.y)
}

/// So many places along a curve, evenly spaced: how far along, where, and which way it goes.
pub fn along(path: &[P], count: usize) -> Vec<(f32, Vec2, Vec2)> {
    let points: Vec<Vec2> = path.iter().map(|&(x, y)| vec2(x, y)).collect();
    let line = smooth(&points, false, |_| 8);
    let long: f32 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let mut places = Vec::with_capacity(count);
    let (mut gone, mut k) = (0.0, 0);
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        while k + 2 < line.len() && gone + line[k].distance(line[k + 1]) < t * long {
            gone += line[k].distance(line[k + 1]);
            k += 1;
        }
        let way = (line[k + 1] - line[k]).normalize_or_zero();
        places.push((t, line[k] + way * (t * long - gone), way));
    }
    places
}

fn length(path: &[P]) -> f32 {
    path.windows(2)
        .map(|pair| (pair[0].0 - pair[1].0).hypot(pair[0].1 - pair[1].1))
        .sum()
}

/// The side of a backbone that is up.
pub fn upward(way: Vec2) -> Vec2 {
    -way.perp()
}

/// A row of vertebrae. `above` and `below` are how long the spines are that stand on them and
/// hang from them, by how far along they are.
pub fn backbone(
    brush: &mut Brush,
    path: &[P],
    count: usize,
    (front, back): (f32, f32),
    above: impl Fn(f32) -> f32,
    below: impl Fn(f32) -> f32,
) {
    // In a tiny one they are fewer, and nothing hangs from them.
    let tiny = brush.scale() < 0.2;
    let gap = if tiny { 6.0 } else { 4.6 };
    let most = (length(path) * brush.scale() / gap).max(3.0) as usize;
    let count = count.min(most);
    let step = length(path) / count as f32;
    let places = along(path, count);
    for &(t, at, way) in &places {
        let up = upward(way);
        let half = (front + (back - front) * t) / 2.0;
        let spine = |long: f32, up: Vec2, wide: f32| {
            let (foot, tip) = (
                at + up * half * 0.7,
                at + up * (half + long) + way * long * 0.34,
            );
            [
                foot - way * step * wide,
                foot + way * step * wide,
                tip + way * step * wide * 0.8,
                tip - way * step * wide * 0.8,
            ]
            .map(pair)
        };
        if above(t) > 0.0 {
            brush.block(&spine(above(t), up, 0.27), IVORY);
        }
        if below(t) > 0.0 && !tiny {
            brush.block(&spine(below(t), -up, 0.18), IVORY);
        }
    }
    for &(t, at, way) in &places {
        let up = upward(way) * (front + (back - front) * t) / 2.0;
        let long = way * step * 0.44;
        brush.block(
            &[
                at - long + up,
                at + up * 0.78,
                at + long + up,
                at + long - up,
                at - up * 0.72,
                at - long - up,
            ]
            .map(pair),
            IVORY,
        );
    }
}

/// Ribs that hang from a backbone, on one side of the body.
pub fn ribs(
    brush: &mut Brush,
    path: &[P],
    count: usize,
    long: impl Fn(f32) -> f32,
    wide: f32,
    colour: Color,
) {
    let small = brush.scale() < 0.35;
    let gap = if small { 7.0 } else { 5.0 };
    let most = (length(path) * brush.scale() / gap).max(3.0) as usize;
    let count = count.min(most);
    let wide = wide.max(if small { 3.0 } else { 1.6 } / brush.scale());
    for (t, at, way) in along(path, count) {
        let (long, up) = (long(t), upward(way));
        // Out and back, and then in again under the chest.
        let bend = |down: f32, back: f32| pair(at - up * long * down + way * long * back);
        brush.tube(
            &[
                bend(0.0, 0.0),
                bend(0.32, 0.13),
                bend(0.7, 0.16),
                bend(1.0, 0.03),
            ],
            wide,
            wide * 0.62,
            colour,
        );
    }
}

/// A leg bone: a shaft with a knob at each end.
pub fn bone(brush: &mut Brush, from: P, to: P, wide: f32, colour: Color) {
    let (a, b) = (vec2(from.0, from.1), vec2(to.0, to.1));
    let (way, long) = ((b - a).normalize_or_zero(), a.distance(b));
    let knob = (wide * 0.55).min(long * 0.3);
    let place = |down: f32, side: f32| pair(a + way * down + way.perp() * side * wide);
    brush.form(
        &[
            place(-knob * 0.5, 0.26),
            place(knob * 0.3, 0.52),
            place(knob * 1.5, 0.27),
            place(long * 0.5, 0.22),
            place(long - knob * 1.5, 0.27),
            place(long - knob * 0.3, 0.5),
            place(long + knob * 0.4, 0.3),
            place(long + knob * 0.4, -0.3),
            place(long - knob * 0.3, -0.5),
            place(long - knob * 1.5, -0.27),
            place(long * 0.5, -0.22),
            place(knob * 1.5, -0.27),
            place(knob * 0.3, -0.52),
            place(-knob * 0.5, -0.26),
        ],
        colour,
    );
}

/// A bent claw, from the end of a toe. `bend` is how far its point turns down.
pub fn claw(brush: &mut Brush, at: P, tip: P, wide: f32, bend: f32, colour: Color) {
    let (a, b) = (vec2(at.0, at.1), vec2(tip.0, tip.1));
    let way = (b - a).normalize_or_zero();
    // Bent to the side that is lower.
    let side = if way.x >= 0.0 {
        way.perp()
    } else {
        -way.perp()
    };
    let middle = a.lerp(b, 0.5) + side * bend;
    brush.form(
        &[
            pair(a + side * wide * 0.5),
            pair(middle + side * wide * 0.38),
            pair(b),
            pair(middle - side * wide * 0.32),
            pair(a - side * wide * 0.5),
        ],
        colour,
    );
}

/// How a leg stands: its hip or shoulder, its knee or elbow, its ankle or wrist, and the ball
/// of its foot.
pub struct Leg {
    pub joints: [P; 4],
    /// Of the upper bone, and of the foot's.
    pub wide: (f32, f32),
    /// How many toes, how long each is, and how much of that is claw.
    pub toes: (usize, f32, f32),
}

impl Leg {
    pub fn draw(&self, brush: &mut Brush, far: bool) {
        let (bones, claws) = if far { (FAR, FAR_HORN) } else { (IVORY, HORN) };
        let [hip, knee, ankle, ball] = self.joints;
        let (upper, foot) = self.wide;
        // The foot: a bone for each toe, side by side.
        let (count, long, share) = self.toes;
        for k in 0..count {
            let side = k as f32 - (count - 1) as f32 / 2.0;
            let top = (ankle.0 + side * foot * 0.45, ankle.1);
            let end = (ball.0 + side * foot * 0.75, ball.1);
            bone(brush, top, end, foot, bones);
            let reach = long * (1.0 - 0.13 * side.abs());
            let tip = end.0 + reach;
            let joint = end.0 + reach * (1.0 - share);
            bone(brush, end, (joint, ball.1 * 0.62), foot * 0.8, bones);
            claw(
                brush,
                (joint, ball.1 * 0.62),
                (tip, 1.0),
                foot * 0.72,
                -foot * 0.16,
                claws,
            );
        }
        bone(brush, knee, ankle, upper * 0.78, bones);
        // The thin bone beside the shin.
        let side = upper * 0.34;
        brush.tube(
            &[
                (knee.0 - side, knee.1 - side),
                (ankle.0 - side * 0.7, ankle.1),
            ],
            upper * 0.2,
            upper * 0.16,
            bones,
        );
        bone(brush, hip, knee, upper, bones);
    }
}

/// A row of teeth along a jaw, which point down, or up if they are less than nothing long.
pub fn teeth(brush: &mut Brush, line: &[P], count: usize, long: impl Fn(f32) -> f32, wide: f32) {
    if brush.scale() < 0.3 {
        return;
    }
    for (t, at, way) in along(line, count) {
        let across = way * wide * 0.5;
        let tip = at - vec2(0.0, long(t)) - vec2(wide * 0.15, 0.0);
        brush.mark(&[pair(at - across), pair(at + across), pair(tip)], TOOTH);
    }
}
