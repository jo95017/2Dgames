//! What each hall is made of, read from its plan.

use std::sync::OnceLock;

use macroquad::math::{Vec2, vec2};

use super::plans::{NAMES, PLANS};

/// How many museums there are, and halls in each.
pub const MUSEUMS: usize = 3;
pub const HALLS: usize = 8;
pub const CELL: f32 = 40.0;
pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;

/// Rows above the first one drawn.
const ABOVE: usize = 3;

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
    /// `museum` and `hall` count from 1.
    pub(super) fn of(museum: usize, hall: usize, lifts: bool) -> &'static Self {
        static LAYOUTS: [[[OnceLock<Layout>; HALLS]; MUSEUMS]; 2] =
            [const { [const { [const { OnceLock::new() }; HALLS] }; MUSEUMS] }; 2];
        let (museum, hall) = (museum - 1, hall - 1);
        LAYOUTS[usize::from(lifts)][museum][hall].get_or_init(|| read(&PLANS[museum][hall], lifts))
    }
}

/// The names of a museum's halls. `museum` counts from 1.
pub fn hall_names(museum: usize) -> &'static [&'static str; HALLS] {
    &NAMES[museum.clamp(1, MUSEUMS) - 1]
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
        for (plan, name) in PLANS.iter().flatten().zip(NAMES.as_flattened()) {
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
