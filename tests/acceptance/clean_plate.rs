//! What the player asked for: catch the vegetables, bin the treats, and never be cheated.

use retro2d::clean_plate::{Course, Event, Input, Kind, LANE, Phase, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const STILL: Input = Input {
    across: 0.0,
    upward: 0.0,
    fire: false,
    tap: false,
};
const FIRE: Input = Input {
    fire: true,
    tap: true,
    ..STILL
};

/// Steps a world, and gives back everything that happened.
fn run(world: &mut World, input: Input, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.step(&input, DT);
        events.extend(world.take_events());
    }
    events
}

/// Lets one thing slide down a bare table on to a plate that never moves.
fn drop_on_plate(level: u8, kind: Kind) -> (World, Vec<Event>) {
    let mut world = World::bare(level);
    let at = world.plate.pos;
    world.put(kind, at.x, at.y - 200.0);
    let events = run(&mut world, STILL, 4.0);
    (world, events)
}

/// Fires one bin at one thing above the plate.
fn fire_at(level: u8, kind: Kind) -> (World, Vec<Event>) {
    let mut world = World::bare(level);
    world.run = 9;
    let at = world.plate.pos;
    world.put(kind, at.x, at.y - 300.0);
    let mut events = run(&mut world, FIRE, DT * 1.5);
    events.extend(run(&mut world, STILL, 0.6));
    (world, events)
}

/// Plays a whole game on autopilot, looking at the world after every step.
fn watch_game(level: u8, seed: u64, mut look: impl FnMut(&World, &[Event])) -> World {
    let mut world = World::new(level, seed);
    while !world.is_over() && world.time < 900.0 {
        let input = world.autopilot();
        world.step(&input, DT);
        let events = world.take_events();
        look(&world, &events);
    }
    world
}

#[test]
fn vegetables_are_caught_by_touching_them() {
    for level in SKILLS {
        for kind in [Kind::Broccoli, Kind::Carrot] {
            let (world, events) = drop_on_plate(level, kind);
            assert_eq!(world.plate.pile, [kind], "skill {level}");
            assert!(world.score > 0, "skill {level}");
            assert!(!events.iter().any(|e| matches!(e, Event::Cracked { .. })));
        }
    }
}

#[test]
fn treats_are_shot_with_bins() {
    for level in SKILLS {
        for kind in [Kind::Chocolate, Kind::IceCream] {
            let (world, events) = fire_at(level, kind);
            assert!(
                events.iter().any(|e| matches!(e, Event::Binned { .. })),
                "skill {level}: {kind:?}"
            );
            assert!(world.foods.is_empty() && world.score > 0, "skill {level}");
        }
    }
}

#[test]
fn a_treat_on_the_plate_cracks_it() {
    for level in SKILLS {
        for kind in [Kind::Chocolate, Kind::IceCream] {
            let before = World::bare(level).plates;
            let (world, _) = drop_on_plate(level, kind);
            assert_eq!(world.plates, before - 1, "skill {level}: {kind:?}");
        }
    }
}

#[test]
fn a_bin_that_hits_a_vegetable_wastes_it_and_ends_the_run() {
    for level in SKILLS {
        for kind in [Kind::Broccoli, Kind::Carrot] {
            let (world, events) = fire_at(level, kind);
            assert!(events.iter().any(|e| matches!(e, Event::Wasted { .. })));
            assert!(world.foods.is_empty(), "skill {level}: it is gone");
            assert_eq!(world.run, 0, "skill {level}");
            assert_eq!(world.score, 0, "skill {level}: nothing is taken away");
            assert_eq!(world.plates, World::bare(level).plates, "skill {level}");
        }
    }
}

#[test]
fn firing_at_nothing_costs_nothing() {
    for level in SKILLS {
        let mut world = World::bare(level);
        world.run = 9;
        world.score = 100;
        for _ in 0..300 {
            run(&mut world, FIRE, DT * 1.5);
        }
        assert_eq!((world.run, world.score), (9, 100), "skill {level}");
        assert_eq!(world.plates, World::bare(level).plates, "skill {level}");
    }
}

#[test]
fn holding_fire_down_blindly_scores_less_than_choosing() {
    for level in 1..=2 {
        let (mut chosen, mut blind) = (0, 0);
        for seed in 1..=4 {
            chosen += watch_game(level, seed, |_, _| {}).score;

            let mut world = World::new(level, seed);
            while !world.is_over() && world.time < 900.0 {
                let input = Input {
                    fire: true,
                    ..world.autopilot()
                };
                world.step(&input, DT);
            }
            blind += world.score;
        }
        assert!(
            blind * 5 < chosen * 4,
            "skill {level}: blind {blind}, chosen {chosen}"
        );
    }
}

