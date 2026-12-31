//! The little red mail plane: a model of flat faces that can be seen from any side, each face
//! in the light that it is turned to.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use macroquad::math::{Mat3, Vec2, Vec3, vec2, vec3};
use macroquad::prelude::Color;

use super::book::{GOLD, RED};
use super::kit::INK;
use super::robin::{Mood, pilot};
use crate::shared::ink::{Ink, fade, hex, mix};

const CREAM: Color = hex(0xfff0d8);
const BLUE: Color = hex(0x2440b0);

struct Face {
    corners: Vec<Vec3>,
    colour: Color,
    /// Which way it looks. Nothing for one that can be seen from both sides, as a fin can.
    out: Vec3,
}

/// Where the pilot's neck is.
const SEAT: Vec3 = vec3(-13.0, 15.0, 0.0);

/// The whole model: x towards its nose, y up, z towards us.
static MODEL: LazyLock<Vec<Face>> = LazyLock::new(|| {
    let mut faces = body();
    wings(&mut faces);
    tail(&mut faces);
    // A windscreen.
    let screen = [
        vec3(6.0, 15.0, -8.0),
        vec3(6.0, 15.0, 8.0),
        vec3(3.0, 20.5, 6.0),
        vec3(3.0, 20.5, -6.0),
    ];
    sheet(&mut faces, &screen, hex(0xb8ecff));
    faces
});

/// A face that is seen from both sides.
fn sheet(faces: &mut Vec<Face>, corners: &[Vec3], colour: Color) {
    faces.push(Face {
        corners: corners.to_vec(),
        colour,
        out: Vec3::ZERO,
    });
}

fn body() -> Vec<Face> {
    let mut faces = Vec::new();
    // How far along, how high its middle is, half its height and width there, and the colour
    // from there back.
    let rings = [
        (47.0, 0.0, 10.0, 10.0, INK),
        (42.0, 0.0, 16.0, 16.0, GOLD),
        (28.0, 0.0, 17.5, 17.0, RED),
        (8.0, 0.0, 17.0, 15.0, RED),
        (-10.0, 1.0, 14.0, 12.0, RED),
        (-26.0, 3.0, 9.5, 8.0, CREAM),
        (-32.0, 3.6, 8.0, 6.5, RED),
        (-52.0, 5.5, 3.5, 2.5, RED),
    ];
    let ring = |k: usize, i: usize| {
        let (x, y, high, wide, _) = rings[k];
        let turn = Vec2::from_angle((i as f32 + 0.5) / 8.0 * TAU);
        vec3(x, y + turn.y * high, turn.x * wide)
    };
    for k in 0..rings.len() - 1 {
        for i in 0..8 {
            let turn = Vec2::from_angle((i as f32 + 1.0) / 8.0 * TAU);
            let slope = (rings[k + 1].2 - rings[k].2) / (rings[k].0 - rings[k + 1].0);
            faces.push(Face {
                corners: vec![
                    ring(k, i),
                    ring(k, i + 1),
                    ring(k + 1, i + 1),
                    ring(k + 1, i),
                ],
                colour: rings[k].4,
                out: vec3(slope, turn.y, turn.x).normalize(),
            });
        }
    }
    faces.push(Face {
        corners: (0..8).map(|i| ring(0, i)).collect(),
        colour: hex(0x38406c),
        out: Vec3::X,
    });
    // The boss of the propeller.
    for i in 0..6 {
        let at = |i: usize| {
            let turn = Vec2::from_angle(i as f32 / 6.0 * TAU) * 5.5;
            vec3(48.0, turn.y, turn.x)
        };
        sheet(&mut faces, &[at(i), at(i + 1), vec3(57.0, 0.0, 0.0)], GOLD);
    }
    faces
}

/// One low pair, in lengths, so that every length is sorted by itself.
fn wings(faces: &mut Vec<Face>) {
    const REACH: f32 = 82.0;
    for side in [-1.0, 1.0] {
        for (k, pair) in [0.1, 0.4, 0.68, 0.84, 1.0].windows(2).enumerate() {
            let edge = |t: f32, ahead: bool, up: f32| {
                // They grow narrower, and their ends are cut round.
                let cut = 5.0 * t + if t > 0.99 { 7.0 } else { 0.0 };
                let x = if ahead { 32.0 - cut } else { -2.0 + cut };
                vec3(x, -10.0 + 14.0 * t + up, side * REACH * t)
            };
            let colour = [RED, RED, CREAM, RED][k];
            let (a, b) = (pair[0], pair[1]);
            let top = [
                edge(a, true, 2.0),
                edge(b, true, 2.0),
                edge(b, false, 1.0),
                edge(a, false, 1.0),
            ];
            let foot = top.map(|at| at - vec3(0.0, 4.6, 0.0));
            let mut add = |corners: [Vec3; 4], out: Vec3| {
                faces.push(Face {
                    corners: corners.to_vec(),
                    colour,
                    out: out.normalize(),
                });
            };
            add(top, vec3(0.0, 1.0, -0.17 * side));
            add(foot, vec3(0.0, -1.0, 0.17 * side));
            add([top[0], top[1], foot[1], foot[0]], Vec3::X);
            add([top[3], top[2], foot[2], foot[3]], -Vec3::X);
            if k == 3 {
                add([top[1], top[2], foot[2], foot[1]], vec3(0.0, 0.0, side));
            }
        }
    }
}

