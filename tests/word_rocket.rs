//! The rules of Word Rocket: edge cases, and whole games by players of several kinds.

use retro2d::shared::random::Random;
use retro2d::word_rocket::words::{self, Clue};
use retro2d::word_rocket::{Event, Input, LAUNCH_TIME, Mark, Phase, SCRUB_TIME, TRIPS, World};
use retro2d::word_rocket_view::pictures;

const DT: f32 = 1.0 / 60.0;

/// The longest a game may take, in steps.
const LONGEST: u32 = 60 * 60 * 20;

fn press(world: &mut World, letter: u8) -> Vec<Event> {
    let input = Input {
        guess: Some(letter),
        ..Input::default()
    };
    world.step(&input, DT);
    world.take_events()
}

fn fresh(world: &World, right: bool) -> u8 {
    (b'A'..=b'Z')
        .find(|&l| world.mark(l) == Mark::Fresh && world.word().contains(char::from(l)) == right)
        .expect("such a letter is left")
}

/// Plays a whole game. `player` is asked at every step. Returns the world and the seconds.
fn play(level: u8, seed: u64, mut player: impl FnMut(&World) -> Input) -> (World, f32) {
    let mut world = World::new(level, seed);
    for step in 0..LONGEST {
        if world.is_finished() {
            return (world, step as f32 * DT);
        }
        let input = player(&world);
        world.step(&input, DT);
    }
    panic!("skill {level}, seed {seed}: the game never ended");
}

#[test]
fn a_steady_player_wins_at_every_skill() {
    for level in 1..=5 {
        for seed in 0..40 {
            let (world, seconds) = play(level, seed, |world| world.autopilot());
            assert_eq!(world.phase, Phase::Won, "skill {level}, seed {seed}");
            assert_eq!(world.launches, TRIPS);
            assert!(seconds < 480.0, "skill {level}: {seconds} s");
        }
    }
}

/// A small child who looks at the picture but is right only one time in three.
#[test]
fn a_clumsy_player_still_gets_home_at_the_easiest_skill() {
    let mut won = 0;
    for seed in 0..60 {
        let mut dice = Random::new(seed ^ 77);
        let (world, _) = play(1, seed, |world| {
            if world.phase != Phase::Guessing || world.since_guess < 3.0 {
                return Input::default();
            }
            let right = dice.unit() < 0.33;
            Input {
                guess: Some(fresh(world, right)),
                ..Input::default()
            }
        });
        won += u32::from(world.phase == Phase::Won);
    }
    println!("clumsy at skill 1: {won} of 60");
    assert!(won >= 57, "{won} of 60");
}

/// Someone who has read the clue but does not know this list of words: half the letters
/// come from thinking of words that fit, and half are just common ones.
#[test]
fn an_ordinary_player_wins_less_often_as_the_skill_rises() {
    let rate = |level| {
        let games = (0..100).filter(|&seed| {
            let mut dice = Random::new(seed ^ 5);
            let (world, _) = play(level, seed, |world| {
                if world.phase != Phase::Guessing || world.since < 2.0 || world.since_guess < 2.0 {
                    return Input::default();
                }
                let common = b"ETAOINSRHLDCUMFPGWYBVKXJQZ";
                let common = common.iter().find(|&&l| world.mark(l) == Mark::Fresh);
                Input {
                    guess: if dice.unit() < 0.5 {
                        common.copied()
                    } else {
                        world.autopilot().guess
                    },
                    ..Input::default()
                }
            });
            world.phase == Phase::Won
        });
        games.count()
    };
    let rates: Vec<usize> = (1..=5).map(rate).collect();
    println!("an ordinary player, wins of 100 by skill: {rates:?}");
    assert!(rates[0] >= 95 && rates[1] >= 90, "{rates:?}");
    assert!(rates[4] < rates[1], "skill 5 is dull: {rates:?}");
    assert!(rates[4] > 20, "skill 5 is hopeless: {rates:?}");
}

#[test]
fn the_picture_gives_a_child_every_word_it_needs() {
    for word in words::of(1) {
        assert_eq!(word.clue, Clue::Picture);
        assert!(pictures::drawing(word.text).is_some(), "{}", word.text);
    }
    assert!(pictures::drawing("XYLOPHONE").is_none());
}

