//! Flat, anti-aliased shapes drawn as one mesh with a colour at each corner.
//!
//! Every shape is given a thin transparent edge, so it is smooth at any resolution
//! without multisampling. Shapes collect in one buffer and reach the GPU together: a
//! full scene needs one or two draw calls and no textures.

use std::collections::HashMap;

use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::prelude::{Color, Vec2, vec2};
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

    /// The area inside the outline, and that of the triangles. They differ if the outline
    /// crosses or touches itself, and then the shape is filled wrongly.
    #[cfg(test)]
    pub(super) fn areas(&self) -> (f32, f32) {
        let count = self.points.len();
        let twice: f32 = (0..count)
            .map(|i| self.points[i].perp_dot(self.points[(i + 1) % count]))
            .sum();
        let filled = self.triangles.as_chunks::<3>().0.iter().map(|corners| {
            let [a, b, c] = corners.map(|i| self.points[usize::from(i)]);
            ((b - a).perp_dot(c - a) / 2.0).abs()
        });
        (twice.abs() / 2.0, filled.sum())
    }
}

/// A drawing made once and shown many times, such as a landscape that keeps still.
pub struct Print {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Print {
    /// Keeps whatever `draw` draws, which must fit in one batch. `render_scale` is that of
    /// the picture it will be shown in. No window is needed.
    pub fn new(render_scale: f32, draw: impl FnOnce(&mut Ink)) -> Self {
        let mut ink = Ink::unready(render_scale);
        draw(&mut ink);
        Self {
            vertices: ink.mesh.vertices,
            indices: ink.mesh.indices,
        }
    }

    /// How many corners it adds to a frame.
    pub fn corners(&self) -> usize {
        self.vertices.len()
    }

    /// The lowest and the highest place of any corner.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        self.vertices.iter().fold(
            (Vec2::INFINITY, Vec2::NEG_INFINITY),
            |(low, high), vertex| {
                let at = vertex.position.truncate();
                (low.min(at), high.max(at))
            },
        )
    }

    /// The colour at every corner, as if nothing could be seen through.
    pub fn colours(&self) -> impl Iterator<Item = Color> {
        self.vertices
            .iter()
            .map(|vertex| Color::from_rgba(vertex.color[0], vertex.color[1], vertex.color[2], 255))
    }

    /// Leaves out whatever is painted over in the square from the origin to `side`, which is
    /// all that will be shown. It is looked at in steps of half a unit.
    pub fn without_hidden(&self, side: f32) -> Self {
        let wide = (side * 2.0) as usize;
        let mut covered = vec![false; wide * wide];
        let mut seen: Vec<[u16; 3]> = Vec::new();
        // From the front to the back.
        for triangle in self.indices.as_chunks::<3>().0.iter().rev() {
            let corners = triangle.map(|i| self.vertices[usize::from(i)]);
            let solid = corners.iter().all(|vertex| vertex.color[3] == 255);
            let [a, b, c] = corners.map(|vertex| vertex.position.truncate() * 2.0);
            let last = wide as f32 - 1.0;
            let (mut looked, mut shows) = (false, false);
            let rows = a.y.min(b.y).min(c.y).max(0.0)..=a.y.max(b.y).max(c.y).min(last);
            for y in rows.start().ceil() as usize..(rows.end() + 1.0).max(0.0) as usize {
                let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
                for (from, to) in [(a, b), (b, c), (c, a)] {
                    let t = (y as f32 - from.y) / (to.y - from.y);
                    if (0.0..=1.0).contains(&t) {
                        let x = from.x + (to.x - from.x) * t;
                        (left, right) = (left.min(x), right.max(x));
                    }
                }
                let first = left.max(0.0).ceil() as usize;
                let past = (right.min(last) + 1.0).max(0.0) as usize;
                let row = &mut covered[y * wide..][..wide];
                for place in row.get_mut(first..past).unwrap_or_default() {
                    looked = true;
                    shows |= !*place;
                    *place |= solid;
                }
            }
            if shows || !looked {
                seen.push(*triangle);
            }
        }
        Self {
            vertices: self.vertices.clone(),
            indices: seen.into_iter().rev().flatten().collect(),
        }
    }

    /// Cuts out the part inside a rectangle. In the piece, the rectangle's top left corner is
    /// at the origin, for [`Ink::print_at`].
    pub fn piece(&self, corner: Vec2, size: Vec2) -> Self {
        let mut piece = Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        // Triangles that met along an edge still share its corners once they are cut.
        let mut kept: HashMap<([i32; 2], [u8; 4]), u16> = HashMap::new();
        for polygon in self.polygons() {
            let mut outline: Vec<Vertex> = polygon
                .iter()
                .map(|&i| moved(self.vertices[usize::from(i)], corner))
                .collect();
            for (axis, sign, limit) in [
                (0, 1.0, 0.0),
                (0, -1.0, -size.x),
                (1, 1.0, 0.0),
                (1, -1.0, -size.y),
            ] {
                outline = trim(&outline, |at| at[axis] * sign - limit);
            }
            let mut indices: Vec<u16> = outline
                .iter()
                .map(|vertex| {
                    let at = vertex.position.truncate();
                    let place = (at * 64.0).round().as_ivec2().to_array();
                    let next = piece.vertices.len() as u16;
                    let shade = vertex.color.map(|part| part / 8);
                    let index = *kept.entry((place, shade)).or_insert(next);
                    if index == next {
                        piece.vertices.push(*vertex);
                    }
                    index
                })
                .collect();
            indices.dedup();
            for i in 1..indices.len().saturating_sub(1) {
                piece
                    .indices
                    .extend([indices[0], indices[i], indices[i + 1]]);
            }
        }
        piece
    }
}

