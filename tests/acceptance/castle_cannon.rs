//! What the player asked for in Castle Cannon.
//!
//! The figures here are the promises. How big, how windy and how many are settings, in
//! `skill.rs`.

use retro2d::castle_cannon::autopilot::Player;
use retro2d::castle_cannon::{Aim, CASTLES, Event, Input, Phase, Pumpkin, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 3_600.0;

fn aim(angle: f32, power: f32) -> Input {
    Input {
        aim: Some(Aim { angle, power }),
        ..Input::default()
    }
}

const FIRE: Input = Input {
    raise: 0.0,
    push: 0.0,
    aim: None,
    fire: true,
};

/// Waits until the cannon may be fired, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 30 {
        if world.phase == Phase::Aiming || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("the cannon was never ready: {:?}", world.phase);
}

/// Aims, fires and waits for the shot to be over. Returns what happened.
fn shoot(world: &mut World, angle: f32, power: f32) -> Vec<Event> {
    wait(world);
    world.take_events();
    world.step(&aim(angle, power), DT);
    world.step(&FIRE, DT);
    let mut events = world.take_events();
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Fired { .. })),
        "nothing was fired"
    );
    wait(world);
    events.extend(world.take_events());
    events
}

fn fell(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, Event::CastleDown { .. }))
}

/// Straight up, where a shot can do no good.
fn waste(world: &mut World) {
    let events = shoot(world, 85.0, 20.0);
    assert!(!fell(&events), "a wasted shot brought the castle down");
}

/// Plays a whole game, showing the world and its events to `watch` after every step.
fn play(player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World, &[Event])) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        let events = world.take_events();
        watch(&world, &events);
    }
    world
}

// --- aiming -----------------------------------------------------------------------

#[test]
fn a_tap_changes_the_angle_or_the_power_by_one_and_holding_goes_on() {
    let turned = |raise: f32, push: f32, steps: u32| {
        let mut world = World::new(1, 1);
        wait(&mut world);
        let before = world.aim;
        let input = Input {
            raise,
            push,
            ..Input::default()
        };
        for _ in 0..steps {
            world.step(&input, DT);
        }
        (
            world.aim.angle - before.angle,
            world.aim.power - before.power,
        )
    };
    assert_eq!(turned(1.0, 0.0, 3), (1.0, 0.0));
    assert_eq!(turned(-1.0, 0.0, 3), (-1.0, 0.0));
    assert_eq!(turned(0.0, 1.0, 3), (0.0, 1.0));
    assert_eq!(turned(0.0, -1.0, 3), (0.0, -1.0));
    assert!(turned(1.0, 0.0, 90).0 > 12.0);
    assert!(turned(0.0, 1.0, 90).1 > 12.0);
}

#[test]
fn the_angle_and_the_power_are_whole_numbers_within_their_limits() {
    let mut world = World::new(1, 1);
    for (angle, power) in [
        (-400.0, -9.0),
        (400.0, 900.0),
        (f32::NAN, f32::NAN),
        (41.4, 62.7),
    ] {
        wait(&mut world);
        world.step(&aim(angle, power), DT);
        let Aim { angle, power } = world.aim;
        assert!(
            (5.0..=85.0).contains(&angle) && angle.fract() == 0.0,
            "{angle}"
        );
        assert!(
            (20.0..=100.0).contains(&power) && power.fract() == 0.0,
            "{power}"
        );
    }
}

// --- the shot ----------------------------------------------------------------------

#[test]
fn the_same_settings_always_give_the_same_shot() {
    for level in SKILLS {
        for castle in 1..=CASTLES {
            let path = |pause: u32| {
                let mut world = World::at_castle(level, 4, castle);
                wait(&mut world);
                for _ in 0..pause {
                    world.step(&Input::default(), DT);
                }
                // Short of the castle, so that a moving flag plays no part.
                shoot(&mut world, 60.0, 45.0);
                world.paths.clone()
            };
            assert_eq!(path(0), path(97), "skill {level}, castle {castle}");
        }
    }
}

#[test]
fn more_power_goes_further_and_a_middling_angle_furthest() {
    let landing = |angle: f32, power: f32| {
        // The first castle's ground is the flattest.
        let mut world = World::at_castle(1, 2, 1);
        shoot(&mut world, angle, power);
        world.paths[0].last().unwrap().x
    };
    let far = [30.0, 40.0, 50.0].map(|power| landing(45.0, power));
    assert!(far[0] < far[1] && far[1] < far[2], "{far:?}");
    assert!(landing(45.0, 45.0) > landing(20.0, 45.0));
    assert!(landing(45.0, 45.0) > landing(75.0, 45.0));
}

