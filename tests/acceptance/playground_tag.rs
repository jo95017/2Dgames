//! What the player asked for in Playground Tag: children playing tag in an open playground,
//! where nowhere is safe to hang about, and who can be given names.

use macroquad::math::{Vec2, vec2};
use retro2d::playground_tag::names::Names;
use retro2d::playground_tag::playgrounds::PLANS;
use retro2d::playground_tag::world::ROUNDS;
use retro2d::playground_tag::yard::{Cell, Yard};
use retro2d::playground_tag::{CHILDREN, Event, Input, Nature, PLAYER, Phase, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

/// A playground with the clock running, and the opening count done with.
fn playing(level: u8, seed: u64) -> World {
    let mut world = World::new(level, seed);
    while world.phase != Phase::Playing || world.counting().is_some() {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

fn press(across: f32, down: f32) -> Input {
    Input {
        want: vec2(across, down),
        dash: false,
    }
}

/// Puts a child next to the player, close enough to touch.
fn stand_by_player(world: &mut World, who: usize) {
    let at = world.children[PLAYER].cell();
    world.children[who].put(at);
}

/// Sends everybody but the player to the far side of the playground.
fn clear_the_others(world: &mut World) {
    let far = world
        .yard
        .farthest_from(world.children[PLAYER].cell())
        .expect("a playground has room");
    for child in &mut world.children[1..] {
        child.put(far);
    }
}

/// Plays a whole game on autopilot, looking at the world after every step.
fn watch_game(level: u8, seed: u64, mut look: impl FnMut(&World, &[Event])) {
    let mut world = World::new(level, seed);
    while !world.is_finished() && world.time < 900.0 {
        let input = world.autopilot();
        world.step(&input, DT);
        let events = world.take_events();
        look(&world, &events);
    }
    assert!(world.is_finished(), "skill {level}: the game never ended");
}

#[test]
fn being_it_passes_on_by_touch() {
    let mut world = playing(1, 1);
    world.make_it(2);
    world.finish_count();
    stand_by_player(&mut world, 2);
    world.step(&Input::default(), DT);
    assert_eq!(world.it, PLAYER);

    world.finish_count();
    clear_the_others(&mut world);
    world.children[3].safe = 0.0;
    stand_by_player(&mut world, 3);
    world.step(&Input::default(), DT);
    assert_eq!(world.it, 3);
}

#[test]
fn a_child_just_tagged_counts_to_three_before_anyone_can_be_tagged_back() {
    for level in SKILLS {
        let mut world = playing(level, 1);
        world.make_it(2);
        world.finish_count();
        clear_the_others(&mut world);
        stand_by_player(&mut world, 2);
        world.step(&Input::default(), DT);
        assert_eq!(world.it, PLAYER);
        world.take_events();

        let mut heard = Vec::new();
        while world.counting().is_some() {
            // The child who did the tagging stays within reach, and is still safe.
            stand_by_player(&mut world, 2);
            world.step(&Input::default(), DT);
            assert_eq!(world.it, PLAYER, "skill {level}: tagged straight back");
            for event in world.take_events() {
                if let Event::Count { number } = event {
                    heard.push(number);
                }
            }
        }
        // "One" was called with the tag itself.
        assert_eq!(heard, [2, 3], "skill {level}");
    }
}

#[test]
fn only_a_player_who_is_not_it_collects_marbles() {
    let mut world = playing(1, 1);
    clear_the_others(&mut world);
    let left = world.marbles.len();
    let marble = world.marbles[0];

    world.make_it(PLAYER);
    world.finish_count();
    world.children[PLAYER].put(marble);
    world.step(&Input::default(), DT);
    assert_eq!(world.marbles.len(), left);

    world.make_it(1);
    world.children[PLAYER].put(marble);
    world.step(&Input::default(), DT);
    assert_eq!(world.marbles.len(), left - 1);
}

#[test]
fn the_player_runs_any_way_and_stops_on_letting_go() {
    for way in [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 1.0)] {
        let mut world = playing(1, 1);
        clear_the_others(&mut world);
        world.children[PLAYER].put(Cell::new(1, 1));
        let before = world.children[PLAYER].at;
        for _ in 0..12 {
            world.step(&press(way.x, way.y), DT);
        }
        let ran = world.children[PLAYER].at - before;
        assert!(ran.normalize().dot(way.normalize()) > 0.99, "ran {ran}");
        // A slanting run is no faster than a straight one.
        assert!((ran.length() - world.skill.player_pace * 12.0 * DT).abs() < 0.05);

        let stopped = world.children[PLAYER].at;
        for _ in 0..30 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.children[PLAYER].at, stopped);
    }
}

#[test]
fn the_playgrounds_are_open_with_no_corridors_and_no_tunnels() {
    for (round, plan) in PLANS.iter().enumerate() {
        let yard = Yard::new(plan);
        let inside = (yard.width() - 2) * (yard.height() - 2);
        let open = yard.open().len() as i32;
        assert!(open * 4 >= inside * 3, "{round}: only {open} of {inside}");
        assert!(!yard.things().is_empty(), "{round}: nothing to dodge round");

        for &cell in yard.open() {
            // Two can run side by side everywhere.
            let roomy = [(0, 0), (-1, 0), (0, -1), (-1, -1)].iter().any(|(x, y)| {
                [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .iter()
                    .all(|(a, b)| yard.is_open(Cell::new(cell.x + x + a, cell.y + y + b)))
            });
            assert!(roomy, "{round}: a corridor at {cell:?}");
            let edge = cell.x == 0 || cell.x == yard.width() - 1;
            assert!(!edge, "{round}: a tunnel at {cell:?}");
        }
    }
}

#[test]
fn nowhere_has_a_long_way_round_to_it() {
    for (round, plan) in PLANS.iter().enumerate() {
        let yard = Yard::new(plan);
        for &here in yard.open() {
            let (mut count, mut total) = (0.0, 0.0);
            for &there in yard.open() {
                let straight = here.centre().distance(there.centre());
                if straight > 0.0 && straight <= 5.0 {
                    count += 1.0;
                    total += yard.steps(there, here) / straight;
                }
            }
            let round_about = total / count;
            assert!(
                round_about <= 1.5,
                "{round}: {here:?} is {round_about} times as far as it looks"
            );
        }
    }
}

/// Only ever drifts to wherever is farthest from whoever is it.
fn hang_about(world: &World) -> Input {
    let me = &world.children[PLAYER];
    let it = world.children[world.it].cell();
    let mut best = (world.yard.steps(it, me.cell()), Vec2::ZERO);
    for (cell, _) in world.yard.exits(me.cell()) {
        let far = world.yard.steps(it, cell);
        if far > best.0 {
            best = (far, (cell.centre() - me.at).normalize_or_zero());
        }
    }
    press(best.1.x, best.1.y)
}

#[test]
fn a_player_who_hangs_about_is_soon_caught() {
    for level in SKILLS {
        let (mut fleeing, mut caught) = (0.0, 0.0);
        for seed in 1..=12 {
            let mut world = World::new(level, seed);
            while !world.is_finished() && world.time < 900.0 {
                let input = if world.it == PLAYER {
                    world.autopilot()
                } else {
                    hang_about(&world)
                };
                if world.phase == Phase::Playing && world.it != PLAYER {
                    fleeing += DT;
                }
                world.step(&input, DT);
                for event in world.take_events() {
                    caught += f32::from(u8::from(matches!(
                        event,
                        Event::Tagged { who: PLAYER, .. }
                    )));
                }
            }
        }
        let every = fleeing / f32::max(caught, 1.0);
        println!("skill {level}: caught every {every} s");
        let most = if level == 5 { 15.0 } else { 60.0 };
        assert!(every <= most, "skill {level}: only every {every} s");
    }
}

#[test]
fn a_beginner_can_outrun_whoever_is_it() {
    let skill = World::new(1, 1).skill;
    assert!(skill.chase_pace < skill.player_pace * 0.75);
}

#[test]
fn the_four_others_have_four_different_natures() {
    let world = World::new(3, 1);
    let mut natures: Vec<Nature> = world.children[1..]
        .iter()
        .filter_map(|c| c.nature)
        .collect();
    natures.sort_by_key(|n| *n as u8);
    natures.dedup();
    assert_eq!(natures.len(), CHILDREN - 1);
    assert!(world.children[PLAYER].nature.is_none());
}

#[test]
fn the_others_never_stick_in_a_wall_or_dither() {
    for level in SKILLS {
        let mut turned = [f32::NEG_INFINITY; CHILDREN];
        let mut before = [None::<Vec2>; CHILDREN];
        // Where each was last seen to have got to, and for how long since.
        let mut stood = [(Vec2::ZERO, 0.0_f32); CHILDREN];
        let mut round = usize::MAX;
        watch_game(level, 3, |world, _| {
            if world.round != round || world.phase != Phase::Playing {
                round = world.round;
                turned = [f32::NEG_INFINITY; CHILDREN];
                before = [None; CHILDREN];
                stood = [(Vec2::ZERO, 0.0); CHILDREN];
                return;
            }
            for who in 1..CHILDREN {
                let child = &world.children[who];
                assert!(world.yard.is_open(child.cell()), "in a wall");

                let doubled_back = child
                    .heading
                    .zip(before[who])
                    .is_some_and(|(now, then)| now.dot(then) < -0.5);
                if doubled_back {
                    let since = world.time - turned[who];
                    assert!(since > 0.4, "skill {level}: child {who} dithers");
                    turned[who] = world.time;
                }
                before[who] = child.heading.or(before[who]);

                if child.at.distance(stood[who].0) > 0.3 {
                    stood[who] = (child.at, 0.0);
                } else {
                    stood[who].1 += DT;
                }
                let chasing = world.it == who && world.counting().is_none();
                assert!(
                    !chasing || stood[who].1 < 5.0,
                    "skill {level}: child {who} is it, and stuck"
                );
            }
        });
    }
}

#[test]
fn nobody_picks_on_a_beginner() {
    // Being tagged is shared out: the player has no more than a fair share at skill 1.
    let (mut player, mut all) = (0, 0);
    for seed in 1..=4 {
        watch_game(1, seed, |_, events| {
            for event in events {
                if let Event::Tagged { who, .. } = event {
                    all += 1;
                    player += usize::from(*who == PLAYER);
                }
            }
        });
    }
    assert!(all > 20, "only {all} tags in four games");
    assert!(player * 4 <= all, "the player had {player} of {all} tags");
}

#[test]
fn the_player_both_chases_and_runs_away_in_every_game() {
    // Even a player whom nobody can catch gets a turn at being it.
    for level in SKILLS {
        let (mut chasing, mut fleeing) = (0.0, 0.0);
        watch_game(level, 1, |world, _| {
            if world.phase == Phase::Playing {
                if world.it == PLAYER {
                    chasing += DT;
                } else {
                    fleeing += DT;
                }
            }
        });
        assert!(chasing > 5.0, "skill {level}: only {chasing} s as it");
        assert!(fleeing > 60.0, "skill {level}: only {fleeing} s running");
    }
}

#[test]
fn a_treat_makes_the_player_fast_for_a_few_seconds() {
    let run = |treat: bool| {
        let mut world = playing(1, 1);
        clear_the_others(&mut world);
        world.children[PLAYER].put(Cell::new(1, 1));
        if treat {
            world.drop_treat(Cell::new(1, 1));
        }
        let mut distance = 0.0;
        for _ in 0..60 {
            clear_the_others(&mut world);
            let before = world.children[PLAYER].at;
            world.step(&press(1.0, 0.0), DT);
            distance += (world.children[PLAYER].at - before).length();
        }
        distance
    };
    assert!(run(true) > run(false) * 1.25);
}

#[test]
fn a_playtime_ends_with_the_bell_and_the_next_playground_differs() {
    let mut seen = Vec::new();
    watch_game(1, 1, |world, events| {
        if events.iter().any(|e| matches!(e, Event::Bell { .. })) {
            seen.push((world.round, world.yard.clone()));
        }
    });
    assert_eq!(seen.len(), ROUNDS, "a won game sees every playground");
    assert!(seen.len() >= 4);
    for (i, (_, yard)) in seen.iter().enumerate() {
        assert!(seen[i + 1..].iter().all(|(_, other)| other != yard));
    }
}

#[test]
fn being_tagged_costs_one_star_and_never_the_game_at_once() {
    for level in SKILLS {
        let mut world = playing(level, 1);
        let stars = world.stars;
        assert!(stars >= 3);
        world.make_it(1);
        world.finish_count();
        stand_by_player(&mut world, 1);
        world.step(&Input::default(), DT);
        assert_eq!(world.stars, stars - 1);
        assert!(!world.is_finished());
    }
}

#[test]
fn a_whole_game_takes_a_few_minutes() {
    for level in SKILLS {
        let mut time = 0.0;
        watch_game(level, 1, |world, _| time = world.time);
        assert!(
            (120.0..=480.0).contains(&time),
            "skill {level}: {time} seconds"
        );
    }
}

#[test]
fn all_five_children_can_be_named_and_the_names_are_kept() {
    let mut names = Names::default();
    for who in 0..CHILDREN {
        names.clear(who);
        for letter in *b"PAMELA" {
            names.push(who, letter);
        }
    }
    let kept = Names::parse(names.to_text().as_bytes());
    assert_eq!(kept, names);
    assert_eq!(kept.of(PLAYER), "PAMELA");
}
