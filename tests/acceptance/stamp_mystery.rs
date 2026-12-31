//! What the player asked for in The Stamp Mystery.
//!
//! The figures here are the promises. How large a page is and which countries come at which
//! skill are settings, in `skill.rs` and in the tables of facts.

use std::collections::HashSet;
use std::fs;

use macroquad::math::vec2;
use retro2d::stamp_mystery::autopilot::Player;
use retro2d::stamp_mystery::facts::{self, Clue};
use retro2d::stamp_mystery::{Album, Input, LETTERS, Phase, World, map};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 7_200.0;
const COUNTRIES: usize = 195;
const PADS: u32 = 3;
/// In these the country is named, and the player finds it on the map.
const SWAPPED: [usize; 2] = [3, 6];
/// What a letter can have, in the order in which it turns up.
const CLUES: [Clue; 6] = [
    Clue::Taste,
    Clue::Landmark,
    Clue::Neighbours,
    Clue::Capital,
    Clue::Flag,
    Clue::Shape,
];
/// How far from its pin a country can still be pointed at, on a map 1000 wide.
const REACH: f32 = 8.0;

fn answer(country: usize) -> Input {
    Input {
        answer: Some(country),
        ..Input::default()
    }
}

fn more() -> Input {
    Input {
        more: true,
        ..Input::default()
    }
}

fn next() -> Input {
    Input {
        next: true,
        ..Input::default()
    }
}

/// Goes on, pressing nothing but "next", until the game has reached this phase.
fn until(world: &mut World, phase: Phase) {
    for _ in 0..60 * 60 {
        if world.phase == phase {
            return;
        }
        world.step(&next(), DT);
    }
    panic!("stuck at {:?}, waiting for {phase:?}", world.phase);
}

fn ready(level: u8, seed: u64, letter: usize) -> World {
    let mut world = World::at_letter(level, seed, letter);
    until(&mut world, Phase::Reading);
    world.take_events();
    world
}

/// A country that is not the answer, and has not been tried.
fn mistake(world: &World) -> usize {
    if world.is_swapped() {
        let tried = |country: &usize| world.tried.contains(country);
        (0..COUNTRIES)
            .find(|country| *country != world.secret && !tried(country))
            .unwrap()
    } else {
        let mut page = world.page.iter().copied();
        page.find(|country| *country != world.secret && !world.tried.contains(country))
            .unwrap()
    }
}

fn play(mut world: World, mut decide: impl FnMut(&World) -> Input) -> World {
    while world.time < LONGEST && !world.is_finished() {
        let input = decide(&world);
        world.step(&input, DT);
        world.take_events();
    }
    world
}

// 1. A good player wins, a clumsy one wins at skill 1, and a lazy one never does.

#[test]
fn a_steady_player_finishes_every_skill() {
    for level in SKILLS {
        for seed in 1..=6 {
            let player = Player::steady(level, seed);
            let world = play(World::new(level, seed), |world| player.decide(world));
            assert_eq!(world.phase, Phase::Won, "skill {level}, seed {seed}");
            assert!(world.score > 0);
        }
    }
}

#[test]
fn a_small_child_finishes_skill_1() {
    let won = (1..=20).filter(|&seed| {
        let player = Player::clumsy(seed);
        play(World::new(1, seed), |world| player.decide(world)).phase == Phase::Won
    });
    assert!(won.count() >= 16);
}

#[test]
fn doing_nothing_or_one_thing_never_wins_or_piles_up_points() {
    let lazy: [fn(&World) -> Input; 5] = [
        |_| Input::default(),
        |_| next(),
        |_| more(),
        |world| answer(world.page.first().copied().unwrap_or(0)),
        |world| answer(world.page.last().copied().unwrap_or(0)),
    ];
    for level in SKILLS {
        for (way, idle) in lazy.iter().enumerate() {
            let (mut idle_score, mut good_score) = (0, 0);
            for seed in 1..=10 {
                let good = Player::steady(level, seed);
                good_score += play(World::new(level, seed), |world| good.decide(world)).score;
                let mut world = World::new(level, seed);
                // Ten minutes is long enough to show that it is stuck.
                while world.time < 600.0 && !world.is_finished() {
                    // With "next" pressed too, so that the game cannot merely wait.
                    let input = Input {
                        next: true,
                        ..idle(&world)
                    };
                    world.step(&input, DT);
                }
                assert_ne!(world.phase, Phase::Won, "skill {level}, way {way}");
                idle_score += world.score;
            }
            assert!(idle_score * 4 < good_score, "skill {level}, way {way}");
        }
    }
}

// 2. All 195 are there once, each with every kind of clue, and a source.