#[test]
fn the_last_path_stays_on_show_until_the_next_shot_has_landed() {
    let mut world = World::new(1, 1);
    wait(&mut world);
    assert!(world.paths.is_empty());
    waste(&mut world);
    let first = world.paths.clone();
    assert!(first[0].len() > 5);

    for _ in 0..600 {
        world.step(&Input::default(), DT);
    }
    assert_eq!(world.paths, first);
    world.step(&aim(80.0, 25.0), DT);
    world.step(&FIRE, DT);
    for _ in 0..20 {
        world.step(&Input::default(), DT);
        assert_eq!(world.phase, Phase::Flying);
        assert_eq!(world.paths, first);
    }
    wait(&mut world);
    assert_ne!(world.paths, first);
}

// --- castles --------------------------------------------------------------------------

#[test]
fn every_castle_can_be_brought_down_by_one_good_shot() {
    for level in SKILLS {
        for seed in 1..=4 {
            for castle in 1..=CASTLES {
                let mut world = World::at_castle(level, seed, castle);
                wait(&mut world);
                let hit = (20..=100).rev().step_by(2).any(|power| {
                    (6..=84).step_by(3).any(|angle| {
                        // A moving flag may have to be waited for.
                        let waits = if world.flag_moves() { 4 } else { 1 };
                        (0..waits).any(|turn| {
                            let mut trial = world.clone();
                            for _ in 0..turn * 40 {
                                trial.step(&Input::default(), DT);
                            }
                            fell(&shoot(&mut trial, angle as f32, power as f32))
                        })
                    })
                });
                assert!(hit, "skill {level}, seed {seed}, castle {castle}");
            }
        }
    }
}

#[test]
fn there_are_eight_landscapes_and_none_is_much_like_another() {
    assert_eq!(CASTLES, 8);
    for seed in 1..=5 {
        let grounds: Vec<Vec<f32>> = (1..=CASTLES)
            .map(|castle| {
                let world = World::at_castle(3, seed, castle);
                (0..64).map(|k| world.ground(k as f32 * 20.0)).collect()
            })
            .collect();
        for (i, a) in grounds.iter().enumerate() {
            for (j, b) in grounds.iter().enumerate().skip(i + 1) {
                let apart: f32 = a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum();
                assert!(apart / 64.0 > 12.0, "castles {} and {}", i + 1, j + 1);
            }
        }
    }
}

#[test]
fn a_castle_down_leads_to_the_next_and_the_eighth_wins() {
    let mut downs = 0;
    let world = play(Player::steady(2, 6), 2, 6, |world, events| {
        for event in events {
            if let Event::CastleDown { .. } = event {
                downs += 1;
            }
            if let Event::CastleStarted = event {
                assert_eq!(world.castle, downs + 1);
            }
        }
    });
    assert_eq!((world.phase, downs), (Phase::Won, CASTLES));
}

#[test]
fn running_out_of_pumpkins_costs_one_cart_and_the_same_castle_is_tried_again() {
    for level in SKILLS {
        let mut world = World::at_castle(level, 3, 2);
        wait(&mut world);
        let (carts, pumpkins, flag) = (world.carts, world.pumpkins(), world.flag());
        assert!(carts > 0);
        for left in (1..=pumpkins).rev() {
            assert_eq!((world.carts, world.pumpkins()), (carts, left));
            waste(&mut world);
        }
        assert_eq!((world.carts, world.castle), (carts - 1, 2));
        assert_eq!(world.pumpkins(), pumpkins);
        assert_eq!(world.flag().x, flag.x);
        assert!(!world.is_finished());
    }
}

#[test]
fn the_game_is_lost_when_no_cart_is_left() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        let mut shots = 0;
        while !world.is_finished() {
            waste(&mut world);
            shots += 1;
            assert!(shots < 100);
        }
        assert_eq!(world.phase, Phase::Lost);
        assert_eq!(world.score, 0);
    }
}

#[test]
fn fewer_pumpkins_used_means_more_points() {
    let points = |wasted: u32| {
        for seed in 1..50 {
            let mut world = World::at_castle(1, seed, 1);
            for _ in 0..wasted {
                waste(&mut world);
            }
            wait(&mut world);
            let Some(good) = world.answer() else { continue };
            if fell(&shoot(&mut world, good.angle, good.power)) {
                return world.score;
            }
        }
        panic!("no castle fell");
    };
    let points = [0, 2, 4].map(points);
    assert!(points[0] > points[1] && points[1] > points[2], "{points:?}");
}

