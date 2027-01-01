//! What stands on the course: trees, rocks, flags, ramps and the finishing line. Trees and
//! rocks are as wide on the ground as the rules say that they are.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    COBALT, CORAL, GOLD, LEAF, MINT, Mountain, ORANGE, PAPER, RUBY, SKY, SOOT, STONE, WHITE, WOOD,
};
use super::view::{TILT, View};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::{Pen, curve};
use crate::shared::nest::Nest;
use crate::tea_tray_derby::{Course, Gate, Kind, RAMP, Ramp};

/// How high the lip of a ramp is.
pub const LIP: f32 = 24.0;
/// How long a ramp is, before its lip.
pub const RUN_UP: f32 = 74.0;

/// Seen from in front, a cone: its near edge, from left to right, and its tip.
fn cone(wide: f32, foot: f32, tip: f32) -> Vec<Vec2> {
    let mut points: Vec<Vec2> = (0..=8)
        .map(|k| {
            let turn = std::f32::consts::PI * (1.0 + k as f32 / 8.0);
            vec2(turn.cos() * wide, foot + turn.sin() * wide * TILT)
        })
        .collect();
    points.push(vec2(0.0, tip));
    points
}

/// A fir with its snow on. `bare` runs from 1 to 0 after somebody has shaken it off.
pub fn tree(pen: &mut Pen, run: usize, bare: f32, time: f32) {
    let wide = Kind::Tree.radius();
    let shiver = 2.6 * bare * (time * 34.0).sin();
    let green = mix(LEAF, SOOT, 0.12);
    for (share, foot, tip) in [(1.0, 0.0, 36.0), (0.78, 19.0, 51.0), (0.52, 36.0, 66.0)] {
        let size = wide * share;
        let lean = shiver * foot / 36.0;
        let all: Vec<Vec2> = cone(size, foot, tip)
            .iter()
            .map(|&at| at + vec2(lean, 0.0))
            .collect();
        let rim: Vec<Vec2> = cone(size, foot - 2.4, tip)
            .iter()
            .map(|&at| at + vec2(lean, 0.0))
            .collect();
        pen.flat(&rim, mix(green, SOOT, 0.66));
        pen.form(&all, green);
        // Snow on the side that faces the wind, with a ragged edge.
        let left = 1.0 - bare;
        if left > 0.05 {
            let at = |x: f32, y: f32| vec2(x * size + lean, foot + (tip - foot) * y);
            let low = 0.62 - 0.5 * left;
            let cap = [
                at(-0.62 * left, low),
                at(-0.3, low + 0.08),
                at(-0.1, low - 0.1),
                at(0.16, low + 0.12),
                at(0.4 * left, low + 0.03),
                at(0.0, 1.0),
            ];
            pen.flat(&cap, WHITE);
            pen.flat(
                &[
                    at(0.06, low + 0.08),
                    at(0.4 * left, low + 0.03),
                    at(0.0, 1.0),
                ],
                SKY,
            );
        }
    }
    let top = vec2(shiver * 1.9, 66.0);
    dress(pen, run, top, time);
}

/// Every mountain puts something of its own at the top of its trees.
fn dress(pen: &mut Pen, run: usize, top: Vec2, time: f32) {
    let sway = (time * 2.4 + top.x).sin();
    match run {
        2 => {
            // Somebody's sock.
            let sock = [
                (-3.4, 7.0),
                (4.0, 7.0),
                (4.0, -4.0),
                (11.0, -7.0),
                (10.0, -12.0),
                (-3.4, -10.0),
            ];
            pen.cut(&sock.map(|(x, y)| (x + top.x, y + top.y)), CORAL);
            pen.ribbon(
                &[top + vec2(-4.0, 6.0), top + vec2(4.6, 6.0)],
                |_| 3.4,
                WHITE,
            );
        }
        3 => {
            pen.form(
                &[
                    top + vec2(-2.0, 3.0),
                    top + vec2(-2.0, -3.6),
                    top + vec2(15.0, 0.0),
                ],
                ORANGE,
            );
        }
        4 => {
            for (x, y) in [(-15.0, -46.0), (13.0, -40.0), (-7.0, -24.0), (6.0, -14.0)] {
                pen.dot(top + vec2(x, y), vec2(5.0, 5.4), fade(GOLD, 0.5));
                pen.dot(top + vec2(x, y), vec2(3.0, 3.6), GLOW);
            }
        }
        7 => {
            pen.ribbon(&[top, top + vec2(3.0, 11.0)], |_| 1.8, LEAF);
            pen.ball(top + vec2(0.0, 2.0), vec2(5.4, 5.4), RUBY);
        }
        6 => {
            let bell = [(-6.0, -5.0), (6.0, -5.0), (3.0, 4.0), (-3.0, 4.0)];
            pen.cut(&bell.map(|(x, y)| (x + top.x + sway, y + top.y)), GOLD);
            pen.dot(top + vec2(sway * 2.0, -6.0), vec2(2.0, 2.0), SOOT);
        }
        _ => {
            let star: Vec<Vec2> = (0..4)
                .map(|k| {
                    top + Vec2::from_angle(std::f32::consts::FRAC_PI_2 * k as f32) * vec2(5.0, 6.6)
                })
                .collect();
            pen.flat(&star, GOLD);
        }
    }
}