#[test]
fn missing_things_never_costs_a_plate() {
    for level in SKILLS {
        for kind in Kind::ALL {
            let mut world = World::bare(level);
            let before = world.plates;
            world.plate.pos.x = LANE.0 + 60.0;
            // A doughnut rolls about, so it starts where it cannot reach the plate.
            world.put(kind, LANE.1 - 60.0, 380.0);
            world.run = 5;
            run(&mut world, STILL, 5.0);
            assert_eq!(world.plates, before, "skill {level}: {kind:?}");
            assert_eq!(world.run, 5, "skill {level}: {kind:?}");
        }
    }
}

#[test]
fn a_lunchbox_banks_the_pile_and_big_piles_are_worth_more_each() {
    let banked = |count: usize| {
        let mut world = World::bare(1);
        world.plate.pile = vec![Kind::Carrot; count];
        let at = world.plate.pos;
        world.put_lunchbox(at.x, at.y - 150.0);
        run(&mut world, STILL, 3.0);
        assert!(world.plate.pile.is_empty());
        world.score as f32 / count as f32
    };
    assert!(banked(6) > banked(2));
    assert!(banked(16) > banked(6));
}

#[test]
fn a_crack_spills_half_of_the_pile() {
    for level in SKILLS {
        let mut world = World::bare(level);
        world.plate.pile = vec![Kind::Broccoli; 10];
        let at = world.plate.pos;
        world.put(Kind::Chocolate, at.x, at.y - 120.0);
        run(&mut world, STILL, 2.0);
        assert_eq!(world.plate.pile.len(), 5, "skill {level}");
    }
}

#[test]
fn five_courses_of_about_a_minute_then_a_cake_with_tiers_then_a_win() {
    for level in SKILLS {
        let mut courses: Vec<(Course, f32)> = Vec::new();
        let mut cake_at = None;
        let mut tiers = 0;
        let world = watch_game(level, 3, |world, events| {
            for event in events {
                match event {
                    Event::CourseBegan(course) => courses.push((*course, world.time)),
                    Event::CakeArrived => cake_at = Some(world.time),
                    Event::TierDown { .. } => tiers += 1,
                    _ => {}
                }
            }
        });
        assert_eq!(world.phase, Phase::Won, "skill {level}");
        assert_eq!(
            courses.iter().map(|c| c.0).collect::<Vec<_>>(),
            Course::ALL,
            "skill {level}"
        );
        let ends = courses[1..].iter().map(|c| c.1).chain(cake_at);
        for ((course, start), end) in courses.iter().zip(ends) {
            assert!(
                (50.0..75.0).contains(&(end - start)),
                "skill {level}: {course:?} took {}",
                end - start
            );
        }
        assert!(tiers >= 3, "skill {level}: {tiers} tiers");
    }
}

#[test]
fn each_course_brings_something_new() {
    let newcomer = [
        (Course::Lunch, Kind::PeaPod),
        (Course::Picnic, Kind::Doughnut),
        (Course::Party, Kind::Jelly),
    ];
    for level in SKILLS {
        let mut seen: Vec<(Course, Kind)> = Vec::new();
        let mut mice = Vec::new();
        watch_game(level, 2, |world, events| {
            for food in &world.foods {
                if !seen.contains(&(world.course, food.kind)) {
                    seen.push((world.course, food.kind));
                }
            }
            if events.iter().any(|e| matches!(e, Event::MouseCame { .. })) {
                mice.push(world.course);
            }
        });
        for (course, kind) in newcomer {
            let first = seen.iter().find(|s| s.1 == kind).map(|s| s.0);
            assert_eq!(first, Some(course), "skill {level}: {kind:?}");
        }
        assert_eq!(mice.first(), Some(&Course::Banquet), "skill {level}");
    }
}

#[test]
fn there_is_always_something_to_catch_or_shoot_within_four_seconds() {
    for level in SKILLS {
        for seed in 1..=4 {
            let (mut empty, mut longest) = (0.0_f32, 0.0_f32);
            watch_game(level, seed, |world, _| {
                let above = |y: f32| y > -20.0 && y < world.plate.pos.y;
                let busy = world.foods.iter().any(|food| above(food.pos.y))
                    || world.cake.as_ref().is_some_and(|cake| above(cake.pos.y))
                    || matches!(world.phase, Phase::Won | Phase::Lost);
                empty = if busy { 0.0 } else { empty + DT };
                longest = longest.max(empty);
            });
            assert!(longest <= 4.0, "skill {level}, seed {seed}: {longest} s");
        }
    }
}

