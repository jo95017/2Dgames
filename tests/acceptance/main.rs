//! What the player asked for: real threats, over once passed, and simple weapons.

use std::collections::HashMap;

use retro2d::storm_petrel::aircraft;
use retro2d::storm_petrel::enemies::Kind;
use retro2d::storm_petrel::{Event, Input, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

/// Flies a whole mission on autopilot, looking at the world after every step.
fn watch_mission(level: u8, seed: u64, mut look: impl FnMut(&World, &[Event])) {
    let mut world = World::new(level, seed);
    while !world.is_finished() && world.time < 600.0 {
        let input = world.autopilot();
        world.step(&input, DT);
        let events = world.take_events();
        look(&world, &events);
    }
}

#[test]
fn nothing_hangs_in_the_air() {
    // Whatever is off the ground must be flying, and flying towards the player.
    for level in SKILLS {
        for seed in 1..=4 {
            watch_mission(level, seed, |world, _| {
                let near = |x: f32| (0.0..1_000.0).contains(&(x - world.aircraft.pos.x));
                for enemy in world.enemies.iter().filter(|e| near(e.pos.x)) {
                    let foot = enemy.pos.y - enemy.kind.half_size().y;
                    let up = foot - world.course.surface(enemy.pos.x);
                    assert!(
                        up.abs() < 1.0 || enemy.vel.x < -20.0,
                        "skill {level}: a {:?} hangs {up} up",
                        enemy.kind
                    );
                }
            });
        }
    }
}

#[test]
fn fighters_come_from_ahead_and_fly_straight_past() {
    for level in SKILLS {
        let mut seen = 0;
        watch_mission(level, 1, |world, events| {
            let fighters = || world.enemies.iter().filter(|e| e.kind == Kind::Fighter);
            for fighter in fighters() {
                assert!(
                    fighter.vel.x < 0.0 && fighter.vel.y == 0.0,
                    "skill {level}: a fighter turned, to {}",
                    fighter.vel
                );
            }
            if events.iter().any(|e| matches!(e, Event::Fighters { .. })) {
                for fighter in fighters().filter(|f| f.age < 0.05) {
                    seen += 1;
                    assert!(
                        fighter.pos.x > world.aircraft.pos.x + 900.0,
                        "skill {level}: a fighter came from {} ahead",
                        fighter.pos.x - world.aircraft.pos.x
                    );
                }
            }
        });
        assert!(seen > 0, "skill {level}: no fighters came");
    }
}

#[test]
fn missiles_never_turn() {
    let mut launched = 0;
    for level in SKILLS {
        let mut angles: HashMap<u32, f32> = HashMap::new();
        watch_mission(level, 1, |world, _| {
            for missile in &world.missiles {
                let first = *angles.entry(missile.serial).or_insert(missile.angle);
                assert_eq!(first, missile.angle, "skill {level}: a missile turned");
            }
        });
        launched += angles.len();
    }
    assert!(launched > 0, "no missile was ever fired");
}

#[test]
fn a_missile_is_dodged_by_climbing_away() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        world.enemies.clear();
        world.start_at(5_900.0);
        world.aircraft.pos.y = 300.0;

        let mut left_at = None;
        for step in 0..900 {
            let climb = if left_at.is_some() { 1.0 } else { 0.0 };
            world.aircraft.shielded = 0.0;
            // Only the missile is being tested.
            world.shots.clear();
            world.step(
                &Input {
                    climb,
                    ..Input::default()
                },
                DT,
            );
            for event in world.take_events() {
                match event {
                    Event::MissileAway { .. } if left_at.is_none() => {
                        left_at = Some(step);
                        world.enemies.clear();
                    }
                    Event::PlayerHit { .. } if left_at.is_some() => {
                        panic!("skill {level}: the missile hit")
                    }
                    _ => {}
                }
            }
        }
        assert!(left_at.is_some(), "skill {level}: no missile was fired");
    }
}

#[test]
fn nothing_fires_once_it_has_been_passed() {
    for level in SKILLS {
        watch_mission(level, 1, |world, events| {
            for event in events {
                if let Event::EnemyShot { at } | Event::MissileAway { at } = event {
                    assert!(
                        at.x >= world.aircraft.pos.x,
                        "skill {level}: {event:?} from {} behind",
                        world.aircraft.pos.x - at.x
                    );
                }
            }
        });
    }
}

/// Works one trigger for two minutes, in a cool aircraft with nobody about. Returns how
/// many times it fired, and whether it ran out.
fn fire_away(level: u8, press: impl Fn(u32) -> Input) -> (usize, bool) {
    let mut world = World::new(level, 1);
    world.enemies.clear();
    world.start_at(400.0);
    let (mut fired, mut empty) = (0, false);

    for step in 0..7_200 {
        world.enemies.clear();
        world.shots.clear();
        world.missiles.clear();
        world.aircraft.pos.y = world.course.surface(world.aircraft.pos.x) + 200.0;
        world.aircraft.vel.y = 0.0;
        world.aircraft.fuel = aircraft::FULL_FUEL;
        world.aircraft.heat = 0.0;
        world.step(&press(step), DT);
        for event in world.take_events() {
            fired += usize::from(matches!(event, Event::Cannon | Event::BombAway));
            empty |= event == Event::Empty;
        }
    }
    (fired, empty)
}

#[test]
fn bombs_and_rounds_are_unlimited_only_at_skills_1_and_2() {
    let bombing = |step: u32| Input {
        bomb: step.is_multiple_of(60),
        ..Input::default()
    };
    // Let go for a moment each second, so an empty cannon can say so.
    let shooting = |step: u32| Input {
        cannon: !step.is_multiple_of(60),
        ..Input::default()
    };

    for level in SKILLS {
        let (bombs, out_of_bombs) = fire_away(level, bombing);
        let (rounds, out_of_rounds) = fire_away(level, shooting);
        if level <= 2 {
            assert!(
                !out_of_bombs && bombs == 120,
                "skill {level}: {bombs} bombs"
            );
            assert!(
                !out_of_rounds && rounds > 1_000,
                "skill {level}: {rounds} rounds"
            );
        } else {
            assert!(out_of_bombs && bombs < 120, "skill {level}: {bombs} bombs");
            assert!(
                out_of_rounds && rounds < 1_000,
                "skill {level}: {rounds} rounds"
            );
        }
    }
}

#[test]
fn the_cannon_overheats_only_from_skill_3() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        world.enemies.clear();
        world.start_at(400.0);
        world.aircraft.pos.y = 400.0;
        let mut overheated = false;
        for _ in 0..600 {
            world.enemies.clear();
            world.aircraft.vel.y = 0.0;
            world.step(
                &Input {
                    cannon: true,
                    ..Input::default()
                },
                DT,
            );
            overheated |= world.take_events().contains(&Event::Overheated);
        }
        assert_eq!(overheated, level > 2, "skill {level}");
    }
}