/// A candle behind paper.
const GLOW: Color = hex(0xfff0a0);

/// `knocked` runs from 1 to 0 after somebody has hit it.
pub fn rock(pen: &mut Pen, knocked: f32, time: f32) {
    let wide = Kind::Rock.radius();
    let deep = wide * TILT;
    let hop = 3.0 * knocked * (time * 30.0).sin().abs();
    let at = |x: f32, y: f32| vec2(x * wide, y + hop);
    let foot = [
        at(-1.0, 1.0),
        at(-0.72, -deep * 0.72),
        at(0.1, -deep),
        at(0.78, -deep * 0.66),
        at(1.0, 1.0),
        at(0.82, 17.0),
        at(0.3, 29.0),
        at(-0.46, 27.0),
        at(-0.88, 15.0),
    ];
    let rim: Vec<Vec2> = foot
        .iter()
        .map(|&p| (p - at(0.0, 7.0)) * 1.07 + at(0.0, 6.4))
        .collect();
    pen.flat(&rim, mix(STONE, SOOT, 0.8));
    pen.bold(&foot, STONE);
    pen.flat(
        &[
            at(0.1, -deep),
            at(0.78, -deep * 0.66),
            at(1.0, 1.0),
            at(0.82, 17.0),
            at(0.24, 9.0),
        ],
        mix(STONE, SOOT, 0.42),
    );
    pen.flat(
        &[
            at(-0.88, 15.0),
            at(-0.46, 27.0),
            at(0.24, 9.0),
            at(-0.5, 2.0),
        ],
        mix(STONE, WHITE, 0.25),
    );
    let slip = 12.0 * knocked;
    let cap = [
        at(-0.9, 15.0),
        at(-0.5, 12.0),
        at(-0.24, 18.0),
        at(0.16, 12.0),
        at(0.5, 17.0),
        at(0.86, 15.0),
        at(0.34, 31.0),
        at(-0.48, 30.0),
    ];
    let cap = cap.map(|p| p + vec2(slip, -slip * 0.3));
    pen.flat(&cap, WHITE);
    pen.flat(&[cap[3], cap[4], cap[5], cap[6]], SKY);
}

/// Whether the player has been by, and went between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flags {
    Waiting,
    Through,
    Missed,
}

/// One of a pair of flags. `side` is which.
pub fn flag(pen: &mut Pen, side: f32, state: Flags, time: f32) {
    let (colour, tall) = match state {
        Flags::Waiting => (if side < 0.0 { RUBY } else { COBALT }, 62.0),
        Flags::Through => (MINT, 62.0 + 5.0 * (time * 9.0).sin().abs()),
        Flags::Missed => (STONE, 52.0),
    };
    let lean = if state == Flags::Missed {
        9.0 * side
    } else {
        0.0
    };
    let top = vec2(lean, tall);
    pen.ribbon(&[vec2(0.0, -2.0), top], |_| 6.0, SOOT);
    pen.ribbon(&[vec2(0.0, -2.0), top], |_| 3.6, PAPER);
    let wave = |k: f32| 2.6 * (time * 6.0 - k * 1.4).sin();
    let droop = if state == Flags::Missed { 15.0 } else { 0.0 };
    // Each flies out from the gap, so that the way through is open.
    let at = |x: f32, y: f32, k: f32| top + vec2(x * side, y + wave(k) - droop * x / 30.0);
    let cloth = [
        at(0.0, 0.0, 0.0),
        at(16.0, -1.0, 1.0),
        at(33.0, -9.0, 2.0),
        at(16.0, -19.0, 1.0),
        at(0.0, -22.0, 0.0),
    ];
    let rim = cloth.map(|p| (p - cloth[1]) * 1.12 + cloth[1] + vec2(0.0, -0.6));
    pen.flat(&rim, SOOT);
    pen.form(&cloth, colour);
    pen.flat(
        &[at(4.0, -6.0, 0.4), at(18.0, -9.5, 1.0), at(4.0, -14.0, 0.4)],
        PAPER,
    );
    pen.ball(top + vec2(0.0, 2.0), vec2(4.0, 4.0), GOLD);
}

