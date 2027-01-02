//! Castle Cannon's rules, beyond what the acceptance tests promise.

use macroquad::math::vec2;
use retro2d::castle_cannon::autopilot::Player;
use retro2d::castle_cannon::{Aim, CASTLES, Event, Input, Phase, Pumpkin, World};

const DT: f32 = 1.0 / 60.0;

fn ready(level: u8, seed: u64, castle: usize) -> World {
    let mut world = World::at_castle(level, seed, castle);
    while world.phase != Phase::Aiming {
        world.step(&Input::default(), DT);
    }
    world
}

#[test]
fn every_castle_of_many_games_has_a_good_answer_and_does_not_fall_to_the_first_aim() {
    for level in 1..=5 {
        for seed in 1..=25 {
            for castle in 1..=CASTLES {
                let world = World::at_castle(level, seed, castle);
                assert!(world.answer().is_some(), "{level} {seed} {castle}");
                assert!(!world.would_hit(), "{level} {seed} {castle}");
            }
        }
    }
}

#[test]
fn everything_stands_on_the_ground_inside_the_picture() {
    for level in 1..=5 {
        for seed in 1..=25 {
            for castle in 1..=CASTLES {
                let mut world = World::at_castle(level, seed, castle);
                for column in &world.fort.columns {
                    assert!(column.x > 740.0 && column.x < 1_160.0);
                    let off = world.ground(column.x + 23.0) - world.fort.base;
                    assert!(off.abs() < 6.0, "{level} {seed} {castle}: {off}");
                }
                for _ in 0..200 {
                    world.step(&Input::default(), DT);
                    let flag = world.flag().y;
                    assert!((30.0..600.0).contains(&flag), "a flag at {flag}");
                }
                if let Some(wall) = world.wall {
                    assert!(wall.top > 60.0, "a wall up to {}", wall.top);
                    assert!(wall.x > 300.0);
                }
            }
        }
    }
}

#[test]
fn a_box_knocked_out_lets_the_boxes_above_it_and_the_flag_come_down() {
    let mut world = ready(1, 1, 4);
    let keep = world.fort.keep;
    let before = world.fort.columns[keep].boxes;
    let flag = world.flag();
    world.fort.knock(keep, 0);
    assert_eq!(world.fort.columns[keep].boxes, before - 1);
    assert_eq!(world.flag(), flag, "it falls, and does not jump");
    for _ in 0..60 {
        world.step(&Input::default(), DT);
    }
    assert_eq!(world.flag(), flag + vec2(0.0, 38.0));

    // Even with no boxes left there is a flag to hit.
    for _ in 0..9 {
        world.fort.knock(keep, 5);
    }
    assert_eq!(world.fort.columns[keep].boxes, 0);
}

#[test]
fn a_new_cart_brings_the_castle_back_whole() {
    let mut world = ready(1, 2, 1);
    let whole = world.fort.clone();
    world.fort.knock(0, 0);
    let carts = world.carts;
    while world.carts == carts {
        let input = Input {
            aim: Some(Aim {
                angle: 85.0,
                power: 20.0,
            }),
            fire: true,
            ..Input::default()
        };
        world.step(&input, DT);
    }
    assert_eq!(world.fort, whole);
}

#[test]
fn every_shot_ends_and_nothing_is_ever_out_of_range() {
    for castle in 1..=CASTLES {
        for angle in [5.0, 30.0, 45.0, 70.0, 85.0] {
            for power in [20.0, 60.0, 100.0] {
                let mut world = ready(5, 7, castle);
                for _ in 0..3 {
                    let aim = Some(Aim { angle, power });
                    world.step(
                        &Input {
                            aim,
                            fire: true,
                            ..Input::default()
                        },
                        DT,
                    );
                    let mut steps = 0;
                    while world.phase == Phase::Flying {
                        world.step(&Input::default(), DT);
                        steps += 1;
                        assert!(steps < 60 * 20, "castle {castle}: {angle} {power}");
                        for ball in &world.flying {
                            assert!(ball.at.is_finite() && ball.vel.is_finite());
                        }
                    }
                    while !matches!(world.phase, Phase::Aiming | Phase::Won) {
                        world.step(&Input::default(), DT);
                    }
                }
            }
        }
    }
}

#[test]
fn a_bouncing_pumpkin_never_bounces_twice_from_one_touch() {
    for angle in (5..=85).step_by(5) {
        for power in (20..=100).step_by(10) {
            let mut world = ready(1, 1, 1);
            // Nothing but level ground to bounce on.
            for column in &mut world.fort.columns {
                column.boxes = 0;
            }
            world.waiting[0] = Pumpkin::Bouncing;
            let aim = Aim {
                angle: angle as f32,
                power: power as f32,
            };
            let fire = Input {
                aim: Some(aim),
                fire: true,
                ..Input::default()
            };
            world.step(&fire, DT);
            let mut bounced = false;
            while world.phase == Phase::Flying {
                world.take_events();
                world.step(&Input::default(), DT);
                let bounces = world
                    .take_events()
                    .iter()
                    .any(|event| matches!(event, Event::Bounced { .. }));
                assert!(!(bounced && bounces), "{angle} degrees, power {power}");
                bounced = bounces;
            }
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let play = || {
        let player = Player::steady(4, 9);
        let mut world = World::new(4, 9);
        let mut events: Vec<Event> = Vec::new();
        while !world.is_finished() {
            let input = player.decide(&world);
            world.step(&input, DT);
            events.extend(world.take_events());
        }
        (world.score, world.time, events)
    };
    assert!(play() == play());
}
