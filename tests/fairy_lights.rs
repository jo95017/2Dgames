//! Fairy Lights' working parts: how hard the tangles are, the players made of code, and
//! whatever can go wrong with a bulb in the hand.

use std::time::Instant;

use macroquad::math::{Vec2, vec2};
use retro2d::fairy_lights::autopilot::Player;
use retro2d::fairy_lights::{Event, FIELD, Input, Phase, VILLAGES, World};

const DT: f32 = 1.0 / 60.0;

fn ready(level: u8, seed: u64, village: usize) -> World {
    let mut world = World::at_village(level, seed, village);
    while world.phase != Phase::Untangling {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

fn mouse(pointer: Vec2, press: bool, button: bool) -> Input {
    Input {
        pointer: Some(pointer),
        press,
        button,
        ..Input::default()
    }
}

fn drag(world: &mut World, bulb: usize, to: Vec2) {
    let from = world.bulbs[bulb].at;
    world.step(&mouse(from, true, true), DT);
    world.step(&mouse(to, false, true), DT);
    world.step(&mouse(to, false, false), DT);
}

#[test]
fn the_same_way_with_a_detour_is_worth_less() {
    for level in 1..=5 {
        for seed in 1..=10 {
            let earned = |detours: usize| {
                let mut world = ready(level, seed, 1);
                let bulb = world.bulbs.iter().position(|bulb| !bulb.nailed).unwrap();
                let home = world.bulbs[bulb].at;
                for _ in 0..detours {
                    drag(&mut world, bulb, vec2(0.0, 0.0));
                    drag(&mut world, bulb, home);
                }
                while let Some((bulb, to)) = world.advice() {
                    drag(&mut world, bulb, to);
                }
                assert_eq!(world.phase, Phase::Lit);
                world.score
            };
            assert!(earned(0) > earned(2), "skill {level}, seed {seed}");
        }
    }
}

#[test]
fn a_hint_is_given_once_until_a_bulb_moves() {
    let hint = Input {
        hint: true,
        ..Input::default()
    };
    let mut world = ready(3, 1, 1);
    world.step(&hint, DT);
    let given = world.hint.unwrap();
    world.step(&hint, DT);
    assert_eq!((world.hint, world.hints), (Some(given), 1));
    drag(&mut world, given.0, given.1);
    assert_eq!(world.hint, None);
}

#[test]
fn pausing_puts_the_bulb_back_and_costs_nothing() {
    let mut world = ready(2, 1, 1);
    let before = world.bulbs.clone();
    world.step(&mouse(before[0].at, true, true), DT);
    world.step(&mouse(vec2(5.0, 5.0), false, true), DT);
    assert_ne!(world.bulbs, before);
    world.let_go();
    assert_eq!(
        (&world.bulbs, world.moves, world.held()),
        (&before, 0, None)
    );
}

#[test]
fn a_new_press_while_the_keys_hold_a_bulb_loses_neither() {
    let mut world = ready(2, 2, 1);
    let grab = Input {
        grab: true,
        ..Input::default()
    };
    world.step(&grab, DT);
    let first = world.held().unwrap();
    let carry = Input {
        across: 1.0,
        ..Input::default()
    };
    for _ in 0..20 {
        world.step(&carry, DT);
    }
    let second = (first + 1) % world.bulbs.len();
    let at = world.bulbs[second].at;
    world.step(&mouse(at, true, true), DT);
    assert_eq!((world.held(), world.moves), (Some(second), 1));
}

#[test]
fn a_mouse_far_off_the_field_does_no_harm() {
    let mut world = ready(1, 3, 1);
    for at in [vec2(-1e9, 1e9), vec2(f32::MAX, f32::MIN), FIELD * 2.0] {
        drag(&mut world, 0, at);
        assert!(world.bulbs[0].at.is_finite());
    }
}

/// A tangle is made, and a hint worked out, inside one frame.
#[test]
fn nothing_takes_long() {
    let (mut making, mut hinting) = (0.0_f32, 0.0_f32);
    for seed in 1..=30 {
        for level in 1..=5 {
            for village in 1..=VILLAGES {
                let began = Instant::now();
                let mut world = World::at_village(level, seed, village);
                making = making.max(began.elapsed().as_secs_f32());
                while world.phase != Phase::Untangling {
                    world.step(&Input::default(), DT);
                }
                let began = Instant::now();
                world.advice();
                hinting = hinting.max(began.elapsed().as_secs_f32());
            }
        }
    }
    let ms = 1_000.0;
    println!(
        "making took {:.1} ms at most, a hint {:.1} ms",
        making * ms,
        hinting * ms
    );
    assert!(making < 0.5 && hinting < 0.1);
}

#[test]
fn the_allowances_suit_the_players_made_of_code() {
    for level in 1..=5 {
        let (mut won, mut moves, mut seconds, mut spent, mut score) = (0, 0, 0.0, 0, 0);
        for seed in 1..=20 {
            let mut world = World::new(level, seed);
            let mut player = Player::steady(level, seed);
            while !world.is_finished() {
                world.step(&player.decide(&world), DT);
                for event in world.take_events() {
                    spent += u32::from(event == Event::FuseSpent);
                    moves += u32::from(matches!(event, Event::PutDown { .. }));
                }
            }
            won += u32::from(world.phase == Phase::Won);
            seconds += world.time;
            score += world.score;
        }
        println!(
            "skill {level}: won {won} of 20, {} moves, {:.0} s, {} points a game, {spent} fuses",
            moves / 20,
            seconds / 20.0,
            score / 20
        );
        assert!(won >= 15, "skill {level}: won {won} of 20");
    }
}
