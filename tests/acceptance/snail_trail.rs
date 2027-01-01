//! What the player asked for in Snail Trail.
//!
//! The figures here are the promises. What a list draws is worked out a second time here, from
//! the rules alone.

use std::collections::HashSet;

use retro2d::snail_trail::autopilot::Player;
use retro2d::snail_trail::{Edit, Event, Input, Order, PICTURES, Phase, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 14_400.0;

type Point = (f64, f64);
type Line = (Point, Point);

fn ready(level: u8, seed: u64, number: usize) -> World {
    let mut world = World::at_picture(level, seed, number);
    wait(&mut world);
    world.take_events();
    world
}

/// Waits until the list may be written, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 300 {
        if world.phase == Phase::Writing || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("the list could never be written: {:?}", world.phase);
}

fn edit(world: &mut World, edit: Edit) {
    world.step(&Input { edit: Some(edit) }, DT);
}

/// Writes an order as a person would: the order, and then its number.
fn write(world: &mut World, order: Order) {
    match order {
        Order::Forward(long) => {
            edit(world, Edit::Forward);
            edit(world, Edit::Length(long));
        }
        Order::Left(angle) => {
            edit(world, Edit::Left);
            edit(world, Edit::Angle(angle));
        }
        Order::Right(angle) => {
            edit(world, Edit::Right);
            edit(world, Edit::Angle(angle));
        }
        Order::Repeat(times) => edit(world, Edit::Loop(times)),
        // It came with its Repeat.
        Order::End => edit(world, Edit::Move(1)),
    }
}

fn write_all(world: &mut World, list: &[Order]) {
    edit(world, Edit::Clear);
    for &order in list {
        write(world, order);
    }
}

/// The list without its Repeats.
fn spelt_out(list: &[Order]) -> Vec<Order> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < list.len() {
        if let Order::Repeat(times) = list[at] {
            let mut depth = 0;
            let long = list[at..]
                .iter()
                .position(|order| {
                    depth += i32::from(matches!(order, Order::Repeat(_)));
                    depth -= i32::from(*order == Order::End);
                    depth == 0
                })
                .unwrap();
            for _ in 0..times {
                out.extend(spelt_out(&list[at + 1..at + long]));
            }
            at += long + 1;
        } else {
            out.push(list[at]);
            at += 1;
        }
    }
    out
}

/// The lines that a list draws.
fn drawn(list: &[Order], start: Point, facing: f64) -> Vec<Line> {
    let (mut at, mut facing) = (start, facing);
    let mut lines = Vec::new();
    for order in spelt_out(list) {
        match order {
            Order::Forward(long) => {
                let (sin, cos) = facing.to_radians().sin_cos();
                let to = (at.0 + sin * f64::from(long), at.1 - cos * f64::from(long));
                lines.push((at, to));
                at = to;
            }
            Order::Left(angle) => facing -= f64::from(angle),
            Order::Right(angle) => facing += f64::from(angle),
            Order::Repeat(_) | Order::End => unreachable!(),
        }
    }
    lines
}

