//! What the player asked for in Legion Bridge.
//!
//! The figures here are the promises. How many and how quick are settings, in `skill.rs`.

use std::collections::HashSet;

use retro2d::legion_bridge::autopilot::Player;
use retro2d::legion_bridge::{BRIDGES, Event, Input, NUMERALS, Phase, STONES, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 7_200.0;

fn digit(digit: u8) -> Input {
    Input {
        digit: Some(digit),
        ..Input::default()
    }
}

const ENTER: Input = Input {
    digit: None,
    rub: false,
    enter: true,
};

/// Waits until there is a sum or a numeral to answer, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 60 {
        if matches!(world.phase, Phase::Asking | Phase::Bonus) || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("nothing was asked: {:?}", world.phase);
}

fn give(world: &mut World, answer: u32) {
    for byte in answer.to_string().bytes() {
        world.step(&digit(byte - b'0'), DT);
    }
    world.step(&ENTER, DT);
}

/// Gives a wrong answer that is never the right one.
fn err(world: &mut World) {
    let answer = world.sum().answer;
    give(world, if answer == 1 { 2 } else { 1 });
}

fn play(player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World, &[Event])) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        let events = world.take_events();
        watch(&world, &events);
    }
    world
}

/// Every sum of one game played without a mistake.
fn sums(level: u8, seed: u64) -> Vec<(usize, String, u32)> {
    let mut world = World::new(level, seed);
    let mut seen = Vec::new();
    wait(&mut world);
    while !world.is_finished() {
        if world.phase == Phase::Bonus {
            let value = world.numeral().unwrap().value;
            give(&mut world, value);
        } else {
            let sum = world.sum().clone();
            seen.push((world.bridge, sum.text.clone(), sum.answer));
            give(&mut world, sum.answer);
        }
        wait(&mut world);
    }
    seen
}

/// Works out one side of a sum by itself: numbers and signs, times and divide first.
/// None for a division that does not come out whole, or anything below nothing.
fn work_out(side: &str) -> Option<i64> {
    let words: Vec<&str> = side.split_whitespace().collect();
    let number = |word: &str| word.parse::<i64>().unwrap_or_else(|_| panic!("{side}"));
    let mut terms: Vec<(i64, i64)> = vec![(1, number(words[0]))];
    for pair in words[1..].chunks(2) {
        let value = number(pair[1]);
        let last = terms.last_mut().unwrap();
        match pair[0] {
            "+" => terms.push((1, value)),
            "-" => terms.push((-1, value)),
            "×" => last.1 *= value,
            "÷" if value != 0 && last.1 % value == 0 => last.1 /= value,
            "÷" => return None,
            sign => panic!("{sign} in {side}"),
        }
    }
    let mut total = 0;
    for (sign, value) in terms {
        total += sign * value;
        if total < 0 {
            return None;
        }
    }
    Some(total)
}

fn numbers(text: &str) -> Vec<u32> {
    text.split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect()
}

// --- the sums --------------------------------------------------------------------------

#[test]
fn every_answer_is_right_and_never_negative_a_fraction_or_over_200() {
    for level in SKILLS {
        for seed in 1..=20 {
            for (_, text, answer) in sums(level, seed) {
                assert_eq!(text.matches('?').count(), 1, "{text}");
                assert!(answer <= 200, "{text}: {answer}");
                let whole = text.replace('?', &answer.to_string());
                let (left, right) = whole.split_once('=').unwrap();
                let (left, right) = (work_out(left), work_out(right));
                assert!(left.is_some() && left == right, "{text}: {answer}");
            }
        }
    }
}

#[test]
fn a_missing_number_has_only_one_answer() {
    for seed in 1..=10 {
        for (_, text, answer) in sums(5, seed) {
            let works = |guess: u32| {
                let whole = text.replace('?', &guess.to_string());
                let (left, right) = whole.split_once('=').unwrap();
                let left = work_out(left);
                left.is_some() && left == work_out(right)
            };
            let right: Vec<u32> = (0..=400).filter(|&guess| works(guess)).collect();
            assert_eq!(right, [answer], "{text}");
        }
    }
}