#[test]
fn there_are_195_countries_each_there_once() {
    let countries = facts::countries();
    assert_eq!(countries.len(), COUNTRIES);
    let names: HashSet<_> = countries.iter().map(|country| country.name).collect();
    let codes: HashSet<_> = countries.iter().map(|country| country.code).collect();
    assert_eq!((names.len(), codes.len()), (COUNTRIES, COUNTRIES));
    for name in ["Vatican City", "State of Palestine", "United Kingdom"] {
        let titled = |known: &&str| {
            known.trim_start_matches("State of ") == name.trim_start_matches("State of ")
        };
        assert!(names.iter().any(|known| titled(&known)), "no {name}");
    }
    for name in ["Taiwan", "Kosovo", "England", "Scotland", "Wales"] {
        assert!(!names.contains(name), "{name}");
    }
}

#[test]
fn every_country_has_every_kind_of_clue_with_its_source() {
    for (id, country) in facts::countries().iter().enumerate() {
        for clue in CLUES {
            let source = facts::source(clue, id);
            assert!(!source.article.is_empty(), "{}: {clue:?}", country.name);
            // The shapes and flags are pictures, and come from a named collection.
            if !matches!(clue, Clue::Flag | Clue::Shape) {
                assert!(source.revision > 0, "{}: {clue:?}", country.name);
            }
            let text = facts::text(clue, id);
            assert!(!text.is_empty(), "{}: {clue:?}", country.name);
            assert!(
                !text.to_lowercase().contains(&country.name.to_lowercase()),
                "{} is given away by {text:?}",
                country.name
            );
        }
    }
}

/// Facts that a child who knows countries would catch at once.
#[test]
fn the_choices_agreed_are_kept() {
    let id = |name: &str| {
        let found = facts::countries().iter().position(|c| c.name == name);
        found.unwrap_or_else(|| panic!("no {name}"))
    };
    let capital = |name: &str| facts::countries()[id(name)].capital;
    for city in ["Pretoria", "Cape Town", "Bloemfontein"] {
        assert!(capital("South Africa").contains(city), "{city}");
    }
    assert_eq!(capital("Australia"), "Canberra");
    for (name, both) in [
        ("Russia", ["Europe", "Asia"]),
        ("Turkey", ["Europe", "Asia"]),
        ("Egypt", ["Africa", "Asia"]),
    ] {
        for continent in both {
            let on = &facts::countries()[id(name)].continents;
            assert!(on.contains(&continent), "{name}: {continent}");
        }
    }
    // A border has two sides.
    for (a, country) in facts::countries().iter().enumerate() {
        for &b in &country.neighbours {
            assert!(facts::countries()[b].neighbours.contains(&a) && a != b);
        }
    }
}

// 3. The clues shown never fit two countries on the page.

#[test]
fn every_clue_fits_exactly_one_country_on_the_page() {
    for level in SKILLS {
        for seed in 1..=60 {
            for letter in (1..=LETTERS).filter(|letter| !SWAPPED.contains(letter)) {
                let world = ready(level, seed, letter);
                assert!(world.clues.len() >= 4, "too few clues");
                assert!(world.page.contains(&world.secret));
                for &clue in &world.clues {
                    let fits: Vec<_> = world
                        .page
                        .iter()
                        .filter(|&&country| facts::fits(clue, world.secret, country))
                        .collect();
                    assert_eq!(
                        fits,
                        [&world.secret],
                        "skill {level}, seed {seed}, {clue:?}"
                    );
                }
                let order: Vec<_> = CLUES
                    .into_iter()
                    .filter(|clue| world.clues.contains(clue))
                    .collect();
                assert_eq!(world.clues, order, "the clues come in their order");
            }
        }
    }
}

#[test]
fn a_page_has_4_to_16_different_countries_and_grows_with_skill() {
    let mut last = 0;
    for level in SKILLS {
        let count = ready(level, 1, 1).page.len();
        assert!((4..=16).contains(&count) && count > last, "skill {level}");
        last = count;
        for seed in 1..=20 {
            let page = ready(level, seed, 1).page;
            let different: HashSet<_> = page.iter().collect();
            assert_eq!((page.len(), different.len()), (count, count));
        }
    }
    assert_eq!((ready(1, 1, 1).page.len(), last), (4, 16));
}

// 4. A wrong answer costs exactly one ink pad and shows a clue. Fewer clues earn more.

#[test]
fn a_wrong_answer_costs_one_ink_pad_and_shows_the_next_clue() {
    for level in SKILLS {
        for letter in 1..=LETTERS {
            let mut world = ready(level, 3, letter);
            assert_eq!(world.pads, PADS);
            let shown = world.shown;
            let wrong = mistake(&world);
            world.step(&answer(wrong), DT);
            assert_eq!((world.pads, world.shown), (PADS - 1, shown + 1));
            // The same mistake is not paid for twice.
            world.step(&answer(wrong), DT);
            assert_eq!((world.pads, world.shown), (PADS - 1, shown + 1));
            assert_eq!((world.phase, world.score), (Phase::Reading, 0));
        }
    }
}

