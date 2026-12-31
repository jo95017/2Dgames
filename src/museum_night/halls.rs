//! The eight halls, drawn by hand as letters.
//!
//! Each letter is a square of [`CELL`] units. A floor's top is the top of its square, so
//! whoever stands on it is in the square above.
//!
//! - `=` floor. One can jump up through it, but not fall through.
//! - `H` ladder. Its top square is floor too, and so is any with floor beside it.
//! - `LL` shaft: a lift from skill 3, and until then a ladder up the middle, with floors
//!   carried across.
//! - `D` door. `1` to `7` bones, in the order of [`super::PARTS`].
//! - `a` a suit of armour, `b` one from skill 2, `c` one from skill 3.

use std::sync::OnceLock;

use macroquad::math::{Vec2, vec2};

pub const HALLS: usize = 8;
pub const CELL: f32 = 40.0;
pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;

/// Rows above the first one drawn.
const ABOVE: usize = 3;

pub const NAMES: [&str; HALLS] = [
    "ENTRANCE HALL",
    "FOSSIL GALLERY",
    "EGYPTIAN ROOM",
    "CLOCK ROOM",
    "GEM VAULT",
    "OCEAN HALL",
    "SPACE GALLERY",
    "DINOSAUR HALL",
];

const PLANS: [[&str; 15]; HALLS] = [
    [
        "................................",
        "..1.......a..............2......",
        "=====H=======....=======H=======",
        ".....H..................H.......",
        ".....H..................H.......",
        ".....H....3.........b...H....4..",
        "=============H==================",
        ".............H..................",
        ".............H..................",
        "..5..........H........a......6..",
        "====H======================H====",
        "....H......................H....",
        "....H......................H....",
        "D...H........7....c........H....",
        "================================",
    ],
    [
        "................................",
        "...1.......2..a.........3.......",
        "=======..======H====..==========",
        "...............H................",
        "...............H................",
        "....4..........H..b........5....",
        "==H=======..=======..========H==",
        "..H..........................H..",
        "..H..........................H..",
        "..H....a..........6..........H..",
        "=========..=====H=====..========",
        "................H...............",
        "................H...............",
        "D...........7...H........c......",
        "================================",
    ],
    [
        "................................",
        ".2..............1...........3...",
        "=====LL====....====....==LL=====",
        ".....LL..................LL.....",
        ".....LL.....==.......==..LL.....",
        ".....LL...a.....4......b.LL.....",
        "==H==========..====..========H==",
        "..H..........................H..",
        "..H.......====....====.......H..",
        "..H..5.......a......6..c.....H..",
        "=======H======....======H=======",
        ".......H................H.......",
        ".......H................H.......",
        "D......H.......7........H.......",
        "================================",
    ],
    [
        "................................",
        ".1........a....LL....b........2.",
        "=======..======LL======..=======",
        "...............LL...............",
        "...............LL...............",
        "...3.....b.....LL......a....4...",
        "=====H=========LL=========H=====",
        ".....H.........LL.........H.....",
        ".....H..==.....LL.....==..H.....",
        "..5..H.........LL.........H..6..",
        "=========..====LL====..=========",
        "...............LL...............",
        "...............LL...............",
        "D....c.......7.LL......a........",
        "================================",
    ],
    [
        "..1..........................2..",
        ".........a............b.........",
        "=====H====..==..==..====H=======",
        ".....H..................H.......",
        ".....H..................H.......",
        ".b...H.......3....4.....H...a...",
        "==========H====..====H==========",
        "..5.......H..........H.......6..",
        "====......H..........H......====",
        "..........H.c........H..........",
        "=======LL=====....=====LL=======",
        ".......LL..............LL.......",
        ".......LL..............LL.......",
        "D......LL....b...7.....LL.......",
        "================================",
    ],
    [
        "................................",
        ".2..a..........1...........b..3.",
        "=======LL====......====LL=======",
        ".......LL..............LL.......",
        ".......LL......==......LL.......",
        ".......LL..4........5..LL.......",
        "===H=======..======..=======H===",
        "...H........................H...",
        "...H........................H...",
        "...Hb...........6..........cH...",
        "======..==LL==..====..==LL======",
        "..........LL............LL......",
        "..........LL............LL......",
        "D.........LL.....7..a...LL......",
        "================================",
    ],
    [
        "................................",
        "..1............2.............3..",
        "======....==========....======..",
        "................................",
        ".......==..............==.......",
        "...b.............a.........4....",
        "=====LL========..=======LL======",
        ".....LL.....5......6....LL......",
        ".....LL....===....===...LL......",
        "..c..LL........a........LL......",
        "==========..====H===..==========",
        "................H...............",
        "................H...............",
        "D.......a.......H.......b...7...",
        "================================",
    ],
    [
        "................................",
        ".1.......b..............a.....2.",
        "=====H=====..==LL==..=====H=====",
        ".....H.........LL.........H.....",
        ".....H..==.....LL.....==..H.....",
        "..b..H......3..LL..4......H..a..",
        "========..=====LL=====..========",
        "...5...........LL...........6...",
        "..===..........LL..........===..",
        "...........c...LL...a...........",
        "====H==..======LL======..==H====",
        "....H..........LL..........H....",
        "....H..........LL..........H....",
        "D...H......a...LL...7...b..H....",
        "================================",
    ],
];

/// One can stand anywhere along it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    pub left: f32,
    pub right: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ladder {
    pub x: f32,
    /// The heights of the floors at its ends.
    pub top: f32,
    pub bottom: f32,
}

/// Where a lift runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Shaft {
    pub x: f32,
    /// The heights of its floors, from the top down.
    pub stops: Vec<f32>,
}

