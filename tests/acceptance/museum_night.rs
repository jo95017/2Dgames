//! What the player asked for in Museum Night.
//!
//! The figures here are the promises. How fast and how many are settings, in `skill.rs`.

use std::collections::{HashMap, HashSet, VecDeque};

use macroquad::math::{Vec2, vec2};

use retro2d::museum_night::autopilot::Player;
use retro2d::museum_night::{
    Armour, Bumper, DINOSAURS, Event, Goose, HALLS, Input, Keeper, Phase, World,
};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 3_600.0;

const STILL: Input = Input {
    across: 0.0,
    climb: 0.0,
    jump: false,
};
const LEFT: Input = Input {
    across: -1.0,
    ..STILL
};
const RIGHT: Input = Input {
    across: 1.0,
    ..STILL
};
const UP: Input = Input {
    climb: 1.0,
    ..STILL
};
const DOWN: Input = Input {
    climb: -1.0,
    ..STILL
};
const JUMP: Input = Input {
    jump: true,
    ..STILL
};

/// A hall under way, with nobody about but the player.
fn quiet(level: u8, seed: u64, hall: usize) -> World {
    let mut world = World::at_hall(level, seed, hall);
    for _ in 0..60 * 20 {
        if world.phase == Phase::Playing {
            world.keeper.safe = 0.0;
            empty(&mut world);
            world.take_events();
            return world;
        }
        world.step(&STILL, DT);
    }
    panic!("the hall never opened");
}

fn empty(world: &mut World) {
    world.armours.clear();
    world.goose = None;
    world.clock = None;
}

fn run(world: &mut World, input: &Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT).round() as usize {
        world.step(input, DT);
        events.extend(world.take_events());
    }
    events
}

fn bumps(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::Bumped { .. }))
        .count()
}

/// Puts the player in the middle of the widest floor there is, away from its ends.
fn on_a_wide_floor(world: &mut World) -> f32 {
    let floors = &world.layout().floors;
    let widest = floors
        .iter()
        .max_by(|a, b| (a.right - a.left).total_cmp(&(b.right - b.left)))
        .unwrap();
    let at = vec2((widest.left + widest.right) / 2.0, widest.y);
    world.keeper = Keeper::new(at);
    run(world, &STILL, 0.1);
    assert!(world.keeper.is_standing());
    at.y
}

// --- walking, climbing and jumping ----------------------------------------------------

#[test]
fn arrows_walk_and_space_jumps() {
    for level in SKILLS {
        let mut world = quiet(level, 1, 1);
        let floor = on_a_wide_floor(&mut world);
        let from = world.keeper.at;
        run(&mut world, &RIGHT, 0.3);
        assert!(world.keeper.at.x > from.x + 20.0);
        let from = world.keeper.at;
        run(&mut world, &LEFT, 0.5);
        assert!(world.keeper.at.x < from.x - 20.0);
        assert_eq!(world.keeper.at.y, floor);

        run(&mut world, &JUMP, 0.2);
        assert!(world.keeper.at.y < floor - 30.0, "skill {level}: no jump");
        run(&mut world, &STILL, 1.0);
        assert_eq!(world.keeper.at.y, floor);
    }
}

#[test]
fn a_ladder_can_be_climbed_to_its_top_and_down_again() {
    for hall in 1..=HALLS {
        let mut world = quiet(1, 1, hall);
        let ladders = world.layout().ladders.clone();
        assert!(!ladders.is_empty());
        for ladder in ladders {
            world.keeper = Keeper::new(vec2(ladder.x, ladder.bottom));
            run(&mut world, &UP, 8.0);
            assert!((world.keeper.at.y - ladder.top).abs() < 1.0, "hall {hall}");
            assert!(world.keeper.is_standing(), "hall {hall}: no floor on top");
            run(&mut world, &DOWN, 8.0);
            assert!((world.keeper.at.y - ladder.bottom).abs() < 1.0);
        }
    }
}

