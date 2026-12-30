//! The wall being mended: chunky tiles in a tray, in a gold frame.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    GILT, GOLD, NIGHT, Nest, PAPER, PLASTER, RUBY, SAPPHIRE, SOOT, WARM, WHITE, pen,
};
use super::pictures::{Cuts, SIDE};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::tile_palace::{Board, Cell};

/// Where the picture goes in play: its top left corner, and how wide it is.
pub const CORNER: Vec2 = vec2(346.0, 36.0);
pub const WIDE: f32 = 588.0;
/// How wide the frame is round it.
pub const FRAME: f32 = 27.0;

/// The baked clay under the glaze.
const CLAY: Color = hex(0xb8604a);

/// A wall on the screen, of any size.
#[derive(Debug, Clone, Copy)]
pub struct Wall {
    pub corner: Vec2,
    pub wide: f32,
    pub side: usize,
}

impl Wall {
    pub fn in_play(side: usize) -> Self {
        Self {
            corner: CORNER,
            wide: WIDE,
            side,
        }
    }

    pub fn cell(&self) -> f32 {
        self.wide / self.side as f32
    }

    /// The top left corner of a place, counted in tiles across and down.
    pub fn at(&self, place: Vec2) -> Vec2 {
        self.corner + place * self.cell()
    }

    pub fn middle(&self, place: Vec2) -> Vec2 {
        self.at(place + 0.5)
    }

    /// The place under a point of the picture.
    pub fn under(&self, point: Vec2) -> Option<Cell> {
        let place = ((point - self.corner) / self.cell()).floor();
        let on = place.cmpge(Vec2::ZERO).all() && place.max_element() < self.side as f32;
        on.then_some((place.x as i32, place.y as i32))
    }
}

/// How one tile looks just now.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    /// Its number, if it has one painted on it.
    pub number: Option<usize>,
    /// How far it is lifted off the wall, from 0 to 1.
    pub lift: f32,
    /// How far it has grown together with the rest, from 0 to 1.
    pub whole: f32,
}

/// Where the tiles are, which may be on the way to where they should be.
#[derive(Debug, Clone)]
pub struct Tiles {
    /// For each tile, first the one that belongs at the top left.
    pub at: Vec<Vec2>,
}

/// Tiles a second, for a tile with one square to go.
const PACE: f32 = 11.0;

pub fn home(side: usize, tile: usize) -> Vec2 {
    vec2((tile % side) as f32, (tile / side) as f32)
}

/// Where the board says each tile is. The last tile is in the gap.
fn places(board: &Board) -> Vec<Vec2> {
    let side = board.side();
    let mut places = vec![Vec2::ZERO; side * side];
    for (i, &tile) in board.tiles().iter().enumerate() {
        let tile = usize::from(tile).checked_sub(1).unwrap_or(side * side - 1);
        places[tile] = home(side, i);
    }
    places
}

impl Tiles {
    pub fn mended(side: usize) -> Self {
        Self {
            at: (0..side * side).map(|tile| home(side, tile)).collect(),
        }
    }

    /// Slides every tile towards its place. A tile that is far behind goes faster.
    pub fn slide(&mut self, board: &Board, dt: f32) {
        for (at, to) in self.at.iter_mut().zip(places(board)) {
            let left = to - *at;
            let far = left.length();
            let step = PACE * far.max(1.0) * dt;
            *at = if step >= far {
                to
            } else {
                *at + left / far * step
            };
        }
    }

    /// Part of the way through a shuffle, from where they were when it began.
    pub fn fly(&mut self, from: &[Vec2], board: &Board, share: f32) {
        for (k, (at, to)) in self.at.iter_mut().zip(places(board)).enumerate() {
            let t = flight(k, from.len(), share);
            *at = from[k].lerp(to, t * t * (3.0 - 2.0 * t));
        }
    }
}

