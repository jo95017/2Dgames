//! What the player asked for: guess the word, build the rocket, and nobody comes to harm.

use std::collections::HashSet;

use retro2d::word_rocket::words::{self, Clue};
use retro2d::word_rocket::{Event, Input, Mark, Phase, World};
use retro2d::word_rocket_view::pictures;

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

fn guess(world: &mut World, letter: u8) -> Vec<Event> {
    let input = Input {
        guess: Some(letter),
        ..Input::default()
    };
    world.step(&input, DT);
    world.take_events()
}

/// A letter the player has not tried that is, or is not, in the word.
fn untried(world: &World, right: bool) -> u8 {
    (b'A'..=b'Z')
        .find(|&l| world.mark(l) == Mark::Fresh && world.word().contains(char::from(l)) == right)
        .expect("such a letter is left")
}

fn solve(world: &mut World) {
    while world.phase == Phase::Guessing {
        let letter = untried(world, true);
        guess(world, letter);
    }
}

fn fail(world: &mut World) {
    while world.phase == Phase::Guessing {
        let letter = untried(world, false);
        guess(world, letter);
    }
}

/// Waits for the launch, or the rain, to be over.
fn wait(world: &mut World) {
    for _ in 0..3_600 {
        if matches!(world.phase, Phase::Guessing | Phase::Won | Phase::Over) {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("nothing happened for a minute");
}

// --- guessing --------------------------------------------------------------------

#[test]
fn a_right_letter_shows_every_place_it_has_and_builds_the_rocket() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        let (built, left) = (world.built(), world.left);
        let letter = untried(&world, true);
        guess(&mut world, letter);

        for (i, l) in world.word().bytes().enumerate() {
            assert!(l != letter || world.shows(i), "skill {level}");
        }
        assert!(world.built() > built, "skill {level}: nothing was built");
        assert_eq!(world.left, left, "skill {level}: a right letter cost time");
    }
}

#[test]
fn a_wrong_letter_takes_one_from_the_countdown_and_leaves_the_rocket_alone() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        let (built, left) = (world.built(), world.left);
        let letter = untried(&world, false);
        guess(&mut world, letter);
        assert_eq!(world.left, left - 1);
        assert_eq!(world.built(), built);
        assert_eq!(world.mark(letter), Mark::Wrong);
    }
}

#[test]
fn pressing_a_used_letter_again_costs_nothing() {
    let mut world = World::new(3, 1);
    for right in [true, false] {
        let letter = untried(&world, right);
        guess(&mut world, letter);
        let (left, score) = (world.left, world.score);
        guess(&mut world, letter);
        assert_eq!((world.left, world.score), (left, score));
    }
}

#[test]
fn finding_the_whole_word_launches_the_rocket_to_the_next_world() {
    let mut world = World::new(1, 1);
    let from = world.launches;
    solve(&mut world);
    assert_eq!(world.phase, Phase::Launching);
    assert_eq!(world.built(), 1.0);
    wait(&mut world);
    assert_eq!(world.launches, from + 1);
    assert_eq!(world.phase, Phase::Guessing);
}

#[test]
fn running_out_of_countdown_puts_the_launch_off_and_shows_the_word() {
    let mut world = World::new(1, 1);
    let (launches, chances) = (world.launches, world.chances);
    let word = world.word();
    fail(&mut world);
    assert_eq!(world.phase, Phase::Scrubbed);
    assert_eq!(world.word(), word, "the word must stay up to be read");
    assert!((0..word.len()).all(|i| world.shows(i)));
    assert_eq!(world.chances, chances - 1);

    wait(&mut world);
    assert_eq!(world.launches, launches, "the same world is tried again");
    assert_ne!(world.word(), word, "with a new word");
}

// --- the journey -----------------------------------------------------------------

#[test]
fn a_journey_is_six_to_eight_launches_and_then_it_is_won() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        let mut launches = 0;
        while world.phase == Phase::Guessing {
            solve(&mut world);
            launches += 1;
            wait(&mut world);
        }
        assert_eq!(world.phase, Phase::Won);
        assert!((6..=8).contains(&launches), "{launches} launches");
    }
}

