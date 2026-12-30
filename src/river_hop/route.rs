//! Finding a way home, by trying every hop and every wait.
//!
//! The game asks for one before it shows a farm, so that none is impossible, and the tests
//! follow them.

use std::collections::HashSet;

use super::farm::{BASKETS, COLUMN, Farm, HOME, REACH, WIDE, basket_x};
use super::world::{HOP, Hop};

/// The steps of a second. Hops and waits are each this many steps long.
const STEP: f32 = 1.0 / 60.0;
const BEAT: usize = 8;
/// Room to spare round everything, so that a way found is not a matter of a hair.
const SPARE: f32 = 5.0;
/// Places closer than this count as the same.
const NEAR: f32 = 12.0;

struct Spot {
    row: usize,
    x: f32,
    before: usize,
    hop: Option<Hop>,
}

/// What to press at each step to get from a place to a basket, setting out at `time` and
/// taking at most `limit` seconds.
pub fn find(
    farm: &Farm,
    (row, x): (usize, f32),
    basket: usize,
    time: f32,
    limit: f32,
) -> Option<Vec<Option<Hop>>> {
    debug_assert!(basket < BASKETS);
    let mut spots = vec![Spot {
        row,
        x,
        before: 0,
        hop: None,
    }];
    let mut layer = 0..1;
    let beats = (limit / (STEP * BEAT as f32)) as usize;
    for beat in 0..beats {
        let now = time + (beat * BEAT) as f32 * STEP;
        let mut seen = HashSet::new();
        for from in layer.clone() {
            let (row, x) = (spots[from].row, spots[from].x);
            let drift = farm.carries(row, x, 0.0, now).unwrap_or(0.0);
            for hop in [
                Some(Hop::Up),
                None,
                Some(Hop::Left),
                Some(Hop::Right),
                Some(Hop::Down),
            ] {
                let landed = match hop {
                    None => stay(farm, row, x, drift, now).map(|x| (row, x)),
                    Some(hop) => {
                        if row + 1 == HOME && hop == Hop::Up {
                            if (x - basket_x(basket)).abs() < REACH - SPARE {
                                return Some(presses(&spots, from));
                            }
                            None
                        } else {
                            leap(farm, row, x, hop, now)
                        }
                    }
                };
                let Some((row, x)) = landed else {
                    continue;
                };
                if seen.insert((row, (x / NEAR) as i32)) {
                    spots.push(Spot {
                        row,
                        x,
                        before: from,
                        hop,
                    });
                }
            }
        }
        layer = layer.end..spots.len();
    }
    None
}

/// Waiting for one beat: where it leads, if it is safe throughout.
fn stay(farm: &Farm, row: usize, x: f32, drift: f32, now: f32) -> Option<f32> {
    (1..=BEAT / 2)
        .all(|half| {
            let later = (half * 2) as f32 * STEP;
            farm.holds(row, x + drift * later, SPARE, now + later)
        })
        .then_some(x + drift * BEAT as f32 * STEP)
}

/// Where a hop leads, if it is safe to land there.
fn leap(farm: &Farm, row: usize, x: f32, hop: Hop, now: f32) -> Option<(usize, f32)> {
    let (row, x) = hop.from(row, x)?;
    let sides = COLUMN / 2.0..=WIDE - COLUMN / 2.0;
    (sides.contains(&x) && farm.holds(row, x, SPARE, now + HOP)).then_some((row, x))
}

/// The presses that lead to a spot, and the last one up into the basket.
fn presses(spots: &[Spot], mut at: usize) -> Vec<Option<Hop>> {
    let mut hops = vec![Some(Hop::Up)];
    while at != 0 {
        hops.push(spots[at].hop);
        at = spots[at].before;
    }
    hops.iter()
        .rev()
        .flat_map(|&hop| std::iter::once(hop).chain(std::iter::repeat_n(None, BEAT - 1)))
        .collect()
}
