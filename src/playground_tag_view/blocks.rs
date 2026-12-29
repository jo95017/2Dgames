//! Everything that stands between the paths: hedges, and the things in the playground.

mod hedges;

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::{Color, WHITE};

use hedges::Hedges;

use super::palette::{CREAM, LINE, Look, WOOD, WOOD_DARK, Weather};
use super::{TILE, place};
use crate::playground_tag::maze::{Block, Cell, Maze, Thing};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::hash;

/// What a playground's obstacles look like, worked out once.
pub struct Blocks {
    hedges: Hedges,
    things: Vec<Thing>,
    tunnels: Vec<Cell>,
}

impl Blocks {
    pub fn new(maze: &Maze) -> Self {
        Self {
            hedges: Hedges::new(maze),
            things: maze.things(),
            tunnels: maze
                .open()
                .iter()
                .copied()
                .filter(|&cell| maze.is_tunnel(cell))
                .collect(),
        }
    }

    pub fn draw(&self, ink: &mut Ink, look: &Look, time: f32) {
        self.hedges.draw(ink, look);
        for thing in &self.things {
            let corner = place(thing.corner.centre()) - Vec2::splat(TILE / 2.0);
            let size = thing.size.centre() * TILE;
            match thing.block {
                Block::Pond => pond(ink, look, corner, size, time),
                Block::Sand => sandpit(ink, look, corner, size),
                Block::Frame => climbing_frame(ink, look, corner, size),
                Block::Bench => bench(ink, look, corner, size),
                Block::Tree => trees(ink, look, corner, size, time),
                Block::Path | Block::Hedge => {}
            }
        }
        for &cell in &self.tunnels {
            let (inner, _) = tunnel_ends(cell);
            ink.ellipse(inner, vec2(11.0, 24.0), LINE);
        }
    }

    /// The tubes themselves, which hide whoever crawls in them.
    pub fn draw_tunnels(&self, ink: &mut Ink) {
        for &cell in &self.tunnels {
            tube(ink, cell);
        }
    }
}

/// Where a tunnel opens, and the side of the picture it runs to.
fn tunnel_ends(cell: Cell) -> (Vec2, f32) {
    let at = place(cell.centre());
    let side = if cell.x == 0 { -1.0 } else { 1.0 };
    (at - vec2(side * 14.0, 2.0), side)
}

fn tube(ink: &mut Ink, cell: Cell) {
    let (inner, side) = tunnel_ends(cell);
    let blue = hex(0x2f9bd8);
    let band = |ink: &mut Ink, from: f32, to: f32, high: f32, low: f32, colour| {
        let (a, b) = (inner.x + side * from, inner.x + side * to);
        ink.rect(a.min(b), inner.y + high, (b - a).abs(), low - high, colour);
    };
    band(ink, 0.0, 70.0, -27.0, 26.0, LINE);
    band(ink, 0.0, 70.0, -24.0, 23.0, blue);
    band(ink, 0.0, 70.0, -19.0, -10.0, mix(blue, WHITE, 0.45));
    band(ink, 0.0, 70.0, 11.0, 23.0, mix(blue, LINE, 0.3));
    for at in [3.0, 27.0] {
        band(ink, at - 3.0, at + 6.0, -28.0, 27.0, LINE);
        band(ink, at - 1.0, at + 4.0, -26.0, 25.0, hex(0xffd15c));
    }
}

/// A rounded rectangle, `inset` in from the edges of a place.
fn slab(corner: Vec2, size: Vec2, inset: f32, round: f32) -> Vec<Vec2> {
    let (low, high) = (
        corner + Vec2::splat(inset),
        corner + size - Vec2::splat(inset),
    );
    let round = round.min((high - low).min_element() / 2.0);
    let corners = [
        (vec2(high.x - round, high.y - round), 0.0),
        (vec2(low.x + round, high.y - round), 0.25),
        (vec2(low.x + round, low.y + round), 0.5),
        (vec2(high.x - round, low.y + round), 0.75),
    ];
    corners
        .iter()
        .flat_map(|&(middle, turn)| {
            (0..=5).map(move |k| middle + Vec2::from_angle((turn + k as f32 / 20.0) * TAU) * round)
        })
        .collect()
}