impl Print {
    /// The triangles, with those that were cut from one polygon of a single colour put together
    /// again. A polygon with no hollows can be cut whole, and gains fewer corners.
    fn polygons(&self) -> Vec<Vec<u16>> {
        let at = |i: u16| self.vertices[usize::from(i)].position.truncate();
        let colour = |i: u16| self.vertices[usize::from(i)].color;
        let turn = |a: u16, b: u16, c: u16| (at(b) - at(a)).perp_dot(at(c) - at(b));
        let mut polygons: Vec<Vec<u16>> = Vec::new();
        for &[a, b, c] in self.indices.as_chunks::<3>().0 {
            if let Some(last) = polygons.last_mut() {
                let (before, end) = (last[last.len() - 2], last[last.len() - 1]);
                let way = turn(last[0], last[1], last[2]);
                let bulges = [turn(before, b, c), turn(b, c, a), turn(c, a, last[1])]
                    .iter()
                    .all(|bend| bend * way > 0.0);
                let flat = last.iter().all(|&i| colour(i) == colour(c));
                if last[0] == a && end == b && flat && bulges {
                    last.push(c);
                    continue;
                }
            }
            polygons.push(vec![a, b, c]);
        }
        polygons
    }
}

/// The same corner, measured from a new origin.
fn moved(vertex: Vertex, origin: Vec2) -> Vertex {
    Vertex {
        position: vertex.position - origin.extend(0.0),
        ..vertex
    }
}

/// Cuts off the part of a polygon where `side` is below nothing.
fn trim(outline: &[Vertex], side: impl Fn(Vec2) -> f32) -> Vec<Vertex> {
    let mut left = Vec::with_capacity(outline.len() + 1);
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let (from, to) = (side(a.position.truncate()), side(b.position.truncate()));
        if from >= 0.0 {
            left.push(a);
        }
        if (from > 0.0 && to < 0.0) || (from < 0.0 && to > 0.0) {
            let t = from / (from - to);
            let blend = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t) as u8;
            left.push(Vertex {
                position: a.position.lerp(b.position, t),
                color: std::array::from_fn(|k| blend(a.color[k], b.color[k])),
                ..a
            });
        }
    }
    left
}

pub struct Ink {
    mesh: Mesh,
    /// Width of the soft edge, in canvas units: one pixel of the canvas texture.
    feather: f32,
    /// Leaves the soft edges off, which halves the corners. For small markings inside a shape
    /// that has a soft edge of its own, in a drawing of which there are many.
    pub hard: bool,
    /// Whether lines are drawn soft right to their middles, with three corners a point and
    /// not four. It suits the smallest letters, and blurs others.
    pub slim: bool,
    scratch: Vec<Vec2>,
    batches: usize,
    corners: usize,
}

impl Ink {
    pub fn new(render_scale: f32) -> Self {
        Self::fresh_buffers();

        let mut ink = Self::unready(render_scale);
        ink.mesh.vertices.reserve(BATCH);
        ink.mesh.indices.reserve(INDICES);
        ink
    }

