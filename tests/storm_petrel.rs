//! Storm Petrel's rules, played through the same input a player uses.

use retro2d::shared::scores::{Entry, PLACES, Table};
use retro2d::storm_petrel::aircraft::{self, Aircraft, Damage, Flight};
use retro2d::storm_petrel::course::{FINISH, Stage};
use retro2d::storm_petrel::enemies::Kind;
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
    quiet_world_at_skill(1, x)
}

fn quiet_world_at_skill(level: u8, x: f32) -> World {
    let mut world = World::new(level, 1);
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
    // Skill 1 carries fuel to spare.
    let mut world = quiet_world_at_skill(2, 400.0);
    world.aircraft.fuel = aircraft::FULL_FUEL;
    // Twenty minutes: far longer than any real trip, so a stalled one fails, not hangs.
    let limit = (20.0 * 60.0 / DT) as u32;

    for _ in 0..limit {
        if world.aircraft.pos.x >= FINISH {
            return Ok(world.aircraft.fuel);
        }

        world.enemies.clear();
        // Held level and clear of the land: only the engine is being tested.
        let x = world.aircraft.pos.x;
        world.aircraft.pos.y = world.course.surface(x) + 200.0;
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
    panic!("the trip never ended: stuck at {}", world.aircraft.pos.x)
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
    let mut world = quiet_world_at_skill(3, 5_000.0);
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
    let mut world = quiet_world_at_skill(3, 5_000.0);
    let bomb = Input {
        bomb: true,
        ..idle()
    };

    run(&mut world, bomb, 0.5);
    assert_eq!(world.aircraft.bombs, Some(aircraft::FULL_BOMBS - 1));
}

#[test]
fn damage_comes_in_stages() {
    let skill = retro2d::storm_petrel::Skill::new(3);
    let mut craft = Aircraft::new(macroquad::math::Vec2::ZERO, &skill);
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
        let skill = retro2d::storm_petrel::Skill::new(level);
        let mut craft = Aircraft::new(macroquad::math::Vec2::ZERO, &skill);
        craft.flight = Flight::Flying;
        // A missile, the worst thing the enemy has.
        craft.hurt(32.0, &skill);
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
            if world.take_events().contains(&Event::Fighters) {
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
fn a_landing_made_while_climbing_earns_no_more_than_a_soft_one() {
    // Just below the deck, and on the way up.
    let mut world = over_the_deck(-20.0);
    world.aircraft.vel.y = 150.0;
    world.step(&climb(), DT);
    assert_eq!(world.phase, Phase::Landed);
    let soft = world
        .tally
        .bonuses
        .iter()
        .find(|(name, _)| *name == "SOFT LANDING");
    assert_eq!(soft, Some(&("SOFT LANDING", 500)));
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

/// The picture stretches the fins by how far it has rolled, so more than half a turn either
/// way would draw them too long.
#[test]
fn a_falling_aircraft_rolls_over_and_over() {
    let mut world = quiet_world(30_000.0);
    world.aircraft.pos.y = 700.0;
    world.aircraft.hull = 0.0;
    let mut turned = 0.0;
    while world.phase == Phase::Flying {
        let before = world.aircraft.roll;
        world.step(&idle(), DT);
        let roll = world.aircraft.roll;
        assert!(roll.abs() <= std::f32::consts::PI + 0.001, "rolled {roll}");
        turned += (roll - before).rem_euclid(std::f32::consts::TAU);
    }
    assert!(turned > std::f32::consts::TAU, "only turned {turned}");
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

#[test]
fn the_sky_is_clear_above_the_ground_along_the_whole_route() {
    for level in 1..=5 {
        let mut world = quiet_world_at_skill(level, 400.0);
        let mut x = 400.0;
        while x < FINISH - 600.0 {
            let ground = world.course.surface(x);
            assert!(
                ground < aircraft::CEILING - 200.0,
                "skill {level}: no room to climb over {x}"
            );

            // Nothing may stop an aircraft, or a round, anywhere from low to the ceiling.
            let mut height = ground + 60.0;
            while height < aircraft::CEILING {
                world.enemies.clear();
                world.aircraft.pos = macroquad::math::vec2(x, height);
                world.aircraft.vel = macroquad::math::Vec2::ZERO;
                world.step(&idle(), DT);
                for event in world.take_events() {
                    assert!(
                        !matches!(event, Event::Scraped { .. } | Event::Explosion { .. }),
                        "skill {level}: {event:?} at {x}, {height}"
                    );
                }
                height += 90.0;
            }
            x += 180.0;
        }
    }
}

#[test]
fn a_peak_hides_the_aircraft_and_climbing_over_it_does_not() {
    let mut world = quiet_world(Stage::Caldera.start());
    let from = Stage::Caldera.start() + 3_000.0;
    let peak = (0..600)
        .map(|i| from + i as f32 * 20.0)
        .find(|&x| {
            let here = world.course.surface(x);
            here > 230.0 && here >= world.course.highest(x - 300.0, x + 300.0)
        })
        .expect("the Caldera has peaks");
    let top = world.course.surface(peak);

    world.aircraft.pos = macroquad::math::vec2(peak - 520.0, top - 20.0);
    assert!(
        world.height() > aircraft::RADAR_FLOOR,
        "not low, only masked"
    );
    assert!(!world.is_visible());
    world.aircraft.pos.y = top + 200.0;
    assert!(world.is_visible());
}

#[test]
fn fighters_come_in_every_stage() {
    let mut world = World::new(1, 1);
    let mut seen = Vec::new();
    while !world.is_finished() && world.time < 600.0 {
        let input = world.autopilot();
        world.step(&input, DT);
        if world.take_events().contains(&Event::Fighters) {
            seen.push(world.stage);
        }
    }

    for stage in Stage::ALL {
        assert!(seen.contains(&stage), "none in {stage:?}");
    }
}

#[test]
fn fighters_in_a_formation_never_overlap() {
    let world = meet_fighters(5);
    let half = Kind::Fighter.half_size();
    for (i, a) in world.enemies.iter().enumerate() {
        for b in &world.enemies[i + 1..] {
            let gap = (a.pos - b.pos).abs();
            assert!(gap.x > half.x * 2.0 || gap.y > half.y * 2.0, "{gap}");
        }
    }
}

#[test]
fn fighters_never_fly_through_anything_else() {
    for level in [1, 3, 5] {
        let mut world = World::new(level, 2);
        while !world.is_finished() && world.time < 600.0 {
            let input = world.autopilot();
            world.step(&input, DT);
            let fighters = world.enemies.iter().filter(|e| e.kind == Kind::Fighter);
            for fighter in fighters {
                for other in world.enemies.iter().filter(|e| e.kind != Kind::Fighter) {
                    let gap = (fighter.pos - other.pos).abs()
                        - fighter.kind.half_size()
                        - other.kind.half_size();
                    assert!(
                        gap.x > 0.0 || gap.y > 0.0,
                        "skill {level}: through a {:?} at {}",
                        other.kind,
                        other.pos
                    );
                }
            }
        }
    }
}

#[test]
fn a_helicopter_shoots_and_can_be_shot_down() {
    let mut world = World::new(1, 1);
    world.enemies.retain(|e| e.kind == Kind::Helicopter);
    let height = world.enemies[0].pos.y;
    world.start_at(world.enemies[0].pos.x - 1_200.0);

    let mut shot_at = false;
    for _ in 0..400 {
        world.aircraft.pos.y = height;
        world.aircraft.shielded = 1.0;
        let near = world.enemies[0].pos.x - world.aircraft.pos.x < 500.0;
        world.step(
            &Input {
                cannon: near,
                ..idle()
            },
            DT,
        );
        shot_at |= world
            .take_events()
            .iter()
            .any(|e| matches!(e, Event::EnemyShot { .. }));
        if world.tally.kills > 0 {
            break;
        }
    }
    assert!(shot_at, "it never fired");
    assert_eq!(world.tally.kills, 1);
}

/// Waits for the first patrol, with no other enemy about.
fn meet_fighters(level: u8) -> World {
    let mut world = quiet_world_at_skill(level, 5_900.0);
    world.aircraft.pos.y = 300.0;
    for _ in 0..600 {
        world.step(&idle(), DT);
        if world.take_events().contains(&Event::Fighters) {
            return world;
        }
    }
    panic!("no fighters came");
}

#[test]
fn skill_sets_the_number_of_fighters() {
    let numbers: Vec<usize> = (1..=5)
        .map(|level| meet_fighters(level).enemies.len())
        .collect();
    assert!(numbers[0] >= 2);
    assert!(numbers.is_sorted());
    assert!(numbers[4] > numbers[0]);
}

#[test]
fn fighters_shoot_launch_missiles_and_hit() {
    let mut world = meet_fighters(3);
    let events = run(&mut world, idle(), 8.0);

    assert!(events.iter().any(|e| matches!(e, Event::EnemyShot { .. })));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::MissileAway { .. }))
    );
    assert!(events.iter().any(|e| matches!(e, Event::PlayerHit { .. })));
}

#[test]
fn a_fighter_gives_warning_before_its_missile() {
    let mut world = meet_fighters(3);
    let mut warned = 0.0;
    for _ in 0..600 {
        if world.lock() > 0.05 {
            warned += DT;
        }
        world.step(&idle(), DT);
        if world
            .take_events()
            .iter()
            .any(|e| matches!(e, Event::MissileAway { .. }))
        {
            assert!(warned > 1.0, "only {warned} s of warning");
            return;
        }
    }
    panic!("no missile came");
}

#[test]
fn fighters_can_be_shot_down() {
    let mut world = meet_fighters(1);
    let before = world.score;
    for _ in 0..600 {
        // Held level with one fighter, as a player would.
        let Some(fighter) = world.enemies.first().map(|e| e.pos) else {
            break;
        };
        world.aircraft.pos.y = fighter.y;
        world.aircraft.shielded = 1.0;
        let cannon = fighter.x - world.aircraft.pos.x < 800.0;
        world.step(&Input { cannon, ..idle() }, DT);
        if world.tally.kills > 0 {
            break;
        }
    }
    assert!(world.tally.kills > 0, "the cannon destroyed nothing");
    assert!(world.score >= before + Kind::Fighter.points());
}

#[test]
fn targets_that_fire_back_are_worth_more() {
    let world = World::new(5, 1);
    let points = |armed: bool| {
        world
            .enemies
            .iter()
            .map(|e| e.kind)
            .filter(move |kind| kind.is_armed() == armed && *kind != Kind::Dome)
            .map(Kind::points)
    };
    assert!(points(true).min() > points(false).max());
    assert!(Some(Kind::Fighter.points()) > points(false).max());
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
fn the_top_skills_are_hard_but_can_be_won() {
    let landings = |level: u8| {
        (1..=24)
            .filter(|&seed| play(level, seed).phase == Phase::Landed)
            .count()
    };

    // The autopilot is a plain pilot, so what it can do a practised player can too.
    let (third, fourth, fifth) = (landings(3), landings(4), landings(5));
    assert!(fourth >= 12, "skill 4: {fourth} of 24");
    assert!(fifth >= 3, "skill 5: {fifth} of 24");
    assert!(
        third > fourth && fourth > fifth,
        "{third}, {fourth}, {fifth}"
    );
    println!("landings at skills 3 to 5: {third}, {fourth}, {fifth} of 24");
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
