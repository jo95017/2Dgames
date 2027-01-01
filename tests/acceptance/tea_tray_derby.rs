//! What the player asked for in Tea Tray Derby.
//!
//! The figures here are the promises. How fast and how wide are settings, in `skill.rs`.

use retro2d::tea_tray_derby::autopilot::Player;
use retro2d::tea_tray_derby::{Event, Input, Phase, RIVALS, RUNS, TRAY, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 7_200.0;

/// Kittens that must be beaten at each skill.
const TO_BEAT: [usize; 5] = [0, 1, 2, 3, 3];

fn press(across: f32, upward: f32) -> Input {
    Input { across, upward }
}

/// A run that has just started.
fn racing(level: u8, seed: u64, run: usize) -> World {
    let mut world = World::at_run(level, seed, run);
    while world.phase == Phase::Ready {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

/// The same with the other kittens far behind, where they can bump into nobody.
fn alone(level: u8, seed: u64, run: usize) -> World {
    let mut world = racing(level, seed, run);
    for (k, rival) in world.rivals.iter_mut().enumerate() {
        rival.sled.along = -4_000.0 - 400.0 * k as f32;
    }
    world
}

/// Steers for the clear line, without hurrying.
fn follow(world: &World) -> Input {
    let sled = &world.player;
    let off = world.course.line(sled.along + sled.speed * 0.3) - sled.x;
    press((off / 30.0).clamp(-1.0, 1.0), 0.0)
}

fn place_of(events: &[Event]) -> Option<(usize, u32)> {
    events.iter().find_map(|event| match *event {
        Event::Finished { place, points } => Some((place, points)),
        _ => None,
    })
}

// --- courses --------------------------------------------------------------------------

/// The clear line keeps to the course, bends no faster than a tray can turn, and touches
/// nothing, wherever the geese have got to.
#[test]
fn there_is_always_a_way_through() {
    for level in SKILLS {
        for seed in 1..=12 {
            for run in 1..=RUNS {
                let world = World::at_run(level, seed, run);
                let (course, skill) = (&world.course, &world.skill);
                let name = format!("skill {level}, seed {seed}, run {run}");
                let mut along = 0.0;
                while along < course.length {
                    let x = course.line(along);
                    let (left, right) = course.edges(along);
                    assert!(x - TRAY > left && x + TRAY < right, "{name}: {along}");
                    let slope = (course.line(along + 10.0) - x).abs() / 10.0;
                    let needed = slope * skill.speed;
                    assert!(needed < skill.turn, "{name}: {along}: {needed}");
                    for thing in &course.things {
                        let (near, far) = thing.reach();
                        let across = (near - x).max(x - far).max(0.0);
                        let apart = across.hypot(thing.along - along);
                        let touching = thing.kind.radius() + TRAY;
                        assert!(apart > touching, "{name}: {:?} at {along}", thing.kind);
                    }
                    along += 10.0;
                }
            }
        }
    }
}

#[test]
fn each_skill_is_faster_and_narrower_with_ice_from_skill_3() {
    let worlds: Vec<World> = SKILLS.map(|level| World::new(level, 1)).collect();
    for pair in worlds.windows(2) {
        assert!(pair[0].skill.speed < pair[1].skill.speed);
        let wide = |world: &World| {
            let (left, right) = world.course.edges(500.0);
            right - left
        };
        assert!(wide(&pair[0]) > wide(&pair[1]));
    }
    for level in SKILLS {
        let icy = (1..=RUNS).any(|run| !World::at_run(level, 1, run).course.ice.is_empty());
        assert_eq!(icy, level >= 3, "skill {level}");
    }
}

#[test]
fn eight_runs_are_all_different_and_each_has_flags_and_ramps() {
    assert_eq!((RUNS, RIVALS), (8, 4));
    for level in SKILLS {
        let courses: Vec<_> = (1..=RUNS)
            .map(|run| World::at_run(level, 1, run).course)
            .collect();
        for (k, course) in courses.iter().enumerate() {
            assert!(!course.gates.is_empty() && !course.ramps.is_empty());
            assert!(courses[..k].iter().all(|other| other != course));
        }
    }
}

// --- the tray -------------------------------------------------------------------------

#[test]
fn up_goes_faster_and_down_brakes() {
    for level in SKILLS {
        let far = |upward: f32| {
            let mut world = alone(level, 1, 1);
            for _ in 0..90 {
                world.step(&press(0.0, upward), DT);
            }
            world.player.along
        };
        assert!(far(1.0) > far(0.0) && far(0.0) > far(-1.0), "skill {level}");
    }
}

#[test]
fn left_and_right_steer() {
    for level in SKILLS {
        for across in [-1.0, 1.0] {
            let mut world = alone(level, 1, 1);
            let before = world.player.x;
            for _ in 0..30 {
                world.step(&press(across, 0.0), DT);
            }
            assert!((world.player.x - before) * across > 10.0, "skill {level}");
        }
    }
}

#[test]
fn deep_snow_stops_a_tray_until_it_is_steered_out() {
    for level in SKILLS {
        let mut world = alone(level, 2, 1);
        for _ in 0..60 * 8 {
            world.step(&press(1.0, 1.0), DT);
        }
        let stuck = world.player.along;
        assert!(world.player.speed < 1.0, "skill {level}: still moving");
        for _ in 0..60 * 5 {
            world.step(&press(0.0, 1.0), DT);
        }
        assert!(world.player.along - stuck < 5.0, "skill {level}: crept on");
        for _ in 0..60 * 6 {
            let input = follow(&world);
            world.step(&input, DT);
        }
        assert!(world.player.along - stuck > 300.0, "skill {level}: stuck");
    }
}

// --- tumbles, flags, ramps and bumps --------------------------------------------------

#[test]
fn a_tumble_costs_time_and_never_ends_the_run() {
    for level in SKILLS {
        let mut world = alone(level, 3, 1);
        let thing = *world
            .course
            .things
            .iter()
            .find(|thing| thing.along > 200.0)
            .unwrap();
        world.player.x = thing.at(world.run_time);
        world.player.along = thing.along - thing.kind.radius() - TRAY - 4.0;
        let (run, trays) = (world.number, world.trays);
        let mut tumbles = 0;
        for _ in 0..30 {
            world.player.x = thing.at(world.run_time);
            world.step(&Input::default(), DT);
            let fell = |event: &Event| matches!(event, Event::Tumbled { who: None, .. });
            tumbles += world.take_events().iter().filter(|&e| fell(e)).count();
        }
        assert_eq!(tumbles, 1, "skill {level}: {:?}", thing.kind);
        assert!(world.player.speed < 1.0);
        for _ in 0..60 * 4 {
            let input = follow(&world);
            world.step(&input, DT);
        }
        assert_eq!((world.phase, world.number), (Phase::Racing, run));
        assert_eq!(world.trays, trays, "a tumble cost a tray");
        assert!(
            world.player.speed > 50.0,
            "skill {level}: did not get going"
        );
    }
}

#[test]
fn flags_give_points_and_speed_and_missing_them_costs_nothing() {
    for level in SKILLS {
        let world = alone(level, 4, 1);
        let gate = world.course.gates[0];
        let pass = |off: f32| {
            let mut world = world.clone();
            world.player.along = gate.along - 20.0;
            world.player.x = gate.x + off;
            world.player.speed = world.skill.speed;
            for _ in 0..25 {
                world.step(&Input::default(), DT);
            }
            (world.score, world.player.along)
        };
        let (through, outside) = (pass(0.0), pass(gate.half + 15.0));
        assert!(through.0 > 0, "skill {level}: no points");
        assert!(through.1 > outside.1, "skill {level}: no faster");
        assert_eq!(outside.0, 0, "skill {level}");
        assert!(outside.1 - gate.along > 0.0, "skill {level}: held up");
    }
}

#[test]
fn a_ramp_sends_the_tray_into_the_air_over_whatever_is_there() {
    for level in SKILLS {
        let mut world = alone(level, 5, 1);
        let ramp = world.course.ramps[0];
        world.player.along = ramp.along - 5.0;
        world.player.x = ramp.x;
        world.player.speed = world.skill.speed;
        for _ in 0..12 {
            world.step(&Input::default(), DT);
        }
        assert!(world.player.is_flying(), "skill {level}");
        for _ in 0..90 {
            world.step(&Input::default(), DT);
        }
        assert!(!world.player.is_flying(), "skill {level}: never landed");
    }
}

#[test]
fn trays_that_touch_nudge_apart_and_nobody_tumbles() {
    for level in SKILLS {
        let mut world = alone(level, 6, 1);
        world.course.things.clear();
        world.player.along = 400.0;
        world.player.x = world.course.line(400.0);
        world.rivals[0].sled = world.player.clone();
        world.rivals[0].sled.x += TRAY;
        let mut bumped = false;
        for _ in 0..40 {
            world.step(&Input::default(), DT);
            for event in world.take_events() {
                bumped |= matches!(event, Event::Bumped { .. });
                assert!(!matches!(event, Event::Tumbled { .. }), "skill {level}");
            }
        }
        let (a, b) = (&world.player, &world.rivals[0].sled);
        let apart = (a.x - b.x).hypot(a.along - b.along);
        assert!(bumped && apart > 1.9 * TRAY, "skill {level}: {apart}");
    }
}

// --- the other kittens ----------------------------------------------------------------

#[test]
fn the_others_never_hurry_because_the_player_is_ahead() {
    for level in SKILLS {
        let after = |lead: f32| {
            let mut world = racing(level, 7, 1);
            world.player.along = lead;
            for _ in 0..60 * 10 {
                // Out of everyone's way, and always that far ahead.
                world.player.along = world
                    .rivals
                    .iter()
                    .fold(0.0, |far: f32, rival| far.max(rival.sled.along))
                    + lead;
                world.step(&press(0.0, -1.0), DT);
            }
            world
                .rivals
                .iter()
                .map(|rival| rival.sled.along)
                .collect::<Vec<_>>()
        };
        assert_eq!(after(700.0), after(2_500.0), "skill {level}");
    }
}

#[test]
fn the_others_wait_for_a_player_far_behind_only_at_skills_1_and_2() {
    for level in SKILLS {
        let after = |behind: f32| {
            let mut world = racing(level, 8, 1);
            for rival in &mut world.rivals {
                rival.sled.along += 3_000.0;
            }
            for _ in 0..60 * 5 {
                world.player.along = 3_000.0 - behind;
                world.step(&press(0.0, -1.0), DT);
            }
            world.rivals.iter().map(|r| r.sled.along).sum::<f32>()
        };
        // Near enough not to be waited for, but too far to be bumped.
        let (close, far) = (after(200.0), after(2_500.0));
        assert_eq!(
            far < close - 100.0,
            level <= 2,
            "skill {level}: {far} {close}"
        );
    }
}

// --- places, points and trays ---------------------------------------------------------

/// Puts the player at the finish once `ahead` of the others are home.
fn finish_behind(level: u8, ahead: usize) -> (World, Vec<Event>) {
    let mut world = racing(level, 9, 2);
    let length = world.course.length;
    for (k, rival) in world.rivals.iter_mut().enumerate() {
        rival.sled.along = if k < ahead { length - 1.0 } else { 0.0 };
        rival.sled.speed = 200.0;
    }
    for _ in 0..30 {
        if world.phase != Phase::Racing {
            break;
        }
        world.step(&Input::default(), DT);
    }
    let mut events = world.take_events();
    if world.phase == Phase::Racing {
        world.player.along = length - 1.0;
        world.player.speed = 200.0;
        for _ in 0..30 {
            world.step(&Input::default(), DT);
        }
        events.extend(world.take_events());
    }
    (world, events)
}

#[test]
fn falling_short_costs_one_tray_and_the_same_run_again() {
    for level in SKILLS {
        for ahead in 0..=RIVALS {
            let (mut world, _) = finish_behind(level, ahead);
            let enough = RIVALS - ahead >= TO_BEAT[usize::from(level) - 1];
            let name = format!("skill {level}, {ahead} ahead");
            assert_eq!(world.trays, if enough { 3 } else { 2 }, "{name}");
            let course = world.course.clone();
            while !matches!(world.phase, Phase::Ready | Phase::Racing) {
                world.step(&Input::default(), DT);
            }
            assert_eq!(world.number, if enough { 3 } else { 2 }, "{name}");
            assert_eq!(world.course == course, !enough, "{name}");
        }
    }
}

#[test]
fn a_better_place_is_worth_more() {
    for level in SKILLS {
        let most_ahead = RIVALS - TO_BEAT[usize::from(level) - 1];
        let mut last = u32::MAX;
        for ahead in 0..=most_ahead {
            let (_, events) = finish_behind(level, ahead);
            let (place, points) = place_of(&events).unwrap();
            assert_eq!(place, ahead + 1, "skill {level}");
            assert!(points > 0 && points < last, "skill {level}, place {place}");
            last = points;
        }
    }
}

#[test]
fn the_game_ends_when_no_tray_is_left() {
    for level in 2..=5 {
        let mut world = World::new(level, 10);
        while !world.is_finished() {
            assert!(world.time < LONGEST, "skill {level}: no end");
            world.step(&press(0.0, -1.0), DT);
        }
        assert_eq!((world.phase, world.trays), (Phase::Lost, 0));
    }
}

// --- whole games ----------------------------------------------------------------------

fn play(mut player: Player, level: u8, seed: u64) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        world.take_events();
    }
    world
}

#[test]
fn a_steady_player_can_win_at_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| play(Player::steady(level, seed), level, seed).phase == Phase::Won)
            .count();
        assert!(won >= 6, "skill {level}: won {won} of 12");
    }
}

#[test]
fn a_slow_and_clumsy_player_wins_at_skill_1() {
    for seed in 1..=12 {
        let world = play(Player::clumsy(seed), 1, seed);
        assert_eq!((world.phase, world.number), (Phase::Won, 8), "seed {seed}");
    }
}

#[test]
fn doing_nothing_or_holding_one_key_never_wins_and_never_piles_up_points() {
    for level in SKILLS {
        let fair = play(Player::steady(level, 1), level, 1).score;
        for (across, upward) in [(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            for seed in 1..=4 {
                let mut world = World::new(level, seed);
                for _ in 0..60 * 400 {
                    world.step(&press(across, upward), DT);
                    world.take_events();
                }
                let name = format!("skill {level}, seed {seed}, {across} {upward}");
                assert_ne!(world.phase, Phase::Won, "{name}");
                assert_eq!(world.number, 1, "{name}");
                assert!(world.score * 10 < fair, "{name}: {}", world.score);
            }
        }
    }
}
