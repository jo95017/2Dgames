//! Making rooms, each with a list that solves it.
//!
//! At skills 1 to 3 walls are strewn at random, and the shortest list is searched for. A
//! room that needs a Repeat or a second list would hardly ever turn up like that. So at
//! skills 4 and 5 the list comes first, and the room is built round the path it takes.

use super::order::{Lists, Order, spell_out};
use super::room::{Cell, Door, Room, Way};
use super::skill::Skill;
use super::world::ROOMS;
use crate::shared::random::Random;

/// A room, a list that solves it, and how many spaces each list has.
#[derive(Debug, Clone)]
pub struct Puzzle {
    pub room: Room,
    pub answer: Lists,
    pub spaces: [usize; 2],
}

/// The least floor in a room built round a path, so that it is not all wall.
const ROOMY: usize = 17;

fn below(random: &mut Random, count: usize) -> usize {
    (random.unit() * count as f32) as usize
}

fn pick<T: Copy>(random: &mut Random, from: &[T]) -> T {
    from[below(random, from.len())]
}

/// Something that grows from the first room to the last.
fn grown((first, last): (usize, usize), number: usize) -> usize {
    let t = (number - 1) as f32 / (ROOMS - 1) as f32;
    (first as f32 + (last as f32 - first as f32) * t).round() as usize
}

/// Makes room `number`, from 1.
pub fn make(skill: &Skill, number: usize, random: &mut Random) -> Puzzle {
    // Nearly every try at skills 1 to 3 gives a room, and about one in some hundreds later.
    loop {
        let made = if skill.level <= 3 {
            strewn(skill, number, random)
        } else {
            traced(skill, number, random)
        };
        if let Some(puzzle) = made {
            return puzzle;
        }
    }
}

// --- from walls -------------------------------------------------------------------------

fn strewn(skill: &Skill, number: usize, random: &mut Random) -> Option<Puzzle> {
    const LOOKS: usize = 60;
    let (wide, tall) = skill.size;
    let length = grown(skill.length, number);
    let mut best: Option<(usize, Puzzle)> = None;
    for _ in 0..LOOKS {
        let walls = random.range(0.18, 0.4);
        let floor: Vec<bool> = (0..wide * tall).map(|_| random.unit() > walls).collect();
        let mut free: Vec<Cell> = (0..wide * tall)
            .filter(|&i| floor[i as usize])
            .map(|i| (i % wide, i / wide))
            .collect();
        let bolts = grown(skill.bolts, number);
        if free.len() < bolts + 3 {
            continue;
        }
        let mut take = || free.swap_remove(below(random, free.len()));
        let (start, charger) = (take(), take());
        let bolts = (0..bolts).map(|_| take()).collect();
        let mut room = Room {
            wide,
            tall,
            floor,
            start,
            facing: pick(random, &Way::ALL),
            charger,
            bolts,
            doors: Vec::new(),
        };
        let Some(list) = room.shortest(skill.orders) else {
            continue;
        };
        room.wall_up();
        let off = list.len().abs_diff(length);
        if best.as_ref().is_none_or(|(least, _)| off < *least) {
            let spaces = [list.len() + skill.spare, 0];
            let answer = [list, Vec::new()];
            best = Some((
                off,
                Puzzle {
                    room,
                    answer,
                    spaces,
                },
            ));
        }
        if off == 0 {
            break;
        }
    }
    best.map(|(_, puzzle)| puzzle)
}

// --- from a list ------------------------------------------------------------------------

/// Plain orders that do something: no turn is undone, and there are no three in a row.
fn steps(random: &mut Random, count: usize) -> Vec<Order> {
    let mut list: Vec<Order> = Vec::new();
    while list.len() < count {
        let turned = matches!(list.last(), Some(Order::TurnLeft | Order::TurnRight));
        let order = if turned || random.unit() < 0.6 {
            Order::Forward
        } else {
            pick(random, &[Order::TurnLeft, Order::TurnRight])
        };
        list.push(order);
    }
    list
}

fn repeated(random: &mut Random, most: usize, inside: Vec<Order>) -> Vec<Order> {
    let times = 2 + below(random, most - 1) as u8;
    let mut list = vec![Order::Repeat(times)];
    list.extend(inside);
    list.push(Order::End);
    list
}

fn between(random: &mut Random, low: usize, high: usize) -> usize {
    low + below(random, high - low + 1)
}

/// A list with a Repeat, or two in the last rooms.
fn looped(random: &mut Random, number: usize) -> Lists {
    let mut list = Vec::new();
    let before = between(random, 0, 1 + number / 6);
    list.extend(steps(random, before));
    let long = between(random, 1 + number.min(4) / 2, 2 + number / 4);
    let inside = steps(random, long);
    list.extend(repeated(random, 5, inside));
    if number > 7 {
        let long = between(random, 1, 3);
        let inside = steps(random, long);
        list.extend(repeated(random, 4, inside));
    }
    let after = between(random, 0, 2);
    list.extend(steps(random, after));
    [list, Vec::new()]
}