fn pond(ink: &mut Ink, look: &Look, corner: Vec2, size: Vec2, time: f32) {
    let frozen = look.weather == Weather::Snow;
    let water = if frozen { hex(0xa9dcf2) } else { hex(0x3fa9dc) };
    ink.convex(&slab(corner + vec2(3.0, 5.0), size, 3.0, 40.0), look.shadow);
    ink.convex(&slab(corner, size, 3.0, 40.0), LINE);
    ink.convex(&slab(corner, size, 5.0, 38.0), hex(0xb9b3ae));
    ink.convex(&slab(corner, size, 14.0, 32.0), mix(water, LINE, 0.45));
    ink.convex(&slab(corner + vec2(0.0, 3.0), size, 16.0, 30.0), water);

    let middle = corner + size / 2.0;
    if frozen {
        for i in 0..6 {
            let at = middle + vec2(hash(41, i) - 0.5, hash(42, i) - 0.5) * (size - 70.0);
            let turn = Vec2::from_angle(hash(43, i) * TAU) * 13.0;
            ink.line(at - turn, at + turn, 2.4, fade(WHITE, 0.8));
        }
        return;
    }

    for i in 0..5 {
        let wide = 9.0 + 5.0 * (time * 1.7 + i as f32).sin();
        let at = middle + vec2(hash(44, i) - 0.5, hash(45, i) - 0.5) * (size - 66.0);
        ink.line(
            at - vec2(wide, 0.0),
            at + vec2(wide, 0.0),
            2.6,
            fade(WHITE, 0.55),
        );
    }
    for i in 0..3 {
        let at = middle + vec2(hash(46, i) - 0.5, hash(47, i) - 0.5) * (size - 62.0);
        ink.ellipse(at, vec2(10.0, 7.0), hex(0x2f8a5a));
        ink.ellipse(at - vec2(0.0, 1.0), vec2(8.0, 5.2), hex(0x5cc078));
    }
    duck(ink, middle, size, time);
}

/// It paddles to and fro.
fn duck(ink: &mut Ink, middle: Vec2, size: Vec2, time: f32) {
    let across = (time * 0.45).sin();
    let way = if (time * 0.45).cos() >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let at = middle + vec2(across * (size.x / 2.0 - 48.0), 6.0 + (time * 3.0).sin());
    let yellow = hex(0xffd23f);
    ink.ellipse(at, vec2(14.0, 9.0), LINE);
    ink.circle(at + vec2(way * 9.0, -10.0), 8.4, LINE);
    ink.convex(
        &[
            at + vec2(way * 14.0, -14.0),
            at + vec2(way * 24.0, -9.0),
            at + vec2(way * 14.0, -5.0),
        ],
        hex(0xff8a2a),
    );
    ink.ellipse(at, vec2(12.0, 7.0), yellow);
    ink.circle(at + vec2(way * 9.0, -10.0), 6.5, yellow);
    ink.ellipse(at + vec2(-way * 2.0, -1.0), vec2(6.5, 3.6), hex(0xf0ad22));
    ink.circle(at + vec2(way * 11.0, -11.5), 1.5, LINE);
}

fn sandpit(ink: &mut Ink, look: &Look, corner: Vec2, size: Vec2) {
    let snowy = look.weather == Weather::Snow;
    let sand = if snowy { hex(0xe9eef5) } else { hex(0xf6d98a) };
    ink.convex(&slab(corner + vec2(4.0, 6.0), size, 4.0, 8.0), look.shadow);
    ink.convex(&slab(corner, size, 3.0, 8.0), LINE);
    ink.convex(&slab(corner, size, 5.5, 7.0), WOOD);
    ink.convex(&slab(corner, size, 13.0, 4.0), LINE);
    ink.convex(&slab(corner, size, 15.0, 4.0), mix(sand, WOOD_DARK, 0.25));
    ink.convex(&slab(corner + vec2(0.0, 2.5), size, 17.5, 4.0), sand);

    let span = (size.x * size.y / 900.0) as i64;
    for i in 0..span {
        let at = corner
            + vec2(24.0, 24.0)
            + vec2(hash(51, i), hash(52, i)) * (size - 48.0).max(Vec2::ZERO);
        ink.line(at, at + vec2(4.0, 1.0), 2.0, mix(sand, WOOD, 0.45));
    }
    if size.y > 90.0 {
        castle(ink, corner + size * vec2(0.36, 0.54), sand);
        bucket(ink, corner + size * vec2(0.74, 0.5));
    } else {
        bucket(ink, corner + size * vec2(0.3, 0.52));
    }
}

