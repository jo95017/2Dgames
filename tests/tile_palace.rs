//! Tile Palace's working parts: the hints, the allowances and the code-made players.

use std::time::Instant;

use retro2d::tile_palace::autopilot::Player;
use retro2d::tile_palace::{Event, Input, Phase, WALLS, World};

const DT: f32 = 1.0 / 60.0;

fn ready(level: u8, seed: u64, wall: usize) -> World {
    let mut world = World::at_wall(level, seed, wall);
    while world.phase != Phase::Sliding {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

const HINT: Input = Input {
    slide: None,
    click: None,
    hint: true,
};

#[test]
fn a_hint_is_given_once_until_a_tile_moves() {
    let mut world = ready(3, 1, 1);
    world.step(&HINT, DT);
    let at = world.hint.unwrap();
    assert_eq!(world.take_events(), [Event::Hinted { at }]);
    world.step(&HINT, DT);
    assert!(world.take_events().is_empty());
    assert_eq!((world.hint, world.hints), (Some(at), 1));
    let click = Input {
        click: Some(at),
        ..Input::default()
    };
    world.step(&click, DT);
    assert_eq!(world.hint, None);
    assert_eq!(world.moves, 1);
}

#[test]
fn the_hints_take_as_many_moves_as_the_wall_says_it_needs() {
    for level in 1..=5 {
        for seed in 1..=10 {
            let mut world = ready(level, seed, 1);
            while world.phase == Phase::Sliding {
                world.step(&HINT, DT);
                let click = Input {
                    click: world.hint,
                    ..Input::default()
                };
                world.step(&click, DT);
            }
            assert_eq!(world.moves, world.needed, "skill {level}, seed {seed}");
        }
    }
}

/// A hint is worked out inside one frame, so it must be quick on a small computer too.
#[test]
fn no_hint_takes_long() {
    let mut worst = 0.0_f32;
    for seed in 1..=40 {
        for wall in 1..=WALLS {
            let mut world = ready(if seed % 2 == 0 { 2 } else { 4 }, seed, wall);
            while world.phase == Phase::Sliding {
                let began = Instant::now();
                world.step(&HINT, DT);
                worst = worst.max(began.elapsed().as_secs_f32());
                let click = Input {
                    click: world.hint,
                    ..Input::default()
                };
                world.step(&click, DT);
            }
        }
    }
    println!("the slowest hint took {:.1} ms", worst * 1_000.0);
    assert!(worst < 0.5, "a hint took {worst} s");
}

#[test]
fn the_allowances_suit_the_players_made_of_code() {
    for level in 1..=5 {
        let (mut won, mut needed, mut seconds, mut spent) = (0, 0, 0.0, 0);
        for seed in 1..=40 {
            let mut world = World::new(level, seed);
            let player = Player::steady(level, seed);
            needed += world.needed;
            while !world.is_finished() {
                world.step(&player.decide(&world), DT);
                let events = world.take_events();
                spent += events.iter().filter(|&&e| e == Event::TrowelSpent).count();
            }
            won += u32::from(world.phase == Phase::Won);
            seconds += world.time;
        }
        println!(
            "skill {level}: won {won} of 40, {} moves needed, {:.0} s a game, {spent} trowels",
            needed / 40,
            seconds / 40.0
        );
        assert!(won >= 24, "skill {level}: won {won} of 40");
    }
}

#[test]
fn the_clock_stops_where_it_was_when_the_time_is_up() {
    let mut world = ready(5, 1, 1);
    while world.phase == Phase::Sliding {
        world.step(&Input::default(), DT);
    }
    assert_eq!(world.phase, Phase::Spent);
    assert!(world.time_left().unwrap() < 0.1);
}