/// Walks off the right end of a floor. Returns the world as the player stepped into the air.
fn over_an_edge(level: u8) -> World {
    for hall in 1..=HALLS {
        let world = quiet(level, 1, hall);
        for floor in &world.layout().floors {
            let mut world = world.clone();
            world.keeper = Keeper::new(vec2(floor.right - 30.0, floor.y));
            run(&mut world, &STILL, 0.1);
            for _ in 0..60 {
                world.step(&RIGHT, DT);
                if !world.keeper.is_standing() {
                    return world;
                }
            }
        }
    }
    panic!("no floor has an end to walk off");
}

#[test]
fn a_jump_pressed_just_after_leaving_an_edge_still_counts() {
    for level in SKILLS {
        let edge = over_an_edge(level);
        let mut soon = edge.clone();
        run(&mut soon, &RIGHT, 0.05);
        let from = soon.keeper.at.y;
        run(&mut soon, &JUMP, 0.15);
        assert!(soon.keeper.at.y < from - 20.0, "skill {level}: too strict");

        let mut late = edge;
        run(&mut late, &RIGHT, 0.2);
        let from = late.keeper.at.y;
        run(&mut late, &JUMP, 0.05);
        assert!(late.keeper.at.y > from, "skill {level}: jumped on nothing");
    }
}

#[test]
fn a_jump_pressed_just_before_landing_still_counts() {
    for level in SKILLS {
        let mut world = quiet(level, 1, 1);
        let floor = on_a_wide_floor(&mut world);
        run(&mut world, &JUMP, DT);
        // Let go, and wait until the floor is a moment away.
        let mut last = world.clone();
        while !world.keeper.is_standing() {
            last = world.clone();
            world.step(&STILL, DT);
        }
        let mut before = quiet(level, 1, 1);
        before.keeper = last.keeper;
        before.keeper.at.y = floor - 20.0;
        run(&mut before, &JUMP, DT);
        assert!(!before.keeper.is_standing());
        run(&mut before, &STILL, 0.25);
        assert!(before.keeper.at.y < floor - 20.0, "skill {level}");
    }
}

#[test]
fn holding_jump_jumps_once() {
    let mut world = quiet(1, 1, 1);
    on_a_wide_floor(&mut world);
    let events = run(&mut world, &JUMP, 4.0);
    let jumps = events
        .iter()
        .filter(|event| matches!(event, Event::Jumped { .. }))
        .count();
    assert_eq!(jumps, 1);
}

// --- every bone can be reached --------------------------------------------------------

/// A place the player can be, told apart finely enough for searching.
///
/// For each lift, its height, the way it goes and how long it still waits.
type Place = (i32, i32, Vec<(i32, bool, i32)>);

fn place(world: &World) -> Place {
    let at = world.keeper.at;
    let lifts = world
        .lifts
        .iter()
        .map(|lift| {
            let waits = (lift.waiting.max(0.0) * 4.0) as i32;
            ((lift.at.y / 20.0).round() as i32, lift.rising, waits)
        })
        .collect();
    (
        (at.x / 20.0).round() as i32,
        (at.y / 10.0).round() as i32,
        lifts,
    )
}

/// Does one thing and comes to rest. Returns the bones touched, or nothing if it hurt.
fn attempt(world: &mut World, input: &Input, seconds: f32) -> Option<Vec<usize>> {
    let mut touched = Vec::new();
    let mut steps = 0;
    let least = (seconds / DT).round() as usize;
    loop {
        for bone in &mut world.bones {
            bone.found = false;
        }
        empty(world);
        // A direction is held until the feet are down again.
        let resting = world.keeper.is_standing() || world.keeper.is_climbing();
        let input = if steps < least || !resting {
            Input {
                jump: input.jump && steps < least,
                ..*input
            }
        } else {
            return Some(touched);
        };
        world.step(&input, DT);
        for event in world.take_events() {
            match event {
                Event::Bumped { .. } => return None,
                Event::Bone { which, .. } => touched.push(which),
                _ => {}
            }
        }
        steps += 1;
        assert!(steps < 60 * 10, "never came to rest");
    }
}

