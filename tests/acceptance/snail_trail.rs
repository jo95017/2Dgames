//! What the player asked for in Snail Trail.
//!
//! The figures here are the promises. What a programme draws is worked out a second time here,
//! from the rules alone.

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

/// Waits until the programme may be written, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 300 {
        if world.phase == Phase::Writing || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("the programme could never be written: {:?}", world.phase);
}

fn edit(world: &mut World, edit: Edit) {
    world.step(&Input { edit: Some(edit) }, DT);
}

fn type_in(world: &mut World, code: &str) {
    for key in code.chars() {
        edit(world, Edit::Type(key));
    }
}

/// Orders as a person would type them.
fn code(list: &[Order]) -> String {
    let turn = |letter: char, angle: u16| match angle {
        90 => letter.to_string(),
        _ => format!("{letter}{angle}"),
    };
    list.iter()
        .map(|&order| match order {
            Order::Forward(long) => format!("F{long}"),
            Order::Left(angle) => turn('L', angle),
            Order::Right(angle) => turn('R', angle),
            Order::Repeat(times) => format!("{times}("),
            Order::End => ")".to_owned(),
        })
        .collect()
}

/// Rubs out whatever is there and types a programme.
fn write(world: &mut World, code: &str) {
    edit(world, Edit::Clear);
    type_in(world, code);
    assert_eq!(world.code, code);
}