fn from_line(p: Point, ((ax, ay), (bx, by)): Line) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let along = (((p.0 - ax) * dx + (p.1 - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - ax - dx * along).hypot(p.1 - ay - dy * along)
}

/// Whether every part of some lines is on others.
fn covered(lines: &[Line], by: &[Line]) -> bool {
    lines.iter().all(|&((ax, ay), (bx, by_))| {
        (0..=40).all(|k| {
            let share = f64::from(k) / 40.0;
            let p = (ax + (bx - ax) * share, ay + (by_ - ay) * share);
            by.iter().any(|&line| from_line(p, line) < 0.06)
        })
    })
}

fn picture(world: &World) -> Vec<Line> {
    let point = |at: macroquad::math::Vec2| (f64::from(at.x), f64::from(at.y));
    world
        .picture
        .lines
        .iter()
        .map(|&(a, b)| (point(a), point(b)))
        .collect()
}

fn draws_it(world: &World, list: &[Order]) -> bool {
    let start = world.picture.start;
    let start = (f64::from(start.x), f64::from(start.y));
    let trail = drawn(list, start, f64::from(world.picture.facing));
    let picture = picture(world);
    covered(&trail, &picture) && covered(&picture, &trail)
}

/// The straight pieces of a picture, each as long as it can be. One Forward can draw no more
/// than one of them.
fn pieces(lines: &[Line]) -> usize {
    let mut pieces: Vec<Line> = Vec::new();
    for &line in lines {
        let mut whole = line;
        pieces.retain(|&piece| {
            let way = |((ax, ay), (bx, by)): Line| {
                let long = (bx - ax).hypot(by - ay);
                ((bx - ax) / long, (by - ay) / long)
            };
            let (one, two) = (way(whole), way(piece));
            let straight = (one.0 * two.1 - one.1 * two.0).abs() < 1e-3;
            let meets = [piece.0, piece.1]
                .iter()
                .any(|&p| from_line(p, whole) < 1e-3)
                || [whole.0, whole.1]
                    .iter()
                    .any(|&p| from_line(p, piece) < 1e-3);
            if !(straight && meets) {
                return true;
            }
            let along = |p: Point| p.0 * one.0 + p.1 * one.1;
            let ends = [whole.0, whole.1, piece.0, piece.1];
            let least = ends
                .into_iter()
                .min_by(|a, b| along(*a).total_cmp(&along(*b)));
            let most = ends
                .into_iter()
                .max_by(|a, b| along(*a).total_cmp(&along(*b)));
            whole = (least.unwrap(), most.unwrap());
            false
        });
        pieces.push(whole);
    }
    pieces.len()
}

/// Sends the snail off, and waits until it is right, or it is time to mend the list.
fn go(world: &mut World) -> Vec<Event> {
    if world.phase == Phase::Writing {
        edit(world, Edit::Go);
    }
    for _ in 0..60 * 300 {
        if !matches!(world.phase, Phase::Drawing | Phase::Wrong) {
            return world.take_events();
        }
        world.step(&Input::default(), DT);
    }
    panic!("the snail never stopped");
}

fn points(events: &[Event]) -> Option<u32> {
    events.iter().find_map(|event| match *event {
        Event::Right { points } => Some(points),
        _ => None,
    })
}

/// A list that is allowed at every skill and draws no picture.
const WRONG: [Order; 1] = [Order::Forward(9)];

// --- pictures -------------------------------------------------------------------------

#[test]
fn every_picture_can_be_drawn_with_the_orders_and_spaces_given() {
    for level in SKILLS {
        for seed in 1..=20 {
            for number in 1..=PICTURES {
                let mut world = ready(level, seed, number);
                let answer = world.answer().to_vec();
                let name = format!("skill {level}: {}", world.picture.name);
                assert!(answer.len() <= world.spaces(), "{name}");
                assert!(draws_it(&world, &answer), "{name}");
                write_all(&mut world, &answer);
                if world.phase == Phase::Writing {
                    assert_eq!(world.list, answer, "{name}");
                }
                assert!(points(&go(&mut world)).is_some(), "{name}");
            }
        }
    }
}

/// A list with no Repeat needs a Forward for each straight piece, and a turn between them.
#[test]
fn skill_4_and_5_pictures_cannot_be_drawn_without_repeat() {
    for level in 4..=5 {
        for seed in 1..=20 {
            for number in 1..=PICTURES {
                let world = ready(level, seed, number);
                let least = 2 * pieces(&picture(&world)) - 1;
                let name = world.picture.name;
                assert!(world.spaces() < least, "{name}: {} {least}", world.spaces());
            }
        }
    }
}

#[test]
fn ten_different_pictures_make_a_game() {
    assert_eq!(PICTURES, 10);
    for level in SKILLS {
        let mut names = HashSet::new();
        let world = play(Player::steady(level, 3), level, 3, |world| {
            names.insert(world.picture.name);
        });
        assert!(names.len() >= world.number, "skill {level}: {names:?}");
    }
}

// --- orders ---------------------------------------------------------------------------

#[test]
fn each_skill_has_its_own_turns_and_repeats() {
    let tries: [(u16, [bool; 5]); 5] = [
        (90, [true; 5]),
        (45, [false, true, true, true, true]),
        (30, [false, false, true, true, true]),
        (120, [false, false, true, true, true]),
        (72, [false, false, false, false, true]),
    ];
    for level in SKILLS {
        let mut world = ready(level, 1, 1);
        for (angle, allowed) in tries {
            edit(&mut world, Edit::Clear);
            write(&mut world, Order::Right(angle));
            let written = world.list == [Order::Right(angle)];
            assert_eq!(
                written,
                allowed[usize::from(level) - 1],
                "skill {level}, {angle}"
            );
        }
        edit(&mut world, Edit::Clear);
        edit(&mut world, Edit::Loop(3));
        assert_eq!(world.list.is_empty(), level < 4, "skill {level}");
        edit(&mut world, Edit::Loop(2));
        let nested = [Order::Repeat(3), Order::Repeat(2), Order::End, Order::End];
        assert_eq!(world.list == nested, level == 5, "skill {level}");
    }
}

#[test]
fn the_dial_shows_the_turn_that_will_be_written() {
    for level in SKILLS {
        let mut world = ready(level, 1, 1);
        for &angle in &[90, 45, 120, 72] {
            edit(&mut world, Edit::Clear);
            edit(&mut world, Edit::Angle(angle));
            let shown = world.angle;
            edit(&mut world, Edit::Left);
            assert_eq!(world.list, [Order::Left(shown)], "skill {level}");
        }
    }
}

// --- drawing --------------------------------------------------------------------------

#[test]
fn the_snail_does_exactly_what_the_list_says() {
    let lists: [&[Order]; 3] = [
        &[Order::Forward(2), Order::Right(90), Order::Forward(1)],
        &[
            Order::Left(90),
            Order::Forward(1),
            Order::Left(90),
            Order::Forward(2),
            Order::Left(90),
            Order::Forward(2),
        ],
        &[Order::Right(90), Order::Right(90), Order::Forward(1)],
    ];
    for level in 2..=5 {
        for list in lists {
            let mut world = ready(level, 2, 8);
            if list.len() > world.spaces() {
                continue;
            }
            write_all(&mut world, list);
            assert_eq!(world.list, list);
            edit(&mut world, Edit::Go);
            while world.phase == Phase::Drawing {
                world.step(&Input::default(), DT);
            }
            let start = world.picture.start;
            let start = (f64::from(start.x), f64::from(start.y));
            let wanted = drawn(list, start, f64::from(world.picture.facing));
            let trail: Vec<Line> = world
                .trail()
                .iter()
                .map(|&(a, b)| {
                    let point = |p: macroquad::math::Vec2| (f64::from(p.x), f64::from(p.y));
                    (point(a), point(b))
                })
                .collect();
            assert!(
                covered(&trail, &wanted) && covered(&wanted, &trail),
                "{list:?}"
            );
        }
    }
}

#[test]
fn the_order_being_done_is_known_all_the_way() {
    let mut world = ready(4, 1, 5);
    let answer = world.answer().to_vec();
    write_all(&mut world, &answer);
    edit(&mut world, Edit::Go);
    let mut lit = HashSet::new();
    while world.phase == Phase::Drawing {
        let at = world.running().expect("no order is lit");
        assert!(!matches!(answer[at], Order::Repeat(_) | Order::End));
        lit.insert(at);
        world.step(&Input::default(), DT);
    }
    let orders = answer
        .iter()
        .filter(|order| !matches!(order, Order::Repeat(_) | Order::End))
        .count();
    assert_eq!(lit.len(), orders);
}

/// Each way round a square, and with a line gone over twice.
#[test]
fn any_list_that_draws_the_picture_will_do() {
    let mut found = false;
    for seed in 1..=40 {
        for number in 1..=PICTURES {
            let start = ready(2, seed, number);
            if start.picture.name != "DIAMOND" {
                continue;
            }
            found = true;
            let side = match start.answer()[1] {
                Order::Forward(long) => long,
                other => panic!("{other:?}"),
            };
            for right in [true, false] {
                let turn = |angle| {
                    if right {
                        Order::Right(angle)
                    } else {
                        Order::Left(angle)
                    }
                };
                // The snail starts at a side corner, and the shape is on one side of it only.
                let inward = start.answer()[0];
                let first = match (inward, right) {
                    (Order::Right(_), true) => Order::Right(45),
                    (Order::Right(_), false) => Order::Right(135),
                    (_, true) => Order::Left(135),
                    (_, false) => Order::Left(45),
                };
                let mut list = vec![first];
                for _ in 0..4 {
                    list.extend([Order::Forward(side), turn(90)]);
                }
                let mut world = start.clone();
                write_all(&mut world, &list);
                assert_eq!(world.list, list);
                assert!(points(&go(&mut world)).is_some(), "right: {right}");
            }
        }
    }
    assert!(found, "no diamond in any game");
}

#[test]
fn part_of_a_picture_or_more_than_it_is_not_right() {
    for level in 2..=5 {
        for number in 1..=PICTURES {
            let world = ready(level, 4, number);
            let answer = world.answer().to_vec();
            let last = answer
                .iter()
                .rposition(|order| matches!(order, Order::Forward(_)))
                .unwrap();
            let mut less = answer.clone();
            less.remove(last);
            let mut more = answer.clone();
            more.insert(0, Order::Forward(9));
            for list in [less, more] {
                if draws_it(&world, &list) || list.len() > world.spaces() {
                    continue;
                }
                let mut world = world.clone();
                write_all(&mut world, &list);
                let events = go(&mut world);
                assert_eq!(points(&events), None, "{}", world.picture.name);
            }
        }
    }
}

// --- going wrong ----------------------------------------------------------------------

#[test]
fn the_list_and_the_trail_stay_after_a_wrong_try() {
    for level in 2..=5 {
        let mut world = ready(level, 5, 3);
        write_all(&mut world, &WRONG);
        let events = go(&mut world);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::WentWrong { .. }))
        );
        assert_eq!(world.phase, Phase::Writing, "skill {level}");
        assert_eq!(world.list, WRONG);
        assert!(
            !world.trail().is_empty(),
            "skill {level}: the trail has gone"
        );
        assert_eq!(world.marked, Some(0), "skill {level}: nothing is marked");
    }
}