/// Every bone can be reached from everywhere, with no torch lost on the way.
fn explore(level: u8, hall: usize) {
    let tries = [
        (LEFT, 0.12),
        (RIGHT, 0.12),
        (UP, 0.2),
        (DOWN, 0.2),
        (JUMP, 0.1),
        (Input { jump: true, ..LEFT }, 0.1),
        (
            Input {
                jump: true,
                ..RIGHT
            },
            0.1,
        ),
        (STILL, 0.4),
    ];
    let start = quiet(level, 1, hall);
    let bones = start.bones.len();
    let mut starts = vec![start.clone()];
    for floor in &start.layout().floors {
        let mut x = floor.left + 10.0;
        while x < floor.right {
            let mut world = start.clone();
            world.keeper = Keeper::new(vec2(x, floor.y));
            starts.push(world);
            x += 40.0;
        }
    }

    let mut seen: HashMap<Place, usize> = HashMap::new();
    let mut waiting = VecDeque::new();
    // For each place, those it can be reached from.
    let mut from: Vec<Vec<usize>> = Vec::new();
    let mut touching: Vec<HashSet<usize>> = vec![HashSet::new(); bones];
    for mut world in starts {
        attempt(&mut world, &STILL, DT).expect("hurt by standing still");
        let next = seen.len();
        if *seen.entry(place(&world)).or_insert(next) == next {
            from.push(Vec::new());
            waiting.push_back((next, world));
        }
    }
    while let Some((here, world)) = waiting.pop_front() {
        for (input, seconds) in &tries {
            let mut world = world.clone();
            let Some(touched) = attempt(&mut world, input, *seconds) else {
                continue;
            };
            for bone in touched {
                touching[bone].insert(here);
            }
            let next = seen.len();
            let there = *seen.entry(place(&world)).or_insert(next);
            if there == next {
                from.push(Vec::new());
                waiting.push_back((there, world));
            }
            from[there].push(here);
        }
    }

    let places: Vec<Place> = {
        let mut places: Vec<_> = seen.into_iter().collect();
        places.sort_by_key(|(_, i)| *i);
        places.into_iter().map(|(place, _)| place).collect()
    };
    for (bone, touching) in touching.into_iter().enumerate() {
        let name = format!("skill {level}, hall {hall}, bone {bone}");
        assert!(!touching.is_empty(), "{name}: cannot be reached");
        let mut can = vec![false; from.len()];
        let mut waiting: Vec<usize> = touching.into_iter().collect();
        while let Some(here) = waiting.pop() {
            if !std::mem::replace(&mut can[here], true) {
                waiting.extend(&from[here]);
            }
        }
        if let Some(stuck) = can.iter().position(|can| !can) {
            panic!("{name}: cannot be reached from {:?}", places[stuck]);
        }
    }
}

#[test]
fn every_bone_can_be_reached_from_anywhere_one_can_stand() {
    std::thread::scope(|scope| {
        for hall in 1..=HALLS {
            scope.spawn(move || SKILLS.for_each(|level| explore(level, hall)));
        }
    });
}

// --- bumps and falls ------------------------------------------------------------------

/// Waits for the player to be back on their feet. Returns what happened.
fn recover(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..60 * 30 {
        world.step(&STILL, DT);
        events.extend(world.take_events());
        if world.phase == Phase::Playing || world.is_finished() {
            return events;
        }
    }
    panic!("nobody ever got up");
}

/// A place in the air, two floors above whatever is under it.
fn above_a_long_drop(world: &World) -> Vec2 {
    let floors = &world.layout().floors;
    for x in (1..32).map(|i| i as f32 * 40.0) {
        for low in floors {
            let over = |y: f32, left: f32, right: f32| {
                y < low.y && y > low.y - 310.0 && x > left - 20.0 && x < right + 20.0
            };
            let clear = !floors.iter().any(|it| over(it.y, it.left, it.right))
                && !world.lifts.iter().any(|it| (it.at.x - x).abs() < 80.0);
            if clear && low.y > 400.0 && x > low.left && x < low.right {
                return vec2(x, low.y - 300.0);
            }
        }
    }
    panic!("nowhere to fall");
}

