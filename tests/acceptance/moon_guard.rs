//! What the player asked for: proper space invaders, defending a base on the Moon, for
//! everyone from a six-year-old at skill 1 to a grown-up at skill 5.

use std::collections::HashSet;

use retro2d::moon_guard::{
    Bomb, Capsule, Event, Input, Kind, Phase, Power, Shot, WAVES, World, waves,
};
use retro2d::shared::stage::WIDTH;

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

const REST: Input = Input {
    across: 0.0,
    fire: false,
};
const FIRE: Input = Input {
    across: 0.0,
    fire: true,
};

/// A wave with its invaders in place and marching.
fn wave(level: u8, number: usize) -> World {
    let mut world = World::at_wave(level, 7, number);
    while world.phase == Phase::Arriving {
        world.step(&REST, DT);
    }
    world.take_events();
    world
}

fn run(world: &mut World, input: &Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.step(input, DT);
        events.extend(world.take_events());
    }
    events
}

/// Marches with nobody shooting at anybody.
fn march(world: &mut World, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.bombs.clear();
        world.ship = None;
        world.step(&REST, DT);
        events.extend(world.take_events());
    }
    events
}

fn beats(events: &[Event]) -> usize {
    let beat = |e: &&Event| matches!(e, Event::March { .. });
    events.iter().filter(beat).count()
}

/// Puts one of the player's shots just under the first invader of a kind.
fn shoot(world: &mut World, kind: Kind) -> Vec<Event> {
    let target = world.invaders.iter().find(|i| i.kind == kind);
    let at = world.place(target.expect("that kind is in the wave"));
    world.shots = vec![Shot {
        at: at + macroquad::math::vec2(0.0, 40.0),
    }];
    let mut events = Vec::new();
    while !world.shots.is_empty() {
        world.step(&REST, DT);
        events.extend(world.take_events());
    }
    events
}

/// A bomb about to land on the cannon.
fn bomb_the_cannon(world: &mut World) {
    let at = world.cannon.place() - macroquad::math::vec2(0.0, 40.0);
    world.bombs = vec![Bomb {
        at,
        speed: 300.0,
        from: Kind::Drone,
    }];
}

// --- the march -------------------------------------------------------------------

#[test]
fn the_invaders_march_sideways_and_at_the_edge_step_down_and_turn() {
    for level in SKILLS {
        let mut world = wave(level, 1);
        let start = world.squads[0].clone();
        let (mut turned, mut low) = (false, start.at.y);
        for _ in 0..(120.0 / DT) as u32 {
            let before = world.squads[0].clone();
            march(&mut world, DT * 1.5);
            let now = &world.squads[0];
            for invader in &world.invaders {
                let x = world.place(invader).x;
                assert!((0.0..WIDTH).contains(&x), "skill {level}: off the picture");
            }
            if now.way != before.way {
                assert!(now.at.y > before.at.y, "skill {level}: turned, not lower");
                turned = true;
                break;
            }
            assert_eq!(now.at.y, before.at.y, "skill {level}: sank without turning");
            low = low.max(now.at.y);
        }
        assert!(turned, "skill {level}: never reached the edge");
    }
}

#[test]
fn the_march_and_its_beat_quicken_as_the_invaders_fall() {
    for level in SKILLS {
        let mut many = wave(level, 1);
        let mut few = many.clone();
        few.invaders.truncate(3);

        let (x, y) = (many.squads[0].at.x, few.squads[0].at.x);
        let (slow, quick) = (march(&mut many, 3.0), march(&mut few, 3.0));
        assert!(beats(&slow) >= 2, "skill {level}: no beat");
        assert!(beats(&quick) > beats(&slow) * 2, "skill {level}");
        let far = |world: &World, from: f32| (world.squads[0].at.x - from).abs();
        assert!(far(&few, y) > far(&many, x) * 2.0, "skill {level}");
    }
}