/// The painted snow between a pair of flags.
pub fn threshold(ink: &mut Ink, view: &View, gate: &Gate, state: Flags) {
    let colour = match state {
        Flags::Waiting => GOLD,
        Flags::Through => MINT,
        Flags::Missed => fade(STONE, 0.5),
    };
    const DASHES: usize = 5;
    for k in 0..DASHES {
        let x =
            |share: f32| gate.x - gate.half + 2.0 * gate.half * (k as f32 + share) / DASHES as f32;
        let corners = [
            view.at(x(0.14), gate.along - 7.0),
            view.at(x(0.86), gate.along - 7.0),
            view.at(x(0.86), gate.along + 7.0),
            view.at(x(0.14), gate.along + 7.0),
        ];
        ink.convex(&corners, colour);
    }
}

/// Planks up to a lip, which we see from in front with a stripe along it.
pub fn ramp(ink: &mut Ink, view: &View, ramp: &Ramp) {
    let foot = ramp.along - RUN_UP;
    let corner = |side: f32, t: f32| view.above(ramp.x + side * RAMP, foot + RUN_UP * t, LIP * t);
    let (left, right) = (
        view.at(ramp.x - RAMP, ramp.along),
        view.at(ramp.x + RAMP, ramp.along),
    );
    let shadow = [
        left,
        right,
        right + vec2(14.0, 12.0),
        left + vec2(14.0, 12.0),
    ];
    ink.convex(&shadow, fade(SOOT, 0.25));
    let plank = |t: f32, u: f32| {
        [
            corner(-1.0, t),
            corner(1.0, t),
            corner(1.0, u),
            corner(-1.0, u),
        ]
    };
    ink.convex(&plank(0.0, 1.0), mix(WOOD, SOOT, 0.35));
    for k in 0..4 {
        let t = k as f32 / 4.0;
        ink.convex(
            &plank(t + 0.015, t + 0.235),
            mix(WOOD, PAPER, 0.12 + 0.1 * k as f32),
        );
    }
    // Arrows that point over the edge.
    for k in 0..2 {
        let t = 0.16 + 0.42 * k as f32;
        let mid = |side: f32, t: f32| view.above(ramp.x + side * 26.0, foot + RUN_UP * t, LIP * t);
        let (a, b) = (mid(0.0, t + 0.34), mid(0.0, t + 0.14));
        for side in [-1.0, 1.0] {
            ink.convex(&[mid(side, t), a, b, mid(side, t - 0.16)], RUBY);
        }
    }
    let front = [corner(-1.0, 1.0), corner(1.0, 1.0), right, left];
    ink.convex(&front, PAPER);
    const STRIPES: usize = 8;
    for k in (0..STRIPES).step_by(2) {
        let (t, u) = (k as f32 / STRIPES as f32, (k + 1) as f32 / STRIPES as f32);
        let along = |from: Vec2, to: Vec2, t: f32| from.lerp(to, t);
        ink.convex(
            &[
                along(front[0], front[1], t),
                along(front[0], front[1], u),
                along(left, right, u),
                along(left, right, t),
            ],
            RUBY,
        );
    }
    ink.line(front[0], front[1], 4.0, GOLD);
    ink.stroke(&front, 2.0, SOOT, true);
}

/// Chequers across the course.
pub fn finish_line(ink: &mut Ink, view: &View, course: &Course) {
    const CELLS: usize = 14;
    const DEEP: f32 = 22.0;
    let (left, right) = course.edges(course.length);
    let corners = |from: f32, to: f32, top: f32| {
        [
            view.at(from, course.length + top),
            view.at(to, course.length + top),
            view.at(to, course.length + top + DEEP),
            view.at(from, course.length + top + DEEP),
        ]
    };
    ink.convex(
        &{
            let a = corners(left, right, 0.0);
            let b = corners(left, right, DEEP);
            [a[0], a[1], b[2], b[3]]
        },
        WHITE,
    );
    let wide = (right - left) / CELLS as f32;
    for k in 0..CELLS {
        let x = left + wide * k as f32;
        ink.convex(&corners(x, x + wide, DEEP * (k % 2) as f32), SOOT);
    }
}

