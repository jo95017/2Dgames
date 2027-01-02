//! Tea Tray Derby's working parts: how the kittens made of code get on.

use retro2d::tea_tray_derby::autopilot::Player;
use retro2d::tea_tray_derby::{Event, Input, Phase, RIVALS, RUNS, World};

const DT: f32 = 1.0 / 60.0;

#[test]
fn the_others_suit_the_players_made_of_code() {
    for level in 1..=5 {
        let (mut won, mut seconds, mut score, mut short) = (0, 0.0, 0, 0);
        let (mut tumbles, mut others, mut snow, mut runs) = (0, 0, 0, 0);
        let mut places = [0; RIVALS + 1];
        for seed in 1..=20 {
            let mut world = World::new(level, seed);
            let mut player = Player::steady(level, seed);
            while !world.is_finished() {
                world.step(&player.decide(&world), DT);
                for event in world.take_events() {
                    match event {
                        Event::Tumbled { who: None, .. } => tumbles += 1,
                        Event::Tumbled { .. } => others += 1,
                        Event::IntoDeepSnow => snow += 1,
                        Event::RunStarted => runs += 1,
                        Event::FellShort => short += 1,
                        Event::Finished { place, .. } => places[place - 1] += 1,
                        _ => {}
                    }
                }
            }
            won += u32::from(world.phase == Phase::Won);
            seconds += world.time;
            score += world.score;
        }
        let each = |count: i32| count as f32 / runs as f32;
        println!(
            "skill {level}: won {won} of 20, {:.0} s and {} points a game, places {places:?}, \
             {short} short; each run {:.1} tumbles, {:.1} by the others, {:.1} times in snow",
            seconds / 20.0,
            score / 20,
            each(tumbles),
            each(others),
            each(snow),
        );
        assert!(won >= 12, "skill {level}: won {won} of 20");
    }
}

fn racing(level: u8, seed: u64) -> World {
    let mut world = World::new(level, seed);
    while world.phase == Phase::Ready {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

#[test]
fn nobody_moves_before_the_off() {
    let mut world = World::new(3, 1);
    let hurry = Input {
        across: 1.0,
        upward: 1.0,
    };
    while world.phase == Phase::Ready {
        world.step(&hurry, DT);
        assert_eq!(world.player.along, 0.0);
    }
    assert_eq!(world.take_events(), [Event::RunStarted, Event::Go]);
}

#[test]
fn a_nudge_into_a_tree_is_not_a_tumble() {
    let mut world = racing(3, 1);
    let thing = world.course.things[0];
    world.player.along = thing.along - 30.0;
    world.player.x = thing.at(world.run_time);
    world.player.nudge(0.0, 0.0);
    for _ in 0..20 {
        world.step(&Input::default(), DT);
    }
    let fell = |event: &Event| matches!(event, Event::Tumbled { who: None, .. });
    assert!(!world.take_events().iter().any(fell));
}

#[test]
fn points_for_flags_are_not_earned_twice_by_trying_again() {
    let mut world = racing(5, 2);
    world.score = 1_000;
    let gate = world.course.gates[0];
    world.player.along = gate.along - 5.0;
    world.player.x = gate.x;
    world.player.speed = 300.0;
    world.step(&Input::default(), DT);
    world.step(&Input::default(), DT);
    assert!(world.score > 1_000);
    for rival in &mut world.rivals {
        rival.sled.along = world.course.length - 1.0;
        rival.sled.speed = 300.0;
    }
    for _ in 0..10 {
        world.step(&Input::default(), DT);
    }
    assert_eq!((world.phase, world.score), (Phase::Short, 1_000));

    // The tray slides on for a moment, and the flags it passes then earn nothing.
    let gate = world.course.gates[1];
    world.player.along = gate.along - 5.0;
    world.player.x = gate.x;
    world.player.speed = 300.0;
    world.step(&Input::default(), DT);
    world.step(&Input::default(), DT);
    assert_eq!((world.phase, world.score), (Phase::Short, 1_000));
}

#[test]
fn every_place_is_given_once() {
    for level in 1..=5 {
        let mut world = racing(level, 4);
        let mut player = Player::steady(level, 4);
        while world.phase == Phase::Racing {
            world.step(&player.decide(&world), DT);
        }
        let mut places: Vec<usize> = world.rivals.iter().filter_map(|r| r.place).collect();
        places.extend(world.place);
        places.sort();
        assert!(places.iter().copied().eq(1..=places.len()), "{places:?}");
        if let Some(place) = world.place {
            assert_eq!(world.standing(), place);
        }
    }
}

#[test]
fn nonsense_from_the_keys_does_no_harm() {
    let mut world = racing(4, 5);
    for across in [f32::MAX, f32::MIN, 1e9] {
        for _ in 0..30 {
            world.step(
                &Input {
                    across,
                    upward: across,
                },
                DT,
            );
        }
    }
    assert!(world.player.x.is_finite() && world.player.along.is_finite());
    assert_eq!(World::at_run(99, 1, 99).number, RUNS);
}