/// Where a suit of armour begins, and how far it walks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Post {
    pub at: Vec2,
    pub left: f32,
    pub right: f32,
    pub from_skill: u8,
}

/// Everything in a hall that keeps still.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub floors: Vec<Floor>,
    pub ladders: Vec<Ladder>,
    pub shafts: Vec<Shaft>,
    pub door: Vec2,
    /// The middles of the bones, in the order of [`super::PARTS`].
    pub bones: Vec<Vec2>,
    pub(super) posts: Vec<Post>,
}

impl Layout {
    /// `hall` counts from 1. Those outside the museum are moved to its nearest end.
    pub(super) fn of(hall: usize, lifts: bool) -> &'static Self {
        static LAYOUTS: [[OnceLock<Layout>; HALLS]; 2] =
            [const { [const { OnceLock::new() }; HALLS] }; 2];
        let hall = hall.clamp(1, HALLS) - 1;
        LAYOUTS[usize::from(lifts)][hall].get_or_init(|| read(&PLANS[hall], lifts))
    }
}

fn read(plan: &[&str], lifts: bool) -> Layout {
    let rows: Vec<&[u8]> = plan.iter().map(|row| row.as_bytes()).collect();
    let columns = (WIDTH / CELL) as usize;
    let square = |row: usize, column: usize| rows[row].get(column).copied().unwrap_or(b'.');
    let height = |row: usize| (row + ABOVE) as f32 * CELL;
    let across = |column: usize| column as f32 * CELL;

    let is_floor = |row: usize, column: usize| {
        let beside = |same: u8| {
            let left = (0..column).rev().map(|i| square(row, i));
            let right = (column + 1..columns).map(|i| square(row, i));
            let next = |mut it: Box<dyn Iterator<Item = u8> + '_>| it.find(|&it| it != same);
            next(Box::new(left)) == Some(b'=') || next(Box::new(right)) == Some(b'=')
        };
        match square(row, column) {
            b'=' => true,
            b'H' => beside(b'H'),
            b'L' => !lifts && beside(b'L'),
            _ => false,
        }
    };

    let mut floors: Vec<Floor> = Vec::new();
    for row in 0..rows.len() {
        for column in (0..columns).filter(|&column| is_floor(row, column)) {
            let (left, right, y) = (across(column), across(column + 1), height(row));
            match floors.last_mut() {
                Some(last) if last.y == y && last.right == left => last.right = right,
                _ => floors.push(Floor { left, right, y }),
            }
        }
    }

    let mut layout = Layout {
        floors,
        ladders: Vec::new(),
        shafts: Vec::new(),
        door: Vec2::ZERO,
        bones: vec![Vec2::ZERO; 7],
        posts: Vec::new(),
    };
    for row in 0..rows.len() {
        for column in 0..columns {
            let what = square(row, column);
            let middle = vec2(across(column) + CELL / 2.0, height(row) + CELL / 2.0);
            let feet = vec2(middle.x, height(row + 1));
            let starts = row == 0 || square(row - 1, column) != what;
            let end = || {
                (row..rows.len())
                    .find(|&row| square(row, column) != what)
                    .unwrap_or(rows.len() - 1)
            };
            match what {
                b'D' => layout.door = feet,
                b'1'..=b'7' => layout.bones[usize::from(what - b'1')] = middle,
                b'a'..=b'c' => layout
                    .posts
                    .push(post(&layout.floors, feet, what - b'a' + 1)),
                b'H' if starts => layout.ladders.push(Ladder {
                    x: middle.x,
                    top: height(row),
                    bottom: height(end()),
                }),
                b'L' if starts && column + 1 < columns && square(row, column + 1) == b'L' => {
                    // The row over the top floor may be drawn as shaft as well.
                    let level = |row: usize| column > 0 && square(row, column - 1) == b'=';
                    let stops: Vec<f32> = (row..=end())
                        .filter(|&row| level(row))
                        .map(height)
                        .collect();
                    let (Some(&top), Some(&bottom)) = (stops.first(), stops.last()) else {
                        continue;
                    };
                    let x = across(column + 1);
                    if lifts {
                        layout.shafts.push(Shaft { x, stops });
                    } else {
                        layout.ladders.push(Ladder { x, top, bottom });
                    }
                }
                _ => {}
            }
        }
    }
    // Whoever comes in, or is brought back, has room at the door.
    let door = layout.door;
    for post in &mut layout.posts {
        if post.at.y == door.y {
            post.left = post.left.max(door.x + 150.0);
        }
    }
    layout
}

fn post(floors: &[Floor], at: Vec2, from_skill: u8) -> Post {
    let under = floors
        .iter()
        .find(|floor| floor.y == at.y && (floor.left..=floor.right).contains(&at.x));
    let (left, right) = under.map_or((at.x, at.x), |floor| (floor.left, floor.right));
    Post {
        at,
        left: left + 16.0,
        right: right - 16.0,
        from_skill,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plan_is_whole() {
        for (plan, name) in PLANS.iter().zip(NAMES) {
            for row in plan {
                assert_eq!(row.len(), 32, "{name}: {row}");
                assert!(row.bytes().all(|it| b".=HLDabc1234567".contains(&it)));
            }
            let letters = plan.concat();
            for one in "D1234567".chars() {
                assert_eq!(letters.matches(one).count(), 1, "{name}: {one}");
            }
            for lifts in [false, true] {
                let layout = read(plan, lifts);
                for post in &layout.posts {
                    assert!(post.right - post.left > 60.0, "{name}: {post:?}");
                }
                let lowest = layout.floors.last().unwrap();
                assert_eq!((lowest.left, lowest.right, lowest.y), (0.0, WIDTH, 680.0));
            }
        }
    }
}
