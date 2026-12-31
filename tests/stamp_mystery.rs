//! The Stamp Mystery's working parts: the tables, making a page and the code-made players.

use std::collections::HashSet;
use std::time::Instant;

use retro2d::shared::random::Random;
use retro2d::stamp_mystery::autopilot::Player;
use retro2d::stamp_mystery::facts::{self, Clue};
use retro2d::stamp_mystery::{Album, Event, Input, LETTERS, Phase, World, map};

const DT: f32 = 1.0 / 60.0;

fn id(code: &str) -> usize {
    facts::by_code(code).unwrap_or_else(|| panic!("no {code}"))
}

fn reading(level: u8, seed: u64, letter: usize, album: Album) -> World {
    let mut world = World::with_album(level, seed, letter, album);
    while world.phase == Phase::Arriving {
        world.step(&Input::default(), DT);
    }
    world
}

/// An unknown code in a list would be left out without a word.
#[test]
fn every_line_and_every_code_of_the_tables_is_used() {
    let lines = |table: &'static str| table.lines().filter(|line| !line.starts_with('#'));
    let countries = include_str!("../src/stamp_mystery/facts/countries.tsv");
    let clues = include_str!("../src/stamp_mystery/facts/clues.tsv");
    assert_eq!(lines(countries).count(), facts::countries().len());
    assert_eq!(lines(clues).count(), facts::countries().len() * 3);
    let places: HashSet<_> = lines(clues)
        .map(|line| line.split('\t').take(2).collect::<Vec<_>>())
        .collect();
    assert_eq!(places.len(), facts::countries().len() * 3);
    let lists = lines(countries).map(|line| line.split('\t').nth(5));
    for list in lists.chain(lines(clues).map(|line| line.split('\t').nth(6))) {
        for code in list.unwrap().split_whitespace() {
            id(code);
        }
    }
}

#[test]
fn clues_read_well() {
    assert_eq!(
        facts::text(Clue::Capital, id("AU")),
        "Its capital city is Canberra."
    );
    assert_eq!(
        facts::text(Clue::Capital, id("MX")),
        "Its capital city has the same name as the country in it."
    );
    assert_eq!(
        facts::text(Clue::Capital, id("BO")),
        "Its capitals are Sucre and La Paz."
    );
    assert_eq!(
        facts::text(Clue::Neighbours, id("CA")),
        "Its neighbours are the United States and Denmark."
    );
    assert_eq!(
        facts::text(Clue::Capital, id("US")),
        "Its capital city is Washington, D.C."
    );
    assert_eq!(
        facts::text(Clue::Continent, id("TR")),
        "It lies in both Asia and Europe."
    );
}

#[test]
fn a_clue_that_two_countries_share_fits_both() {
    let fits = |clue, a, b| facts::fits(clue, id(a), id(b));
    assert!(fits(Clue::Capital, "MX", "KW") && !fits(Clue::Capital, "FR", "DE"));
    // One lies in two seas, and the other in one of them.
    assert!(fits(Clue::Neighbours, "AG", "JM") && !fits(Clue::Neighbours, "JM", "MT"));
}

#[test]
fn flags_that_cannot_be_told_apart_are_never_the_clue_that_decides() {
    assert!(facts::fits(Clue::Flag, id("TD"), id("RO")));
    assert!(!facts::fits(Clue::Flag, id("TD"), id("ML")));
    // They do meet at the highest skill, where the flag is then left out.
    let met = (0..4_000).any(|seed| {
        let world = World::new(5, seed);
        let twins = [id("TD"), id("RO")];
        let both = twins.iter().all(|twin| world.page.contains(twin));
        let asked = twins.contains(&world.secret);
        if both && asked {
            assert!(!world.clues.contains(&Clue::Flag));
        }
        both && asked
    });
    assert!(met);
}

#[test]
fn pages_get_harder_to_tell_apart_with_skill() {
    let kin = |level: u8| -> f32 {
        let shares = (0..200).map(|seed| {
            let world = World::new(level, seed);
            let continent = |&&c: &&usize| facts::fits(Clue::Continent, world.secret, c);
            world.page.iter().filter(continent).count() as f32 / world.page.len() as f32
        });
        shares.sum::<f32>() / 200.0
    };
    assert!(kin(5) > kin(1) && kin(5) > 0.5);
}