#[test]
fn words_fit_their_skill_and_their_tiles() {
    for (level, range) in [(1, 3..=4), (2, 4..=5), (3, 5..=7), (4, 6..=9), (5, 6..=11)] {
        for word in words::of(level) {
            assert!(range.contains(&word.text.len()), "{level}: {}", word.text);
        }
    }
}

#[test]
fn a_game_can_never_run_out_of_words() {
    for level in 1..=5 {
        let most = TRIPS + World::new(level, 1).chances as usize + 1;
        assert!(words::of(level).count() >= most);
    }
}

#[test]
fn a_skill_out_of_range_is_brought_into_it() {
    assert_eq!(World::new(0, 1).skill.level, 1);
    assert_eq!(World::new(99, 1).skill.level, 5);
}

#[test]
fn anything_but_a_capital_letter_is_ignored() {
    let mut world = World::new(2, 1);
    world.take_events();
    for odd in [0, b' ', b'a', b'@', b'[', 255] {
        assert!(press(&mut world, odd).is_empty());
        assert_eq!(world.mark(odd), Mark::Fresh);
    }
    assert_eq!(world.left, world.skill.countdown);
}

#[test]
fn letters_typed_during_a_launch_do_nothing() {
    let mut world = World::new(1, 1);
    while world.phase == Phase::Guessing {
        let letter = fresh(&world, true);
        press(&mut world, letter);
    }
    world.take_events();
    let score = world.score;
    for letter in b'A'..=b'Z' {
        assert!(press(&mut world, letter).is_empty());
    }
    assert_eq!((world.score, world.phase), (score, Phase::Launching));
}

#[test]
fn a_launch_can_be_hurried_but_not_missed_by_a_late_tap() {
    let hurry = Input {
        hurry: true,
        ..Input::default()
    };
    let mut world = World::new(1, 1);
    while world.phase == Phase::Guessing {
        let letter = fresh(&world, true);
        press(&mut world, letter);
    }
    world.step(&hurry, DT);
    assert_eq!(world.phase, Phase::Launching);
    for _ in 0..120 {
        world.step(&Input::default(), DT);
    }
    world.step(&hurry, DT);
    assert_eq!((world.phase, world.launches), (Phase::Guessing, 1));
}

#[test]
fn a_launch_and_the_rain_end_by_themselves() {
    for (right, seconds) in [(true, LAUNCH_TIME), (false, SCRUB_TIME)] {
        let mut world = World::new(4, 1);
        while world.phase == Phase::Guessing {
            let letter = fresh(&world, right);
            press(&mut world, letter);
        }
        let mut steps = 0;
        while world.phase != Phase::Guessing {
            world.step(&Input::default(), DT);
            steps += 1;
            assert!(steps < 60 * 20);
        }
        assert!((steps as f32 * DT - seconds).abs() < 0.1);
    }
}

#[test]
fn a_wrong_letter_breaks_the_run_and_a_new_word_does_not() {
    let mut world = World::new(5, 2);
    while world.phase == Phase::Guessing {
        let letter = fresh(&world, true);
        press(&mut world, letter);
    }
    let run = world.run;
    assert!(run > 1);
    for _ in 0..600 {
        world.step(&Input::default(), DT);
    }
    assert_eq!(world.run, run);
    let letter = fresh(&world, false);
    press(&mut world, letter);
    assert_eq!((world.run, world.tally.best_run), (0, run));
}

#[test]
fn hints_come_as_often_as_they_are_needed_and_never_take_a_right_letter() {
    let mut world = World::new(1, 4);
    let mut hints = 0;
    while world.phase == Phase::Guessing {
        let letter = fresh(&world, false);
        for event in press(&mut world, letter) {
            if let Event::Hint(letters) = event {
                hints += 1;
                for letter in letters {
                    assert!(!world.word().contains(char::from(letter)));
                }
            }
        }
    }
    assert!(hints >= 3, "{hints}");
}

#[test]
fn the_clever_skills_give_no_hints() {
    for level in [4, 5] {
        let mut world = World::new(level, 1);
        while world.phase == Phase::Guessing {
            let letter = fresh(&world, false);
            let events = press(&mut world, letter);
            assert!(!events.iter().any(|e| matches!(e, Event::Hint(_))));
        }
    }
}