/// A list that calls the second one at least twice.
fn calling(random: &mut Random, number: usize) -> Lists {
    let long = between(random, 3, 4 + number / 5);
    let second = steps(random, long);
    let mut first = Vec::new();
    if number > 1 && random.unit() < 0.5 {
        let mut inside = vec![Order::Call];
        let more = between(random, 0, 2);
        inside.extend(steps(random, more));
        first.extend(repeated(random, 3, inside));
        let after = between(random, 0, 1);
        first.extend(steps(random, after));
        if number > 6 {
            first.push(Order::Call);
        }
    } else {
        for k in 0..between(random, 2, 3 + number / 6) {
            if k > 0 {
                let more = between(random, 0, 2);
                first.extend(steps(random, more));
            }
            first.push(Order::Call);
        }
        let after = between(random, 0, 1);
        first.extend(steps(random, after));
    }
    [first, second]
}

/// A room built round the path of a list, if the path makes a good one.
fn traced(skill: &Skill, number: usize, random: &mut Random) -> Option<Puzzle> {
    let answer = if skill.level == 4 {
        looped(random, number)
    } else {
        calling(random, number)
    };
    let spaces = [
        answer[0].len() + skill.spare,
        if answer[1].is_empty() {
            0
        } else {
            answer[1].len() + skill.spare
        },
    ];
    let facing = pick(random, &Way::ALL);
    let (path, size) = path_of(&answer, facing)?;
    let (wide, tall) = skill.size;
    if size.0 > wide || size.1 > tall || path.len() < 6 + number * 2 / 3 {
        return None;
    }
    // A path with too few corners in it is dull.
    if corners(&path) < 1 + number / 3 {
        return None;
    }
    // Anywhere that it fits.
    let shift = (
        below(random, (wide - size.0 + 1) as usize) as i32,
        below(random, (tall - size.1 + 1) as usize) as i32,
    );
    let path: Vec<Cell> = path
        .iter()
        .map(|&(x, y)| (x + shift.0, y + shift.1))
        .collect();
    let (start, charger) = (path[0], *path.last()?);
    let visits = |at: Cell| path.iter().filter(|&&other| other == at).count();
    if visits(charger) > 1 {
        return None;
    }

    let mut floor = vec![false; (wide * tall) as usize];
    for (i, open) in floor.iter_mut().enumerate() {
        let at = (i as i32 % wide, i as i32 / wide);
        *open = path.contains(&at) || random.unit() < 0.46;
    }
    let mut free: Vec<usize> = (1..path.len() - 1)
        .filter(|&i| path[i] != start && !path[..i].contains(&path[i]))
        .collect();
    let mut doors = Vec::new();
    if skill.level == 5 {
        // A switch, and further on a door that the robot meets only then.
        if free.len() < 3 {
            return None;
        }
        let first = below(random, free.len() - 1);
        let second = between(random, first + 1, free.len() - 1);
        let (switch, at) = (path[free[first]], path[free[second]]);
        free.remove(second);
        free.remove(first);
        doors.push(Door { at, switch });
    }
    let count = grown(skill.bolts, number);
    if free.len() < count {
        return None;
    }
    let bolts = (0..count)
        .map(|_| path[free.swap_remove(below(random, free.len()))])
        .collect();
    let mut room = Room {
        wide,
        tall,
        floor,
        start,
        facing,
        charger,
        bolts,
        doors,
    };
    room.wall_up();
    if room.floor.iter().filter(|&&open| open).count() < ROOMY {
        return None;
    }
    is_good(&room, skill, &answer, &spaces).then_some(Puzzle {
        room,
        answer,
        spaces,
    })
}

/// Whether the list works, plain orders are too many for its spaces, and each door matters.
fn is_good(room: &Room, skill: &Skill, answer: &Lists, spaces: &[usize; 2]) -> bool {
    if !room.is_solved_by(answer) {
        return false;
    }
    if room
        .shortest(skill.orders)
        .is_none_or(|list| list.len() <= spaces[0])
    {
        return false;
    }
    room.doors.iter().all(|door| {
        let mut shut = room.clone();
        if let Some(i) = shut.index(door.at) {
            shut.floor[i] = false;
        }
        shut.shortest(skill.orders).is_none()
    })
}

/// How often a path changes direction.
fn corners(path: &[Cell]) -> usize {
    path.windows(3)
        .filter(|three| {
            let [a, b, c] = [three[0], three[1], three[2]];
            (b.0 - a.0, b.1 - a.1) != (c.0 - b.0, c.1 - b.1)
        })
        .count()
}

/// The squares that a list visits where nothing is in the way, moved so that the least is 0
/// both ways, and how much room they take.
fn path_of(answer: &Lists, facing: Way) -> Option<(Vec<Cell>, (i32, i32))> {
    let mut at = (0, 0);
    let mut way = facing;
    let mut path = vec![at];
    let mut last = None;
    for (_, order) in spell_out(answer) {
        match order {
            Order::Forward => {
                at = way.from(at);
                path.push(at);
            }
            Order::TurnLeft => way = Way::ALL[(way as usize + 3) % 4],
            Order::TurnRight => way = Way::ALL[(way as usize + 1) % 4],
            _ => {}
        }
        last = Some(order);
    }
    // A turn at the end would be for nothing.
    if last != Some(Order::Forward) {
        return None;
    }
    let least = |of: fn(&Cell) -> i32| path.iter().map(of).min().unwrap_or(0);
    let (left, top) = (least(|at| at.0), least(|at| at.1));
    for at in &mut path {
        *at = (at.0 - left, at.1 - top);
    }
    let most = |of: fn(&Cell) -> i32| path.iter().map(of).max().unwrap_or(0) + 1;
    let size = (most(|at| at.0), most(|at| at.1));
    Some((path, size))
}
