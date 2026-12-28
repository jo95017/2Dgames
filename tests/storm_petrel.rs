//! Storm Petrel's rules, played through the same input a player uses.

use retro2d::storm_petrel::aircraft::{self, Aircraft, Damage, Flight};
use retro2d::storm_petrel::course::{FINISH, Stage};
use retro2d::storm_petrel::enemies::Kind;
use retro2d::storm_petrel::scores::{Entry, PLACES, Table};
use retro2d::storm_petrel::weapons::bomb_target;
use retro2d::storm_petrel::world::{DECK_HEIGHT, LIVES, SHIP_SPEED};
use retro2d::storm_petrel::{Event, Input, Loss, Phase, World};

const DT: f32 = 1.0 / 60.0;

fn idle() -> Input {
    Input::default()
}

fn climb() -> Input {
    Input {
        climb: 1.0,
        ..idle()
    }
}

/// Runs the world with one input and returns everything that happened.
fn run(world: &mut World, input: Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.step(&input, DT);
        events.extend(world.take_events());
    }
    events
}

/// A world with nobody in it, and the aircraft flying at a place on the route.
fn quiet_world(x: f32) -> World {
    let mut world = World::new(1, 1);
    world.enemies.clear();
    world.start_at(x);
    world.aircraft.shielded = 0.0;
    world
}

/// The aircraft hanging over the deck of the waiting ship.
fn over_the_deck(height: f32) -> World {
    let mut world = quiet_world(FINISH - 2_000.0);
    run(&mut world, idle(), DT * 2.0);
    assert!(world.ship.home);
    world.aircraft.pos.x = world.ship.x;
    world.aircraft.pos.y = DECK_HEIGHT + aircraft::WHEELS + height;
    world.aircraft.vel = macroquad::math::vec2(SHIP_SPEED, 0.0);
    world.aircraft.throttle = 0.0;
    world
}

#[test]
fn the_aircraft_waits_on_the_moving_deck_until_told_to_climb() {
    let mut world = World::new(1, 1);
    let start = world.aircraft.pos;

    run(
        &mut world,
        Input {
            throttle: 1.0,
            ..idle()
        },
        2.0,
    );
    assert_eq!(world.phase, Phase::Ready);
    assert_eq!(world.aircraft.pos.y, start.y);
    assert!((world.aircraft.pos.x - start.x - SHIP_SPEED * 2.0).abs() < 2.0);
}

#[test]
fn it_lifts_off_vertically_and_then_flies_forward() {
    let mut world = World::new(1, 1);

    let events = run(&mut world, climb(), 1.5);
    assert!(events.contains(&Event::Lifted));
    assert!(world.height() > 80.0);
    assert!(
        (world.aircraft.pos.x - world.ship.x).abs() < 90.0,
        "drifted off the deck"
    );

    run(
        &mut world,
        Input {
            throttle: 1.0,
            ..idle()
        },
        4.0,
    );
    assert!(world.aircraft.vel.x > 400.0);
    assert!(world.aircraft.pos.x > world.ship.x + 500.0);
}

/// Fuel left on reaching the ship at a steady throttle, or how far it got without.
fn trip(throttle: f32) -> Result<f32, f32> {
    let mut world = quiet_world(400.0);
    world.aircraft.fuel = aircraft::FULL_FUEL;
    while world.aircraft.pos.x < FINISH {
        world.enemies.clear();
        // Held level and clear of the land: only the engine is being tested.
        let x = world.aircraft.pos.x;
        let roof = world.course.roof(x).min(700.0);
        world.aircraft.pos.y = (world.course.surface(x) + roof) / 2.0;
        world.aircraft.vel.y = 0.0;
        world.aircraft.throttle = throttle;
        world.aircraft.shielded = 1.0;
        world.aircraft.hull = aircraft::FULL_HULL;
        world.shots.clear();
        world.missiles.clear();
        world.step(&idle(), DT);
        if world.aircraft.fuel <= 0.0 {
            return Err(world.aircraft.pos.x);
        }
    }
    Ok(world.aircraft.fuel)
}

#[test]
fn cruising_gets_home_with_fuel_and_full_throttle_does_not() {
    let left = trip(0.55).expect("cruising ran out of fuel");
    assert!(left > 15.0, "only {left} left");

    let reached = trip(1.0).expect_err("full throttle got home");
    assert!(reached > FINISH * 0.4, "ran out at once, at {reached}");
    assert!(reached < FINISH * 0.95);
}