#[test]
fn a_bump_costs_exactly_one_torch_and_keeps_the_bones() {
    for level in SKILLS {
        for by in [Bumper::Armour, Bumper::Goose, Bumper::Fall, Bumper::Clock] {
            let meets = match by {
                Bumper::Armour => true,
                Bumper::Fall => level >= 2,
                Bumper::Goose => level >= 4,
                Bumper::Clock => level == 5,
            };
            if !meets {
                continue;
            }
            let mut world = quiet(level, 1, 2);
            on_a_wide_floor(&mut world);
            for bone in world.bones.iter_mut().take(3) {
                bone.found = true;
            }
            let at = world.keeper.at;
            let torches = world.torches;
            match by {
                // Several at once still cost only one.
                Bumper::Armour => {
                    let armour = Armour::new(at, at.x - 60.0, at.x + 60.0, 40.0);
                    world.armours.extend([armour.clone(), armour]);
                }
                Bumper::Goose => world.goose = Some(Goose::charging(at, 1.0, 100.0)),
                Bumper::Fall => world.keeper = Keeper::new(above_a_long_drop(&world)),
                Bumper::Clock => world.clock = Some(DT),
            }
            let mut events = Vec::new();
            for _ in 0..90 {
                if world.phase == Phase::Playing {
                    events.extend(run(&mut world, &STILL, DT));
                }
            }
            events.extend(recover(&mut world));
            let hits: Vec<_> = events
                .iter()
                .filter_map(|event| match event {
                    Event::Bumped { by, .. } => Some(*by),
                    _ => None,
                })
                .collect();
            assert_eq!(hits, [by], "skill {level}");
            assert_eq!(world.torches, torches - 1, "skill {level}, {by:?}");
            let found = world.bones.iter().filter(|bone| bone.found).count();
            assert!(found >= 3, "skill {level}, {by:?}: bones were lost");
        }
    }
}

#[test]
fn falling_is_harmless_at_skill_1_and_a_short_drop_is_harmless_always() {
    for level in SKILLS {
        for hall in 1..=HALLS {
            let world = quiet(level, 1, hall);
            let lowest = world.layout().floors.iter().map(|floor| floor.y);
            let lowest = lowest.fold(0.0, f32::max);
            // From the top to the bottom at skill 1, or down one floor.
            let drop = if level == 1 { 600.0 } else { 120.0 };
            for x in (1..16).map(|i| i as f32 * 80.0) {
                let mut world = world.clone();
                world.keeper = Keeper::new(vec2(x, lowest - drop));
                let events = run(&mut world, &STILL, 3.0);
                assert_eq!(bumps(&events), 0, "skill {level}, hall {hall}, {x}");
            }
        }
    }
}

#[test]
fn nobody_is_bumped_as_they_get_up() {
    for level in SKILLS {
        for hall in 1..=HALLS {
            for seed in 1..=4 {
                let mut world = World::at_hall(level, seed, hall);
                recover(&mut world);
                let events = run(&mut world, &STILL, 2.0);
                assert_eq!(bumps(&events), 0, "skill {level}, hall {hall}");
                world.keeper.safe = 0.0;
                let at = world.keeper.at;
                world.armours[0] = Armour::new(at, at.x - 5.0, at.x + 5.0, 1.0);
                let events = run(&mut world, &STILL, DT);
                assert_eq!(bumps(&events), 1);
                world.armours.remove(0);
                recover(&mut world);
                let events = run(&mut world, &STILL, 1.5);
                assert_eq!(bumps(&events), 0, "skill {level}, hall {hall}");
            }
        }
    }
}

#[test]
fn the_game_is_over_when_no_torch_is_left() {
    let mut world = quiet(2, 1, 1);
    world.torches = 1;
    let at = world.keeper.at;
    world
        .armours
        .push(Armour::new(at, at.x - 20.0, at.x + 20.0, 10.0));
    recover(&mut world);
    assert_eq!((world.phase, world.torches), (Phase::Over, 0));
}

// --- dinosaurs ------------------------------------------------------------------------

/// Leaves one bone, and puts the player on it.
fn finish(world: &mut World) -> Vec<Event> {
    for bone in &mut world.bones[1..] {
        bone.found = true;
    }
    world.keeper = Keeper::new(world.bones[0].at);
    run(world, &STILL, DT)
}