/// How far through its own flight one tile is, when all of them are `share` of the way.
pub fn flight(tile: usize, count: usize, share: f32) -> f32 {
    let wait = 0.45 * ((tile * 7) % count) as f32 / count as f32;
    ((share - wait) / 0.55).clamp(0.0, 1.0)
}

/// The tray behind the tiles, with plaster in whatever part of it is empty.
pub fn tray(ink: &mut Ink, wall: &Wall, tiles: &Tiles) {
    let (corner, wide, cell) = (wall.corner, wall.wide, wall.cell());
    ink.rect(corner.x, corner.y, wide, wide, hex(0x4a2a50));
    let empty: Vec<Vec2> = (0..wall.side * wall.side)
        .map(|i| home(wall.side, i))
        .filter(|place| {
            let fixed = &tiles.at[..tiles.at.len() - 1];
            fixed.iter().all(|at| at.distance(*place) > 0.05)
        })
        .collect();
    // With tiles in the air there is no time to look at the plaster.
    let sweeps = if empty.len() < 5 { 4 } else { 0 };
    for place in empty {
        let at = wall.at(place);
        let bed = mix(PLASTER, hex(0x7a5a80), 0.62);
        ink.rect(at.x, at.y, cell, cell, bed);
        // Swept across with a trowel, ready for the tile.
        for k in 0..sweeps {
            let y = 0.24 + 0.2 * k as f32;
            let sweep: Vec<Vec2> = (0..=6)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    at + vec2(0.14 + 0.74 * t, y - 0.09 * (t * PI).sin()) * cell
                })
                .collect();
            let paint = mix(bed, WHITE, 0.16);
            ink.ribbon(&sweep, |i| {
                (0.07 * cell * (i as f32 / 6.0 * PI).sin() + 1.0, paint)
            });
        }
        // It is deep: the edge above and to the left throws a shadow.
        let shade = fade(SOOT, 0.42);
        ink.rect(at.x, at.y, cell, cell * 0.085, shade);
        ink.rect(at.x, at.y + cell * 0.085, cell * 0.065, cell * 0.915, shade);
    }
}

/// One tile, with its top left corner at `at`, in the picture's own units.
pub fn tile(
    ink: &mut Ink,
    letters: &Lettering,
    cuts: &Cuts,
    wall: &Wall,
    home: usize,
    at: Vec2,
    look: &Look,
) {
    let cell = wall.cell();
    let gap = 1.0 - look.whole;
    // What shows of its thickness, below and to the right.
    let deep = vec2(0.034, 0.055) * cell * gap;
    let grown = 1.0 + 0.07 * look.lift;
    let raised = vec2(-0.02, -0.06) * cell * look.lift;
    let size = (cell - 0.012 * cell * gap) * grown;
    let face = vec2(size, size) - deep;
    let side = face.min_element();
    let at = at + Vec2::splat(cell - cell * grown) / 2.0 + raised;
    if look.lift > 0.02 {
        let drop = at + vec2(0.09, 0.13) * cell * look.lift;
        ink.rect(drop.x, drop.y, size, size, fade(SOOT, 0.4));
    }
    if gap > 0.0 {
        let body = |ink: &mut Ink, points: [Vec2; 4], colour: Color| {
            ink.convex(&points.map(|point| at + point), colour);
        };
        let deep = deep * (1.0 + 0.5 * look.lift);
        let (s, d) = (side, deep);
        body(
            ink,
            [vec2(0.0, s), vec2(s, s), vec2(s, s) + d, vec2(d.x, s + d.y)],
            mix(CLAY, SOOT, 0.55),
        );
        body(
            ink,
            [vec2(s, 0.0), vec2(s, s), vec2(s, s) + d, vec2(s + d.x, d.y)],
            mix(CLAY, SOOT, 0.28),
        );
    }
    ink.print_at(
        cuts.tile(wall.side, home),
        at,
        side / (SIDE / wall.side as f32),
    );
    if gap > 0.0 {
        // The glaze is thick, and catches the lamp along two edges.
        let edge = 0.024 * cell * gap;
        let bevel = |ink: &mut Ink, a: Vec2, b: Vec2, inward: [Vec2; 2], paint: Color| {
            ink.convex(
                &[at + a, at + b, at + b + inward[1], at + a + inward[0]],
                paint,
            );
        };
        let s = side;
        let (tl, tr, bl, br) = (Vec2::ZERO, vec2(s, 0.0), vec2(0.0, s), vec2(s, s));
        let e = edge;
        bevel(ink, tl, tr, [vec2(e, e), vec2(-e, e)], fade(WHITE, 0.72));
        bevel(ink, tl, bl, [vec2(e, e), vec2(e, -e)], fade(WHITE, 0.42));
        bevel(ink, bl, br, [vec2(e, -e), vec2(-e, -e)], fade(SOOT, 0.5));
        bevel(ink, tr, br, [vec2(-e, e), vec2(-e, -e)], fade(SOOT, 0.32));
    }
    if let Some(number) = look.number
        && gap > 0.5
    {
        badge(
            ink,
            letters,
            number,
            at + Vec2::splat(0.045 * cell),
            0.27 * cell.min(165.0),
        );
    }
}

