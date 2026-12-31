//! Museum Night's working parts, and how hard it is for players made of code.

use std::collections::HashSet;

use retro2d::museum_night::autopilot::Player;
use retro2d::museum_night::{Bumper, Event, HALLS, Input, MUSEUMS, Phase, World, dinosaurs};

const DT: f32 = 1.0 / 60.0;

#[derive(Default)]
struct Tally {
    won: u64,
    score: u32,
    halls: usize,
    seconds: f32,
    slowest: f32,
    bumps: [u32; 4],
}

fn tally(museum: usize, level: u8, games: u64, player: fn(u64) -> Player) -> Tally {
    let mut tally = Tally::default();
    for seed in 1..=games {
        let mut world = World::in_museum(museum, level, seed, 1);
        let mut player = player(seed);
        let mut began = 0.0;
        while !world.is_finished() && world.time < 3_600.0 {
            let input: Input = player.decide(&world);
            world.step(&input, DT);
            for event in world.take_events() {
                match event {
                    Event::HallBegan => began = world.time,
                    Event::HallCleared { .. } => {
                        tally.slowest = tally.slowest.max(world.time - began);
                    }
                    Event::Bumped { by, .. } => {
                        let kinds = [Bumper::Armour, Bumper::Goose, Bumper::Fall, Bumper::Clock];
                        let which = kinds.iter().position(|&kind| kind == by).unwrap();
                        tally.bumps[which] += 1;
                    }
                    _ => {}
                }
            }
        }
        tally.won += u64::from(world.phase == Phase::Won);
        tally.score += world.score;
        tally.halls += world.hall;
        tally.seconds += world.time;
    }
    tally
}

#[test]
fn how_hard_the_first_is() {
    how_hard_it_is(1);
}

#[test]
fn how_hard_the_second_is() {
    how_hard_it_is(2);
}

#[test]
fn how_hard_the_third_is() {
    how_hard_it_is(3);
}

fn how_hard_it_is(museum: usize) {
    const GAMES: u64 = 6;
    let tallies: Vec<_> = std::thread::scope(|scope| {
        let both = (1..=5).flat_map(|level| [(level, true), (level, false)]);
        let running: Vec<_> = both
            .map(|(level, steady)| {
                let player = if steady {
                    Player::steady
                } else {
                    Player::clumsy
                };
                let work = scope.spawn(move || tally(museum, level, GAMES, player));
                (level, steady, work)
            })
            .collect();
        running
            .into_iter()
            .map(|(level, steady, work)| (level, steady, work.join().unwrap()))
            .collect()
    });
    for (level, steady, it) in &tallies {
        let games = GAMES as f32;
        println!(
            "museum {museum}, skill {level} {}: won {} of {GAMES}, {:5.0} points, hall {:.1}, {:4.0} s, slowest \
             hall {:3.0} s, bumps {:?}",
            if *steady { "steady" } else { "clumsy" },
            it.won,
            it.score as f32 / games,
            it.halls as f32 / games,
            it.seconds / games,
            it.slowest,
            it.bumps,
        );
    }
    for (level, steady, it) in tallies {
        if steady {
            assert!(
                it.won * 2 > GAMES,
                "museum {museum}, skill {level}: won {}",
                it.won
            );
        } else if level == 1 {
            assert!(
                it.won * 4 >= GAMES * 3,
                "museum {museum}, clumsy: won {}",
                it.won
            );
        }
    }
}

#[test]
fn the_three_museums_share_no_hall_and_no_dinosaur() {
    let mut names = HashSet::new();
    let mut plans = Vec::new();
    for museum in 1..=MUSEUMS {
        for (dinosaur, hall) in dinosaurs(museum).iter().zip(1..=HALLS) {
            assert!(names.insert(dinosaur.name), "{} twice", dinosaur.name);
            assert!(dinosaur.fact.len() > 30 && dinosaur.revision > 0);
            let world = World::in_museum(museum, 1, 1, hall);
            assert_eq!(world.dinosaur(), dinosaur);
            assert!(names.insert(world.hall_name()));
            assert!(!plans.contains(world.layout()), "{}", world.hall_name());
            plans.push(world.layout().clone());
        }
    }
}