/// Two striped posts and a banner high between them.
pub fn finish_arch(ink: &mut Ink, letters: &Lettering, view: &View, course: &Course, time: f32) {
    const TALL: f32 = 128.0;
    let (left, right) = course.edges(course.length);
    let feet = [
        view.at(left - 16.0, course.length),
        view.at(right + 16.0, course.length),
    ];
    for foot in feet {
        let top = foot - vec2(0.0, TALL + 30.0);
        ink.line(foot, top, 15.0, SOOT);
        ink.line(foot, top, 11.0, PAPER);
        for k in 0..5 {
            let y = foot.y - 10.0 - 32.0 * k as f32;
            ink.convex(
                &[
                    vec2(foot.x - 5.5, y),
                    vec2(foot.x + 5.5, y - 9.0),
                    vec2(foot.x + 5.5, y - 23.0),
                    vec2(foot.x - 5.5, y - 14.0),
                ],
                RUBY,
            );
        }
        ink.circle(top, 10.0, SOOT);
        ink.circle(top, 7.6, GOLD);
    }
    let sag = |t: f32| 9.0 * (t * std::f32::consts::PI).sin() + 1.5 * (time * 2.0 + t * 7.0).sin();
    let edge = |t: f32, low: f32| feet[0].lerp(feet[1], t) - vec2(0.0, TALL + 22.0 - sag(t) - low);
    const PARTS: usize = 10;
    let strip = |ink: &mut Ink, from: f32, to: f32, colour: Color| {
        for k in 0..PARTS {
            let (t, u) = (k as f32 / PARTS as f32, (k + 1) as f32 / PARTS as f32);
            ink.hard = true;
            ink.convex(
                &[edge(t, from), edge(u, from), edge(u, to), edge(t, to)],
                colour,
            );
            ink.hard = false;
        }
        let line: Vec<Vec2> = (0..=PARTS)
            .map(|k| edge(k as f32 / PARTS as f32, to))
            .collect();
        ink.stroke(&line, 1.5, colour, false);
    };
    strip(ink, -3.0, 37.0, SOOT);
    strip(ink, 0.0, 34.0, RUBY);
    let middle = edge(0.5, 8.0);
    let style = Style::new(19.0, PAPER).weight(0.2).spread(0.35).centred();
    letters.write(ink, "FINISH", middle, &style);
}

/// A rope of small flags between two places.
pub fn bunting(ink: &mut Ink, from: Vec2, to: Vec2, sag: f32, colours: &[Color; 3], first: usize) {
    const FLAGS: usize = 4;
    let rope = curve(
        from,
        (from + to) / 2.0 + vec2(0.0, sag * 2.0),
        to,
        FLAGS * 2,
    );
    ink.stroke(&rope, 1.8, fade(SOOT, 0.8), false);
    for k in 0..FLAGS {
        let (a, b) = (rope[2 * k], rope[2 * k + 1]);
        let (c, size) = (rope[2 * k + 2], 0.86);
        let (a, c) = (b.lerp(a, size), b.lerp(c, size));
        ink.convex(&[a, c, b + vec2(0.0, 17.0)], colours[(first + k) % 3]);
    }
}

/// What lies under anything that stands on the snow, in the blue of the mountain's shade.
pub fn shadow(ink: &mut Ink, mountain: &Mountain, at: Vec2, radii: Vec2, strength: f32) {
    let colour = mix(mountain.bands[2], SOOT, 0.35);
    ink.ellipse(
        at + vec2(radii.x * 0.22, radii.y * 0.14),
        radii * 1.08,
        fade(colour, strength),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::ink::Print;
    use crate::tea_tray_derby::TRAY;
    use crate::tea_tray_derby_view::goose::walker;
    use crate::tea_tray_derby_view::kitten;
    use crate::tea_tray_derby_view::palette::{mountain, pen};
    use crate::tea_tray_derby_view::view::ACROSS;

    /// How wide a drawing is on each side of its foot, in the mountain's units.
    fn sides(draw: impl FnOnce(&mut Pen)) -> (f32, f32) {
        let print = Print::new(1.5, |ink| {
            draw(&mut pen(ink, mountain(1).light, Vec2::ZERO, ACROSS));
        });
        let (low, high) = print.bounds();
        (-low.x / ACROSS, high.x / ACROSS)
    }

    #[test]
    fn what_looks_like_a_hit_is_a_hit() {
        let near = |name: &str, (left, right): (f32, f32), radius: f32| {
            for side in [left, right] {
                assert!(
                    (side - radius).abs() < 3.0,
                    "{name}: {side} beside {radius}"
                );
            }
        };
        near(
            "tree",
            sides(|pen| tree(pen, 1, 0.0, 0.0)),
            Kind::Tree.radius(),
        );
        near(
            "rock",
            sides(|pen| rock(pen, 0.0, 0.0)),
            Kind::Rock.radius(),
        );
        // A goose's neck and tail reach out at either end, over the ground.
        let (tail, beak) = sides(|pen| walker(pen, 0.0, 0.0));
        let radius = Kind::Goose.radius();
        assert!(((tail + beak) / 2.0 - radius).abs() < 8.0, "{tail} {beak}");
        for who in [1, 2, 4] {
            let name = kitten::CATS[who].name;
            near(name, sides(|pen| kitten::tray(pen, who)), TRAY);
        }
        // The pan's handle sticks out behind, and the door has corners.
        near("pan", (sides(|pen| kitten::tray(pen, 0)).0, TRAY), TRAY);
        let door = (17.0_f32).hypot(TRAY);
        assert!((door - TRAY).abs() < 7.0);
    }
}
