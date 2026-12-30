//! Flat, anti-aliased shapes drawn as one mesh with a colour at each corner.
//!
//! Every shape is given a thin transparent edge, so it is smooth at any resolution
//! without multisampling. Shapes collect in one buffer and reach the GPU together: a
//! full scene needs one or two draw calls. A game with pictures keeps them on a sheet that
//! has a white spot too, so that shapes and pictures can share a draw call.

use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::prelude::{Color, Texture2D, Vec2, vec2};
use macroquad::window::gl_set_drawcall_buffer_capacity;

/// Corners in one draw call. Indices are 16-bit, so this cannot pass 65535.
const BATCH: usize = 40_000;

/// Indices in one draw call. No shape uses more than four and a half for each corner.
const INDICES: usize = BATCH * 5;

/// Limits how far a pointed joint reaches: joints sharper than this lose their tip.
const MITRE: f32 = 0.45;

pub const fn hex(rgb: u32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
        1.0,
    )
}

/// A colour part of the way from one to another.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let blend = |a: f32, b: f32| a + (b - a) * t;
    Color::new(
        blend(a.r, b.r),
        blend(a.g, b.g),
        blend(a.b, b.b),
        blend(a.a, b.a),
    )
}

/// The same colour, more transparent.
pub fn fade(colour: Color, alpha: f32) -> Color {
    Color::new(colour.r, colour.g, colour.b, colour.a * alpha)
}

/// Where and how to place a shape drawn with y up around its own origin.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub at: Vec2,
    /// Anticlockwise on screen, in radians.
    pub angle: f32,
    /// A negative x faces the other way.
    pub scale: Vec2,
}

impl Place {
    pub fn new(at: Vec2) -> Self {
        Self {
            at,
            angle: 0.0,
            scale: Vec2::ONE,
        }
    }

    pub fn turned(self, angle: f32) -> Self {
        Self { angle, ..self }
    }

    pub fn scaled(self, x: f32, y: f32) -> Self {
        Self {
            scale: vec2(x, y),
            ..self
        }
    }

    pub fn apply(&self, point: Vec2) -> Vec2 {
        let turned = Vec2::from_angle(self.angle).rotate(point * self.scale);
        self.at + vec2(turned.x, -turned.y)
    }
}

/// An outline cut into triangles once, so any simple polygon can be filled.
#[derive(Debug, Clone)]
pub struct Shape {
    points: Vec<Vec2>,
    triangles: Vec<u16>,
}

impl Shape {
    pub fn new(points: &[(f32, f32)]) -> Self {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
        let triangles = cut_ears(&points);
        Self { points, triangles }
    }
}

/// A texture to draw pictures from.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub texture: Texture2D,
    /// A place on it that is white all round, as shares of its width and height. Flat shapes
    /// take their paint from there.
    pub white: Option<Vec2>,
}

pub struct Ink {
    mesh: Mesh,
    /// Where on the present texture flat shapes find white.
    white: Option<Vec2>,
    /// Width of the soft edge, in canvas units: one pixel of the canvas texture.
    feather: f32,
    scratch: Vec<Vec2>,
    batches: usize,
    corners: usize,
}

