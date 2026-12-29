//! The formations, one for each wave.

use macroquad::math::{Vec2, vec2};

use super::invaders::{Invader, Kind, Squad};
use crate::shared::stage::WIDTH;

/// Eight waves of invaders, then the mothership.
pub const WAVES: usize = 9;

const PITCH: Vec2 = vec2(74.0, 52.0);

/// Height of the middle of the top row, under the bonus ship's lane.
const TOP: f32 = 122.0;

/// Height at which the mothership's escort marches.
const ESCORT: f32 = 262.0;

/// Rows from the top, one letter an invader: d drone, w wasp, e eye, s splitter,
/// g warden, h hawk. A row that starts with < sets off the other way.
const PLANS: [&[&str]; WAVES] = [
    // A plain block, to learn on.
    &["eeeeeeeee", "wwwwwwwww", "wwwwwwwww", "ddddddddd"],
    // An arrowhead.
    &[
        "eeewwwwweee",
        " wwwwwwwww ",
        " ddwwwwwdd ",
        "   ddddd   ",
        "    ddd    ",
    ],
    // A chequered board, with the first splitters.
    &[
        "e e e e e e",
        " s s s s s ",
        "w w w w w w",
        " s s s s s ",
        "d d d d d d",
    ],
    // Rows that march opposite ways.
    &["eeeeeeeee", "<wwwwwwwww", "wwwwwwwww", "<ddddddddd"],
    // Wardens walk in front of the rest.
    &["ee ee ee ee", "wwwwwwwwwww", " ddddddddd ", " g g g g g "],
    // A ring with hawks inside it.
    &[
        "   eeeee   ",
        " www   www ",
        "ww  hhh  ww",
        " ddd   ddd ",
        "   ddddd   ",
    ],
    // Two towers.
    &[
        "eehe   ehee",
        "wsww   wwsw",
        "wwsw   wsww",
        "dddd   dddd",
        "g  g   g  g",
    ],
    // A bit of everything, the rows crossing.
    &[
        "h ee e ee h",
        "<wwwwwwwww",
        "s s s s s s",
        "<ddddddddd",
        "g  g  g  g",
    ],
    // The mothership's escort.
    &["d d d d d d d"],
];

/// The squads and invaders of a wave, `low` units lower than usual.
pub fn muster(wave: usize, low: f32, next_id: &mut u32) -> (Vec<Squad>, Vec<Invader>) {
    let wave = wave.clamp(1, WAVES);
    let rows = PLANS[wave - 1];
    let top = if wave == WAVES { ESCORT } else { TOP + low };

    let squad = |way| Squad {
        at: Vec2::ZERO,
        way,
    };
    let mut squads = vec![squad(1.0)];
    if rows.iter().any(|row| row.starts_with('<')) {
        squads.push(squad(-1.0));
    }

    let mut invaders = Vec::new();
    for (row, plan) in rows.iter().enumerate() {
        let squad = usize::from(plan.starts_with('<'));
        let plan = plan.trim_start_matches('<');
        let left = (WIDTH - PITCH.x * (plan.len() - 1) as f32) / 2.0;
        for (column, letter) in plan.chars().enumerate() {
            let Some(kind) = kind(letter) else { continue };
            *next_id += 1;
            invaders.push(Invader {
                id: *next_id,
                kind,
                squad,
                home: vec2(left + PITCH.x * column as f32, top + PITCH.y * row as f32),
                shield: kind == Kind::Warden,
                dive: None,
            });
        }
    }
    (squads, invaders)
}

fn kind(letter: char) -> Option<Kind> {
    Some(match letter {
        'd' => Kind::Drone,
        'w' => Kind::Wasp,
        'e' => Kind::Eye,
        's' => Kind::Splitter,
        'g' => Kind::Warden,
        'h' => Kind::Hawk,
        _ => return None,
    })
}

/// The first wave that brings a kind.
pub fn first_with(wanted: Kind) -> Option<usize> {
    (1..=WAVES).find(|&wave| {
        PLANS[wave - 1]
            .iter()
            .any(|row| row.chars().any(|letter| kind(letter) == Some(wanted)))
    })
}