#[test]
fn sums_stay_within_their_skill() {
    let mut kinds: Vec<HashSet<char>> = vec![HashSet::new(); 6];
    let mut missing = 0;
    let mut long = 0;
    for level in SKILLS {
        for seed in 1..=20 {
            for (_, text, answer) in sums(level, seed) {
                let signs: Vec<char> = text.chars().filter(|c| "+-×÷".contains(*c)).collect();
                kinds[usize::from(level)].extend(&signs);
                let given = numbers(&text);
                let most = given.iter().copied().max().unwrap().max(answer);
                let asks_result = text.ends_with("= ?");
                missing += u32::from(!asks_result);
                long += u32::from(signs.len() > 1);
                if level < 5 {
                    assert!(asks_result, "skill {level}: {text}");
                    assert_eq!(signs.len(), 1, "skill {level}: {text}");
                }
                let tables: &[u32] = match level {
                    2 => &[2, 5, 10],
                    3 => &[2, 3, 4, 5, 8, 10],
                    _ => &[2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
                };
                match (level, signs[0]) {
                    (1, '+' | '-') => assert!(most <= 10, "{text}"),
                    (2, '+' | '-') => assert!(most <= 20, "{text}"),
                    (3, '+' | '-') => assert!(most <= 100, "{text}"),
                    (2..=4, '×') => {
                        assert!(given.iter().any(|n| tables.contains(n)), "{text}");
                        assert!(given.iter().all(|&n| n <= 12), "{text}");
                    }
                    (4, '÷') => assert!(answer <= 12 && given[1] <= 12, "{text}"),
                    (4, '+' | '-') => assert!(most <= 100, "{text}"),
                    (5, _) => {}
                    _ => panic!("skill {level}: {text}"),
                }
            }
        }
    }
    let set = |signs: &str| signs.chars().collect::<HashSet<char>>();
    assert_eq!(kinds[1], set("+-"));
    assert_eq!(kinds[2], set("+-×"));
    assert_eq!(kinds[3], set("+-×"));
    assert!(kinds[4].contains(&'×') && kinds[4].contains(&'÷'));
    assert_eq!(kinds[5], set("+-×÷"));
    assert!(missing > 100 && long > 100, "{missing} {long}");
}

#[test]
fn skill_1_has_objects_to_count_and_they_agree_with_the_sum() {
    for seed in 1..=10 {
        let mut world = World::new(1, seed);
        for _ in 0..STONES {
            wait(&mut world);
            let sum = world.sum().clone();
            let count = sum.count.expect("nothing to count");
            let given = numbers(&sum.text);
            assert_eq!((count.first, count.second), (given[0], given[1]));
            assert_eq!(count.takes_away, sum.text.contains('-'));
            give(&mut world, sum.answer);
        }
    }
    assert!(World::new(3, 1).sum().count.is_none());
}

#[test]
fn no_sum_appears_twice_on_a_bridge() {
    for level in SKILLS {
        for seed in 1..=20 {
            let mut seen = HashSet::new();
            for (bridge, text, _) in sums(level, seed) {
                assert!(seen.insert((bridge, text.clone())), "skill {level}: {text}");
            }
        }
    }
}

#[test]
fn different_games_have_different_sums() {
    for level in SKILLS {
        let texts = |seed| {
            sums(level, seed)
                .into_iter()
                .map(|s| s.1)
                .collect::<Vec<_>>()
        };
        assert_ne!(texts(1), texts(2));
    }
}

// --- stones and barbarians ----------------------------------------------------------------

#[test]
fn a_right_answer_lays_one_stone_and_a_wrong_one_lays_none() {
    for level in SKILLS {
        let mut world = World::new(level, 2);
        wait(&mut world);
        let gap = world.gap();
        let right = world.sum().answer;
        give(&mut world, right);
        assert_eq!(world.stones, 1);
        assert!(gap - world.gap() < 0.5);

        wait(&mut world);
        let gap = world.gap();
        err(&mut world);
        assert_eq!(world.stones, 1);
        let closer = gap - world.gap();
        assert!((0.99..1.5).contains(&closer), "skill {level}: {closer}");
    }
}

#[test]
fn a_missed_sum_is_answered_for_the_player_and_comes_back_on_the_same_bridge() {
    for level in SKILLS {
        for stones in [0, 4, 9] {
            let mut world = World::new(level, 5);
            wait(&mut world);
            while world.stones < stones {
                let right = world.sum().answer;
                give(&mut world, right);
                wait(&mut world);
            }
            let missed = world.sum().text.clone();
            err(&mut world);
            assert_eq!(world.phase, Phase::Showing);
            assert_eq!(world.sum().text, missed);

            wait(&mut world);
            let mut came_back = false;
            while world.bridge == 1 && world.phase == Phase::Asking {
                came_back |= world.sum().text == missed;
                let right = world.sum().answer;
                give(&mut world, right);
                wait(&mut world);
            }
            assert!(came_back, "skill {level}, after {stones}: {missed}");
        }
    }
}

#[test]
fn waiting_costs_nothing_at_skills_1_and_2_and_brings_them_closer_from_3() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        wait(&mut world);
        let gap = world.gap();
        for _ in 0..60 * 20 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.gap() < gap, level >= 3, "skill {level}");
        assert_eq!(world.phase, Phase::Asking, "20 seconds is not too long");
        for _ in 0..60 * 600 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.phase == Phase::Asking, level <= 2, "skill {level}");
    }
}

