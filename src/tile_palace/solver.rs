//! Finds a way to mend a wall, a few tiles at a time, as a person would.
//!
//! A 3x3 wall is done all at once, by the shortest way there is. A 4x4 wall is done by its
//! top row, then its left side, then the top row of the 3x3 that is left, then the rest. Each part goes by its own shortest
//! way, so the whole is a good way but not the best. Every move brings the part in hand one
//! nearer, so asking afresh after each move still gets to the end.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use super::board::{Board, WAYS, step};
use super::world::Way;

/// Tiles to put home together. They stay there while the later ones are done.
const SMALL: &[&[u8]] = &[&[1, 2, 3, 4, 5, 6, 7, 8]];
const LARGE: &[&[u8]] = &[
    &[1, 2],
    &[3, 4],
    &[5, 9, 13],
    &[6, 7, 8],
    &[10, 11, 12, 14, 15],
];

fn parts(side: usize) -> &'static [&'static [u8]] {
    match side {
        3 => SMALL,
        _ => LARGE,
    }
}

/// The moves that mend the wall. Empty if it is whole.
pub fn solve(board: &Board) -> Vec<Way> {
    let mut board = board.clone();
    let mut moves = Vec::new();
    for part in 0..parts(board.side()).len() {
        for way in bring_home(&board, part) {
            board.slide(way);
            moves.push(way);
        }
    }
    moves
}

/// The next move of [`solve`], without working out the rest.
pub fn next(board: &Board) -> Option<Way> {
    (0..parts(board.side()).len()).find_map(|part| bring_home(board, part).first().copied())
}

/// The shortest way to bring a part's tiles home, leaving those of the parts before it alone.
/// The last part brings the gap home as well.
fn bring_home(board: &Board, part: usize) -> Vec<Way> {
    let parts = parts(board.side());
    let group = parts[part];
    let is_last = part + 1 == parts.len();
    let side = board.side() as i32;
    let fixed: Vec<bool> = (0..side * side)
        .map(|i| {
            let home = i as u8 + 1;
            parts[..part].iter().any(|done| done.contains(&home))
        })
        .collect();
    let far = |tile: u8, at: u8| {
        let (at, home) = (i32::from(at), i32::from(tile) - 1);
        ((at % side - home % side).abs() + (at / side - home / side).abs()) as u32
    };

    let find = |tile: u8| board.tiles().iter().position(|&t| t == tile).unwrap_or(0) as u8;
    let mut start: Place = [0; 9];
    start[0] = find(0);
    for (slot, &tile) in start[1..].iter_mut().zip(group) {
        *slot = find(tile);
    }
    let guess = |place: &Place| -> u32 {
        let tiles = group.iter().zip(&place[1..]);
        tiles.map(|(&tile, &at)| far(tile, at)).sum()
    };
    let corner = (side * side - 1) as u8;
    let is_done = |place: &Place| guess(place) == 0 && (!is_last || place[0] == corner);

    // The fewest moves to each place so far, and the last of them.
    let mut came: Reached = Reached::default();
    came.insert(start, (0, None));
    // The most hopeful first, and of those the furthest on.
    let mut queue = BinaryHeap::from([(Reverse(guess(&start)), 0, start)]);
    while let Some((_, moves, place)) = queue.pop() {
        if moves > came[&place].0 {
            continue;
        }
        if is_done(&place) {
            return trail(&came, place, group.len(), side);
        }
        for way in WAYS {
            let Some(next) = pushed(&place, way, group.len(), side) else {
                continue;
            };
            let is_shorter = came.get(&next).is_none_or(|&(known, _)| moves + 1 < known);
            if !fixed[usize::from(next[0])] && is_shorter {
                came.insert(next, (moves + 1, Some(way)));
                queue.push((Reverse(moves + 1 + guess(&next)), moves + 1, next));
            }
        }
    }
    Vec::new()
}

/// Where the gap is, then where each tile of a group is. The other tiles do not matter.
type Place = [u8; 9];

/// The fewest moves to each place, and the last of them.
type Reached = HashMap<Place, (u32, Option<Way>), BuildHasherDefault<Quick>>;

/// A hash for places, which are small and not chosen by anyone. The standard one takes most of
/// the time of a search.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = self.0 << 4 ^ self.0 >> 60 ^ u64::from(byte);
        }
    }

    fn finish(&self) -> u64 {
        let mixed = self.0.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        mixed ^ mixed >> 32
    }
}

/// The tile beside the gap goes this way. None if there is not one.
fn pushed(place: &Place, way: Way, count: usize, side: i32) -> Option<Place> {
    let gap = i32::from(place[0]);
    let (dx, dy) = step(way);
    let (x, y) = (gap % side - dx, gap / side - dy);
    if !(0..side).contains(&x) || !(0..side).contains(&y) {
        return None;
    }
    let from = (x + y * side) as u8;
    let mut next = *place;
    next[0] = from;
    for at in &mut next[1..=count] {
        if *at == from {
            *at = place[0];
        }
    }
    Some(next)
}

/// The moves that led to a place, in order.
fn trail(came: &Reached, mut place: Place, count: usize, side: i32) -> Vec<Way> {
    let mut moves = Vec::new();
    while let Some(&(_, Some(way))) = came.get(&place) {
        moves.push(way);
        let Some(before) = pushed(&place, opposite(way), count, side) else {
            break;
        };
        place = before;
    }
    moves.reverse();
    moves
}

fn opposite(way: Way) -> Way {
    match way {
        Way::Up => Way::Down,
        Way::Down => Way::Up,
        Way::Left => Way::Right,
        Way::Right => Way::Left,
    }
}
