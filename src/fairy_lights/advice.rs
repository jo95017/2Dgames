//! Which bulb to move next, and where.

use macroquad::math::{Vec2, vec2};

use super::tangle::{APART, BULB, FIELD, Tangle, cross};

/// A bulb this near to its home is as good as there: nothing in the first layout is so close
/// that it would matter.
const NEAR: f32 = 6.0;

/// Places tried for the last move, across and down.
const GRID: (usize, usize) = (28, 14);

/// A move that helps. Doing what this says, again and again, always untangles the wires.
///
/// Every home is empty when a tangle begins, so a bulb goes straight to its own. If the player
/// has put another bulb there, that one goes first.
pub fn next(tangle: &Tangle) -> Option<(usize, Vec2)> {
    if tangle.crossings().is_empty() {
        return None;
    }
    last_move(tangle).or_else(|| homeward(tangle))
}

/// How many moves the hints would take.
pub fn moves_needed(tangle: &Tangle) -> u32 {
    let mut tangle = tangle.clone();
    let mut moves = 0;
    while let Some((bulb, to)) = next(&tangle) {
        tangle.bulbs[bulb].at = to;
        moves += 1;
    }
    moves
}

fn homeward(tangle: &Tangle) -> Option<(usize, Vec2)> {
    let astray: Vec<usize> = (0..tangle.bulbs.len())
        .filter(|&bulb| tangle.at(bulb).distance(tangle.bulbs[bulb].home) > NEAR)
        .collect();
    let crossings = tangle.crossings();
    // The bulb with the most crossings on its wires, so that the move is seen to help.
    let tangled = |bulb: usize| {
        let mine = |wire: usize| tangle.wires[wire].0 == bulb || tangle.wires[wire].1 == bulb;
        crossings
            .iter()
            .filter(|&&(one, two)| mine(one) || mine(two))
            .count()
    };
    let ready = astray
        .iter()
        .copied()
        .filter(|&bulb| tangle.is_free(bulb, tangle.bulbs[bulb].home))
        .max_by_key(|&bulb| tangled(bulb));
    if let Some(bulb) = ready {
        return Some((bulb, tangle.bulbs[bulb].home));
    }
    // Every home is taken by another bulb. Whichever is in the first one steps aside.
    let home = tangle.bulbs[*astray.first()?].home;
    let bulb = astray
        .into_iter()
        .skip(1)
        .find(|&bulb| tangle.at(bulb).distance(home) < APART)?;
    let aside = grid()
        .filter(|&place| tangle.is_free(bulb, place))
        .find(|place| {
            let clear = |home: Vec2| home.distance(*place) >= APART;
            tangle.bulbs.iter().all(|other| clear(other.home))
        })?;
    Some((bulb, aside))
}

/// One move that untangles everything, if there is one.
fn last_move(tangle: &Tangle) -> Option<(usize, Vec2)> {
    let crossings = tangle.crossings();
    let has = |wire: usize, bulb: usize| {
        let (a, b) = tangle.wires[wire];
        a == bulb || b == bulb
    };
    (0..tangle.bulbs.len())
        .filter(|&bulb| !tangle.bulbs[bulb].nailed)
        // Moving a bulb can only undo the crossings of its own wires.
        .filter(|&bulb| {
            crossings
                .iter()
                .all(|&(one, two)| has(one, bulb) || has(two, bulb))
        })
        .find_map(|bulb| Some((bulb, clear_place(tangle, bulb)?)))
}

/// Somewhere that a bulb's wires would cross nothing.
fn clear_place(tangle: &Tangle, bulb: usize) -> Option<Vec2> {
    let wires = &tangle.wires;
    let mine = |&wire: &usize| wires[wire].0 == bulb || wires[wire].1 == bulb;
    let (own, others): (Vec<usize>, Vec<usize>) = (0..wires.len()).partition(mine);
    let is_clear = |place: Vec2| {
        let at = |k: usize| if k == bulb { place } else { tangle.at(k) };
        own.iter().enumerate().all(|(k, &one)| {
            others
                .iter()
                .chain(&own[..k])
                .all(|&two| !cross(at, wires[one], wires[two], BULB + 4.0))
        })
    };
    std::iter::once(tangle.bulbs[bulb].home)
        .chain(grid())
        .find(|&place| tangle.is_free(bulb, place) && is_clear(place))
}

/// Places all over the field, row by row.
fn grid() -> impl Iterator<Item = Vec2> {
    let (across, down) = GRID;
    (0..across * down).map(move |k| {
        let share = vec2(
            ((k % across) as f32 + 0.5) / across as f32,
            ((k / across) as f32 + 0.5) / down as f32,
        );
        share * FIELD
    })
}
