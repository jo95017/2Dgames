//! The board: its squares, the ice, the gems as they move, and the player's hand.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::gems::{Gems, Pose};
use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, NIGHT, WHITE};
use crate::gem_drop::board::{Cell, Colour, NEW, Piece, SIDE, Swap};
use crate::gem_drop::world::{CLEAR, SHUFFLE, SLIDE_BACK, SWAP};
use crate::gem_drop::{Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::random::smoothstep;

pub const CELL: f32 = 78.0;
pub const CORNER: Vec2 = Vec2::new(328.0, 48.0);
const RADIUS: f32 = 31.0;

const TILE_TOP: Color = hex(0x382a66);
const TILE_FOOT: Color = hex(0x241a4a);
const ICE_TOP: Color = hex(0xbdeffc);
const ICE_FOOT: Color = hex(0x4f9fc9);

/// The middle of a square.
pub fn centre(cell: Cell) -> Vec2 {
    CORNER + (vec2(cell.col as f32, cell.row as f32) + 0.5) * CELL
}

pub fn middle() -> Vec2 {
    CORNER + CELL * SIDE as f32 / 2.0
}

/// The square under a place in the picture.
pub fn cell_at(at: Vec2) -> Option<Cell> {
    let off = ((at - CORNER) / CELL).floor();
    let side = 0.0..SIDE as f32;
    (side.contains(&off.x) && side.contains(&off.y)).then_some(Cell {
        col: off.x as usize,
        row: off.y as usize,
    })
}

pub fn draw(ink: &mut Ink, gems: &Gems, world: &World, time: f32) {
    draw_squares(ink, world);
    draw_hand_under(ink, world, time);

    // The gem that moves over the other is drawn last.
    let front = match world.phase {
        Phase::Swapping { swap, .. } => Some(swap.to),
        Phase::SlidingBack { swap, .. } => Some(swap.from),
        _ => world.hand.picked,
    };
    let order = Cell::all().filter(|&cell| Some(cell) != front);
    for cell in order.chain(front) {
        if let Some(piece) = world.board.at(cell) {
            draw_piece(ink, gems, world, cell, &piece, time);
        }
    }
    draw_hand_over(ink, world, time);
}

fn draw_squares(ink: &mut Ink, world: &World) {
    let open = || Cell::all().filter(|&cell| world.board.is_open(cell));
    let half = CELL / 2.0;
    for (grow, colour) in [(12.0, GOLD_DEEP), (9.0, GOLD), (5.0, NIGHT)] {
        for cell in open() {
            let corner = centre(cell) - half - grow;
            let size = CELL + grow * 2.0;
            // Lit from above.
            let foot = if grow == 9.0 { GOLD_DARK } else { colour };
            block(ink, corner, vec2(size, size), 2.0, colour, foot);
        }
    }
    for cell in open() {
        let corner = centre(cell) - half + 1.0;
        let size = vec2(CELL - 2.0, CELL - 2.0);
        let light = if (cell.col + cell.row).is_multiple_of(2) {
            0.05
        } else {
            0.0
        };
        let (top, foot) = (mix(TILE_TOP, WHITE, light), mix(TILE_FOOT, WHITE, light));
        block(ink, corner, size, 6.0, top, foot);
        if world.board.ice(cell) > 0 {
            draw_ice(ink, centre(cell), CELL - 4.0, world.board.ice(cell));
        }
    }
}

/// A rectangle with its corners cut.
pub fn block(ink: &mut Ink, corner: Vec2, size: Vec2, cut: f32, top: Color, foot: Color) {
    let (l, t) = (corner.x, corner.y);
    let (r, b) = (l + size.x, t + size.y);
    let points = [
        vec2(l + cut, t),
        vec2(r - cut, t),
        vec2(r, t + cut),
        vec2(r, b - cut),
        vec2(r - cut, b),
        vec2(l + cut, b),
        vec2(l, b - cut),
        vec2(l, t + cut),
    ];
    ink.convex_blend(&points, (t, top), (b, foot));
}

/// A pane of ice. One about to break shows its cracks.
pub fn draw_ice(ink: &mut Ink, at: Vec2, size: f32, layers: u8) {
    let half = size / 2.0;
    let (top, foot) = if layers > 1 {
        (WHITE, ICE_TOP)
    } else {
        (ICE_TOP, ICE_FOOT)
    };
    block(ink, at - half, vec2(size, size), size * 0.12, top, foot);
    let point = |x: f32, y: f32| at + vec2(x, y) * half;
    if layers > 1 {
        // A second pane set inside the first.
        let inner = size * 0.76;
        block(
            ink,
            at - inner / 2.0,
            vec2(inner, inner),
            size * 0.1,
            ICE_FOOT,
            ICE_TOP,
        );
        return;
    }
    let shine = [
        point(-0.9, -0.2),
        point(-0.2, -0.9),
        point(0.1, -0.9),
        point(-0.9, 0.1),
    ];
    ink.convex(&shine, fade(WHITE, 0.7));
    let cracks: [&[(f32, f32)]; 3] = [
        &[(0.92, -0.75), (0.6, -0.5), (0.66, -0.1), (0.3, 0.1)],
        &[(-0.9, 0.6), (-0.5, 0.55), (-0.3, 0.85)],
        &[(0.9, 0.62), (0.55, 0.6), (0.4, 0.92)],
    ];
    for crack in cracks {
        let points: Vec<Vec2> = crack.iter().map(|&(x, y)| point(x, y)).collect();
        ink.stroke(&points, size * 0.035, WHITE, false);
    }
}

fn draw_piece(ink: &mut Ink, gems: &Gems, world: &World, cell: Cell, piece: &Piece, time: f32) {
    let mut pose = Pose::new(centre(cell), RADIUS);
    pose.at.y -= piece.lift * CELL;

    // Gems come out of the dark above the highest square of their column.
    let top = (0..=cell.row).find(|&row| world.board.is_open(Cell { row, ..cell }));
    let top = centre(Cell {
        row: top.unwrap_or(0),
        ..cell
    })
    .y - CELL / 2.0;
    let above = (top - pose.at.y) / CELL;
    if above > 0.6 {
        return;
    }
    pose.radius *= 1.0 - smoothstep(-0.4, 0.6, above);

    if piece.lift > 0.0 {
        pose.stretch = vec2(0.95, 1.06);
    } else {
        // Lands with a squash and a small hop.
        let give = (-9.0 * piece.rested).exp() * (piece.rested * 24.0).cos();
        pose.stretch = vec2(1.0 + 0.15 * give, 1.0 - 0.17 * give);
        pose.at.y += RADIUS * 0.17 * give;
        pose.at.y -= 5.0 * (piece.rested * 14.0).sin().max(0.0) * (-7.0 * piece.rested).exp();
    }

    match world.phase {
        Phase::Swapping { swap, age } => slide(&mut pose, swap, cell, 1.0 - age / SWAP),
        Phase::SlidingBack { swap, age } => {
            // Half way there, a shake of the head, and home.
            let t = age / SLIDE_BACK;
            slide(
                &mut pose,
                swap,
                cell,
                0.42 * (t * std::f32::consts::PI).sin(),
            );
        }
        Phase::Clearing { age } if piece.going => {
            let t = age / CLEAR;
            pose.flare = smoothstep(0.0, 0.35, t);
            pose.radius *= (1.0 + 0.35 * t) * (1.0 - smoothstep(0.4, 1.0, t));
            pose.turn = 0.9 * t * t;
        }
        Phase::Clearing { age } if piece.kind.is_special() && age < CLEAR => {
            // New ones arrive large. The others are not touched: they have long rested.
            if (NEW..NEW + CLEAR).contains(&piece.rested) {
                pose.radius *= 1.0 + 0.5 * (1.0 - age / CLEAR).powi(2);
            }
        }
        Phase::Shuffling { age } => {
            let t = 1.0 - (age / SHUFFLE * 2.0 - 1.0).abs();
            let t = smoothstep(0.0, 1.0, t);
            let whirl = Vec2::from_angle(t * 2.4).rotate(pose.at - middle());
            pose.at = middle() + whirl * (1.0 - 0.82 * t);
            pose.turn = t * 3.0;
        }
        _ => {}
    }

    if let Some(hint) = world.hint().filter(|h| h.from == cell || h.to == cell) {
        // Two nudges towards each other, then a rest.
        let beat = time % 1.6;
        let nudge = (beat * 12.0).sin() * smoothstep(1.05, 0.0, beat);
        let other = if hint.from == cell {
            hint.to
        } else {
            hint.from
        };
        pose.at += (centre(other) - centre(cell)) * 0.09 * nudge;
        pose.turn += 0.16 * nudge;
        pose.radius *= 1.0 + 0.07 * nudge.abs();
    }
    if world.hand.picked == Some(cell) {
        pose.radius *= 1.13 + 0.03 * (time * 7.0).sin();
        pose.at.y -= 3.0;
    }
    gems.draw(ink, piece.kind, &pose, time, piece.serial);
}

/// Moves one of a pair part of the way to the other's square.
fn slide(pose: &mut Pose, swap: Swap, cell: Cell, part: f32) {
    let other = match cell {
        cell if cell == swap.from => swap.to,
        cell if cell == swap.to => swap.from,
        _ => return,
    };
    let part = smoothstep(0.0, 1.0, part);
    pose.at = pose.at.lerp(centre(other), part);
}

/// The glow under a picked gem, a hint, and a swap that waits for the board to rest.
fn draw_hand_under(ink: &mut Ink, world: &World, time: f32) {
    let lit = |ink: &mut Ink, cell: Cell, strength: f32| {
        let corner = centre(cell) - CELL / 2.0 + 1.0;
        let size = vec2(CELL - 2.0, CELL - 2.0);
        block(
            ink,
            corner,
            size,
            6.0,
            fade(GOLD_PALE, strength),
            fade(GOLD, strength),
        );
    };
    if let Some(cell) = world.hand.picked {
        lit(ink, cell, 0.75 + 0.2 * (time * 7.0).sin());
    }
    if let Some(hint) = world.hint() {
        let strength = 0.22 + 0.16 * (time * 3.9).sin();
        lit(ink, hint.from, strength);
        lit(ink, hint.to, strength);
    }
    if let Some(swap) = world.queued() {
        lit(ink, swap.from, 0.4);
        lit(ink, swap.to, 0.4);
    }
}

/// The keyboard's cursor, and arrows from a picked gem to where it may go.
fn draw_hand_over(ink: &mut Ink, world: &World, time: f32) {
    let hand = &world.hand;
    if let Some(cell) = hand.picked {
        let at = centre(cell);
        let far = CELL * (0.56 + 0.05 * (time * 7.0).sin());
        for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let way = vec2(x, y);
            if !cell_at(at + way * CELL).is_some_and(|next| world.board.is_open(next)) {
                continue;
            }
            for (size, colour) in [(15.0, NIGHT), (10.0, GOLD_PALE)] {
                let tip = at + way * (far + size);
                let back = at + way * (far - (size - 10.0) * 0.6);
                let side = way.perp() * size;
                ink.convex(&[tip, back - side, back + side], colour);
            }
        }
    }

    if hand.by_keys {
        let at = centre(hand.cursor);
        let half = CELL / 2.0 + 1.0 + 1.5 * (time * 5.0).sin();
        for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let corner = at + vec2(x, y) * half;
            let points = [
                corner - vec2(x * 22.0, 0.0),
                corner,
                corner - vec2(0.0, y * 22.0),
            ];
            ink.stroke(&points, 11.0, NIGHT, false);
            ink.stroke(&points, 6.0, WHITE, false);
        }
    }
}

/// The colour that stands for a gem in dust and light.
pub fn light_of(colour: Option<Colour>) -> Color {
    colour.map_or(GOLD_PALE, |colour| super::palette::tones(colour)[3])
}
