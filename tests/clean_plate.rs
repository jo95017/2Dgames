//! Clean Plate's rules: edge cases, and whole games played by a steady and a clumsy hand.

use std::collections::VecDeque;

use macroquad::math::vec2;
use retro2d::clean_plate::{Bin, Course, Event, Input, Kind, LANE, PILE_MOST, Phase, World};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const STILL: Input = Input {
    across: 0.0,
    upward: 0.0,
    fire: false,
    tap: false,
};
const TAP: Input = Input {
    fire: true,
    tap: true,
    ..STILL
};

fn run(world: &mut World, input: Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.step(&input, DT);
        events.extend(world.take_events());
    }
    events
}

/// Plays a whole game with inputs chosen by `press`.
fn play(level: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> World {
    let mut world = World::new(level, seed);
    while !world.is_over() && world.time < 900.0 {
        let input = press(&world);
        world.step(&input, DT);
        world.take_events();
    }
    world
}

/// A player who sees the table as it was `late` seconds ago, though it feels where its own
/// plate is, and who a share of the time does something else altogether for a moment. It
/// stands in for a child, but only roughly.
fn clumsy(level: u8, seed: u64, late: f32, wrong: f32) -> World {
    const LAPSE: u32 = 20;
    let mut random = Random::new(seed);
    let mut seen: VecDeque<World> = VecDeque::new();
    let mut mistake = (0, STILL);
    play(level, seed, |world| {
        seen.push_back(world.clone());
        if seen.len() > (late / DT) as usize {
            seen.pop_front();
        }
        if mistake.0 > 0 {
            mistake.0 -= 1;
            return mistake.1;
        }
        if random.unit() < wrong / LAPSE as f32 {
            let input = Input {
                across: random.spread(1.4).round(),
                fire: random.unit() < 0.5,
                ..STILL
            };
            mistake = (LAPSE, input);
        }
        let mut memory = seen[0].clone();
        memory.plate = world.plate.clone();
        memory.autopilot()
    })
}

#[test]
fn a_steady_player_wins_at_every_skill() {
    for level in SKILLS {
        for seed in 1..=8 {
            let world = play(level, seed, World::autopilot);
            assert_eq!(world.phase, Phase::Won, "skill {level}, seed {seed}");
        }
    }
}

#[test]
fn a_clumsy_player_wins_at_skill_one_and_struggles_at_five() {
    let wins = |level| {
        (1..=10)
            .filter(|&seed| clumsy(level, seed, 0.35, 0.25).phase == Phase::Won)
            .count()
    };
    let (easy, hard) = (wins(1), wins(5));
    assert!(easy >= 9, "won {easy} of 10 at skill 1");
    assert!(hard <= 5, "won {hard} of 10 at skill 5");
}

#[test]
fn the_same_seed_serves_the_same_dinner() {
    let (a, b, c) = (
        play(3, 5, World::autopilot),
        play(3, 5, World::autopilot),
        play(3, 6, World::autopilot),
    );
    assert_eq!((a.score, a.time), (b.score, b.time));
    assert_ne!(a.score, c.score);
}

#[test]
fn a_pod_bursts_into_three_peas_or_is_caught_whole() {
    let mut world = World::bare(1);
    world.put(Kind::PeaPod, LANE.0 + 200.0, 0.0);
    let events = run(&mut world, STILL, 3.0);
    assert!(events.iter().any(|e| matches!(e, Event::PodBurst { .. })));
    assert_eq!(world.foods.len(), 3);
    assert!(world.foods.iter().all(|food| food.kind == Kind::Pea));

    let mut world = World::bare(1);
    let at = world.plate.pos;
    world.put(Kind::PeaPod, at.x, at.y - 100.0);
    run(&mut world, STILL, 1.0);
    assert_eq!(world.plate.pile, [Kind::Pea; 3]);
}

#[test]
fn a_jelly_takes_two_bins() {
    let mut world = World::bare(1);
    let at = world.plate.pos;
    world.put(Kind::Jelly, at.x, at.y - 330.0);
    let first = run(&mut world, TAP, 0.5);
    assert!(first.iter().any(|e| matches!(e, Event::Wobbled { .. })));
    assert_eq!((world.foods.len(), world.score), (1, 0));
    let second = run(&mut world, TAP, 0.8);
    assert!(second.iter().any(|e| matches!(e, Event::Binned { .. })));
    assert!(world.foods.is_empty());
}

#[test]
fn a_doughnut_rolls_and_stays_on_the_table() {
    let mut world = World::bare(5);
    world.put(Kind::Doughnut, 640.0, -40.0);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for _ in 0..140 {
        world.step(&STILL, DT);
        for food in &world.foods {
            (low, high) = (low.min(food.pos.x), high.max(food.pos.x));
        }
    }
    assert!(high - low > 150.0, "{low} to {high}");
    assert!(low > LANE.0 && high < LANE.1);
}

#[test]
fn a_mouse_steals_a_vegetable_and_a_bin_wins_it_back() {
    for shoot in [false, true] {
        let mut world = World::bare(1);
        world.put_course(Course::Banquet);
        world.run = 3;
        let mut mouse_seen = false;
        let (mut stolen, mut saved) = (false, false);
        for _ in 0..900 {
            if world.foods.is_empty() && !mouse_seen {
                world.put(Kind::Carrot, LANE.0 + 300.0, 60.0);
            }
            mouse_seen |= world.mouse.is_some();
            let mut input = STILL;
            if shoot && let Some(mouse) = world.mouse.as_ref().filter(|m| m.carries.is_some()) {
                // The bin has a way to go, so this aims ahead of the mouse.
                world.plate.pos.x = mouse.pos.x + mouse.way * 190.0;
                input = TAP;
            } else {
                world.plate.pos.x = LANE.1 - 70.0;
            }
            world.step(&input, DT);
            for event in world.take_events() {
                stolen |= matches!(event, Event::MouseStole { .. });
                saved |= matches!(event, Event::MouseScared { .. });
            }
        }
        assert!(stolen && world.mouse.is_none());
        assert_eq!(saved, shoot);
        assert_eq!(world.plates, 5);
        assert!(world.run >= 3, "a theft does not end the run");
    }
}

#[test]
fn a_run_multiplies_points_up_to_five_times() {
    let mut world = World::bare(1);
    let mut rises = Vec::new();
    for _ in 0..50 {
        let at = world.plate.pos;
        world.put(Kind::Carrot, at.x, at.y);
        for event in run(&mut world, STILL, DT * 1.5) {
            if let Event::RunGrew { times } = event {
                rises.push(times);
            }
        }
    }
    assert_eq!(rises, [2, 3, 4, 5]);
    assert_eq!(world.times(), 5);
    assert_eq!(world.plate.pile.len(), PILE_MOST, "a pile stops growing");
}

#[test]
fn an_empty_plate_leaves_the_lunchbox_open() {
    let mut world = World::bare(1);
    let at = world.plate.pos;
    world.put_lunchbox(at.x, at.y);
    let events = run(&mut world, STILL, 0.2);
    assert!(!events.iter().any(|e| matches!(e, Event::Banked { .. })));
    assert!(
        world
            .lunchbox
            .is_some_and(|lunchbox| lunchbox.full.is_none())
    );
}

#[test]
fn a_new_plate_is_safe_for_a_moment() {
    let mut world = World::bare(5);
    let at = world.plate.pos;
    for _ in 0..3 {
        world.put(Kind::Chocolate, at.x, at.y);
    }
    run(&mut world, STILL, 0.1);
    assert_eq!(world.plates, 2);
}

#[test]
fn the_last_crack_ends_the_game_and_nothing_more_happens() {
    let mut world = World::bare(5);
    world.plates = 1;
    let at = world.plate.pos;
    world.put(Kind::Doughnut, at.x, at.y);
    let events = run(&mut world, STILL, 0.1);
    assert!(events.contains(&Event::Lost));
    let score = world.score;
    let after = run(&mut world, TAP, 2.0);
    assert!(after.is_empty() && world.score == score && world.plates == 0);
    assert!(world.ended > 1.9);
}

#[test]
fn a_course_survived_brings_back_one_lost_plate() {
    let mut world = World::new(1, 1);
    world.plates = 2;
    while world.course == Course::Breakfast {
        world.plate.shielded = 1.0;
        world.step(&STILL, DT);
    }
    assert_eq!(world.plates, 3);
}

#[test]
fn a_tap_just_before_a_bin_is_ready_still_fires() {
    let mut world = World::bare(5);
    let fired = |events: &[Event]| {
        events
            .iter()
            .filter(|e| matches!(e, Event::Fired { .. }))
            .count()
    };
    let one = run(&mut world, TAP, DT * 1.5);
    run(&mut world, STILL, 0.08);
    let mut rest = run(&mut world, TAP, DT * 1.5);
    rest.extend(run(&mut world, STILL, 0.5));
    assert_eq!((fired(&one), fired(&rest)), (1, 1));
}

#[test]
fn holding_the_trigger_fires_once_at_the_higher_skills() {
    let mut world = World::bare(3);
    let held = Input {
        fire: true,
        ..STILL
    };
    let mut events = run(&mut world, TAP, DT * 1.5);
    events.extend(run(&mut world, held, 2.0));
    let shots = events.iter().filter(|e| matches!(e, Event::Fired { .. }));
    assert_eq!(shots.count(), 1);
}

#[test]
fn wild_input_never_moves_the_plate_off_the_table() {
    let mut world = World::bare(3);
    for across in [f32::NAN, f32::INFINITY, -900.0, 900.0] {
        let input = Input {
            across,
            upward: across,
            ..STILL
        };
        run(&mut world, input, 3.0);
        let at = world.plate.pos;
        assert!(at.is_finite() && at.x > LANE.0 && at.x < LANE.1);
        assert!((400.0..700.0).contains(&at.y));
    }
}

#[test]
fn a_bin_cannot_waste_a_vegetable_that_the_cake_still_hides() {
    let mut world = World::bare(1);
    world.put_cake();
    run(&mut world, STILL, 4.0);
    let cake = world.cake.as_ref().map_or(world.plate.pos, |cake| cake.pos);
    world.put(Kind::Broccoli, cake.x, cake.y - 60.0);
    world.plate.pos.x = cake.x;
    let mut events = run(&mut world, TAP, DT * 1.5);
    events.extend(run(&mut world, STILL, 0.45));
    assert!(events.iter().any(|e| matches!(e, Event::CakeHit { .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::Wasted { .. })));
}

#[test]
fn a_pile_cannot_topple_once_the_game_is_won() {
    let mut world = World::bare(3);
    world.put_cake();
    run(&mut world, STILL, 4.0);
    world.plate.pile = vec![Kind::Carrot; PILE_MOST];
    let cake = world.cake.as_mut().unwrap();
    cake.tiers = vec![1];
    let pos = cake.pos - vec2(0.0, 10.0);
    world.bins.push(Bin { pos, age: 0.0 });
    world.step(&STILL, DT);
    assert_eq!(world.phase, Phase::Won);

    for across in [1.0, -1.0, 1.0, -1.0, 1.0, -1.0] {
        let input = Input { across, ..STILL };
        let events = run(&mut world, input, 0.45);
        assert!(!events.iter().any(|e| matches!(e, Event::Toppled { .. })));
    }
    assert_eq!(world.plate.pile.len(), PILE_MOST);
}