#[test]
fn the_last_invader_is_soon_caught() {
    for level in SKILLS {
        for number in 1..WAVES {
            let mut world = wave(level, number);
            world.invaders.truncate(1);
            let mut waited = 0.0;
            while world.phase == Phase::Fighting || world.phase == Phase::Down {
                let input = world.autopilot();
                run(&mut world, &input, DT * 1.5);
                waited += DT;
                assert!(waited < 15.0, "skill {level}, wave {number}");
            }
        }
    }
}

// --- the invaders ------------------------------------------------------------------

#[test]
fn there_are_at_least_three_kinds_worth_different_points() {
    let worth: HashSet<u32> = [Kind::Drone, Kind::Wasp, Kind::Eye]
        .into_iter()
        .map(Kind::points)
        .collect();
    assert_eq!(worth.len(), 3);

    let first = World::new(1, 1);
    let kinds: HashSet<Kind> = first.invaders.iter().map(|i| i.kind).collect();
    assert!(kinds.len() >= 3, "the first wave shows all three");
}

#[test]
fn a_splitter_breaks_into_two_small_ones() {
    let number = waves::first_with(Kind::Splitter).expect("a wave has splitters");
    let mut world = wave(1, number);
    let before = world.invaders.len();
    shoot(&mut world, Kind::Splitter);
    let shards = world.invaders.iter().filter(|i| i.kind == Kind::Shard);
    assert_eq!(shards.count(), 2);
    assert_eq!(world.invaders.len(), before + 1);
}

#[test]
fn a_warden_loses_its_front_shield_first_and_itself_second() {
    let number = waves::first_with(Kind::Warden).expect("a wave has wardens");
    let mut world = wave(1, number);
    let before = world.invaders.len();
    shoot(&mut world, Kind::Warden);
    assert_eq!(world.invaders.len(), before);
    shoot(&mut world, Kind::Warden);
    assert_eq!(world.invaders.len(), before - 1);
}

