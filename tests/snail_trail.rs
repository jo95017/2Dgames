//! Snail Trail's working parts: the pictures, the language, and the players made of code.

use retro2d::snail_trail::autopilot::Player;
use retro2d::snail_trail::{
    Edit, Event, FIELD, Input, LONGEST, Order, PICTURES, Phase, Why, World, write,
};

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

/// Plays a programme, and says whether that drew the picture.
fn draws(world: &World, list: &[Order]) -> bool {
    let mut world = world.clone();
    world.code = write(list);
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
                world.code = write(world.answer());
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

/// What a programme's words are at a skill level, whether or not it can be played.
fn words(level: u8, code: &str) -> Vec<(String, Result<Order, Why>)> {
    let mut world = ready(level, 1, 1);
    world.code = code.to_owned();
    let words = world.words().into_iter();
    words
        .map(|word| (code[word.at].to_owned(), word.order))
        .collect()
}

#[test]
fn a_number_before_a_bracket_is_shared_with_the_turn_before_it() {
    use Order::{Forward, Left, Repeat, Right};
    let shared = [
        ("R454(", Right(45), 4),
        ("R4(", Right(90), 4),
        ("R12(", Right(90), 12),
        ("R185(", Right(18), 5),
        ("L1204(", Left(120), 4),
        ("R3012(", Right(30), 12),
        ("R1443(", Right(144), 3),
        ("F54(", Forward(5), 4),
        ("F512(", Forward(5), 12),
        ("F12(", Forward(1), 2),
    ];
    for (code, first, times) in shared {
        let orders: Vec<_> = words(5, code).into_iter().map(|word| word.1).collect();
        assert_eq!(orders, [Ok(first), Ok(Repeat(times))], "{code}");
    }
}

#[test]
fn every_answer_reads_back_as_it_was_written() {
    for level in 1..=5 {
        for seed in 1..=20 {
            for number in 1..=PICTURES {
                let world = ready(level, seed, number);
                let code = write(world.answer());
                let orders: Option<Vec<_>> = words(level, &code)
                    .into_iter()
                    .map(|word| word.1.ok())
                    .collect();
                assert_eq!(orders.as_deref(), Some(world.answer()), "{code}");
            }
        }
    }
}

#[test]
fn what_is_wrong_with_a_programme_is_said() {
    let faults = [
        (5, "F10", Why::Length),
        (5, "R360", Why::Turn),
        (3, "R72", Why::Turn),
        (5, "37(F)", Why::Times),
        (5, "04(F)", Why::Times),
        (5, "(F)", Why::NoTimes),
        (5, "44", Why::Alone),
        (5, "4(F", Why::Open),
        (5, "F)", Why::Close),
        (4, "2(2(F))", Why::Deep),
    ];
    for (level, code, why) in faults {
        let mut world = ready(level, 1, 1);
        world.code = code.to_owned();
        edit(&mut world, Edit::Go);
        assert_eq!(world.take_events(), [Event::Senseless(why)], "{code}");
        assert_eq!(world.fault.map(|fault| fault.why), Some(why), "{code}");
    }
}

/// Nothing in the brackets is nothing to do, and is no mistake.
#[test]
fn a_programme_that_does_nothing_is_not_played() {
    for code in ["", "4()"] {
        let mut world = ready(5, 1, 1);
        world.code = code.to_owned();
        edit(&mut world, Edit::Go);
        assert_eq!(world.take_events(), [Event::Refused], "{code}");
        assert_eq!((world.phase, world.failures), (Phase::Writing, 0));
    }
}

#[test]
fn letters_stop_when_the_spaces_are_full_and_numbers_do_not() {
    let mut world = ready(1, 1, 1);
    for _ in 0..world.spaces() {
        edit(&mut world, Edit::Type('F'));
    }
    world.take_events();
    edit(&mut world, Edit::Type('R'));
    assert_eq!(world.take_events(), [Event::Refused]);
    edit(&mut world, Edit::Type('4'));
    assert_eq!(world.take_events(), [Event::Written]);
    assert_eq!(world.used(), world.spaces());
}

#[test]
fn nothing_that_is_pressed_does_harm() {
    let presses = [
        Edit::Type('F'),
        Edit::Type('L'),
        Edit::Type('R'),
        Edit::Type('('),
        Edit::Type(')'),
        Edit::Type('0'),
        Edit::Type('1'),
        Edit::Type('4'),
        Edit::Type('9'),
        Edit::Type('é'),
        Edit::Type('\0'),
        Edit::Move(i32::MIN),
        Edit::Move(i32::MAX),
        Edit::Move(-1),
        Edit::Pick(usize::MAX),
        Edit::Pick(3),
        Edit::Rub,
        Edit::Go,
    ];
    for level in 1..=5 {
        for seed in 1..=5 {
            let mut world = World::new(level, seed);
            let mut at = seed as usize;
            for _ in 0..4_000 {
                at = (at * 31 + 7) % 1_009;
                edit(&mut world, presses[at % presses.len()]);
                assert!(world.used() <= world.spaces() && world.cursor <= world.code.len());
                // Every character belongs to one word, whatever has been typed.
                let words = world.words();
                let ends = words.iter().map(|word| word.at.end);
                let starts = words.iter().map(|word| word.at.start);
                assert!(starts.eq(std::iter::once(0).chain(ends).take(words.len())));
                let last = words.last().map_or(0, |word| word.at.end);
                assert_eq!(last, world.code.len());
            }
        }
    }
}

#[test]
fn a_very_long_programme_comes_to_an_end() {
    let mut world = ready(5, 1, 1);
    world.code = "36(36(R1))".to_owned();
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