#[test]
fn the_game_ends_only_when_every_spare_launch_is_used() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        let spare = world.chances;
        assert!((2..=5).contains(&spare), "{spare} is not a few");
        let mut failures = 0;
        while world.phase == Phase::Guessing {
            fail(&mut world);
            failures += 1;
            wait(&mut world);
        }
        assert_eq!(world.phase, Phase::Over);
        assert_eq!(failures, spare + 1);
    }
}

#[test]
fn no_word_comes_twice_in_a_game() {
    for level in SKILLS {
        for seed in 0..20 {
            let mut world = World::new(level, seed);
            let mut seen = HashSet::new();
            // Some launches are put off, so that a game is as long as it can be.
            while world.phase == Phase::Guessing {
                assert!(seen.insert(world.word()), "{} came twice", world.word());
                if world.chances > 0 {
                    fail(&mut world);
                } else {
                    solve(&mut world);
                }
                wait(&mut world);
            }
        }
    }
}

#[test]
fn the_seed_picks_the_words() {
    let first = |seed| World::new(3, seed).word();
    assert_eq!(first(5), first(5));
    assert!((0..20).map(first).collect::<HashSet<_>>().len() > 10);
}

#[test]
fn letters_runs_and_countdown_left_over_all_score() {
    // The second right letter in a row is worth more than the first.
    let mut world = World::new(5, 1);
    let mut gains = Vec::new();
    for _ in 0..2 {
        let before = world.score;
        let letter = untried(&world, true);
        guess(&mut world, letter);
        gains.push(world.score - before);
    }
    assert!(gains[0] > 0 && gains[1] > gains[0], "{gains:?}");

    // A launch with more countdown left is worth more.
    let launch = |mistakes: u32| {
        let mut world = World::new(5, 1);
        for _ in 0..mistakes {
            let letter = untried(&world, false);
            guess(&mut world, letter);
        }
        solve(&mut world);
        world.score
    };
    assert!(launch(0) > launch(2));
}

// --- for everyone ----------------------------------------------------------------

#[test]
fn the_easiest_skill_is_the_gentlest() {
    let easy = World::new(1, 1);
    let hard = World::new(5, 1);
    assert!(easy.left >= 8 && easy.left > hard.left);
    assert!(easy.shows(0), "the first letter is given");
    assert!(!hard.shows(0));
}

#[test]
fn two_wrong_letters_in_a_row_bring_a_hint_at_the_easiest_skill() {
    let mut world = World::new(1, 1);
    for _ in 0..2 {
        let letter = untried(&world, false);
        guess(&mut world, letter);
    }
    let faded: Vec<u8> = (b'A'..=b'Z')
        .filter(|&l| world.mark(l) == Mark::Faded)
        .collect();
    assert_eq!(faded.len(), 3);
    for letter in faded {
        assert!(!world.word().contains(char::from(letter)));
        let left = world.left;
        guess(&mut world, letter);
        assert_eq!(world.left, left, "a faded letter costs nothing");
    }
}

#[test]
fn words_grow_longer_with_skill() {
    let average = |level| {
        let words: Vec<_> = words::of(level).collect();
        words.iter().map(|w| w.text.len()).sum::<usize>() as f32 / words.len() as f32
    };
    for level in 1..5 {
        assert!(average(level + 1) > average(level) + 0.5, "skill {level}");
    }
    assert!(words::of(1).all(|w| (3..=4).contains(&w.text.len())));
}

#[test]
fn every_skill_has_forty_words_or_more_and_none_twice() {
    for level in SKILLS {
        let words: Vec<&str> = words::of(level).map(|w| w.text).collect();
        let distinct: HashSet<_> = words.iter().collect();
        assert!(words.len() >= 40, "skill {level}: {}", words.len());
        assert_eq!(distinct.len(), words.len(), "skill {level}");
    }
}

#[test]
fn words_use_only_the_letters_a_to_z() {
    for level in SKILLS {
        for word in words::of(level) {
            assert!(
                word.text.bytes().all(|l| l.is_ascii_uppercase()),
                "{}",
                word.text
            );
        }
    }
}

#[test]
fn every_word_has_a_clue_and_the_easiest_have_pictures() {
    for level in SKILLS {
        for word in words::of(level) {
            match word.clue {
                Clue::Picture => assert!(
                    pictures::drawing(word.text).is_some(),
                    "{} has no picture",
                    word.text
                ),
                Clue::Kind(kind) => assert!(level > 1 && !kind.is_empty(), "{}", word.text),
            }
        }
    }
}