#[test]
fn the_first_order_that_leaves_the_picture_is_marked() {
    for level in 2..=3 {
        for number in 1..=PICTURES {
            let mut world = ready(level, 6, number);
            let mut list = world.answer().to_vec();
            // The second Forward goes astray, by way of the turn before it.
            let second = list
                .iter()
                .enumerate()
                .filter(|(_, order)| matches!(order, Order::Forward(_)))
                .nth(1)
                .unwrap()
                .0;
            list[second] = Order::Forward(9);
            if draws_it(&world, &list) {
                continue;
            }
            let start = world.picture.start;
            let start = (f64::from(start.x), f64::from(start.y));
            let facing = f64::from(world.picture.facing);
            let on = covered(&drawn(&list[..=second], start, facing), &picture(&world));
            write_all(&mut world, &list);
            go(&mut world);
            assert!(on || world.marked == Some(second), "{}", world.picture.name);
        }
    }
}

#[test]
fn tries_are_unlimited_at_skill_1_and_six_after_that() {
    for level in SKILLS {
        let mut world = ready(level, 7, 2);
        let name = world.picture.name;
        write_all(&mut world, &WRONG);
        for tried in 1..=5 {
            go(&mut world);
            assert_eq!((world.picture.name, world.lettuces), (name, 3), "{tried}");
        }
        go(&mut world);
        wait(&mut world);
        if level == 1 {
            assert_eq!((world.picture.name, world.lettuces), (name, 3));
        } else {
            assert_ne!(world.picture.name, name, "skill {level}: the same picture");
            assert_eq!((world.lettuces, world.number), (2, 2), "skill {level}");
            assert!(world.list.is_empty());
        }
    }
}