#[test]
fn when_the_barbarians_arrive_one_spare_is_lost_and_the_bridge_starts_again() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        wait(&mut world);
        let right = world.sum().answer;
        give(&mut world, right);
        wait(&mut world);
        let (spares, full) = (world.spares, World::new(level, 3).gap());
        assert!(spares > 0);
        let mut raided = 0;
        for _ in 0..30 {
            err(&mut world);
            wait(&mut world);
            let events = world.take_events();
            raided += events
                .iter()
                .filter(|event| matches!(event, Event::Raided))
                .count();
            if raided > 0 {
                break;
            }
            assert_eq!(world.stones, 1);
        }
        assert_eq!((raided, world.spares), (1, spares - 1));
        assert_eq!((world.bridge, world.stones), (1, 0));
        assert!((world.gap() - full).abs() < 0.1);
    }
}

#[test]
fn the_game_is_lost_when_no_spare_is_left() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        wait(&mut world);
        while !world.is_finished() {
            assert!(world.time < LONGEST);
            err(&mut world);
            wait(&mut world);
        }
        assert_eq!(world.phase, Phase::Lost);
        assert_eq!(world.score, 0);
    }
}

#[test]
fn six_bridges_of_ten_stones_win() {
    assert_eq!((BRIDGES, STONES), (6, 10));
    for level in SKILLS {
        assert_eq!(sums(level, 4).len(), 60);
    }
    let mut built = 0;
    let world = play(Player::steady(1, 2), 1, 2, |_, events| {
        built += events
            .iter()
            .filter(|event| matches!(event, Event::BridgeBuilt { .. }))
            .count();
    });
    assert_eq!((world.phase, built), (Phase::Won, 6));
}

// --- the numerals -----------------------------------------------------------------------------

fn to_numeral(mut value: u32) -> String {
    let mut text = String::new();
    for (size, letters) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while value >= size {
            value -= size;
            text.push_str(letters);
        }
    }
    text
}