fn write_all(world: &mut World, list: &[Order]) {
    write(world, &code(list));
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

fn trail(world: &World) -> Vec<Line> {
    let point = |at: macroquad::math::Vec2| (f64::from(at.x), f64::from(at.y));
    let lines = world.trail();
    lines.iter().map(|&(a, b)| (point(a), point(b))).collect()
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

/// Presses play, and waits until the trail is right, or it is time to mend the programme.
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

/// A programme that is allowed at every skill and draws no picture.
const WRONG: &str = "F9";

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

// --- the language ---------------------------------------------------------------------

/// What the snail draws at a skill when a programme is played. None if it will not set off.
fn played(level: u8, code: &str) -> Option<Vec<Line>> {
    // A picture with room in its list for all of the programmes tried here.
    let mut world = (1..=40)
        .flat_map(|seed| (1..=PICTURES).map(move |number| (seed, number)))
        .map(|(seed, number)| ready(level, seed, number))
        .find(|world| world.spaces() >= 7)
        .expect("no picture has seven spaces");
    // From the middle, so that nothing tried here leaves the paving.
    world.picture.start = macroquad::math::vec2(7.0, 5.0);
    write(&mut world, code);
    edit(&mut world, Edit::Go);
    if world.phase != Phase::Drawing {
        return None;
    }
    while world.phase == Phase::Drawing {
        world.step(&Input::default(), DT);
    }
    Some(trail(&world))
}

fn same(one: &[Line], two: &[Line]) -> bool {
    covered(one, two) && covered(two, one)
}

const MIDDLE: Point = (7.0, 5.0);

#[test]
fn letters_and_numbers_are_steps_and_turns() {
    use Order::{Forward, Left, Right};
    let programmes: [(&str, &[Order]); 5] = [
        (
            "F4RF2RF3",
            &[Forward(4), Right(90), Forward(2), Right(90), Forward(3)],
        ),
        ("F4LF2", &[Forward(4), Left(90), Forward(2)]),
        // R and L alone are 90 degrees, and F alone is one step.
        ("F4R90F2", &[Forward(4), Right(90), Forward(2)]),
        ("FRFF", &[Forward(1), Right(90), Forward(2)]),
        ("RRF3", &[Right(180), Forward(3)]),
    ];
    for level in 1..=3 {
        for (code, list) in programmes {
            let lines = played(level, code).unwrap_or_else(|| panic!("{code} was refused"));
            assert!(same(&lines, &drawn(list, MIDDLE, 0.0)), "{code}");
        }
    }
    let lines = played(3, "R30F4L45F2").unwrap();
    let list = [Right(30), Forward(4), Left(45), Forward(2)];
    assert!(same(&lines, &drawn(&list, MIDDLE, 0.0)));
}

/// The player's own example.
#[test]
fn f5rf2rf3_is_a_programme() {
    for level in 1..=3 {
        let mut world = (1..=40)
            .map(|seed| ready(level, seed, 9))
            .find(|world| world.spaces() >= 5)
            .unwrap();
        world.picture.start = macroquad::math::vec2(7.0, 7.0);
        type_in(&mut world, "F5RF2RF3");
        edit(&mut world, Edit::Go);
        while world.phase == Phase::Drawing {
            world.step(&Input::default(), DT);
        }
        let wanted = [
            ((7.0, 7.0), (7.0, 2.0)),
            ((7.0, 2.0), (9.0, 2.0)),
            ((9.0, 2.0), (9.0, 5.0)),
        ];
        assert!(same(&trail(&world), &wanted), "skill {level}");
    }
}

#[test]
fn a_number_and_brackets_do_something_again() {
    let square = drawn(
        &[Order::Forward(3), Order::Right(90)].repeat(4),
        MIDDLE,
        0.0,
    );
    for level in 4..=5 {
        assert!(same(&played(level, "4(F3R)").unwrap(), &square), "{level}");
    }
    // The turn and the number of times stand next to each other.
    let turned = [
        &[Order::Right(45)][..],
        &[Order::Forward(3), Order::Right(90)].repeat(4),
    ]
    .concat();
    let turned = drawn(&turned, MIDDLE, 0.0);
    assert!(same(&played(5, "R454(F3R)").unwrap(), &turned));

    let mut nested = Vec::new();
    for _ in 0..4 {
        nested.extend([Order::Forward(2), Order::Right(90)].repeat(4));
        nested.push(Order::Right(90));
    }
    let nested = drawn(&nested, MIDDLE, 0.0);
    assert!(same(&played(5, "4(4(F2R)R)").unwrap(), &nested));
    assert_eq!(played(4, "4(4(F2R)R)"), None, "nested at skill 4");
}

#[test]
fn each_skill_has_its_own_turns_and_brackets() {
    let tries: [(&str, [bool; 5]); 5] = [
        ("FR90F", [true; 5]),
        ("FR45F", [false, true, true, true, true]),
        ("FR30F", [false, false, true, true, true]),
        ("FL120F", [false, false, true, true, true]),
        ("FL72F", [false, false, false, false, true]),
    ];
    for level in SKILLS {
        for (code, allowed) in tries {
            let allowed = allowed[usize::from(level) - 1];
            assert_eq!(
                played(level, code).is_some(),
                allowed,
                "skill {level}, {code}"
            );
        }
        let mut world = ready(level, 1, 1);
        edit(&mut world, Edit::Type('('));
        assert_eq!(world.code.is_empty(), level < 4, "skill {level}: a bracket");
    }
}

#[test]
fn keys_that_mean_nothing_do_nothing() {
    for level in SKILLS {
        let mut world = ready(level, 1, 2);
        type_in(&mut world, "F2XZ+é R!\n");
        assert_eq!(world.code, "F2R", "skill {level}");
    }
}

#[test]
fn a_programme_that_makes_no_sense_is_marked_and_costs_no_try() {
    let faults: [(u8, &str, usize); 8] = [
        (1, "FR45", 1),
        (1, "F12", 0),
        (1, "F0", 0),
        (2, "5F", 0),
        (4, "F4(F2R", 1),
        (4, "F2)", 2),
        (4, "1(F2)", 0),
        (4, "(F2)", 0),
    ];
    for (level, code, at) in faults {
        let mut world = ready(level, 12, 2);
        write(&mut world, code);
        world.take_events();
        for _ in 0..10 {
            edit(&mut world, Edit::Go);
            assert_eq!(world.phase, Phase::Writing, "{code}");
        }
        let fault = world.fault.clone().expect("nothing is marked");
        assert_eq!(fault.at.start, at, "{code}");
        assert!(fault.at.end > at && fault.at.end <= code.len(), "{code}");
        assert_eq!((world.failures, world.lettuces), (0, 3), "{code}");
        assert_eq!(world.code, code, "the programme has gone");
        // Mending it takes the mark away.
        edit(&mut world, Edit::Rub);
        assert!(world.fault.is_none(), "{code}");
    }
}

#[test]
fn a_programme_can_be_mended_anywhere() {
    let mut world = ready(1, 1, 5);
    type_in(&mut world, "F5RF2");
    edit(&mut world, Edit::Rub);
    assert_eq!(world.code, "F5RF");
    edit(&mut world, Edit::Pick(2));
    edit(&mut world, Edit::Rub);
    edit(&mut world, Edit::Type('3'));
    assert_eq!(world.code, "F3RF");
    edit(&mut world, Edit::Move(1));
    edit(&mut world, Edit::Move(1));
    edit(&mut world, Edit::Type('7'));
    assert_eq!(world.code, "F3RF7");
    edit(&mut world, Edit::Move(-5));
    edit(&mut world, Edit::Type('L'));
    assert_eq!(world.code, "LF3RF7");
    edit(&mut world, Edit::Clear);
    assert_eq!((world.code.as_str(), world.cursor), ("", 0));
}

// --- drawing --------------------------------------------------------------------------

#[test]
fn the_snail_does_exactly_what_the_programme_says() {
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
            edit(&mut world, Edit::Go);
            while world.phase == Phase::Drawing {
                world.step(&Input::default(), DT);
            }
            let start = world.picture.start;
            let start = (f64::from(start.x), f64::from(start.y));
            let wanted = drawn(list, start, f64::from(world.picture.facing));
            let trail = trail(&world);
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
fn any_programme_that_draws_the_picture_will_do() {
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
fn the_programme_and_the_trail_stay_after_a_wrong_try() {
    for level in SKILLS {
        let mut world = ready(level, 5, 3);
        write(&mut world, WRONG);
        let events = go(&mut world);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::WentWrong { .. }))
        );
        assert_eq!(world.phase, Phase::Writing, "skill {level}");
        assert_eq!(world.code, WRONG);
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
        write(&mut world, WRONG);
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
            assert!(world.code.is_empty());
        }
    }
}

