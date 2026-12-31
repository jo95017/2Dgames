//! What the player asked for in Moon Cheese.
//!
//! The figures here are the promises. How fast and how many are settings, in `skill.rs`.

use macroquad::math::{Vec2, vec2};

use retro2d::moon_cheese::autopilot::Player;
use retro2d::moon_cheese::{
    Cat, Cracker, Crumb, Event, HEIGHT, Input, Lump, PATCHES, Phase, Size, WIDTH, Wool, World,
};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 3_600.0;

const STILL: Input = Input {
    turn: 0.0,
    thrust: false,
    fire: false,
};
const LEFT: Input = Input {
    turn: -1.0,
    ..STILL
};
const RIGHT: Input = Input { turn: 1.0, ..STILL };
const THRUST: Input = Input {
    thrust: true,
    ..STILL
};
const FIRE: Input = Input {
    fire: true,
    ..STILL
};

/// A patch under way, with the rocket's protection worn off.
fn flying(level: u8, seed: u64, patch: usize) -> World {
    let mut world = World::at_patch(level, seed, patch);
    for _ in 0..60 * 20 {
        if world.phase == Phase::Flying {
            world.rocket.safe = 0.0;
            world.take_events();
            return world;
        }
        world.step(&STILL, DT);
    }
    panic!("the patch never began");
}

/// The same, with one lump far from the rocket and nothing else about.
fn quiet(level: u8) -> World {
    let mut world = flying(level, 1, 1);
    world.rocket.at = vec2(640.0, 400.0);
    world.rocket.velocity = Vec2::ZERO;
    world.lumps.truncate(1);
    world.lumps[0].at = vec2(60.0, 60.0);
    world.lumps[0].velocity = Vec2::ZERO;
    world
}

fn run(world: &mut World, input: &Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT).round() as usize {
        world.step(input, DT);
        events.extend(world.take_events());
    }
    events
}

/// The shortest way from one place to another, over the edges if that is nearer.
fn apart(from: Vec2, to: Vec2) -> Vec2 {
    let round = |d: f32, size: f32| d - (d / size).round() * size;
    vec2(round(to.x - from.x, WIDTH), round(to.y - from.y, HEIGHT))
}

/// Puts a cracker in the middle of a lump.
fn shoot(world: &mut World, lump: usize) -> Vec<Event> {
    world.crackers.clear();
    world.crackers.push(Cracker {
        at: world.lumps[lump].at,
        velocity: Vec2::ZERO,
        left: 1.0,
    });
    run(world, &STILL, DT)
}

fn sizes(world: &World) -> Vec<Size> {
    world.lumps.iter().map(|lump| lump.size).collect()
}

// --- flying ---------------------------------------------------------------------------

#[test]
fn left_and_right_turn_the_rocket_and_up_drives_it_the_way_it_points() {
    for level in SKILLS {
        let mut world = quiet(level);
        let ahead = world.rocket.nose();
        run(&mut world, &RIGHT, 0.2);
        assert!(ahead.perp_dot(world.rocket.nose()) > 0.1, "not clockwise");
        run(&mut world, &LEFT, 0.4);
        assert!(ahead.perp_dot(world.rocket.nose()) < -0.1);
        assert_eq!(world.rocket.velocity, Vec2::ZERO, "turning moved it");

        let (from, nose) = (world.rocket.at, world.rocket.nose());
        run(&mut world, &THRUST, 0.3);
        let went = apart(from, world.rocket.at);
        assert!(went.normalize().dot(nose) > 0.99, "skill {level}: {went}");
    }
}

#[test]
fn the_rocket_drifts_on_and_at_skill_1_slows_by_itself() {
    for level in SKILLS {
        let mut world = quiet(level);
        run(&mut world, &THRUST, 0.4);
        let speed = world.rocket.velocity.length();
        let from = world.rocket.at;
        run(&mut world, &STILL, 0.3);
        assert!(
            apart(from, world.rocket.at).length() > 5.0,
            "it stopped dead"
        );
        run(&mut world, &STILL, 2.7);
        let left = world.rocket.velocity.length() / speed;
        match level {
            1 => assert!(left < 0.2, "{left}"),
            4 | 5 => assert!(left > 0.95, "skill {level}: {left}"),
            _ => {}
        }
    }
}