/// Follows every place a plate could be without having been hit, for a player who never
/// fires and moves at only half the plate's speed. The places must never run out.
#[test]
fn every_wave_leaves_a_way_through() {
    const CELL: f32 = 4.0;
    for level in SKILLS {
        for seed in 1..=6 {
            let mut world = World::new(level, seed);
            let count = ((LANE.1 - LANE.0) / CELL) as usize;
            let mut open = vec![true; count];
            let mut owed = 0.0;

            while world.time < 400.0 {
                // The plate itself only watches from here.
                world.plate.shielded = 1.0;
                world.step(&STILL, DT);

                owed += world.plate.top_speed() * 0.5 * DT / CELL;
                while owed >= 1.0 {
                    owed -= 1.0;
                    let was = open.clone();
                    for i in 0..count {
                        open[i] = was[i.saturating_sub(1)] || was[i] || was[(i + 1).min(count - 1)];
                    }
                }
                for food in world.foods.iter().filter(|food| food.kind.is_treat()) {
                    for (i, open) in open.iter_mut().enumerate() {
                        let at = macroquad::math::vec2(
                            LANE.0 + (i as f32 + 0.5) * CELL,
                            world.plate.pos.y,
                        );
                        *open &= !world.would_crack(at, food);
                    }
                }
                assert!(
                    open.contains(&true),
                    "skill {level}, seed {seed}: no way through at {} s",
                    world.time
                );
            }
        }
    }
}

#[test]
fn skill_one_is_slow_wide_and_forgiving() {
    let (easy, hard) = (World::bare(1), World::bare(5));
    assert_eq!(easy.plates, 5);
    assert!(hard.plates < easy.plates);
    assert!(easy.fall_speed() * 2.0 < hard.fall_speed());

    // Off to one side by this much, skill 1 catches a carrot and skill 5 does not.
    let caught = |level: u8| {
        let mut world = World::bare(level);
        let at = world.plate.pos;
        world.put(Kind::Carrot, at.x + 82.0, at.y - 200.0);
        run(&mut world, STILL, 4.0);
        world.plate.pile.len()
    };
    assert_eq!((caught(1), caught(5)), (1, 0));
}

#[test]
fn holding_space_keeps_firing_at_skill_one() {
    let mut world = World::bare(1);
    let held = Input {
        fire: true,
        ..STILL
    };
    let shots = run(&mut world, held, 3.0)
        .iter()
        .filter(|e| matches!(e, Event::Fired { .. }))
        .count();
    assert!(shots >= 6, "{shots}");
}

/// Rushes from side to side with a tall pile.
fn jerk_about(level: u8) -> World {
    let mut world = World::bare(level);
    world.plate.pile = vec![Kind::Broccoli; 18];
    for turn in 0..10 {
        let input = Input {
            across: if turn % 2 == 0 { 1.0 } else { -1.0 },
            ..STILL
        };
        run(&mut world, input, 0.45);
    }
    world
}

#[test]
fn a_tall_pile_topples_only_at_the_higher_skills() {
    for level in 1..=2 {
        assert_eq!(jerk_about(level).plate.pile.len(), 18, "skill {level}");
    }
    for level in 3..=5 {
        let world = jerk_about(level);
        assert!(world.plate.pile.len() < 18, "skill {level}");
        assert_eq!(
            world.plates,
            World::bare(level).plates,
            "no plate is lost by it"
        );
    }
}

#[test]
fn ice_cream_melts_into_slippery_puddles_at_the_higher_skills() {
    for level in SKILLS {
        let mut world = World::bare(level);
        world.put(Kind::IceCream, LANE.0 + 80.0, 0.0);
        let melted = run(&mut world, STILL, 3.0)
            .iter()
            .any(|e| matches!(e, Event::Melted { .. }));
        assert_eq!(melted, level >= 3, "skill {level}");
    }

    // Letting go of the keys on a puddle, the plate slides further than on dry cloth.
    let slide = |wet: bool| {
        let mut world = World::bare(4);
        world.plate.pos.x = LANE.0 + 150.0;
        run(
            &mut world,
            Input {
                across: 1.0,
                ..STILL
            },
            0.5,
        );
        let from = world.plate.pos;
        if wet {
            world.put_puddle(from.x, from.y);
        }
        run(&mut world, STILL, 1.0);
        world.plate.pos.x - from.x
    };
    assert!(slide(true) > slide(false) * 1.5);
}
