//! What the player asked for in Playground Tag: a maze like an arcade chase, but with
//! children playing tag, who can be given names.

use retro2d::playground_tag::maze::{Cell, Dir};
use retro2d::playground_tag::names::Names;
use retro2d::playground_tag::world::ROUNDS;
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

fn press(dir: Dir) -> Input {
    Input {
        want: Some(dir),
        dash: false,
    }
}

/// Puts a child next to the player, close enough to touch.
fn stand_by_player(world: &mut World, who: usize) {
    let at = world.children[PLAYER].cell;
    world.children[who].put(at);
}

/// Sends everybody but the player to the far side of the playground.
fn clear_the_others(world: &mut World) {
    let far = world
        .maze
        .farthest_from(world.children[PLAYER].cell)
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
fn a_turn_pressed_early_is_remembered() {
    let mut world = playing(1, 1);
    clear_the_others(&mut world);
    // The top row runs right from the corner, and the first way down is under it.
    world.children[PLAYER].put(Cell::new(1, 1));
    let turn = (2..20)
        .find(|&x| world.maze.is_open(Cell::new(x, 2)))
        .expect("the top row has a way down");
    world.children[PLAYER].put(Cell::new(turn - 1, 1));
    world.step(&press(Dir::Right), DT);
    for _ in 0..4 {
        world.step(&Input::default(), DT);
    }
    // Pressed and let go before the corner.
    world.step(&press(Dir::Down), DT);
    for _ in 0..30 {
        world.step(&Input::default(), DT);
    }
    let cell = world.children[PLAYER].cell;
    assert!(cell.x == turn && cell.y > 1, "ended at {cell:?}");
}

#[test]
fn a_tunnel_leads_from_one_side_to_the_other() {
    for round in 0..ROUNDS {
        let mut world = World::on_playground(1, 1, round);
        while world.phase != Phase::Playing {
            world.step(&Input::default(), DT);
        }
        world.finish_count();
        let row = (0..world.maze.height())
            .find(|&y| world.maze.is_open(Cell::new(0, y)))
            .expect("every playground has a tunnel");
        clear_the_others(&mut world);
        world.children[PLAYER].put(Cell::new(0, row));
        for _ in 0..60 {
            world.step(&press(Dir::Left), DT);
        }
        assert!(world.children[PLAYER].cell.x > world.maze.width() / 2);
    }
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
        let mut before = [None; CHILDREN];
        let mut stood = [0.0_f32; CHILDREN];
        let mut round = usize::MAX;
        watch_game(level, 3, |world, _| {
            if world.round != round || world.phase != Phase::Playing {
                round = world.round;
                turned = [f32::NEG_INFINITY; CHILDREN];
                before = [None; CHILDREN];
                stood = [0.0; CHILDREN];
                return;
            }
            for who in 1..CHILDREN {
                let child = &world.children[who];
                assert!(world.maze.is_open(child.cell), "in a wall");

                let doubled_back = child.heading.is_some()
                    && before[who] == child.heading.map(|dir| dir.opposite());
                if doubled_back {
                    let since = world.time - turned[who];
                    assert!(since > 0.4, "skill {level}: child {who} dithers");
                    turned[who] = world.time;
                }
                if child.heading.is_some() {
                    before[who] = child.heading;
                    stood[who] = 0.0;
                } else {
                    stood[who] += DT;
                }
                let chasing = world.it == who && world.counting().is_none();
                assert!(
                    !chasing || stood[who] < 4.0,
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
            let before = world.children[PLAYER].at();
            world.step(&press(Dir::Right), DT);
            distance += (world.children[PLAYER].at() - before).length();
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
            seen.push((world.round, world.maze.clone()));
        }
    });
    assert_eq!(seen.len(), ROUNDS, "a won game sees every playground");
    assert!(seen.len() >= 4);
    for (i, (_, maze)) in seen.iter().enumerate() {
        assert!(seen[i + 1..].iter().all(|(_, other)| other != maze));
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