#[test]
fn whatever_leaves_one_edge_comes_back_at_the_other() {
    let edges = [
        (vec2(3.0, 300.0), vec2(-300.0, 0.0)),
        (vec2(WIDTH - 3.0, 300.0), vec2(300.0, 0.0)),
        (vec2(300.0, 3.0), vec2(0.0, -300.0)),
        (vec2(300.0, HEIGHT - 3.0), vec2(0.0, 300.0)),
    ];
    for (at, velocity) in edges {
        let mut world = quiet(5);
        world.lumps[0].at = vec2(900.0, 560.0);
        let mut drifting = world.lumps[0].clone();
        drifting.at = at;
        drifting.velocity = velocity;
        world.lumps.push(drifting);
        world.rocket.at = at + vec2(150.0, 150.0) * velocity.perp().signum().abs();
        world.rocket.velocity = velocity;
        world.crackers = vec![Cracker {
            at: at + vec2(200.0, 200.0) * velocity.perp().signum().abs(),
            velocity,
            left: 1.0,
        }];
        world.crumbs = vec![Crumb {
            at: at + vec2(260.0, 260.0) * velocity.perp().signum().abs(),
            velocity,
            left: 5.0,
        }];
        world.wools = vec![Wool {
            at: at + vec2(320.0, 320.0) * velocity.perp().signum().abs(),
            velocity,
            left: 5.0,
        }];
        let before = [
            world.lumps[1].at,
            world.rocket.at,
            world.crackers[0].at,
            world.crumbs[0].at,
            world.wools[0].at,
        ];
        run(&mut world, &STILL, 0.1);
        let after = [
            world.lumps[1].at,
            world.rocket.at,
            world.crackers[0].at,
            world.crumbs[0].at,
            world.wools[0].at,
        ];
        for (before, after) in before.into_iter().zip(after) {
            assert!((0.0..=WIDTH).contains(&after.x), "{after}");
            assert!((0.0..=HEIGHT).contains(&after.y), "{after}");
            assert!((after - before).length() > 400.0, "{before} to {after}");
            assert!((apart(before, after) - velocity * 0.1).length() < 6.0);
        }
    }
}

// --- cheese ---------------------------------------------------------------------------

#[test]
fn a_big_lump_splits_twice_and_then_becomes_crumbs() {
    for level in SKILLS {
        let mut world = quiet(level);
        world.lumps[0].size = Size::Big;
        shoot(&mut world, 0);
        assert_eq!(sizes(&world), [Size::Middling; 2], "skill {level}");
        assert!(world.crumbs.is_empty());
        shoot(&mut world, 0);
        assert!(world.crumbs.is_empty());
        let mut now = sizes(&world);
        now.sort_by_key(|&size| size == Size::Small);
        assert_eq!(now, [Size::Middling, Size::Small, Size::Small]);

        let small = world
            .lumps
            .iter()
            .position(|lump| lump.size == Size::Small)
            .unwrap();
        shoot(&mut world, small);
        assert_eq!(world.lumps.len(), 2, "a small lump left lumps behind");
        assert!(!world.crumbs.is_empty(), "no crumbs");
    }
}

#[test]
fn crumbs_are_worth_points_when_scooped_up() {
    let mut world = quiet(1);
    world.crumbs = vec![Crumb {
        at: world.rocket.at,
        velocity: Vec2::ZERO,
        left: 5.0,
    }];
    let score = world.score;
    run(&mut world, &STILL, 0.1);
    assert!(world.crumbs.is_empty());
    assert!(world.score > score);

    world.crumbs = vec![Crumb {
        at: world.rocket.at + vec2(300.0, 0.0),
        velocity: Vec2::ZERO,
        left: 1.0,
    }];
    let score = world.score;
    run(&mut world, &STILL, 1.5);
    assert!(world.crumbs.is_empty(), "crumbs stay for ever");
    assert_eq!(world.score, score);
}