#[test]
fn the_game_ends_when_no_lettuce_is_left() {
    for level in 2..=5 {
        let mut world = ready(level, 8, 1);
        for _ in 0..3 * 6 {
            if world.list.is_empty() {
                write_all(&mut world, &WRONG);
            }
            go(&mut world);
            wait(&mut world);
        }
        assert_eq!(
            (world.phase, world.lettuces),
            (Phase::Lost, 0),
            "skill {level}"
        );
    }
}

#[test]
fn at_skill_1_the_snail_draws_each_order_as_it_is_written() {
    for number in 1..=PICTURES {
        let mut world = ready(1, 9, number);
        edit(&mut world, Edit::Forward);
        for _ in 0..60 * 3 {
            world.step(&Input::default(), DT);
        }
        assert!(!world.trail().is_empty(), "nothing was drawn");
        edit(&mut world, Edit::Rub);
        world.step(&Input::default(), DT);
        assert!(world.trail().is_empty(), "the trail was not rubbed out");
    }
    let mut later = ready(2, 9, 1);
    edit(&mut later, Edit::Forward);
    for _ in 0..60 * 3 {
        later.step(&Input::default(), DT);
    }
    assert!(later.trail().is_empty(), "skill 2 draws before GO");
}

#[test]
fn there_is_no_clock() {
    for level in SKILLS {
        let mut world = ready(level, 10, 1);
        for _ in 0..60 * 900 {
            world.step(&Input::default(), DT);
        }
        assert_eq!((world.phase, world.lettuces), (Phase::Writing, 3));
    }
}