#[test]
fn three_right_numerals_follow_each_bridge() {
    assert_eq!(NUMERALS, 3);
    let mut most = [0; 6];
    for level in SKILLS {
        for seed in 1..=20 {
            let mut world = World::new(level, seed);
            let mut asked = 0;
            wait(&mut world);
            while !world.is_finished() {
                if world.phase == Phase::Bonus {
                    let numeral = world.numeral().unwrap().clone();
                    assert_eq!(numeral.text, to_numeral(numeral.value));
                    most[usize::from(level)] = most[usize::from(level)].max(numeral.value);
                    asked += 1;
                    give(&mut world, numeral.value);
                } else {
                    let right = world.sum().answer;
                    give(&mut world, right);
                }
                wait(&mut world);
            }
            assert_eq!(asked, BRIDGES * NUMERALS);
        }
    }
    assert!(most[1] <= 10, "{most:?}");
    assert!(most[5] > 2026 && most[5] < 4000, "{most:?}");
}

#[test]
fn a_mistake_in_the_bonus_costs_nothing_and_a_right_answer_pays() {
    for level in SKILLS {
        let mut world = World::new(level, 6);
        wait(&mut world);
        while world.phase != Phase::Bonus {
            let right = world.sum().answer;
            give(&mut world, right);
            wait(&mut world);
        }
        let before = (world.score, world.spares);
        let value = world.numeral().unwrap().value;
        // Waiting costs nothing either.
        for _ in 0..60 * 300 {
            world.step(&Input::default(), DT);
        }
        give(&mut world, if value == 3 { 2 } else { 3 });
        wait(&mut world);
        assert_eq!((world.score, world.spares), before);
        assert_eq!(world.phase, Phase::Bonus);

        let value = world.numeral().unwrap().value;
        give(&mut world, value);
        assert!(world.score > before.0);
    }
}

// --- typing --------------------------------------------------------------------------------------

#[test]
fn a_number_is_typed_mended_and_sent_only_with_enter() {
    let mut world = World::new(1, 1);
    wait(&mut world);
    let events = |world: &mut World| world.take_events().len();
    events(&mut world);
    // Nothing typed is no answer.
    world.step(&ENTER, DT);
    assert_eq!((world.phase, world.stones), (Phase::Asking, 0));

    world.step(&digit(9), DT);
    world.step(&digit(9), DT);
    assert_eq!(world.typed(), "99");
    let rub = Input {
        rub: true,
        ..Input::default()
    };
    world.step(&rub, DT);
    world.step(&rub, DT);
    world.step(&rub, DT);
    assert_eq!(world.typed(), "");
    assert_eq!(world.phase, Phase::Asking);
    let right = world.sum().answer;
    give(&mut world, right);
    assert_eq!(world.stones, 1);

    // More digits than any answer has are not taken.
    wait(&mut world);
    for _ in 0..20 {
        world.step(&digit(7), DT);
    }
    assert!(world.typed().len() <= 4);
    world.step(&digit(77), DT);
}

// --- who can finish --------------------------------------------------------------------------------

#[test]
fn a_steady_player_can_finish_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                play(Player::steady(level, seed), level, seed, |_, _| {}).phase == Phase::Won
            })
            .count();
        assert!(won >= 7, "skill {level}: {won} of 12");
    }
}

#[test]
fn a_clumsy_player_finishes_skill_1() {
    let won = (1..=12)
        .filter(|&seed| play(Player::clumsy(seed), 1, seed, |_, _| {}).phase == Phase::Won)
        .count();
    assert!(won >= 9, "{won} of 12");
}

#[test]
fn giving_the_same_answer_every_time_never_wins_or_pays() {
    for level in SKILLS {
        for answer in [0, 1, 5, 7, 10, 12, 77] {
            for seed in 1..=4 {
                let mut world = World::new(level, seed);
                wait(&mut world);
                while !world.is_finished() {
                    give(&mut world, answer);
                    wait(&mut world);
                }
                assert_eq!(world.phase, Phase::Lost);
                let fair = play(Player::steady(level, seed), level, seed, |_, _| {}).score;
                assert!(world.score * 4 < fair, "skill {level}: {answer}");
            }
        }
    }
}