fn tail(faces: &mut Vec<Face>) {
    for side in [-1.0, 1.0] {
        let plane = [
            vec3(-36.0, 6.0, 0.0),
            vec3(-42.0, 7.0, side * 25.0),
            vec3(-54.0, 7.0, side * 25.0),
            vec3(-54.0, 6.0, 0.0),
        ];
        sheet(faces, &plane, RED);
    }
    for (k, colour) in [RED, CREAM, BLUE].into_iter().enumerate() {
        let (low, high) = (6.0 + 9.0 * k as f32, 15.0 + 9.0 * k as f32);
        let front = |y: f32| vec3(-34.0 - (y - 6.0) * 0.55, y, 0.0);
        let back = |y: f32| vec3(-57.0 - (y - 6.0) * 0.1, y, 0.0);
        sheet(
            faces,
            &[front(low), front(high), back(high), back(low)],
            colour,
        );
    }
}

fn normal(corners: &[Vec3]) -> Vec3 {
    let cross = (corners[1] - corners[0]).cross(corners[2] - corners[1]);
    cross.normalize_or_zero()
}

/// A colour in the light that falls on something turned this way. The sun is high, and behind
/// our left shoulder.
fn lit(colour: Color, way: Vec3) -> Color {
    let facing = way.dot(vec3(-0.42, 0.78, 0.46).normalize());
    match facing {
        f if f > 0.84 => mix(colour, hex(0xffc040), 0.4),
        f if f > 0.55 => mix(colour, hex(0xffa030), 0.22),
        f if f > 0.12 => colour,
        f if f > -0.3 => mix(colour, hex(0x3c1060), 0.3),
        _ => mix(colour, hex(0x280c54), 0.5),
    }
}

/// A face as it is seen, or nothing where the pilot sits.
type Shown = Option<(Vec<Vec2>, Color)>;

/// How far above it we are, as an angle: the map lies on the table under it.
const ABOVE: f32 = 0.85;

/// Draws the plane. `at` is the middle of its body, and at a `size` of 1 it is about 110 long.
/// `heading` is 0 when it flies to the right, and grows clockwise.
pub fn plane(ink: &mut Ink, at: Vec2, size: f32, heading: f32, mood: Mood, time: f32) {
    let rock = if mood == Mood::Shocked { 9.0 } else { 2.0 };
    let roll = if mood == Mood::Shocked { 0.35 } else { 0.12 };
    let spin = Mat3::from_rotation_x(ABOVE)
        * Mat3::from_rotation_y(-heading)
        * Mat3::from_rotation_x(roll * (time * rock).sin());
    let shown = |point: Vec3| {
        let near = 1.0 + point.z * 0.0022;
        at + vec2(point.x, -point.y) * size * near
    };

    // Each face that is turned to us, and how near it is. The pilot stands for none.
    let mut faces: Vec<(f32, Shown)> = Vec::new();
    for face in MODEL.iter() {
        let corners: Vec<Vec3> = face.corners.iter().map(|&at| spin * at).collect();
        let mut way = if face.out == Vec3::ZERO {
            normal(&corners)
        } else {
            spin * face.out
        };
        if way.z < 0.0 {
            if face.out != Vec3::ZERO {
                continue;
            }
            way = -way;
        }
        let count = corners.len() as f32;
        let flat: Vec<Vec2> = corners.iter().map(|&at| shown(at)).collect();
        let heart = flat.iter().sum::<Vec2>() / count;
        // A little larger than it is, so that nothing shows between two faces.
        let grown = flat
            .iter()
            .map(|&at| at + (at - heart).normalize_or_zero() * 0.6)
            .collect();
        let near = corners.iter().map(|at| at.z).sum::<f32>() / count;
        faces.push((near, Some((grown, lit(face.colour, way)))));
    }
    faces.push(((spin * (SEAT + vec3(0.0, 6.0, 0.0))).z, None));
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));

    let ahead = spin * Vec3::X;
    if ahead.z < 0.0 {
        propeller(ink, &spin, shown, time);
    }
    for (_, face) in &faces {
        if let Some((points, colour)) = face {
            ink.convex(points, *colour);
        } else {
            let side = if ahead.x < 0.0 { -1.0 } else { 1.0 };
            pilot(ink, shown(spin * SEAT), size * 0.5, side, mood, time);
        }
    }
    if ahead.z >= 0.0 {
        propeller(ink, &spin, shown, time);
    }
}

/// A blur, and two blades in it.
fn propeller(ink: &mut Ink, spin: &Mat3, shown: impl Fn(Vec3) -> Vec2, time: f32) {
    let at = |way: Vec2| shown(*spin * vec3(51.0, way.y, way.x));
    let ring: Vec<Vec2> = (0..24)
        .map(|k| at(Vec2::from_angle(k as f32 / 24.0 * TAU) * 31.0))
        .collect();
    let edge = |k: usize| ring[k].distance(ring[(k + 12) % 24]);
    if edge(0).min(edge(6)) > 3.0 {
        ink.convex(&ring, fade(CREAM, 0.34));
    }
    let way = Vec2::from_angle(time * 31.0);
    let thick = 0.13 * edge(0).max(edge(6));
    ink.line(at(way * 29.0), at(way * -29.0), thick * 0.6, fade(INK, 0.7));
}