#[test]
fn an_empty_tank_brings_the_aircraft_down() {
    let mut world = quiet_world(5_000.0);
    world.aircraft.fuel = 0.05;

    let events = run(&mut world, climb(), 1.2);
    assert!(events.contains(&Event::Flameout));
    assert!(world.aircraft.vel.y < 0.0);
}

#[test]
fn the_cannon_overheats_and_recovers() {
    let mut world = quiet_world(5_000.0);
    let fire = Input {
        cannon: true,
        climb: 0.1,
        ..idle()
    };

    let events = run(&mut world, fire, 4.0);
    assert!(events.contains(&Event::Overheated));
    assert!(world.aircraft.overheated);

    let events = run(&mut world, fire, 0.5);
    assert!(
        events.contains(&Event::Cannon) || world.aircraft.overheated,
        "an overheated cannon must stay silent until it cools"
    );

    run(&mut world, idle(), 4.5);
    assert!(!world.aircraft.overheated);
    assert!(run(&mut world, fire, 0.5).contains(&Event::Cannon));
}

#[test]
fn an_overheated_cannon_does_not_fire() {
    let mut world = quiet_world(5_000.0);
    world.aircraft.heat = 100.0;
    world.aircraft.overheated = true;

    let events = run(
        &mut world,
        Input {
            cannon: true,
            ..idle()
        },
        1.0,
    );
    assert!(!events.contains(&Event::Cannon));
}

#[test]
fn a_bomb_keeps_the_speed_of_the_aircraft_and_lands_where_predicted() {
    let distance = |speed: f32| {
        let mut world = quiet_world(5_000.0);
        world.aircraft.pos.y = 300.0;
        world.aircraft.vel = macroquad::math::vec2(speed, 0.0);
        world.aircraft.throttle = speed / aircraft::TOP_SPEED;
        let from = world.aircraft.pos.x;
        let predicted = bomb_target(world.aircraft.pos, world.aircraft.vel, &world.course).x;

        let bomb = Input {
            bomb: true,
            ..idle()
        };
        for _ in 0..240 {
            world.step(&bomb, DT);
            for event in world.take_events() {
                if let Event::Splash { at, big: true } = event {
                    assert!((at.x - predicted).abs() < 25.0, "{} not {predicted}", at.x);
                    return at.x - from;
                }
            }
        }
        panic!("the bomb never landed");
    };

    let (slow, fast) = (distance(200.0), distance(400.0));
    assert!((fast / slow - 2.0).abs() < 0.1, "{slow} and {fast}");
}

#[test]
fn a_held_trigger_drops_one_bomb() {
    let mut world = quiet_world(5_000.0);
    let bomb = Input {
        bomb: true,
        ..idle()
    };

    run(&mut world, bomb, 0.5);
    assert_eq!(world.aircraft.bombs, aircraft::FULL_BOMBS - 1);
}

#[test]
fn damage_comes_in_stages() {
    let mut craft = Aircraft::new(macroquad::math::Vec2::ZERO);
    let skill = retro2d::storm_petrel::Skill::new(3);
    let mut stages = vec![craft.damage()];

    while craft.damage() != Damage::Wrecked {
        craft.shielded = 0.0;
        craft.flight = Flight::Flying;
        assert!(craft.hurt(10.0, &skill) > 0.0);
        if stages.last() != Some(&craft.damage()) {
            stages.push(craft.damage());
        }
    }
    assert_eq!(
        stages,
        [
            Damage::None,
            Damage::Light,
            Damage::Heavy,
            Damage::Critical,
            Damage::Wrecked
        ]
    );
}

#[test]
fn no_single_hit_destroys_a_healthy_aircraft_at_any_skill() {
    for level in 1..=5 {
        let mut craft = Aircraft::new(macroquad::math::Vec2::ZERO);
        craft.flight = Flight::Flying;
        // A missile, the worst thing the enemy has.
        craft.hurt(32.0, &retro2d::storm_petrel::Skill::new(level));
        assert!(craft.hull > 50.0);
    }
}

