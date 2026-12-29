//! The hedges round the playground, and the short ones in it.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::playground_tag::yard::{Block, Cell, Yard};
use crate::playground_tag_view::palette::{LINE, Look, Weather};
use crate::playground_tag_view::{TILE, place};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::random::hash;

/// How far a hedge stands up out of the ground.
const TALL: f32 = 13.0;

/// A straight piece of hedge, as the middles of its ends and its wobbling edge.
struct Run {
    points: Vec<Vec2>,
    swell: Vec<f32>,
}

pub struct Hedges {
    runs: Vec<Run>,
    /// The squares, for the leaves on them.
    hedge: Vec<Cell>,
}

impl Hedges {
    pub fn new(yard: &Yard) -> Self {
        let hedge: Vec<Cell> = (0..yard.height())
            .flat_map(|y| (0..yard.width()).map(move |x| Cell::new(x, y)))
            .filter(|&cell| yard.block(cell) == Block::Hedge)
            .collect();
        Self {
            runs: runs(&hedge),
            hedge,
        }
    }

    pub fn draw(&self, ink: &mut Ink, look: &Look) {
        let layer = |ink: &mut Ink, off: Vec2, width: f32, colour: Color| {
            for run in &self.runs {
                let points: Vec<Vec2> = run.points.iter().map(|&p| p + off).collect();
                ink.ribbon(&points, |i| ((width + run.swell[i]).max(1.0), colour));
            }
        };
        layer(ink, vec2(4.0, 7.0), 42.0, look.shadow);
        layer(ink, Vec2::ZERO, 43.0, look.hedge_line);
        layer(ink, vec2(0.0, -TALL), 43.0, look.hedge_line);
        layer(ink, vec2(0.0, -1.0), 38.0, look.hedge_side);
        layer(ink, vec2(0.0, -TALL), 38.0, look.hedge_top);
        if look.weather == Weather::Snow {
            layer(ink, vec2(0.0, -TALL - 3.0), 27.0, look.hedge_spot);
        }

        for (i, cell) in self.hedge.iter().enumerate() {
            let middle = place(cell.centre()) - vec2(0.0, TALL);
            for k in 0..3 {
                let n = (i * 3 + k) as i64;
                let at = middle + vec2(hash(31, n) - 0.5, hash(32, n) - 0.5) * 30.0;
                if look.weather == Weather::Snow {
                    ink.line(at, at + vec2(5.0, 1.0), 2.2, fade(look.shadow, 0.5));
                } else {
                    let tip = vec2(5.0, 6.0 * hash(33, n) - 3.0);
                    ink.line(at - tip, at + tip, 3.0, look.hedge_leaf);
                }
            }
            let spotted = match look.weather {
                Weather::Clear => 0.10,
                Weather::Leaves => 0.7,
                Weather::Snow => 0.0,
                _ => 0.35,
            };
            if hash(34, i as i64) < spotted {
                let at = middle + vec2(hash(35, i as i64) - 0.5, hash(36, i as i64) - 0.5) * 24.0;
                ink.circle(at, 4.2, look.hedge_spot);
                ink.circle(at, 1.6, mix(look.hedge_spot, LINE, 0.3));
            }
        }
    }
}

/// Straight pieces of hedge, along and then down.
fn runs(hedge: &[Cell]) -> Vec<Run> {
    let has = |x, y| hedge.contains(&Cell::new(x, y));
    let mut runs = Vec::new();
    for (dx, dy) in [(1, 0), (0, 1)] {
        for &Cell { x, y } in hedge {
            if has(x - dx, y - dy) {
                continue;
            }
            let long = (1..).find(|&k| !has(x + dx * k, y + dy * k)).unwrap_or(1);
            // A square on its own is drawn once, along.
            let crossed = has(x - dy, y - dx) || has(x + dy, y + dx);
            if long == 1 && (dy == 1 || crossed) {
                continue;
            }
            runs.push(run(Cell::new(x, y), vec2(dx as f32, dy as f32), long));
        }
    }
    runs
}

fn run(from: Cell, along: Vec2, long: i32) -> Run {
    let start = place(from.centre()) - along * 21.0;
    let length = (long - 1) as f32 * TILE + 42.0;
    let count = (length / 20.0).round() as usize;
    let mut run = Run {
        points: Vec::new(),
        swell: Vec::new(),
    };
    let mut add = |at: f32, swell: f32| {
        run.points.push(start + along * at);
        run.swell.push(swell);
    };
    // The ends are rounded off.
    add(0.0, -20.0);
    add(3.5, -7.0);
    for i in 1..count {
        let at = length * i as f32 / count as f32;
        let n = i64::from(from.x * 91 + from.y * 577) + i as i64;
        add(at, if i % 2 == 0 { 2.5 } else { -1.5 } + hash(30, n) * 2.0);
    }
    add(length - 3.5, -7.0);
    add(length, -20.0);
    run
}