#[test]
fn the_last_bone_builds_a_dinosaur_and_the_eighth_hall_wins() {
    assert_eq!((HALLS, DINOSAURS.len()), (8, 8));
    let names: HashSet<_> = DINOSAURS.iter().map(|dinosaur| dinosaur.name).collect();
    assert_eq!(names.len(), 8, "one is there twice");
    for dinosaur in &DINOSAURS {
        assert!(dinosaur.fact.len() > 30, "{}", dinosaur.name);
        assert!(!dinosaur.article.is_empty() && dinosaur.revision > 0);
    }
    for hall in 1..=HALLS {
        let mut world = quiet(3, 1, hall);
        let score = world.score;
        let events = finish(&mut world);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::HallCleared { .. }))
        );
        assert_eq!(world.phase, Phase::Showing);
        assert_eq!(world.dinosaur(), &DINOSAURS[hall - 1]);
        assert!(world.score > score);

        // It stays until it has been read.
        run(&mut world, &STILL, 60.0);
        assert_eq!((world.phase, world.hall), (Phase::Showing, hall));
        run(&mut world, &JUMP, 0.2);
        for _ in 0..60 * 5 {
            world.step(&STILL, DT);
        }
        if hall == HALLS {
            assert_eq!(world.phase, Phase::Won);
        } else {
            assert_eq!(world.hall, hall + 1);
            assert!(world.bones.iter().all(|bone| !bone.found));
        }
    }
}

// --- skills ---------------------------------------------------------------------------

#[test]
fn skill_1_is_gentle_and_later_skills_bring_faster_armour_lifts_a_goose_and_a_clock() {
    let mut fastest = [0.0_f32; 6];
    for level in SKILLS {
        let (mut lifts, mut geese) = (0, 0);
        for hall in 1..=HALLS {
            let mut world = World::at_hall(level, 1, hall);
            recover(&mut world);
            assert!(!world.armours.is_empty(), "skill {level}, hall {hall}");
            for armour in &world.armours {
                fastest[usize::from(level)] = fastest[usize::from(level)].max(armour.speed);
            }
            lifts += world.lifts.len();
            assert_eq!(world.clock.is_some(), level == 5, "skill {level}");
            for _ in 0..60 * 60 {
                world.armours.clear();
                world.clock = None;
                world.keeper.safe = 1.0;
                world.step(&STILL, DT);
                let honks = world.take_events();
                geese += honks
                    .iter()
                    .filter(|event| matches!(event, Event::GooseCame { .. }))
                    .count();
            }
        }
        assert_eq!(lifts > 0, level >= 3, "skill {level}: {lifts} lifts");
        assert_eq!(geese > 0, level >= 4, "skill {level}: {geese} geese");
    }
    assert!(fastest[1] * 1.3 < fastest[2], "{fastest:?}");
    assert!(fastest[2] < fastest[4], "{fastest:?}");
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
                let mut player = Player::steady(seed);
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
        let mut player = Player::steady(1);
        let fair = play(level, 1, |world| player.decide(world)).score;
        for input in [STILL, LEFT, RIGHT, UP, DOWN, JUMP] {
            for seed in 1..=4 {
                let world = play(level, seed, |_| input);
                let name = format!("skill {level}, seed {seed}, {input:?}");
                assert_ne!(world.phase, Phase::Won, "{name}");
                assert!(world.score * 5 < fair, "{name}: {} of {fair}", world.score);
            }
        }
    }
}

/// The player is always somewhere in the hall.
#[test]
fn nobody_leaves_the_hall() {
    for level in SKILLS {
        for (seed, input) in [LEFT, RIGHT].into_iter().enumerate() {
            let mut world = quiet(level, 1 + seed as u64, 2);
            for i in 0..60 * 30 {
                let jump = i % 40 < 5;
                world.step(&Input { jump, ..input }, DT);
                let Vec2 { x, y } = world.keeper.at;
                assert!((0.0..=1280.0).contains(&x), "{x}");
                assert!((0.0..=720.0).contains(&y), "{y}");
            }
        }
    }
}