#[test]
fn touching_the_sea_hurts_but_does_not_kill() {
    let mut world = quiet_world(5_000.0);
    let dive = Input {
        climb: -1.0,
        ..idle()
    };

    let events = run(&mut world, dive, 1.0);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Scraped { water: true, .. }))
    );
    assert_eq!(world.phase, Phase::Flying);
    assert!(world.aircraft.hull < aircraft::FULL_HULL);
}

#[test]
fn every_mast_left_standing_brings_fighters_sooner() {
    // Time in the storm before the first formation arrives.
    let arrival = |masts_destroyed: u32| {
        let mut world = World::new(1, 1);
        assert!(world.masts_total >= 3);
        world.enemies.clear();
        world.tally.masts = masts_destroyed.min(world.masts_total);
        world.start_at(Stage::Storm.start() - 50.0);
        for step in 0..2400 {
            world.aircraft.pos.y = 400.0;
            world.step(&idle(), DT);
            if world
                .take_events()
                .contains(&Event::Fighters { behind: true })
            {
                return step as f32 * DT;
            }
        }
        panic!("no fighters came");
    };

    let (none, one, all) = (arrival(0), arrival(1), arrival(u32::MAX));
    assert!(none < one, "{none} then {one}");
    assert!(one < all, "{one} then {all}");
}

#[test]
fn destroying_a_mast_counts() {
    let mut world = World::new(1, 1);
    let mast = world
        .enemies
        .iter()
        .find(|e| e.kind == Kind::Mast)
        .expect("there are always masts")
        .pos;
    let before = world.masts_standing();
    world.enemies.retain(|e| e.kind == Kind::Mast);
    world.start_at(mast.x - 700.0);
    world.aircraft.pos.y = mast.y;

    run(
        &mut world,
        Input {
            cannon: true,
            ..idle()
        },
        1.5,
    );
    assert_eq!(world.masts_standing(), before - 1);
}

#[test]
fn missiles_come_only_when_the_aircraft_is_high() {
    let missiles = |height: f32| {
        let mut world = World::new(3, 1);
        world.enemies.retain(|e| e.kind == Kind::Corvette);
        world.start_at(world.enemies[0].pos.x - 1_000.0);
        world.aircraft.throttle = 0.1;
        let mut launched = false;
        for _ in 0..240 {
            world.aircraft.pos.y = height;
            world.aircraft.shielded = 1.0;
            world.step(&idle(), DT);
            launched |= world
                .take_events()
                .iter()
                .any(|e| matches!(e, Event::MissileAway { .. }));
        }
        launched
    };

    assert!(missiles(300.0));
    assert!(!missiles(aircraft::RADAR_FLOOR - 20.0));
}

#[test]
fn a_gentle_landing_ends_the_mission() {
    let mut world = over_the_deck(60.0);
    let descend = Input {
        climb: -0.5,
        ..idle()
    };

    let events = run(&mut world, descend, 3.0);
    assert!(events.contains(&Event::Touchdown { gentle: true }));
    assert_eq!(world.phase, Phase::Landed);
    assert!(!world.tally.bonuses.is_empty());
}

#[test]
fn a_hard_landing_is_refused() {
    let mut world = over_the_deck(60.0);
    let plunge = Input {
        climb: -1.0,
        ..idle()
    };

    let events = run(&mut world, plunge, 0.8);
    assert!(events.contains(&Event::Touchdown { gentle: false }));
    assert_ne!(world.phase, Phase::Landed);
    assert!(world.aircraft.hull < aircraft::FULL_HULL);
}

#[test]
fn a_landing_at_speed_is_refused() {
    let mut world = over_the_deck(4.0);
    world.aircraft.vel.x = 260.0;
    world.aircraft.throttle = 0.4;

    let events = run(
        &mut world,
        Input {
            climb: -0.4,
            ..idle()
        },
        0.4,
    );
    assert!(events.contains(&Event::Touchdown { gentle: false }));
    assert_ne!(world.phase, Phase::Landed);
}

#[test]
fn ejecting_needs_the_key_held_and_saves_the_pilot() {
    let mut world = quiet_world(30_000.0);
    let eject = Input {
        eject: true,
        climb: 0.3,
        ..idle()
    };

    run(&mut world, eject, 0.3);
    run(&mut world, climb(), 0.1);
    assert_eq!(world.phase, Phase::Flying, "a tap must not eject");

    let events = run(&mut world, eject, 1.0);
    assert!(events.contains(&Event::AircraftLost(Loss::Ejected)));
    assert_eq!(world.airframes, LIVES - 1);
    assert_eq!(world.pilots, LIVES);

    let events = run(&mut world, idle(), 2.5);
    assert!(events.contains(&Event::Relaunched));
    assert!(
        world.aircraft.pos.x > 29_000.0,
        "a saved pilot resumes close by"
    );
}