// --- points ---------------------------------------------------------------------------

#[test]
fn fewer_tries_and_a_shorter_list_are_worth_more() {
    for level in 2..=5 {
        let earned = |failures: usize, padded: bool| {
            let mut world = ready(level, 11, 2);
            write_all(&mut world, &WRONG);
            for _ in 0..failures {
                go(&mut world);
            }
            let mut answer = world.answer().to_vec();
            if padded {
                answer.push(Order::Right(90));
            }
            write_all(&mut world, &answer);
            points(&go(&mut world)).unwrap()
        };
        let best = earned(0, false);
        assert!(best > earned(1, false), "skill {level}: tries");
        assert!(best > earned(0, true), "skill {level}: length");
        assert!(earned(5, true) > 0);
    }
}

// --- whole games ----------------------------------------------------------------------

fn play(mut player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World)) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        world.take_events();
        watch(&world);
    }
    world
}

#[test]
fn a_steady_player_can_win_at_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                play(Player::steady(level, seed), level, seed, |_| {}).phase == Phase::Won
            })
            .count();
        assert!(won >= 6, "skill {level}: won {won} of 12");
    }
}

#[test]
fn a_slow_and_clumsy_player_wins_at_skill_1() {
    for seed in 1..=12 {
        let world = play(Player::clumsy(seed), 1, seed, |_| {});
        assert_eq!((world.phase, world.number), (Phase::Won, 10), "seed {seed}");
    }
}

#[test]
fn doing_nothing_or_pressing_one_key_never_wins_and_never_scores() {
    for level in SKILLS {
        let edits = [
            Edit::Forward,
            Edit::Left,
            Edit::Right,
            Edit::Loop(4),
            Edit::Go,
            Edit::Rub,
            Edit::Nudge(1),
            Edit::Digit(5),
        ];
        for press in edits.map(Some).into_iter().chain([None]) {
            for seed in 1..=4 {
                let mut world = World::new(level, seed);
                for step in 0..60 * 200 {
                    let edit = press.filter(|_| step % 15 == 0);
                    world.step(&Input { edit }, DT);
                    world.take_events();
                }
                assert_ne!(world.phase, Phase::Won, "skill {level}, {press:?}");
                assert_eq!(world.score, 0, "skill {level}, {press:?}");
            }
        }
    }
}