impl Ink {
    pub fn new(render_scale: f32) -> Self {
        Self::fresh_buffers();

        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(BATCH),
                indices: Vec::with_capacity(INDICES),
                texture: None,
            },
            white: Some(Vec2::ZERO),
            feather: 1.0 / render_scale,
            scratch: Vec::new(),
            batches: 0,
            corners: 0,
        }
    }

    /// Gives the next draw calls new buffers. macroquad refills the same ones after every
    /// change of camera, and a Raspberry Pi's driver then waits for the GPU to finish with
    /// them. Call this only just after setting a camera: anything not yet sent is lost.
    pub fn fresh_buffers() {
        gl_set_drawcall_buffer_capacity(BATCH + 1, INDICES + 1);
    }

    /// Sends everything drawn so far to the GPU.
    pub fn flush(&mut self) {
        if self.mesh.indices.is_empty() {
            return;
        }
        draw_mesh(&self.mesh);
        self.batches += 1;
        self.corners += self.mesh.vertices.len();
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }

    /// Batches and corners sent since the last call.
    pub fn take_counts(&mut self) -> (usize, usize) {
        (
            std::mem::take(&mut self.batches),
            std::mem::take(&mut self.corners),
        )
    }

    /// Makes room for a flat shape, and returns the index of its first corner.
    fn begin(&mut self, corners: usize) -> u16 {
        if self.white.is_none() {
            self.flush();
            self.mesh.texture = None;
            self.white = Some(Vec2::ZERO);
        }
        self.room(corners)
    }

    fn room(&mut self, corners: usize) -> u16 {
        if self.mesh.vertices.len() + corners >= BATCH {
            self.flush();
        }
        self.mesh.vertices.len() as u16
    }

    fn corner(&mut self, at: Vec2, colour: Color) {
        let white = self.white.unwrap_or_default();
        self.mesh
            .vertices
            .push(Vertex::new(at.x, at.y, 0.0, white.x, white.y, colour));
    }

    /// Draws part of a sheet on a net of `columns` by `rows` patches. For each knot, given as
    /// shares of the width and height, `look` gives its place, its place on the sheet and a
    /// colour to multiply the picture by.
    pub fn picture(
        &mut self,
        sheet: &Sheet,
        (columns, rows): (u16, u16),
        look: impl Fn(Vec2) -> (Vec2, Vec2, Color),
    ) {
        if self.mesh.texture.as_ref() != Some(&sheet.texture) {
            self.flush();
            self.mesh.texture = Some(sheet.texture.clone());
        }
        self.white = sheet.white;

        let base = self.room(usize::from(columns + 1) * usize::from(rows + 1));
        for row in 0..=rows {
            for column in 0..=columns {
                let share = vec2(
                    f32::from(column) / f32::from(columns),
                    f32::from(row) / f32::from(rows),
                );
                let (at, from, tint) = look(share);
                self.mesh
                    .vertices
                    .push(Vertex::new(at.x, at.y, 0.0, from.x, from.y, tint));
            }
        }
        for row in 0..rows {
            for column in 0..columns {
                let a = base + row * (columns + 1) + column;
                let below = a + columns + 1;
                self.quad(a, a + 1, below + 1, below);
            }
        }
    }

    fn quad(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.mesh.indices.extend([a, b, c, a, c, d]);
    }

    /// Fills a polygon with a colour that may change from place to place.
    fn fill(&mut self, points: &[Vec2], triangles: Option<&[u16]>, paint: impl Fn(Vec2) -> Color) {
        let count = points.len();
        if count < 3 {
            return;
        }

        let area: f32 = (0..count)
            .map(|i| points[i].perp_dot(points[(i + 1) % count]))
            .sum();
        let outward = if area > 0.0 { -1.0 } else { 1.0 };
        let base = self.begin(count * 2);

        for i in 0..count {
            let edge = mitre(
                points[(i + count - 1) % count],
                points[i],
                points[(i + 1) % count],
            ) * outward
                * self.feather
                * 0.5;
            let colour = paint(points[i]);
            self.corner(points[i] - edge, colour);
            self.corner(points[i] + edge, fade(colour, 0.0));
        }

        match triangles {
            Some(triangles) => self
                .mesh
                .indices
                .extend(triangles.iter().map(|i| base + i * 2)),
            None => {
                for i in 1..count as u16 - 1 {
                    self.mesh
                        .indices
                        .extend([base, base + i * 2, base + i * 2 + 2]);
                }
            }
        }
        for i in 0..count as u16 {
            let (a, b) = (base + i * 2, base + (i + 1) % count as u16 * 2);
            self.quad(a, b, b + 1, a + 1);
        }
    }

    pub fn shape(&mut self, shape: &Shape, place: &Place, colour: Color) {
        let mut points = std::mem::take(&mut self.scratch);
        points.clear();
        points.extend(shape.points.iter().map(|&point| place.apply(point)));
        self.fill(&points, Some(&shape.triangles), |_| colour);
        self.scratch = points;
    }

    /// Draws the outline of a shape.
    pub fn outline(&mut self, shape: &Shape, place: &Place, width: f32, colour: Color) {
        let points: Vec<Vec2> = shape.points.iter().map(|&p| place.apply(p)).collect();
        self.stroke(&points, width, colour, true);
    }

    /// Fills a polygon with no hollows.
    pub fn convex(&mut self, points: &[Vec2], colour: Color) {
        self.fill(points, None, |_| colour);
    }

    /// Fills a polygon with no hollows, blending between two heights.
    pub fn convex_blend(&mut self, points: &[Vec2], top: (f32, Color), bottom: (f32, Color)) {
        self.fill(points, None, |point| {
            let t = (point.y - top.0) / (bottom.0 - top.0);
            mix(top.1, bottom.1, t.clamp(0.0, 1.0))
        });
    }

    pub fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, colour: Color) {
        // An empty gauge must leave no trace of its soft edges.
        if width < 0.2 || height < 0.2 {
            return;
        }
        self.convex(
            &[
                vec2(x, y),
                vec2(x + width, y),
                vec2(x + width, y + height),
                vec2(x, y + height),
            ],
            colour,
        );
    }

    pub fn circle(&mut self, at: Vec2, radius: f32, colour: Color) {
        self.ellipse(at, vec2(radius, radius), colour);
    }

    pub fn ellipse(&mut self, at: Vec2, radii: Vec2, colour: Color) {
        self.disc_above(at, radii, f32::INFINITY, colour);
    }

    /// A disc with everything below `floor` cut off flat.
    pub fn disc_above(&mut self, at: Vec2, radii: Vec2, floor: f32, colour: Color) {
        let mut points = std::mem::take(&mut self.scratch);
        points.clear();
        points.extend(round(radii.max_element()).map(|turn| {
            let point = at + turn * radii;
            vec2(point.x, point.y.min(floor))
        }));
        self.fill(&points, None, |_| colour);
        self.scratch = points;
    }

    pub fn ring(&mut self, at: Vec2, radius: f32, width: f32, colour: Color) {
        let points: Vec<Vec2> = round(radius).map(|turn| at + turn * radius).collect();
        self.stroke(&points, width, colour, true);
    }

    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, colour: Color) {
        self.stroke(&[from, to], width, colour, false);
    }

    /// A line through several points, with pointed joints.
    pub fn stroke(&mut self, points: &[Vec2], width: f32, colour: Color, closed: bool) {
        self.band(points, closed, |_| (width, colour));
    }

    /// A line whose width and colour are chosen for each point.
    pub fn ribbon(&mut self, points: &[Vec2], look: impl Fn(usize) -> (f32, Color)) {
        self.band(points, false, look);
    }

    fn band(&mut self, points: &[Vec2], closed: bool, look: impl Fn(usize) -> (f32, Color)) {
        let count = points.len();
        if count < 2 {
            return;
        }

        let base = self.begin(count * 4);
        for i in 0..count {
            let before = if i > 0 || closed {
                points[(i + count - 1) % count]
            } else {
                points[i] * 2.0 - points[i + 1]
            };
            let after = if i + 1 < count || closed {
                points[(i + 1) % count]
            } else {
                points[i] * 2.0 - points[i - 1]
            };

            let (width, colour) = look(i);
            let side = mitre(before, points[i], after);
            // A line thinner than a pixel is drawn a pixel wide and fainter.
            let half = width / 2.0;
            let core = (half - self.feather / 2.0).max(0.0);
            let colour = fade(colour, (width / self.feather).min(1.0));
            let clear = fade(colour, 0.0);

            self.corner(points[i] + side * (core + self.feather), clear);
            self.corner(points[i] + side * core, colour);
            self.corner(points[i] - side * core, colour);
            self.corner(points[i] - side * (core + self.feather), clear);
        }

        let links = if closed { count } else { count - 1 };
        for i in 0..links as u16 {
            let (a, b) = (base + i * 4, base + (i + 1) % count as u16 * 4);
            for k in 0..3 {
                self.quad(a + k, b + k, b + k + 1, a + k + 1);
            }
        }
    }

    /// Fills between a skyline and a lower edge. `tops` are `step` apart from `left`;
    /// `look` gives each column's lower edge and its colours at the top and bottom.
    pub fn skyline(
        &mut self,
        left: f32,
        step: f32,
        tops: &[f32],
        look: impl Fn(usize) -> (f32, Color, Color),
    ) {
        if tops.len() < 2 {
            return;
        }

        let base = self.begin(tops.len() * 3);
        for (i, &top) in tops.iter().enumerate() {
            let x = left + i as f32 * step;
            let (bottom, upper, lower) = look(i);
            let away = (top - bottom).signum() * self.feather;
            self.corner(vec2(x, top + away), fade(upper, 0.0));
            self.corner(vec2(x, top), upper);
            self.corner(vec2(x, bottom), lower);
        }
        for i in 0..tops.len() as u16 - 1 {
            let a = base + i * 3;
            self.quad(a, a + 3, a + 4, a + 1);
            self.quad(a + 1, a + 4, a + 5, a + 2);
        }
    }

    /// Rings of flat colour around a point, each a radius and the colour inside it.
    /// They are cut to fit together, so nothing is painted twice.
    pub fn target(&mut self, at: Vec2, rings: &[(f32, Color)]) {
        const SPOKES: u16 = 72;
        let base = self.begin((rings.len() * 2 + 1) * usize::from(SPOKES));

        for spoke in 0..SPOKES {
            let turn =
                Vec2::from_angle(f32::from(spoke) / f32::from(SPOKES) * std::f32::consts::TAU);
            let mut inner = 0.0;
            for &(radius, colour) in rings {
                self.corner(at + turn * inner, colour);
                self.corner(at + turn * radius, colour);
                inner = radius + self.feather;
            }
        }

        let stride = rings.len() as u16 * 2;
        for spoke in 0..SPOKES {
            let (a, b) = (base + spoke * stride, base + (spoke + 1) % SPOKES * stride);
            for k in 0..stride - 1 {
                self.quad(a + k, b + k, b + k + 1, a + k + 1);
            }
        }
    }
}