fn castle(ink: &mut Ink, at: Vec2, sand: Color) {
    let lit = mix(sand, WHITE, 0.25);
    let side = mix(sand, WOOD, 0.35);
    for (x, high) in [(-16.0, 20.0), (16.0, 20.0), (0.0, 31.0)] {
        let base = at + vec2(x, 14.0);
        ink.rect(base.x - 11.0, base.y - high - 2.0, 22.0, high + 4.0, LINE);
        ink.rect(base.x - 9.0, base.y - high, 18.0, high, side);
        for k in 0..3 {
            ink.rect(
                base.x - 9.0 + k as f32 * 7.0,
                base.y - high - 4.0,
                4.5,
                7.0,
                lit,
            );
        }
    }
    let top = at + vec2(0.0, -20.0);
    ink.line(top, top - vec2(0.0, 17.0), 2.4, LINE);
    ink.convex(
        &[
            top - vec2(0.0, 18.0),
            top + vec2(13.0, -13.0),
            top - vec2(0.0, 8.0),
        ],
        hex(0xe8452f),
    );
}

fn bucket(ink: &mut Ink, at: Vec2) {
    let cup = |grow: f32| {
        [
            at + vec2(-11.0 - grow, -8.0 - grow),
            at + vec2(11.0 + grow, -8.0 - grow),
            at + vec2(8.0 + grow, 12.0 + grow),
            at + vec2(-8.0 - grow, 12.0 + grow),
        ]
    };
    ink.convex(&cup(2.0), LINE);
    ink.convex(&cup(0.0), hex(0x3f8df0));
    ink.ellipse(at - vec2(0.0, 8.0), vec2(13.0, 5.0), LINE);
    ink.ellipse(at - vec2(0.0, 8.0), vec2(10.5, 3.2), hex(0xd8ab52));
}

/// Bars over a soft mat, with a slide where there is room.
fn climbing_frame(ink: &mut Ink, look: &Look, corner: Vec2, size: Vec2) {
    ink.convex(&slab(corner, size, 3.0, 10.0), LINE);
    ink.convex(&slab(corner, size, 5.5, 8.0), look.mat);
    ink.convex(&slab(corner, size, 12.0, 6.0), mix(look.mat, WHITE, 0.16));

    let rise = vec2(0.0, -12.0);
    let (low, high) = (corner + Vec2::splat(14.0), corner + size - vec2(14.0, 10.0));
    let columns = (size.x / 50.0).round().max(1.0) as usize;
    let rows = ((size.y / 46.0).round() as usize).max(1);
    let x = |i: usize| low.x + (high.x - low.x) * i as f32 / columns as f32;
    let y = |i: usize| low.y + (high.y - low.y) * i as f32 / rows as f32;
    let bar = |ink: &mut Ink, a: Vec2, b: Vec2, colour: Color| {
        ink.line(a, b, 9.0, LINE);
        ink.line(a, b, 5.4, colour);
        let shine = vec2(-1.0, -1.2);
        ink.line(a + shine, b + shine, 1.6, fade(WHITE, 0.55));
    };

    for i in 0..=columns {
        for j in 0..=rows {
            let foot = vec2(x(i), y(j));
            ink.line(
                foot + vec2(3.0, 3.0),
                foot + vec2(9.0, 5.0),
                7.0,
                fade(LINE, 0.3),
            );
            bar(ink, foot, foot + rise, look.frame[1]);
        }
    }
    for j in 0..=rows {
        bar(
            ink,
            vec2(low.x - 3.0, y(j)) + rise,
            vec2(high.x + 3.0, y(j)) + rise,
            look.frame[0],
        );
    }
    for i in 0..=columns {
        bar(
            ink,
            vec2(x(i), low.y - 3.0) + rise,
            vec2(x(i), high.y + 3.0) + rise,
            look.frame[1],
        );
    }
    for i in 0..=columns {
        for j in 0..=rows {
            let joint = vec2(x(i), y(j)) + rise;
            ink.circle(joint, 6.0, LINE);
            ink.circle(joint, 4.0, hex(0xffe27a));
        }
    }
    if size.x > 200.0 && size.y > 100.0 {
        slide(
            ink,
            vec2(corner.x + size.x * 0.5, low.y + 2.0) + rise,
            size.y - 42.0,
        );
    }
}

fn slide(ink: &mut Ink, top: Vec2, long: f32) {
    let chute = |half: f32, from: f32, to: f32| {
        [
            top + vec2(-half, from),
            top + vec2(half, from),
            top + vec2(half + 3.0, to),
            top + vec2(-half - 3.0, to),
        ]
    };
    let yellow = hex(0xffd23f);
    ink.convex(&chute(20.0, -2.0, long + 6.0), LINE);
    ink.convex(&chute(17.5, 0.0, long + 3.5), hex(0xe59a22));
    ink.convex(&chute(12.0, 0.0, long + 3.5), yellow);
    ink.convex(&chute(4.0, 8.0, long - 12.0), mix(yellow, WHITE, 0.55));
}