#[test]
fn missing_stamps_come_more_often() {
    let mut album = Album::default();
    let missing = id("FR");
    let pool = facts::countries().iter().enumerate();
    for (i, _) in pool.filter(|&(i, country)| country.level == 1 && i != missing) {
        album.add(i);
    }
    let hits =
        (0..200).filter(|&seed| World::with_album(1, seed, 1, album.clone()).secret == missing);
    assert!((130..=175).contains(&hits.count()));
}

/// A person who plays on fills the album in tens of games, not hundreds.
#[test]
fn the_album_can_be_filled() {
    let mut album = Album::default();
    let mut games = 0;
    while !album.is_full() {
        games += 1;
        assert!(games <= 60, "{} stamps after 60 games", album.count());
        let mut world = World::with_album(5, games, 1, album);
        while world.phase != Phase::Won {
            let input = Input {
                answer: (world.phase == Phase::Reading).then_some(world.secret),
                next: true,
                ..Input::default()
            };
            world.step(&input, 0.5);
        }
        album = world.album;
    }
}

#[test]
fn a_swapped_letter_is_answered_on_the_map() {
    let mut world = reading(3, 4, 3, Album::default());
    assert!(world.is_swapped() && world.page.is_empty() && world.shown == 0);
    let chart = map::best_chart(world.secret);
    let at = map::pin(chart, world.secret).unwrap();
    world.take_events();
    world.step(
        &Input {
            answer: map::pick(chart, at),
            ..Input::default()
        },
        DT,
    );
    let points = world.score;
    assert_eq!(world.take_events(), [Event::Solved { points, new: true }]);
}

#[test]
fn nothing_that_is_pressed_breaks_the_game() {
    for seed in 0..40 {
        let mut random = Random::new(seed);
        let mut world = World::new(1 + (seed % 5) as u8, seed);
        for _ in 0..4_000 {
            let any = (random.unit() * 260.0) as usize;
            let input = Input {
                answer: (random.unit() < 0.02).then_some(any),
                more: random.unit() < 0.05,
                next: random.unit() < 0.2,
            };
            world.step(&input, 0.1);
            assert!(world.shown <= world.clues.len() && world.number <= LETTERS && world.pads <= 3);
        }
    }
}

/// How hard it is. A steady player always finishes, and a small child only at the easier skills.
#[test]
fn skill_levels_are_as_hard_as_they_should_be() {
    let finishes = |level: u8, player: fn(u8, u64) -> Player| {
        let games = (0..40).filter(|&seed| {
            let player = player(level, seed);
            let mut world = World::new(level, seed);
            while !world.is_finished() {
                let input = player.decide(&world);
                world.step(&input, DT);
            }
            world.phase == Phase::Won
        });
        games.count()
    };
    for level in 1..=5 {
        assert!(finishes(level, Player::steady) >= 39, "skill {level}");
        assert_eq!(finishes(level, |_, seed| Player::hopeless(seed)), 0);
    }
    assert!(finishes(1, |_, seed| Player::clumsy(seed)) >= 34);
}

#[test]
fn a_page_is_made_in_no_time() {
    World::new(5, 0);
    let start = Instant::now();
    for seed in 0..100 {
        World::new(5, seed);
    }
    let each = start.elapsed().as_secs_f32() / 100.0;
    assert!(each < 0.02, "{each} seconds");
}

#[test]
fn an_album_full_of_rubbish_keeps_its_stamps_and_one_that_cannot_be_read_is_put_aside() {
    let folder = std::env::temp_dir().join(format!("stamp-mystery-bad-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("album.txt");
    std::fs::write(&file, "FR\n".repeat(2_000) + "??\n" + "JP\n").unwrap();
    let mut album = Album::load(&file);
    assert_eq!(album.count(), 2);

    // A folder in its place cannot be read as a file.
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    assert_eq!(Album::load(&file).count(), 0);
    album.add(0);
    album.save(&file).unwrap();
    assert_eq!(Album::load(&file), album);
    assert!(folder.join("album.bad").exists());
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_page_cannot_be_skipped_before_its_button_shows() {
    let mut world = reading(1, 1, 1, Album::default());
    world.step(
        &Input {
            answer: Some(world.secret),
            ..Input::default()
        },
        DT,
    );
    let next = Input {
        next: true,
        ..Input::default()
    };
    for _ in 0..(1.1 / DT) as usize {
        world.step(&next, DT);
        assert_eq!(world.phase, Phase::Solved);
    }
}

#[test]
fn singapores_sea_is_the_philippines_too() {
    let [singapore, philippines] = ["SG", "PH"].map(|code| facts::by_code(code).unwrap());
    assert!(facts::fits(Clue::Neighbours, singapore, philippines));
}