#[test]
fn hawks_dive_at_higher_skills_only_and_give_warning() {
    let number = waves::first_with(Kind::Hawk).expect("a wave has hawks");
    for level in SKILLS {
        let mut world = wave(level, number);
        let mut warned = None;
        let mut dived = false;
        for i in 0..(30.0 / DT) as u32 {
            world.cannon.safe = 1.0;
            for event in march(&mut world, DT * 1.5) {
                match event {
                    Event::DiveWarned { .. } => warned = Some(i),
                    Event::Dived { .. } => {
                        let since = i - warned.expect("a warning comes first");
                        assert!(since as f32 * DT > 0.5, "skill {level}");
                        dived = true;
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(dived, level >= 3, "skill {level}");
    }
}

#[test]
fn in_some_waves_the_rows_march_opposite_ways() {
    let opposite = |number: &usize| {
        let world = World::at_wave(1, 1, *number);
        world.squads.iter().any(|s| s.way != world.squads[0].way)
    };
    assert!((1..WAVES).filter(opposite).count() >= 1);
}

// --- the cannon --------------------------------------------------------------------

#[test]
fn the_cannon_moves_both_ways_stays_in_the_picture_and_fires_up() {
    let mut world = wave(1, 1);
    let start = world.cannon.x;
    for (across, right) in [(1.0, true), (-1.0, false)] {
        let input = Input {
            across,
            fire: false,
        };
        world.cannon.x = start;
        run(&mut world, &input, 0.3);
        assert_eq!(world.cannon.x > start, right);
        run(&mut world, &input, 6.0);
        assert!((20.0..WIDTH - 20.0).contains(&world.cannon.x));
    }

    let mut world = wave(1, 1);
    world.step(&FIRE, DT);
    let low = world.shots[0].at;
    world.step(&REST, DT);
    assert!(world.shots[0].at.y < low.y && world.shots[0].at.x == low.x);
}

#[test]
fn holding_space_keeps_firing_with_several_shots_at_first_and_two_at_most_by_skill_five() {
    let most = |level: u8| {
        let mut world = wave(level, 1);
        // Out at the side, where the shots fly all the way.
        world.cannon.x = 40.0;
        let mut most = 0;
        for _ in 0..240 {
            world.bombs.clear();
            world.step(&FIRE, DT);
            most = most.max(world.shots.len());
        }
        most
    };
    assert!(most(1) >= 4, "{}", most(1));
    assert!(most(2) >= 3, "{}", most(2));
    assert!((1..=2).contains(&most(5)), "{}", most(5));
}

#[test]
fn there_are_five_cannons_at_skill_one_and_three_at_skill_five() {
    assert_eq!(World::new(1, 1).cannons, 5);
    assert_eq!(World::new(5, 1).cannons, 3);
}

#[test]
fn a_hit_costs_one_cannon_and_the_next_is_protected_for_a_moment() {
    for level in SKILLS {
        let mut world = wave(level, 1);
        let cannons = world.cannons;
        bomb_the_cannon(&mut world);
        let events = run(&mut world, &REST, 0.3);
        assert!(events.iter().any(|e| matches!(e, Event::CannonLost { .. })));
        assert_eq!(world.cannons, cannons - 1);

        while world.phase == Phase::Down {
            world.step(&REST, DT);
        }
        assert!(world.cannon.safe > 1.0, "skill {level}: not protected");
        bomb_the_cannon(&mut world);
        run(&mut world, &REST, 0.3);
        assert_eq!(world.cannons, cannons - 1, "skill {level}");
    }
}

#[test]
fn the_game_is_over_when_every_cannon_is_lost() {
    for level in SKILLS {
        let mut world = wave(level, 1);
        world.cannons = 1;
        bomb_the_cannon(&mut world);
        run(&mut world, &REST, 0.3);
        assert_eq!(world.phase, Phase::Over, "skill {level}");
    }
}

#[test]
fn invaders_on_the_ground_end_the_game_but_at_skill_one_only_cost_a_cannon() {
    for level in SKILLS {
        let mut world = wave(level, 1);
        let (cannons, high) = (world.cannons, world.squads[0].at.y);
        world.squads[0].at.y += 330.0;
        let low = world.squads[0].at.y;
        world.step(&REST, DT);
        if level == 1 {
            assert_eq!(world.cannons, cannons - 1);
            assert_ne!(world.phase, Phase::Over);
            run(&mut world, &REST, 3.0);
            assert!(world.squads[0].at.y < (low + high) / 2.0, "not pushed back");
        } else {
            assert_eq!(world.phase, Phase::Over, "skill {level}");
        }
    }
}

#[test]
fn every_enemy_shot_leaves_time_and_room_to_dodge() {
    for level in SKILLS {
        for number in 1..=WAVES {
            let mut world = wave(level, number);
            for _ in 0..(40.0 / DT) as u32 {
                world.cannon.safe = 1.0;
                let input = world.autopilot();
                world.step(&input, DT);
                let fired = world.take_events();
                if !fired.iter().any(|e| matches!(e, Event::Bombed { .. })) {
                    continue;
                }
                let new = world.bombs.last().expect("it was just let go");
                assert!(
                    new.lands_in() > 0.5,
                    "skill {level}, wave {number}: no time"
                );
                // Those that land together leave a gap the cannon can sit in.
                for other in &world.bombs[..world.bombs.len() - 1] {
                    let together = (new.lands_in() - other.lands_in()).abs() < 0.3;
                    let gap = (new.at.x - other.at.x).abs();
                    assert!(!together || gap > 100.0, "skill {level}, wave {number}");
                }
            }
        }
    }
}

// --- the shields -------------------------------------------------------------------

#[test]
fn shields_crumble_a_piece_at_a_time_from_both_sides() {
    for level in SKILLS {
        for ours in [true, false] {
            let mut world = wave(level, 1);
            let whole = world.shields[1].pieces();
            let x = world.shields[1].middle();
            let mut left = whole;
            let mut hits = 0;
            while left > whole / 2 {
                hits += 1;
                assert!(hits < 200, "skill {level}: it never crumbles");
                world.bombs.clear();
                world.shots.clear();
                let x = x + (hits * 17 % 60) as f32 - 30.0;
                if ours {
                    let at = macroquad::math::vec2(x, world.cannon.place().y - 20.0);
                    world.shots.push(Shot { at });
                } else {
                    let at = macroquad::math::vec2(x, 480.0);
                    let from = Kind::Drone;
                    let speed = 300.0;
                    world.bombs.push(Bomb { at, speed, from });
                }
                for _ in 0..30 {
                    world.step(&REST, DT);
                }
                left = world.shields[1].pieces();
            }
            assert!(hits >= 4, "skill {level}: gone after {hits} hits");
        }
    }
}

// --- the bonus ship -----------------------------------------------------------------

#[test]
fn a_bonus_ship_crosses_now_and_then_and_leaves_a_power_when_shot() {
    for level in SKILLS {
        let mut world = wave(level, 1);
        let mut waited = 0.0;
        while world.ship.is_none() {
            world.bombs.clear();
            world.step(&REST, DT);
            waited += DT;
            assert!(waited < 40.0, "skill {level}: no ship came");
        }
        world.take_events();
        run(&mut world, &REST, 1.5);

        let ship = world.ship.as_ref().expect("it is still crossing");
        world.shots = vec![Shot {
            at: ship.at + macroquad::math::vec2(0.0, 24.0),
        }];
        let before = world.score;
        run(&mut world, &REST, 0.2);
        assert!(world.ship.is_none(), "skill {level}: missed");
        assert!(world.score - before > Kind::Hawk.points());
        assert!(world.capsule.is_some(), "skill {level}: it left nothing");
    }
}

fn collect(world: &mut World, power: Power) {
    world.capsule = Some(Capsule {
        power,
        at: world.cannon.place(),
        rest: 0.0,
    });
    world.step(&REST, DT);
    assert!(world.capsule.is_none(), "not collected");
}

#[test]
fn a_double_shot_fires_two_at_once() {
    let mut world = wave(5, 1);
    collect(&mut world, Power::Double);
    world.step(&FIRE, DT);
    assert_eq!(world.shots.len(), 2);
}

#[test]
fn a_repair_makes_the_shields_whole() {
    let mut world = wave(3, 1);
    let whole = world.shields[2].pieces();
    let x = world.shields[2].middle();
    world.bombs = vec![Bomb {
        at: macroquad::math::vec2(x, 480.0),
        speed: 300.0,
        from: Kind::Drone,
    }];
    run(&mut world, &REST, 0.5);
    assert!(world.shields[2].pieces() < whole);
    collect(&mut world, Power::Repair);
    assert_eq!(world.shields[2].pieces(), whole);
}

#[test]
fn a_slow_march_slows_them_for_a_while() {
    let mut plain = wave(4, 1);
    let mut slowed = plain.clone();
    collect(&mut slowed, Power::Slow);
    let (usual, slow) = (march(&mut plain, 5.0), march(&mut slowed, 5.0));
    assert!(beats(&slow) < beats(&usual));
    march(&mut slowed, 15.0);
    assert_eq!(slowed.slow, 0.0, "it wears off");
}

#[test]
fn a_spare_cannon_is_one_more_life() {
    let mut world = wave(3, 1);
    world.cannons = 2;
    collect(&mut world, Power::Spare);
    assert_eq!(world.cannons, 3);
}

// --- the whole game -------------------------------------------------------------------

#[test]
fn there_are_eight_different_waves_and_then_a_mothership() {
    assert_eq!(WAVES, 9);
    let mut seen = HashSet::new();
    for number in 1..WAVES {
        let world = World::at_wave(3, 1, number);
        assert!(world.mothership.is_none());
        let plan: Vec<String> = world
            .invaders
            .iter()
            .map(|i| format!("{:?}{:?}{}", i.kind, i.home, i.squad))
            .collect();
        assert!(seen.insert(plan), "wave {number} has been seen before");
    }
    assert!(World::at_wave(3, 1, WAVES).mothership.is_some());
}

#[test]
fn beating_the_mothership_wins() {
    let mut world = wave(1, WAVES);
    for _ in 0..(180.0 / DT) as u32 {
        let input = world.autopilot();
        world.cannon.safe = 1.0;
        world.step(&input, DT);
        if world.phase == Phase::Won {
            assert!(world.mothership.is_none() && world.invaders.is_empty());
            return;
        }
    }
    panic!("the mothership was still there after three minutes");
}
