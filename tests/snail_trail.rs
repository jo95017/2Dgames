//! Snail Trail's working parts: the pictures, typing numbers, and the players made of code.

use retro2d::snail_trail::autopilot::Player;
use retro2d::snail_trail::{Edit, Event, FIELD, Input, LONGEST, Order, PICTURES, Phase, World};

const DT: f32 = 1.0 / 60.0;

fn ready(level: u8, seed: u64, number: usize) -> World {
    let mut world = World::at_picture(level, seed, number);
    while world.phase != Phase::Writing {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

fn edit(world: &mut World, edit: Edit) {
    world.step(&Input { edit: Some(edit) }, DT);
}

/// Sends the snail off with a list, and says whether that drew the picture.
fn draws(world: &World, list: &[Order]) -> bool {
    let mut world = world.clone();
    world.list = list.to_vec();
    edit(&mut world, Edit::Go);
    while world.phase == Phase::Drawing {
        world.step(&Input::default(), DT);
    }
    world.phase == Phase::Right
}

#[test]
fn every_picture_fits_the_paving_and_takes_no_more_than_a_minute() {
    for level in 1..=5 {
        for seed in 1..=30 {
            for number in 1..=PICTURES {
                let world = ready(level, seed, number);
                let picture = &world.picture;
                let name = format!("skill {level}: {}", picture.name);
                for (a, b) in &picture.lines {
                    for at in [a, b] {
                        let room = at.min(FIELD - *at).min_element();
                        assert!(room > 0.1, "{name}: {at:?}");
                    }
                }
                let size = |f: fn(f32, f32) -> f32, from: f32| {
                    let ends = picture.lines.iter().flat_map(|(a, b)| [a.y, b.y]);
                    ends.fold(from, f)
                };
                assert!(
                    size(f32::max, f32::MIN) - size(f32::min, f32::MAX) > 1.9,
                    "{name}"
                );

                let mut world = world.clone();
                world.list = world.answer().to_vec();
                edit(&mut world, Edit::Go);
                while world.phase == Phase::Drawing {
                    world.step(&Input::default(), DT);
                }
                assert_eq!(world.phase, Phase::Right, "{name}");
                assert!(world.phase_time < 60.0, "{name}");
            }
        }
    }
}

/// From the left corner of the diamond, up and round one way, or down and round the other.
#[test]
fn a_shape_can_be_drawn_either_way_round() {
    let world = (1..=40)
        .flat_map(|seed| (1..=PICTURES).map(move |number| ready(2, seed, number)))
        .find(|world| world.picture.name == "DIAMOND" && world.answer()[0] == Order::Right(45))
        .expect("no diamond in any game");
    let round = |first, turn| {
        let mut list = vec![first];
        for _ in 0..4 {
            list.extend([Order::Forward(5), turn]);
        }
        list
    };
    assert!(draws(&world, &round(Order::Right(45), Order::Right(90))));
    assert!(draws(&world, &round(Order::Right(135), Order::Left(90))));
    assert!(!draws(&world, &round(Order::Left(45), Order::Left(90))));
}

#[test]
fn digits_typed_together_make_one_number() {
    let mut world = ready(5, 1, 1);
    edit(&mut world, Edit::Right);
    for (digit, shown) in [(1, 1), (4, 14), (4, 144), (7, 7), (2, 72)] {
        edit(&mut world, Edit::Digit(digit));
        assert_eq!(world.list, [Order::Right(shown)]);
    }
    let mut world = ready(4, 1, 1);
    edit(&mut world, Edit::Loop(4));
    edit(&mut world, Edit::Digit(1));
    edit(&mut world, Edit::Digit(2));
    assert_eq!(world.list, [Order::Repeat(12), Order::End]);

    // At skill 2, 4 is not a turn by itself, but 45 is.
    let mut world = ready(2, 1, 1);
    edit(&mut world, Edit::Left);
    edit(&mut world, Edit::Digit(4));
    assert_eq!(world.list, [Order::Left(90)]);
    edit(&mut world, Edit::Digit(5));
    assert_eq!(world.list, [Order::Left(45)]);
    edit(&mut world, Edit::Forward);
    for (digit, long) in [(5, 5), (7, 7), (0, 7)] {
        edit(&mut world, Edit::Digit(digit));
        assert_eq!(world.list[1], Order::Forward(long));
    }
}

#[test]
fn a_repeat_and_its_end_come_and_go_together() {
    for after in [false, true] {
        let mut world = ready(4, 1, 2);
        edit(&mut world, Edit::Loop(4));
        edit(&mut world, Edit::Forward);
        edit(&mut world, Edit::Pick(if after { 3 } else { 1 }));
        edit(&mut world, Edit::Rub);
        assert!(
            matches!(world.list[..], [Order::Forward(_)]),
            "{:?}",
            world.list
        );
        assert!(world.cursor <= 1);
    }
}

#[test]
fn nothing_that_is_pressed_does_harm() {
    let presses = [
        Edit::Forward,
        Edit::Loop(0),
        Edit::Loop(255),
        Edit::Length(0),
        Edit::Length(255),
        Edit::Angle(0),
        Edit::Angle(u16::MAX),
        Edit::Times(1),
        Edit::Digit(255),
        Edit::Digit(9),
        Edit::Nudge(i32::MIN),
        Edit::Nudge(i32::MAX),
        Edit::Move(i32::MIN),
        Edit::Move(i32::MAX),
        Edit::Pick(usize::MAX),
        Edit::Left,
        Edit::Rub,
        Edit::Right,
        Edit::Go,
    ];
    for level in 1..=5 {
        for seed in 1..=5 {
            let mut world = World::new(level, seed);
            let mut at = seed as usize;
            for _ in 0..4_000 {
                at = (at * 31 + 7) % 1_009;
                edit(&mut world, presses[at % presses.len()]);
                assert!(world.list.len() <= world.spaces() && world.cursor <= world.list.len());
                let begun = world.list.iter().filter(|o| matches!(o, Order::Repeat(_)));
                let ended = world.list.iter().filter(|&&o| o == Order::End);
                assert_eq!(begun.count(), ended.count());
            }
        }
    }
}

#[test]
fn a_very_long_list_comes_to_an_end() {
    let mut world = ready(5, 1, 1);
    world.list = vec![
        Order::Repeat(36),
        Order::Repeat(36),
        Order::Right(1),
        Order::End,
        Order::End,
    ];
    edit(&mut world, Edit::Go);
    let mut begun = 0;
    while world.phase == Phase::Drawing {
        world.step(&Input::default(), DT);
        let events = world.take_events();
        begun += events
            .iter()
            .filter(|e| matches!(e, Event::Began { .. }))
            .count();
    }
    assert_eq!(begun, LONGEST);
}

#[test]
fn the_tries_suit_the_players_made_of_code() {
    for level in 1..=5 {
        let (mut won, mut seconds, mut score, mut spent) = (0, 0.0, 0, 0);
        for seed in 1..=20 {
            let mut world = World::new(level, seed);
            let mut player = Player::steady(level, seed);
            while !world.is_finished() {
                world.step(&player.decide(&world), DT);
                let events = world.take_events();
                spent += events.iter().filter(|&&e| e == Event::LettuceSpent).count();
            }
            won += u32::from(world.phase == Phase::Won);
            seconds += world.time;
            score += world.score;
        }
        println!(
            "skill {level}: won {won} of 20, {:.0} s and {} points a game, {spent} lettuces",
            seconds / 20.0,
            score / 20
        );
        assert!(won >= 15, "skill {level}: won {won} of 20");
    }
}