// --- skills ---------------------------------------------------------------------------

#[test]
fn skill_1_is_calm_and_roomy_and_skill_5_has_everything() {
    let all = |level: u8, what: &dyn Fn(&World) -> bool| {
        (1..=6)
            .flat_map(|seed| (1..=CASTLES).map(move |castle| World::at_castle(level, seed, castle)))
            .filter(|world| what(world))
            .count()
    };
    for level in 1..=2 {
        assert_eq!(all(level, &World::flag_moves), 0);
        assert_eq!(all(level, &|world| world.wall.is_some()), 0);
    }
    assert_eq!(all(1, &|world| world.wind != 0), 0);
    assert!(all(5, &|world| world.wind != 0) >= 40);
    assert!(all(5, &World::flag_moves) >= 20);
    assert!(all(5, &|world| world.wall.is_some()) >= 20);

    let [easy, hard] = [1, 5].map(|level| World::new(level, 1));
    assert!(easy.skill.flag > hard.skill.flag * 1.6);
    assert!(easy.skill.pumpkins > hard.skill.pumpkins);
    assert!(easy.preview().len() > 5 && hard.preview().is_empty());
}

#[test]
fn some_castles_give_a_bouncing_or_a_splitting_pumpkin() {
    for level in SKILLS {
        for special in [Pumpkin::Bouncing, Pumpkin::Splitting] {
            let count = (1..=CASTLES)
                .filter(|&castle| {
                    let world = World::at_castle(level, 2, castle);
                    world.waiting.contains(&special)
                })
                .count();
            assert!(
                (1..CASTLES).contains(&count),
                "skill {level}: {count} {special:?}"
            );
        }
    }
}

#[test]
fn a_bouncing_pumpkin_bounces_and_a_splitting_one_becomes_three() {
    let throw = |pumpkin| {
        let mut world = World::at_castle(1, 2, 1);
        wait(&mut world);
        world.waiting[0] = pumpkin;
        let mut most = 0;
        world.step(&aim(45.0, 45.0), DT);
        world.step(&FIRE, DT);
        while world.phase == Phase::Flying {
            most = most.max(world.flying.len());
            world.step(&Input::default(), DT);
        }
        let bounces = world
            .take_events()
            .iter()
            .filter(|event| matches!(event, Event::Bounced { .. }))
            .count();
        (most, bounces)
    };
    assert_eq!(throw(Pumpkin::Plain), (1, 0));
    assert_eq!(throw(Pumpkin::Splitting), (3, 0));
    let (most, bounces) = throw(Pumpkin::Bouncing);
    assert!(most == 1 && bounces >= 2, "{most} {bounces}");
}

// --- who can finish --------------------------------------------------------------------

#[test]
fn a_steady_player_can_finish_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                play(Player::steady(level, seed), level, seed, |_, _| {}).phase == Phase::Won
            })
            .count();
        assert!(won >= 7, "skill {level}: {won} of 12");
    }
}

#[test]
fn a_clumsy_player_finishes_skill_1() {
    let won = (1..=12)
        .filter(|&seed| play(Player::clumsy(seed), 1, seed, |_, _| {}).phase == Phase::Won)
        .count();
    assert!(won >= 9, "{won} of 12");
}

#[test]
fn firing_without_aiming_never_wins_or_pays() {
    for level in SKILLS {
        for (raise, push) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            for seed in 1..=6 {
                let mut world = World::new(level, seed);
                while !world.is_finished() {
                    assert!(world.time < LONGEST);
                    let input = Input {
                        raise,
                        push,
                        fire: true,
                        aim: None,
                    };
                    world.step(&input, DT);
                    world.take_events();
                }
                assert_eq!(world.phase, Phase::Lost, "skill {level}: {raise} {push}");
                let fair = play(Player::steady(level, seed), level, seed, |_, _| {}).score;
                assert!(world.score * 3 < fair, "{} of {fair}", world.score);
            }
        }
    }
}

#[test]
fn doing_nothing_never_scores() {
    let mut world = World::new(1, 1);
    for _ in 0..60 * 600 {
        world.step(&Input::default(), DT);
    }
    assert_eq!((world.score, world.castle), (0, 1));
}