/// An enamel number in the corner of a tile.
fn badge(ink: &mut Ink, letters: &Lettering, number: usize, at: Vec2, size: f32) {
    let wide = if number > 9 { size * 1.24 } else { size };
    let plate = |inset: f32| {
        let (a, b, cut) = (at + inset, at + vec2(wide, size) - inset, size * 0.2);
        [
            a,
            vec2(b.x, a.y),
            vec2(b.x, b.y - cut),
            vec2(b.x - cut, b.y),
            vec2(a.x, b.y),
        ]
    };
    ink.convex(&plate(0.0), GOLD);
    ink.convex(&plate(size * 0.09), NIGHT);
    let style = Style::new(size * 0.52, WHITE)
        .weight(0.21)
        .light()
        .centred();
    let middle = at + vec2(wide / 2.0, size * 0.24);
    letters.write(ink, &number.to_string(), middle, &style);
}

/// Gold round the tile to move, and the way that it goes.
pub fn hint(ink: &mut Ink, wall: &Wall, tile: Vec2, gap: Vec2, time: f32) {
    let beat = 0.5 + 0.5 * (time * 7.0).sin();
    let cell = wall.cell() * 1.07;
    let at = wall.at(tile) - vec2(0.055, 0.095) * wall.cell();
    let square = |grow: f32| {
        [
            at - grow,
            at + vec2(cell + grow, -grow),
            at + cell + grow,
            at + vec2(-grow, cell + grow),
        ]
    };
    ink.stroke(&square(3.0 + 5.0 * beat), 13.0, SOOT, true);
    ink.stroke(
        &square(3.0 + 5.0 * beat),
        8.0,
        mix(GOLD, WHITE, 0.6 * beat),
        true,
    );
    // Arrowheads march into the gap.
    let way = (gap - tile).normalize_or_zero();
    let side = way.perp();
    let size = wall.cell() * 0.23;
    for k in 0..2 {
        let march = (time * 1.6).fract() * 0.36;
        let along = -0.2 + 0.36 * k as f32 + march - 0.1;
        let tip = wall.middle(gap) + way * (along * wall.cell() + size * 0.5);
        let clear = (1.0 - (along.abs() - 0.22).max(0.0) * 5.0).clamp(0.0, 1.0);
        let head = |grow: f32| {
            [
                tip - way * (size + grow * 0.4) + side * (size + grow),
                tip + way * grow * 1.4,
                tip - way * (size + grow * 0.4) - side * (size + grow),
            ]
        };
        ink.stroke(&head(0.0), 22.0, fade(SOOT, clear), false);
        ink.stroke(&head(0.0), 14.0, fade(GOLD, clear), false);
    }
}