/// Points around a circle, enough of them to look smooth at a radius.
fn round(radius: f32) -> impl Iterator<Item = Vec2> {
    let count = (radius.abs().sqrt() * 5.0).clamp(10.0, 80.0) as usize;
    (0..count).map(move |i| Vec2::from_angle(i as f32 / count as f32 * std::f32::consts::TAU))
}

/// Sideways direction at a corner, lengthened to keep the line's width.
fn mitre(before: Vec2, at: Vec2, after: Vec2) -> Vec2 {
    let first = (at - before).normalize_or_zero().perp();
    let second = (after - at).normalize_or_zero().perp();
    let first = if first == Vec2::ZERO { second } else { first };
    let second = if second == Vec2::ZERO { first } else { second };

    let middle = (first + second).normalize_or(first);
    middle / middle.dot(first).max(MITRE)
}

/// Cuts a simple polygon into triangles.
fn cut_ears(points: &[Vec2]) -> Vec<u16> {
    let area: f32 = (0..points.len())
        .map(|i| points[i].perp_dot(points[(i + 1) % points.len()]))
        .sum();
    let turn = area.signum();
    let mut left: Vec<u16> = (0..points.len() as u16).collect();
    let mut triangles = Vec::new();

    while left.len() > 3 {
        let count = left.len();
        let ear = (0..count).find(|&i| {
            let [a, b, c] =
                [(i + count - 1) % count, i, (i + 1) % count].map(|k| points[usize::from(left[k])]);
            let bulges = (b - a).perp_dot(c - b) * turn > 0.0;
            bulges
                && !left.iter().map(|&k| points[usize::from(k)]).any(|p| {
                    p != a && p != b && p != c && {
                        (b - a).perp_dot(p - a) * turn >= 0.0
                            && (c - b).perp_dot(p - b) * turn >= 0.0
                            && (a - c).perp_dot(p - c) * turn >= 0.0
                    }
                })
        });
        // A tangled outline has no ear; cutting any corner still ends the loop.
        let i = ear.unwrap_or(0);
        triangles.extend([
            left[(i + count - 1) % count],
            left[i],
            left[(i + 1) % count],
        ]);
        left.remove(i);
    }
    triangles.extend(left);
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hollow_outline_is_cut_to_its_own_area() {
        // An L shape, with an area of 3.
        let outline = [(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)];
        for points in [outline.to_vec(), outline.iter().rev().copied().collect()] {
            let shape = Shape::new(&points);
            let area: f32 = shape
                .triangles
                .chunks(3)
                .map(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| shape.points[usize::from(i)]);
                    ((b - a).perp_dot(c - a) / 2.0).abs()
                })
                .sum();
            assert!((area - 3.0).abs() < 1e-5, "{area}");
        }
    }
}