#[test]
fn asking_for_a_clue_costs_no_ink_pad_and_the_game_ends_with_the_last_one() {
    for level in SKILLS {
        for letter in [2, 3] {
            let mut world = ready(level, 4, letter);
            for _ in 0..10 {
                world.step(&more(), DT);
            }
            assert_eq!((world.pads, world.shown), (PADS, world.clues.len()));
            for left in (0..PADS).rev() {
                assert_eq!(world.phase, Phase::Reading);
                let wrong = mistake(&world);
                world.step(&answer(wrong), DT);
                assert_eq!(world.pads, left);
            }
            until(&mut world, Phase::Lost);
        }
    }
}

#[test]
fn fewer_clues_always_earn_more() {
    for level in SKILLS {
        for letter in 1..=LETTERS {
            let clues = ready(level, 5, letter).clues.len();
            let first = ready(level, 5, letter).shown;
            let earned: Vec<u32> = (first..=clues)
                .map(|shown| {
                    let mut world = ready(level, 5, letter);
                    while world.shown < shown {
                        world.step(&more(), DT);
                    }
                    world.step(&answer(world.secret), DT);
                    assert_eq!((world.phase, world.pads), (Phase::Solved, PADS));
                    world.score
                })
                .collect();
            assert!(earned.len() > 2, "there is little to choose between");
            assert!(earned.windows(2).all(|pair| pair[0] > pair[1]));
            assert!(earned.iter().all(|&points| points > 0));
        }
    }
}

// 5. The album keeps its stamps, and a damaged file does no harm.

#[test]
fn a_solved_letter_puts_its_stamp_in_the_album_and_it_stays() {
    let folder = std::env::temp_dir().join(format!("stamp-mystery-{}", std::process::id()));
    let file = folder.join("album.txt");
    assert_eq!(
        Album::load(&file).count(),
        0,
        "a missing file is an empty album"
    );

    let mut kept = HashSet::new();
    for letter in 1..=LETTERS {
        let mut world = World::with_album(2, 9, letter, Album::load(&file));
        until(&mut world, Phase::Reading);
        world.step(&answer(world.secret), DT);
        assert!(world.album.has(world.secret));
        kept.insert(world.secret);
        world.album.save(&file).unwrap();
        let album = Album::load(&file);
        assert_eq!(album.count(), kept.len());
        assert!(kept.iter().all(|&country| album.has(country)));
    }

    // Damage: half of it gone, nonsense in it, not even text, far too long.
    let whole = fs::read(&file).unwrap();
    fs::write(&file, &whole[..whole.len() / 2]).unwrap();
    assert!(Album::load(&file).count() <= kept.len());
    let mut nonsense = b"\xff\xfe\0 zz 99999999999999999999 \n\n-1\n".to_vec();
    nonsense.extend(&whole);
    fs::write(&file, &nonsense).unwrap();
    assert!(Album::load(&file).count() <= kept.len());
    fs::write(&file, vec![b'x'; 3_000_000]).unwrap();
    assert_eq!(Album::load(&file).count(), 0);
    fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_wrong_answer_puts_nothing_in_the_album() {
    let mut world = ready(1, 2, 1);
    let wrong = mistake(&world);
    world.step(&answer(wrong), DT);
    assert_eq!(world.album.count(), 0);
}

// 6. Every country can come up, and can be pointed at.

#[test]
fn every_country_can_come_up_at_skill_5_as_either_kind_of_letter() {
    for letter in [1, SWAPPED[0]] {
        let mut seen = HashSet::new();
        for seed in 0..6_000 {
            seen.insert(World::at_letter(5, seed, letter).secret);
        }
        assert_eq!(seen.len(), COUNTRIES, "letter {letter}");
    }
}

#[test]
fn every_country_can_be_pointed_at_on_a_map_even_the_tiny() {
    for (id, country) in facts::countries().iter().enumerate() {
        let easy = |chart: usize| {
            let Some(pin) = map::pin(chart, id) else {
                return false;
            };
            (0..16).all(|i| {
                let angle = i as f32 * std::f32::consts::TAU / 16.0;
                let near = pin + vec2(angle.cos(), angle.sin()) * REACH;
                map::pick(chart, pin) == Some(id) && map::pick(chart, near) == Some(id)
            })
        };
        assert!(
            (0..map::charts().len()).any(easy),
            "{} is too small to point at",
            country.name
        );
    }
}

#[test]
fn letters_3_and_6_are_swapped_and_a_game_never_asks_for_a_country_twice() {
    for level in SKILLS {
        let mut world = World::new(level, 11);
        let mut asked = HashSet::new();
        for letter in 1..=LETTERS {
            until(&mut world, Phase::Reading);
            assert_eq!(world.number, letter);
            assert_eq!(world.is_swapped(), SWAPPED.contains(&letter));
            assert!(asked.insert(world.secret), "asked for twice");
            world.step(&answer(world.secret), DT);
            assert_eq!(world.phase, Phase::Solved);
        }
        until(&mut world, Phase::Won);
    }
}