/// A frame fit for a queen, round a picture `wide` across.
pub fn frame(ink: &mut Ink, corner: Vec2, wide: f32, thick: f32) {
    let ring = |out: f32| {
        [
            corner - out,
            corner + vec2(wide + out, -out),
            corner + wide + out,
            corner + vec2(-out, wide + out),
        ]
    };
    let band = |ink: &mut Ink, outer: f32, inner: f32, paint: [Color; 4]| {
        let (a, b) = (ring(outer * thick), ring(inner * thick));
        for k in 0..4 {
            let next = (k + 1) % 4;
            ink.convex(&[a[k], a[next], b[next], b[k]], paint[k]);
        }
    };
    let lit = mix(GILT, WHITE, 0.55);
    let (dark, deep) = (
        mix(GILT, hex(0x8a3a1c), 0.55),
        mix(GILT, hex(0x4a1430), 0.75),
    );
    // Top, right, bottom and left, in the light of the upper left.
    // Its shadow, which must not fall on the picture.
    let far = ring(thick);
    let drop = vec2(8.0, 11.0) * thick / 27.0;
    let shade = fade(SOOT, 0.4);
    ink.convex(&[far[1] + drop, far[2] + drop, far[2], far[1]], shade);
    ink.convex(&[far[3] + drop, far[2] + drop, far[2], far[3]], shade);
    band(ink, 1.05, 0.0, [SOOT; 4]);
    band(ink, 1.0, 0.72, [lit, dark, deep, GOLD]);
    band(ink, 0.72, 0.3, [GILT, GILT, mix(GILT, dark, 0.35), GILT]);
    band(ink, 0.3, 0.06, [deep, GOLD, lit, dark]);
    // Beads along the middle, and a jewel at each corner.
    let points = ring(0.51 * thick);
    let count = (wide / 42.0) as usize;
    for k in 0..4 {
        for i in 1..count {
            let at = points[k].lerp(points[(k + 1) % 4], i as f32 / count as f32);
            let size = thick * 0.13;
            let bead = [
                vec2(-1.0, 0.0),
                vec2(0.0, -1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 1.0),
            ];
            ink.convex(&bead.map(|off| at + off * size), lit);
        }
    }
    for (k, at) in points.into_iter().enumerate() {
        let mut pen = pen(ink, WARM, at, thick / 27.0);
        pen.ball(Vec2::ZERO, vec2(21.0, 21.0), GILT);
        let jewel = [RUBY, SAPPHIRE][k % 2];
        pen.dot(Vec2::ZERO, vec2(12.5, 12.5), SOOT);
        pen.ball(Vec2::ZERO, vec2(11.0, 11.0), jewel);
        pen.dot(vec2(-3.4, 4.2), vec2(2.8, 2.8), WHITE);
    }
}

/// The picture's name, on a plate at the foot of the frame.
pub fn plaque(
    ink: &mut Ink,
    letters: &Lettering,
    middle: Vec2,
    text: &str,
    colour: Color,
    size: f32,
) {
    let style = Style::new(size, colour)
        .weight(0.2)
        .light()
        .spread(0.07)
        .centred();
    let (half, high) = (letters.width(text, &style) / 2.0 + size * 1.5, size * 2.1);
    let plate = |grow: f32| {
        let (w, h) = (half + grow, high / 2.0 + grow);
        [
            vec2(-w + 9.0, -h),
            vec2(w - 9.0, -h),
            vec2(w, 0.0),
            vec2(w - 9.0, h),
            vec2(-w + 9.0, h),
            vec2(-w, 0.0),
        ]
        .map(|at| middle + at)
    };
    ink.convex(&plate(3.5).map(|at| at + vec2(3.0, 5.0)), fade(SOOT, 0.5));
    ink.convex(&plate(3.5), GOLD);
    ink.convex(&plate(0.6), mix(NIGHT, SOOT, 0.35));
    for x in [-half + 13.0, half - 13.0] {
        ink.circle(middle + vec2(x, 0.0), 2.6, mix(GOLD, PAPER, 0.4));
    }
    letters.write(ink, text, middle - vec2(0.0, size / 2.0), &style);
}