    fn unready(render_scale: f32) -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: None,
            },
            feather: 1.0 / render_scale,
            hard: false,
            slim: false,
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

    /// Makes room for a shape, and returns the index of its first corner.
    fn begin(&mut self, corners: usize) -> u16 {
        if self.mesh.vertices.len() + corners >= BATCH {
            self.flush();
        }
        self.mesh.vertices.len() as u16
    }

    fn corner(&mut self, at: Vec2, colour: Color) {
        self.mesh
            .vertices
            .push(Vertex::new(at.x, at.y, 0.0, 0.0, 0.0, colour));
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
        if self.hard {
            self.fill_hard(points, triangles, paint);
            return;
        }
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

    fn fill_hard(
        &mut self,
        points: &[Vec2],
        triangles: Option<&[u16]>,
        paint: impl Fn(Vec2) -> Color,
    ) {
        let base = self.begin(points.len());
        for &at in points {
            self.corner(at, paint(at));
        }
        let indices = &mut self.mesh.indices;
        match triangles {
            Some(triangles) => indices.extend(triangles.iter().map(|i| base + i)),
            None => {
                for i in 1..points.len() as u16 - 1 {
                    indices.extend([base, base + i, base + i + 1]);
                }
            }
        }
    }

    /// Shows a drawing that was made before.
    pub fn print(&mut self, print: &Print) {
        let base = self.begin(print.vertices.len());
        self.mesh.vertices.extend_from_slice(&print.vertices);
        self.mesh
            .indices
            .extend(print.indices.iter().map(|index| base + index));
    }

    /// Shows a drawing that was made before, with its origin here and at another size.
    pub fn print_at(&mut self, print: &Print, at: Vec2, scale: f32) {
        let base = self.begin(print.vertices.len());
        self.mesh
            .vertices
            .extend(print.vertices.iter().map(|vertex| Vertex {
                position: (vertex.position * scale) + at.extend(0.0),
                ..*vertex
            }));
        self.mesh
            .indices
            .extend(print.indices.iter().map(|index| base + index));
    }

    /// Shows a drawing that was made before, with each of its corners moved to where `place`
    /// says. It can be turned, squeezed or tipped over.
    pub fn print_by(&mut self, print: &Print, place: impl Fn(Vec2) -> Vec2) {
        let base = self.begin(print.vertices.len());
        self.mesh
            .vertices
            .extend(print.vertices.iter().map(|vertex| Vertex {
                position: place(vertex.position.truncate()).extend(0.0),
                ..*vertex
            }));
        self.mesh
            .indices
            .extend(print.indices.iter().map(|index| base + index));
    }

    /// Paints the side of a polygon with no hollows that faces `way`, a direction, up to a
    /// hard edge. The paint goes a `share` of the way across, but no deeper than `most`. A
    /// round shape gets a crescent, and looks round.
    pub fn crescent(&mut self, points: &[Vec2], way: Vec2, share: f32, most: f32, colour: Color) {
        self.paint_side(points, way, (share, most), colour, true);
    }

    /// The same with a quarter fewer corners, for a polygon that is already painted: its own
    /// soft edge stands for the crescent's.
    pub fn facet(&mut self, points: &[Vec2], way: Vec2, share: f32, most: f32, colour: Color) {
        self.paint_side(points, way, (share, most), colour, false);
    }

    fn paint_side(
        &mut self,
        points: &[Vec2],
        way: Vec2,
        (share, most): (f32, f32),
        colour: Color,
        soft: bool,
    ) {
        let count = points.len();
        if count < 3 {
            return;
        }

        let area: f32 = (0..count)
            .map(|i| points[i].perp_dot(points[(i + 1) % count]))
            .sum();
        let outward = if area > 0.0 { -1.0 } else { 1.0 };
        let sides: Vec<(Vec2, f32)> = (0..count)
            .map(|i| {
                let side = mitre(
                    points[(i + count - 1) % count],
                    points[i],
                    points[(i + 1) % count],
                ) * outward;
                let facing = side.normalize_or_zero().dot(way);
                let deep = if facing > 0.0 {
                    (across(points, i, -way) * share).min(most * facing)
                } else {
                    0.0
                };
                (side * self.feather * 0.5, deep)
            })
            .collect();

        let painted = |i: usize| sides[i % count].1 > 0.0;
        let row = if soft { 4 } else { 3 } - usize::from(self.hard);
        let mut fresh = true;
        for i in 0..=count {
            if !painted(i) && !painted(i + 1) && !painted(i + count - 1) {
                fresh = true;
                continue;
            }
            let base = self.begin(row);
            let (side, deep) = sides[i % count];
            let at = points[i % count];
            if soft {
                self.corner(at + side, fade(colour, 0.0));
            }
            self.corner(at - side, colour);
            self.corner(at - way * deep, colour);
            if !self.hard {
                self.corner(at - way * (deep + self.feather), fade(colour, 0.0));
            }
            let row = row as u16;
            if !fresh && base >= row && (painted(i) || painted(i + count - 1)) {
                for k in 0..row - 1 {
                    let before = base - row + k;
                    self.quad(before, base + k, base + 1 + k, before + 1);
                }
            }
            fresh = false;
        }
    }

    pub fn shape(&mut self, shape: &Shape, place: &Place, colour: Color) {
        let mut points = std::mem::take(&mut self.scratch);
        points.clear();
        points.extend(shape.points.iter().map(|&point| place.apply(point)));
        self.fill(&points, Some(&shape.triangles), |_| colour);
        self.scratch = points;
    }

    /// Fills triangles that were cut before, such as a country's, each corner moved to where
    /// `place` says. They have no soft edge: a line along the outline gives them one.
    pub fn triangles(
        &mut self,
        points: &[Vec2],
        triangles: &[[u16; 3]],
        place: impl Fn(Vec2) -> Vec2,
        colour: Color,
    ) {
        let base = self.begin(points.len());
        for &point in points {
            self.corner(place(point), colour);
        }
        let indices = triangles.iter().flatten().map(|i| base + i);
        self.mesh.indices.extend(indices);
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

        let row: u16 = match (self.hard, self.slim) {
            (true, _) => 2,
            (_, true) => 3,
            _ => 4,
        };
        let base = self.begin(count * usize::from(row));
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

            if self.hard {
                self.corner(points[i] + side * half, colour);
                self.corner(points[i] - side * half, colour);
                continue;
            }
            if self.slim {
                // As much paint as in a line with a core, and strongest in its middle.
                self.corner(points[i] + side * width.max(self.feather), clear);
                self.corner(points[i], colour);
                self.corner(points[i] - side * width.max(self.feather), clear);
                continue;
            }
            self.corner(points[i] + side * (core + self.feather), clear);
            self.corner(points[i] + side * core, colour);
            self.corner(points[i] - side * core, colour);
            self.corner(points[i] - side * (core + self.feather), clear);
        }

        let links = if closed { count } else { count - 1 };
        for i in 0..links as u16 {
            let (a, b) = (base + i * row, base + (i + 1) % count as u16 * row);
            for k in 0..row - 1 {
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

/// How far it is from a corner of a polygon to its other side.
fn across(points: &[Vec2], corner: usize, way: Vec2) -> f32 {
    let count = points.len();
    let from = points[corner];
    (0..count)
        .filter(|&i| i != corner && (i + 1) % count != corner)
        .filter_map(|i| {
            let (a, b) = (points[i] - from, points[(i + 1) % count] - from);
            let edge = b - a;
            let turn = way.perp_dot(edge);
            let along = a.perp_dot(way) / turn;
            let far = a.perp_dot(edge) / turn;
            (turn != 0.0 && (-0.001..=1.001).contains(&along) && far > 0.0).then_some(far)
        })
        .fold(0.0, f32::max)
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
    fn a_square_is_as_far_across_as_its_side() {
        let square = [vec2(0., 0.), vec2(4., 0.), vec2(4., 4.), vec2(0., 4.)];
        assert_eq!(across(&square, 0, vec2(1., 0.)), 4.0, "along an edge");
        let slant = vec2(1., 1.).normalize();
        assert!((across(&square, 0, slant) - 32_f32.sqrt()).abs() < 1e-4);
        assert_eq!(across(&square, 0, -slant), 0.0, "out of the square");
    }

    #[test]
    fn a_hollow_outline_is_cut_to_its_own_area() {
        // An L shape, with an area of 3.
        let outline = [(0., 0.), (2., 0.), (2., 1.), (1., 1.), (1., 2.), (0., 2.)];
        for points in [outline.to_vec(), outline.iter().rev().copied().collect()] {
            let (area, filled) = Shape::new(&points).areas();
            assert!((area - 3.0).abs() < 1e-5, "{area}");
            assert!((filled - 3.0).abs() < 1e-5, "{filled}");
        }
    }

    /// The area that a drawing covers, and whether all of it is in a rectangle.
    fn covers(print: &Print, size: Vec2) -> (f32, bool) {
        let at = |i: u16| print.vertices[usize::from(i)].position.truncate();
        let area = |t: &[u16; 3]| (at(t[1]) - at(t[0])).perp_dot(at(t[2]) - at(t[0])).abs() / 2.0;
        let inside = |v: &Vertex| {
            let at = v.position.truncate();
            at.cmpge(Vec2::splat(-1e-3)).all() && at.cmple(size + 1e-3).all()
        };
        (
            print.indices.as_chunks::<3>().0.iter().map(area).sum(),
            print.vertices.iter().all(inside),
        )
    }

    #[test]
    fn what_is_painted_over_is_left_out() {
        let red = hex(0xff0000);
        let whole = Print::new(1.0, |ink| {
            ink.rect(20.0, 20.0, 10.0, 10.0, red);
            ink.rect(70.0, 20.0, 40.0, 40.0, red);
            ink.rect(10.0, 10.0, 80.0, 80.0, hex(0x0000ff));
            ink.rect(40.0, 40.0, 10.0, 10.0, fade(red, 0.5));
        });
        let all = whole.indices.len() / 4;
        let left = whole.without_hidden(100.0);
        assert!(left.indices.len() < whole.indices.len() - all / 2);
        // The first is hidden, the second shows at one side, and nothing covers the rest.
        let shown = |k: usize| {
            let corners = k as u16 * 8..(k as u16 + 1) * 8;
            left.indices.iter().any(|i| corners.contains(i))
        };
        assert_eq!([0, 1, 2, 3].map(shown), [false, true, true, true]);
    }

    #[test]
    fn a_polygon_is_cut_whole() {
        let whole = Print::new(1.0, |ink| {
            let round: Vec<Vec2> = (0..40)
                .map(|k| 50.0 + Vec2::from_angle(k as f32 / 40.0 * std::f32::consts::TAU) * 40.0)
                .collect();
            ink.convex(&round, hex(0xff0000));
        });
        // Nothing of its edge is in the middle, so four corners are enough.
        assert_eq!(
            whole.piece(vec2(40.0, 40.0), Vec2::splat(20.0)).corners(),
            4
        );
    }

    #[test]
    fn a_crescent_on_a_painted_polygon_needs_fewer_corners() {
        let square = [vec2(0., 0.), vec2(9., 0.), vec2(9., 9.), vec2(0., 9.)];
        let (way, red) = (vec2(0.0, -1.0), hex(0xff0000));
        let soft = Print::new(1.0, |ink| ink.crescent(&square, way, 0.5, 4.0, red));
        let bare = Print::new(1.0, |ink| ink.facet(&square, way, 0.5, 4.0, red));
        assert_eq!(bare.corners() * 4, soft.corners() * 3);
        assert_eq!(bare.indices.len() * 3, soft.indices.len() * 2);
    }

    #[test]
    fn the_pieces_of_a_drawing_make_up_the_whole() {
        let whole = Print::new(1.0, |ink| {
            ink.circle(vec2(60.0, 60.0), 38.0, hex(0xff0000));
            ink.rect(10.0, 20.0, 90.0, 15.0, hex(0x00ff00));
            ink.line(vec2(5.0, 5.0), vec2(110.0, 100.0), 6.0, hex(0x0000ff));
        });
        let size = Vec2::splat(40.0);
        let mut total = 0.0;
        for i in 0..9 {
            let corner = vec2((i % 3) as f32, (i / 3) as f32) * size;
            let (area, inside) = covers(&whole.piece(corner, size), size);
            assert!(inside, "piece {i} sticks out");
            total += area;
        }
        let (area, _) = covers(&whole, size);
        assert!((total - area).abs() < 0.5, "{total} of {area}");
        assert!(whole.piece(vec2(500.0, 0.0), size).vertices.is_empty());
    }
}