#[test]
fn clearing_all_the_cheese_leads_to_the_next_patch_and_the_eighth_wins() {
    assert_eq!(PATCHES, 8);
    for patch in 1..=PATCHES {
        let mut world = flying(3, 2, patch);
        world.lumps.truncate(1);
        world.lumps[0].size = Size::Small;
        shoot(&mut world, 0);
        for _ in 0..60 * 20 {
            world.step(&STILL, DT);
            if world.patch != patch || world.phase == Phase::Won {
                break;
            }
        }
        if patch == PATCHES {
            assert_eq!(world.phase, Phase::Won);
        } else {
            assert_eq!(world.patch, patch + 1);
            assert!(!world.lumps.is_empty());
        }
    }
}

#[test]
fn skill_1_has_fewer_and_slower_lumps_and_later_skills_more_and_faster() {
    let fastest = |world: &World| {
        let speeds = world.lumps.iter().map(|lump| lump.velocity.length());
        speeds.fold(0.0, f32::max)
    };
    for patch in 1..=PATCHES {
        let easy = flying(1, 3, patch);
        let hard = flying(5, 3, patch);
        assert!(easy.lumps.len() < hard.lumps.len(), "patch {patch}");
        assert!(fastest(&easy) * 1.5 < fastest(&hard), "patch {patch}");
    }
}

// --- bumps ----------------------------------------------------------------------------

/// Steps until a rocket is there to fly, or the game is over. Returns what happened.
fn recover(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..60 * 60 {
        world.step(&STILL, DT);
        events.extend(world.take_events());
        if world.phase == Phase::Flying || world.is_finished() {
            return events;
        }
    }
    panic!("no rocket ever came");
}

fn bumps(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::Bumped { .. }))
        .count()
}

#[test]
fn a_bump_costs_exactly_one_rocket() {
    for level in SKILLS {
        for danger in 0..3 {
            if level == 1 && danger > 0 {
                continue;
            }
            let mut world = quiet(level);
            let rockets = world.rockets;
            let at = world.rocket.at;
            match danger {
                // Several at once still cost only one.
                0 => {
                    let lump = Lump {
                        at,
                        ..world.lumps[0].clone()
                    };
                    world.lumps.extend([lump.clone(), lump]);
                }
                1 => world.wools.push(Wool {
                    at,
                    velocity: Vec2::ZERO,
                    left: 1.0,
                }),
                _ => world.cat = Some(Cat::new(at, vec2(1.0, 0.0))),
            }
            let mut events = run(&mut world, &STILL, DT);
            assert_eq!(world.rockets, rockets - 1, "skill {level}, {danger}");
            world.cat = None;
            events.extend(recover(&mut world));
            assert_eq!(bumps(&events), 1);
            assert_eq!(world.rockets, rockets - 1);
        }
    }
}

#[test]
fn the_game_is_over_when_no_rocket_is_left() {
    let mut world = quiet(2);
    world.rockets = 1;
    world.lumps[0].at = world.rocket.at;
    recover(&mut world);
    assert_eq!((world.phase, world.rockets), (Phase::Over, 0));
}

/// Protection is set aside here, so the place itself must be safe.
#[test]
fn a_new_rocket_never_appears_where_it_would_be_hit_at_once() {
    for level in SKILLS {
        for seed in 1..=30 {
            let patch = 1 + seed as usize % PATCHES;
            let mut world = flying(level, seed, patch);
            // At the start of a patch too.
            for try_ in 0..4 {
                if world.phase != Phase::Flying {
                    break;
                }
                world.rocket.safe = 0.0;
                let events = run(&mut world, &STILL, 1.0);
                assert_eq!(
                    bumps(&events),
                    0,
                    "skill {level}, seed {seed}, rocket {try_}"
                );
                world.rocket.safe = 0.0;
                world.lumps[0].at = world.rocket.at;
                recover(&mut world);
            }
        }
    }
}