#[test]
fn a_crash_loses_the_pilot_and_restarts_the_stage() {
    let mut world = quiet_world(30_000.0);
    world.aircraft.hull = 0.0;

    let events = run(&mut world, idle(), 7.0);
    assert!(events.contains(&Event::OutOfControl));
    assert!(events.contains(&Event::AircraftLost(Loss::Crashed)));
    assert_eq!(world.pilots, LIVES - 1);
    assert!(events.contains(&Event::Relaunched));
    assert!(world.aircraft.pos.x < 24_000.0);
}

#[test]
fn three_lost_aircraft_end_the_game() {
    let mut world = quiet_world(30_000.0);
    let eject = Input {
        eject: true,
        ..idle()
    };

    let mut over = false;
    for _ in 0..LIVES {
        over |= run(&mut world, eject, 1.0).contains(&Event::GameOver);
        over |= run(&mut world, idle(), 3.0).contains(&Event::GameOver);
    }
    assert!(over);
    assert_eq!(world.phase, Phase::Over);
    assert_eq!(world.airframes, 0);
}

/// Plays a whole mission. Returns the world as it ended.
fn play(level: u8, seed: u64) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() && world.time < 600.0 {
        let input = world.autopilot();
        world.step(&input, DT);
        world.take_events();
    }
    world
}

#[test]
fn the_autopilot_completes_the_mission() {
    for seed in 1..=8 {
        let world = play(1, seed);
        assert_eq!(
            world.phase,
            Phase::Landed,
            "seed {seed} at {}",
            world.aircraft.pos
        );
        assert!(
            (240.0..=420.0).contains(&world.time),
            "seed {seed} took {} s",
            world.time
        );
        assert!(world.aircraft.fuel > 0.0);
    }
}

#[test]
fn the_same_seed_gives_the_same_mission() {
    let (a, b) = (play(2, 5), play(2, 5));
    assert_eq!((a.score, a.time), (b.score, b.time));
}

fn scratch(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("storm-petrel-test-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    folder.join(name)
}

fn entry(score: u32) -> Entry {
    Entry {
        name: "ABC".into(),
        score,
        skill: 2,
    }
}

#[test]
fn high_scores_survive_saving_and_stay_in_order() {
    let file = scratch("kept.txt");
    let mut table = Table::default();
    for score in [300, 900, 100, 500] {
        table.insert(entry(score));
    }
    table.save(&file).unwrap();

    let loaded = Table::load(&file);
    assert_eq!(loaded, table);
    let scores: Vec<u32> = loaded.entries.iter().map(|e| e.score).collect();
    assert_eq!(scores, [900, 500, 300, 100]);
}

#[test]
fn a_full_table_keeps_only_the_best() {
    let mut table = Table::default();
    for score in 1..=PLACES as u32 + 3 {
        table.insert(entry(score * 10));
    }
    assert_eq!(table.entries.len(), PLACES);
    assert!(!table.admits(10));
    assert_eq!(table.insert(entry(5)), None);
    assert_eq!(table.insert(entry(99_999)), Some(0));
}

#[test]
fn a_missing_score_file_gives_an_empty_table() {
    assert_eq!(Table::load(&scratch("never-written.txt")), Table::default());
}

#[test]
fn a_damaged_score_file_keeps_only_what_makes_sense() {
    let file = scratch("damaged.txt");
    let mut bytes = b"500 2 ABC\n\xff\xfe\x00rubbish\n-4 1 BAD\n99999999999 1 BIG\n70 9 ABC\n\n80 1 toolong\n60 1 XYZ".to_vec();
    std::fs::write(&file, &bytes).unwrap();
    let scores: Vec<u32> = Table::load(&file).entries.iter().map(|e| e.score).collect();
    assert_eq!(scores, [500, 60]);

    bytes = vec![0xff; 100_000];
    std::fs::write(&file, &bytes).unwrap();
    assert_eq!(Table::load(&file), Table::default());
}