fn bench(ink: &mut Ink, look: &Look, corner: Vec2, size: Vec2) {
    ink.convex(&slab(corner + vec2(4.0, 6.0), size, 7.0, 5.0), look.shadow);
    let along = size.x > size.y;
    let top = corner - vec2(0.0, 7.0);
    if along {
        for x in [18.0, size.x - 26.0] {
            ink.rect(corner.x + x - 2.0, corner.y + 26.0, 12.0, 18.0, LINE);
            ink.rect(corner.x + x, corner.y + 28.0, 8.0, 14.0, hex(0x6d7688));
        }
    }
    let plank = |ink: &mut Ink, i: f32| {
        let (at, wide) = if along {
            (vec2(7.0, 8.0 + i * 11.0), vec2(size.x - 14.0, 9.5))
        } else {
            (vec2(8.0 + i * 11.0, 9.0), vec2(9.5, size.y - 14.0))
        };
        let at = top + at;
        ink.rect(at.x - 2.0, at.y - 2.0, wide.x + 4.0, wide.y + 4.0, LINE);
        ink.rect(at.x, at.y, wide.x, wide.y, WOOD);
        let shine = if along {
            vec2(wide.x, 2.6)
        } else {
            vec2(2.6, wide.y)
        };
        ink.rect(at.x, at.y, shine.x, shine.y, mix(WOOD, WHITE, 0.35));
    };
    for i in 0..3 {
        plank(ink, i as f32);
    }

    if look.weather == Weather::Snow {
        let at = top + size / 2.0;
        let wide = if along {
            vec2(size.x * 0.36, 9.0)
        } else {
            vec2(10.0, size.y * 0.36)
        };
        ink.ellipse(at, wide, WHITE);
        return;
    }
    // Somebody's lunch, left behind.
    let at = top + size * vec2(0.42, 0.42);
    ink.rect(at.x - 13.0, at.y - 13.0, 26.0, 19.0, LINE);
    ink.rect(at.x - 11.0, at.y - 11.0, 22.0, 15.0, look.frame[0]);
    ink.rect(at.x - 11.0, at.y - 5.0, 22.0, 2.5, CREAM);
    ink.ring(at - vec2(0.0, 14.0), 4.5, 2.6, LINE);
    if size.max_element() > 120.0 {
        let apple = top + size * vec2(0.66, 0.66) + vec2(0.0, -10.0);
        ink.circle(apple, 7.0, LINE);
        ink.circle(apple, 5.2, hex(0xe8453c));
        ink.line(
            apple - vec2(0.0, 5.0),
            apple - vec2(-2.0, 10.0),
            2.4,
            WOOD_DARK,
        );
    }
}

/// One big tree, or a row of small ones in a narrow place.
fn trees(ink: &mut Ink, look: &Look, corner: Vec2, size: Vec2, time: f32) {
    let small = size.min_element();
    let count = (size.max_element() / small).round() as usize;
    ink.convex(&slab(corner, size, 4.0, small * 0.4), look.shadow);
    ink.convex(
        &slab(corner, size, 8.0, small * 0.38),
        mix(look.shadow, look.canopy, 0.45),
    );
    for i in 0..count {
        let along = (i as f32 + 0.5) / count as f32;
        let share = if size.y > size.x {
            vec2(0.5, along)
        } else {
            vec2(along, 0.5)
        };
        let at = corner + size * share;
        let sway = vec2((time * 1.1 + at.x).sin() * small * 0.012, 0.0);
        canopy(ink, look, at - vec2(0.0, small * 0.09) + sway, small * 0.43);
    }
}

fn canopy(ink: &mut Ink, look: &Look, at: Vec2, radius: f32) {
    const LOBES: usize = 8;
    let lobe = |i: usize| {
        let turn = Vec2::from_angle(i as f32 / LOBES as f32 * TAU + 0.3);
        at + turn * radius * 0.68
    };
    for i in 0..LOBES {
        ink.circle(lobe(i), radius * 0.36 + 2.6, look.hedge_line);
    }
    for i in 0..LOBES {
        ink.circle(lobe(i), radius * 0.36, look.canopy);
    }
    ink.circle(at, radius * 0.72, look.canopy);
    for i in 0..7 {
        let spot = vec2(hash(61, i) - 0.6, hash(62, i) - 0.65) * radius * 1.1;
        ink.circle(
            at + spot,
            radius * (0.13 + 0.12 * hash(63, i)),
            look.canopy_lit,
        );
    }
    for i in 0..5 {
        let spot = vec2(hash(64, i) - 0.45, hash(65, i) - 0.3) * radius * 1.1;
        ink.circle(at + spot, radius * 0.08, look.hedge_spot);
    }
}