#[test]
fn the_game_ends_when_no_lettuce_is_left() {
    for level in 2..=5 {
        let mut world = ready(level, 8, 1);
        for _ in 0..3 * 6 {
            if world.code.is_empty() {
                write(&mut world, WRONG);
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
fn nothing_is_drawn_until_play_is_pressed() {
    for level in SKILLS {
        for number in 1..=PICTURES {
            let mut world = ready(level, 9, number);
            let start = world.snail();
            let answer = code(world.answer());
            for key in answer.chars() {
                edit(&mut world, Edit::Type(key));
                for _ in 0..30 {
                    world.step(&Input::default(), DT);
                }
                assert!(world.trail().is_empty(), "skill {level}: {}", world.code);
                assert_eq!(world.snail(), start, "skill {level}");
                assert_eq!(world.phase, Phase::Writing, "skill {level}");
            }
            assert!(points(&go(&mut world)).is_some(), "skill {level}");
        }
    }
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
fn fewer_tries_and_a_shorter_programme_are_worth_more() {
    for level in SKILLS {
        let earned = |failures: usize, padded: bool| {
            let mut world = ready(level, 11, 2);
            write(&mut world, WRONG);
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

/// Only letters and brackets count.
#[test]
fn numbers_cost_nothing() {
    for level in SKILLS {
        let earned = |plain: bool| {
            let mut world = ready(level, 11, 2);
            let code = code(world.answer());
            let code = if plain {
                code
            } else {
                code.replace("RF", "R90F").replace("LF", "L90F")
            };
            write(&mut world, &code);
            points(&go(&mut world)).unwrap()
        };
        assert_eq!(earned(true), earned(false), "skill {level}");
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
            Edit::Type('F'),
            Edit::Type('L'),
            Edit::Type('R'),
            Edit::Type('('),
            Edit::Type('5'),
            Edit::Go,
            Edit::Rub,
            Edit::Clear,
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