// --- the cat --------------------------------------------------------------------------

#[test]
fn a_cat_in_a_saucer_comes_from_skill_2_and_never_at_skill_1() {
    for level in SKILLS {
        let (mut came, mut thrown) = (0, 0);
        for seed in 1..=4 {
            let mut world = quiet(level);
            world.lumps[0].at = vec2(60.0, 60.0 + seed as f32);
            for _ in 0..60 * 120 {
                // Kept out of harm's way, and nothing else may end the patch.
                world.rocket.safe = 1.0;
                world.step(&STILL, DT);
                for event in world.take_events() {
                    came += usize::from(event == Event::CatCame);
                    thrown += usize::from(matches!(event, Event::CatThrew { .. }));
                }
            }
        }
        assert_eq!(came > 0, level > 1, "skill {level}");
        assert_eq!(thrown > 0, level > 1, "skill {level}");
    }
}

#[test]
fn a_cracker_sends_the_cat_home_for_points() {
    let mut world = quiet(3);
    let at = vec2(300.0, 500.0);
    world.cat = Some(Cat::new(at, vec2(1.0, 0.0)));
    world.crackers.push(Cracker {
        at,
        velocity: Vec2::ZERO,
        left: 1.0,
    });
    let score = world.score;
    run(&mut world, &STILL, DT);
    assert!(world.cat.is_none());
    assert!(world.score > score);
}

#[test]
fn a_cat_at_skill_5_aims_better_than_one_at_skill_2() {
    // How far to the side of the rocket each ball of wool is thrown, on average.
    let miss = |level| {
        let mut world = quiet(level);
        let (mut total, mut count) = (0.0, 0);
        for _ in 0..60 * 600 {
            world.rocket.safe = 1.0;
            world.step(&STILL, DT);
            for event in world.take_events() {
                if let Event::CatThrew { at, velocity } = event {
                    let to = apart(at, world.rocket.at);
                    total += velocity.angle_between(to).abs();
                    count += 1;
                }
            }
        }
        assert!(count > 10, "skill {level}: {count} throws");
        total / count as f32
    };
    assert!(miss(5) * 2.0 < miss(2), "{} and {}", miss(5), miss(2));
}

// --- whole games ----------------------------------------------------------------------

fn play(level: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() && world.time < LONGEST {
        let input = press(&world);
        world.step(&input, DT);
        world.take_events();
    }
    world
}

#[test]
fn a_steady_player_can_win_at_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                let mut player = Player::steady(level, seed);
                play(level, seed, |world| player.decide(world)).phase == Phase::Won
            })
            .count();
        assert!(won >= 6, "skill {level}: won {won} of 12");
    }
}

#[test]
fn a_slow_and_clumsy_player_can_win_at_skill_1() {
    let won = (1..=12)
        .filter(|&seed| {
            let mut player = Player::clumsy(seed);
            play(1, seed, |world| player.decide(world)).phase == Phase::Won
        })
        .count();
    assert!(won >= 9, "won {won} of 12");
}

#[test]
fn doing_nothing_or_holding_one_key_never_wins_and_never_piles_up_points() {
    for level in SKILLS {
        let mut player = Player::steady(level, 1);
        let fair = play(level, 1, |world| player.decide(world)).score;
        for input in [STILL, LEFT, RIGHT, THRUST, FIRE] {
            for seed in 1..=4 {
                let world = play(level, seed, |_| input);
                let name = format!("skill {level}, seed {seed}, {input:?}");
                assert_ne!(world.phase, Phase::Won, "{name}");
                assert!(world.score * 5 < fair, "{name}: {} of {fair}", world.score);
            }
        }
    }
}
