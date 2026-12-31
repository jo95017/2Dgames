//! Legion Bridge's rules, beyond what the acceptance tests promise.

use retro2d::legion_bridge::autopilot::Player;
use retro2d::legion_bridge::{Input, Numeral, Phase, STONES, Sum, World};
use retro2d::shared::lettering::{Lettering, Style};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

fn send(world: &mut World, answer: u32) {
    while !matches!(world.phase, Phase::Asking | Phase::Bonus) {
        world.step(&Input::default(), DT);
    }
    for byte in answer.to_string().bytes() {
        let input = Input {
            digit: Some(byte - b'0'),
            ..Input::default()
        };
        world.step(&input, DT);
    }
    let enter = Input {
        enter: true,
        ..Input::default()
    };
    world.step(&enter, DT);
}

#[test]
fn numerals_are_written_as_the_romans_would() {
    for (value, text) in [
        (4, "IV"),
        (9, "IX"),
        (14, "XIV"),
        (40, "XL"),
        (99, "XCIX"),
        (444, "CDXLIV"),
        (1_066, "MLXVI"),
        (2_026, "MMXXVI"),
    ] {
        assert_eq!(Numeral::new(value).text, text);
    }
}

#[test]
fn every_kind_of_sum_comes_up_and_no_two_hundred_are_much_alike() {
    for level in 1..=5 {
        let mut random = Random::new(3);
        let mut texts: Vec<String> = (0..200)
            .map(|_| Sum::draw(level, &mut random).text)
            .collect();
        texts.sort();
        texts.dedup();
        // Skill 1 has only 90 sums in all.
        assert!(texts.len() > if level == 1 { 60 } else { 90 }, "{level}");
    }
}

#[test]
fn the_lettering_has_every_sign_a_sum_uses() {
    let letters = Lettering::new();
    let style = Style::new(50.0, macroquad::prelude::WHITE);
    let space = letters.width("  ", &style);
    for sign in ["+", "-", "×", "÷", "=", "?"] {
        let wide = letters.width(&format!("{sign} "), &style);
        assert!((wide - space).abs() > 1.0, "{sign} is written as a space");
    }
}

#[test]
fn two_sums_missed_near_the_end_both_come_back_before_the_bridge_is_done() {
    for seed in 1..=20 {
        let mut world = World::new(4, seed);
        while world.stones < STONES - 2 {
            let right = world.sum().answer;
            send(&mut world, right);
        }
        let mut missed = Vec::new();
        for _ in 0..2 {
            while world.phase != Phase::Asking {
                world.step(&Input::default(), DT);
            }
            missed.push(world.sum().text.clone());
            send(&mut world, 9_999);
        }
        let mut returned = Vec::new();
        while world.stones < STONES {
            while world.phase != Phase::Asking {
                world.step(&Input::default(), DT);
            }
            returned.push(world.sum().text.clone());
            let right = world.sum().answer;
            send(&mut world, right);
        }
        for text in missed {
            assert!(
                returned.contains(&text),
                "seed {seed}: {text} never came back"
            );
        }
    }
}

#[test]
fn a_longer_run_and_a_safer_bridge_pay_more() {
    let score = |mistakes: u32| {
        let mut world = World::new(1, 4);
        for _ in 0..mistakes {
            send(&mut world, 9_999);
        }
        while world.stones < STONES {
            while world.phase != Phase::Asking {
                world.step(&Input::default(), DT);
            }
            let right = world.sum().answer;
            send(&mut world, right);
        }
        world.score
    };
    assert!(score(0) > score(1) && score(1) > score(3));
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let play = || {
        let player = Player::steady(5, 9);
        let mut world = World::new(5, 9);
        while !world.is_finished() {
            let input = player.decide(&world);
            world.step(&input, DT);
        }
        (world.score, world.time, world.right)
    };
    assert_eq!(play(), play());
}

/// Plays on with right answers only, but first loses `lunches` at the last stone of a bridge.
fn score_after_losing(level: u8, seed: u64, lunches: u32) -> u32 {
    let mut world = World::new(level, seed);
    let spares = world.spares;
    let player = Player::steady(level, seed);
    while !world.is_finished() {
        let lost = spares - world.spares;
        if world.phase == Phase::Asking && world.stones == STONES - 1 && lost < lunches {
            send(&mut world, 9_999);
        } else if world.phase == Phase::Asking {
            let right = world.sum().answer;
            send(&mut world, right);
        } else {
            let input = player.decide(&world);
            world.step(&input, DT);
        }
    }
    assert_eq!(world.phase, Phase::Won, "skill {level}, seed {seed}");
    world.score
}

#[test]
fn losing_lunches_on_purpose_never_scores_more() {
    for level in 1..=5 {
        let spares = World::new(level, 1).spares;
        for seed in 1..=4 {
            let scores: Vec<u32> = (0..=spares)
                .map(|lunches| score_after_losing(level, seed, lunches))
                .collect();
            assert!(
                scores.windows(2).all(|pair| pair[0] > pair[1]),
                "skill {level}, seed {seed}: {scores:?}"
            );
        }
    }
}

#[test]
fn a_raid_takes_back_the_stones_points_unless_it_ends_the_game() {
    let mut world = World::new(1, 3);
    loop {
        while world.phase != Phase::Asking {
            world.step(&Input::default(), DT);
        }
        assert_eq!((world.stones, world.score), (0, 0));
        let right = world.sum().answer;
        send(&mut world, right);
        let earned = world.score;
        assert!(earned > 0);

        let last = world.spares == 0;
        while world.phase != Phase::Raid {
            if world.phase == Phase::Asking {
                send(&mut world, 9_999);
            } else {
                world.step(&Input::default(), DT);
            }
        }
        assert_eq!(world.score, if last { earned } else { 0 });
        if last {
            break;
        }
    }
}
