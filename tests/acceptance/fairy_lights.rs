//! What the player asked for in Fairy Lights.
//!
//! The figures here are the promises. Whether wires cross is checked by a second reckoning,
//! written here from the rules alone.

use macroquad::math::{Vec2, vec2};
use retro2d::fairy_lights::autopilot::Player;
use retro2d::fairy_lights::{BULB, Event, FIELD, Input, Phase, VILLAGES, Way, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const WAYS: [Way; 4] = [Way::Up, Way::Down, Way::Left, Way::Right];
const LONGEST: f32 = 7_200.0;

fn ready(level: u8, seed: u64, village: usize) -> World {
    let mut world = World::at_village(level, seed, village);
    wait(&mut world);
    world.take_events();
    world
}

/// Waits until bulbs may be moved, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 60 {
        if world.phase == Phase::Untangling || world.is_finished() {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("the bulbs could never be moved: {:?}", world.phase);
}

fn way(way: Way) -> Input {
    Input {
        way: Some(way),
        ..Input::default()
    }
}

fn space() -> Input {
    Input {
        grab: true,
        ..Input::default()
    }
}

fn hint() -> Input {
    Input {
        hint: true,
        ..Input::default()
    }
}

/// Drags a bulb with the mouse, as a person would.
fn drag(world: &mut World, bulb: usize, to: Vec2) {
    let from = world.bulbs[bulb].at;
    let held = |pointer: Vec2, press: bool| Input {
        pointer: Some(pointer),
        press,
        button: true,
        ..Input::default()
    };
    world.step(&held(from, true), DT);
    for share in [0.3, 0.6, 1.0] {
        world.step(&held(from.lerp(to, share), false), DT);
    }
    let let_go = Input {
        pointer: Some(to),
        ..Input::default()
    };
    world.step(&let_go, DT);
}

fn side(a: Vec2, b: Vec2, p: Vec2) -> f64 {
    let (ax, ay) = (f64::from(a.x), f64::from(a.y));
    (f64::from(b.x) - ax) * (f64::from(p.y) - ay) - (f64::from(b.y) - ay) * (f64::from(p.x) - ax)
}

/// How far a point is from a wire.
fn gap(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
    p.distance(a + (b - a) * along)
}

/// Whether two wires cross, or a bulb at the end of one rests on the other.
fn cross(world: &World, one: usize, two: usize) -> bool {
    let (a, b) = world.wires[one];
    let (c, d) = world.wires[two];
    let at = |bulb: usize| world.bulbs[bulb].at;
    let shared = a == c || a == d || b == c || b == d;
    let through = !shared
        && side(at(a), at(b), at(c)) * side(at(a), at(b), at(d)) < 0.0
        && side(at(c), at(d), at(a)) * side(at(c), at(d), at(b)) < 0.0;
    let rests = |end: usize, (from, to): (usize, usize)| {
        end != from && end != to && gap(at(end), at(from), at(to)) < BULB
    };
    through || rests(a, (c, d)) || rests(b, (c, d)) || rests(c, (a, b)) || rests(d, (a, b))
}

fn is_clear(world: &World, wire: usize) -> bool {
    (0..world.wires.len()).all(|other| other == wire || !cross(world, wire, other))
}

fn clear_wires(world: &World) -> usize {
    (0..world.wires.len())
        .filter(|&wire| is_clear(world, wire))
        .count()
}

/// Does what the hints say until the village is lit.
fn follow_hints(world: &mut World) -> u32 {
    for _ in 0..200 {
        world.step(&hint(), DT);
        let (bulb, to) = world.hint.expect("no hint was given");
        drag(world, bulb, to);
        if world.phase != Phase::Untangling {
            return points(&world.take_events()).expect("the hints ran out of moves");
        }
    }
    panic!("the hints go on for ever");
}

fn points(events: &[Event]) -> Option<u32> {
    events.iter().find_map(|event| match *event {
        Event::Lit { points } => Some(points),
        _ => None,
    })
}

fn places(world: &World) -> Vec<Vec2> {
    world.bulbs.iter().map(|bulb| bulb.at).collect()
}

/// Moves a bulb to and fro until the fuse goes, or `most` times. Never by a way that lights
/// the village.
fn dither(world: &mut World, most: usize) {
    let bulb = world.bulbs.iter().position(|bulb| !bulb.nailed).unwrap();
    let corners = [vec2(0.0, 0.0), vec2(40.0, 60.0)];
    for step in 0..most {
        if world.phase != Phase::Untangling {
            return;
        }
        drag(world, bulb, corners[step % 2]);
        assert_ne!(world.phase, Phase::Lit);
    }
}

// --- tangles --------------------------------------------------------------------------

#[test]
fn no_tangle_starts_solved_or_out_of_reach() {
    for level in SKILLS {
        for seed in 1..=12 {
            for village in 1..=VILLAGES {
                let world = ready(level, seed, village);
                let name = format!("skill {level}, seed {seed}, village {village}");
                assert!(clear_wires(&world) < world.wires.len(), "{name}: solved");
                for bulb in &world.bulbs {
                    let inside = bulb.at.cmpge(Vec2::ZERO).all() && bulb.at.cmple(FIELD).all();
                    assert!(inside, "{name}: {:?}", bulb.at);
                }
                // Every bulb is on a string, and everything hangs together.
                let mut joined = vec![0];
                let mut next = 0;
                while let Some(&here) = joined.get(next) {
                    for &(a, b) in &world.wires {
                        assert_ne!(a, b, "{name}");
                        for (from, to) in [(a, b), (b, a)] {
                            if from == here && !joined.contains(&to) {
                                joined.push(to);
                            }
                        }
                    }
                    next += 1;
                }
                assert_eq!(joined.len(), world.bulbs.len(), "{name}");
            }
        }
    }
}

#[test]
fn each_skill_has_its_own_bulbs_nails_and_limit() {
    for level in SKILLS {
        for village in 1..=VILLAGES {
            let world = ready(level, 1, village);
            let bulbs = world.bulbs.len();
            let wanted = [5..=6, 8..=10, 11..=13, 14..=16, 18..=22][usize::from(level) - 1].clone();
            assert!(wanted.contains(&bulbs), "skill {level}: {bulbs}");
            let nailed = world.bulbs.iter().filter(|bulb| bulb.nailed).count();
            assert_eq!(nailed > 0, level >= 3, "skill {level}");
            assert_eq!(world.moves_left().is_some(), level >= 4, "skill {level}");
        }
    }
}

// --- wires ----------------------------------------------------------------------------

#[test]
fn a_wire_is_lit_exactly_when_nothing_crosses_it() {
    for level in SKILLS {
        for seed in 1..=6 {
            let mut world = ready(level, seed, 1);
            for step in 0..12 {
                for wire in 0..world.wires.len() {
                    let name = format!("skill {level}, seed {seed}, wire {wire}");
                    assert_eq!(world.is_lit(wire), is_clear(&world, wire), "{name}");
                }
                if world.phase != Phase::Untangling {
                    break;
                }
                let bulb = (step * 5) % world.bulbs.len();
                let to = vec2((step * 397 % 1_000) as f32, (step * 211 % 500) as f32);
                drag(&mut world, bulb, to);
            }
        }
    }
}

#[test]
fn a_bulb_resting_on_a_wire_that_is_not_its_own_darkens_it() {
    let mut world = ready(1, 3, 1);
    let (a, b) = world.wires[0];
    let bulb = (0..world.bulbs.len()).find(|&k| k != a && k != b).unwrap();
    let middle = (world.bulbs[a].at + world.bulbs[b].at) / 2.0;
    let start = world.clone();
    drag(&mut world, bulb, middle);
    if world.bulbs[bulb].at.distance(middle) < 1.0 {
        assert!(!world.is_lit(0));
        assert_ne!(world.phase, Phase::Lit);
    } else {
        panic!("the bulb was not put down: {:?}", start.bulbs);
    }
}

#[test]
fn the_village_lights_up_as_soon_as_no_wires_cross() {
    for level in SKILLS {
        for seed in 1..=6 {
            let mut world = ready(level, seed, 2);
            follow_hints(&mut world);
            assert_eq!(world.phase, Phase::Lit);
            assert_eq!(clear_wires(&world), world.wires.len());
        }
    }
}

// --- moving bulbs ---------------------------------------------------------------------

#[test]
fn nailed_bulbs_never_move() {
    for level in 3..=5 {
        for seed in 1..=6 {
            let mut world = ready(level, seed, 1);
            let nailed: Vec<usize> = (0..world.bulbs.len())
                .filter(|&bulb| world.bulbs[bulb].nailed)
                .collect();
            let before = places(&world);
            for &bulb in &nailed {
                drag(&mut world, bulb, vec2(3.0, 3.0));
            }
            assert_eq!(places(&world), before, "skill {level}");
            assert_eq!(world.moves, 0, "a nailed bulb cost a move");
            follow_hints(&mut world);
            for &bulb in &nailed {
                assert_eq!(world.bulbs[bulb].at, before[bulb], "skill {level}");
            }
        }
    }
}

#[test]
fn a_drag_moves_one_bulb_and_counts_once() {
    for level in SKILLS {
        let mut world = ready(level, 2, 1);
        let bulb = world.bulbs.iter().position(|bulb| !bulb.nailed).unwrap();
        let before = places(&world);
        drag(&mut world, bulb, vec2(1.0, 1.0));
        assert_eq!(world.moves, 1);
        for (k, (now, then)) in places(&world).iter().zip(&before).enumerate() {
            assert_eq!(now != then, k == bulb, "skill {level}, bulb {k}");
        }
        // Picking one up and putting it back is not a move.
        let here = world.bulbs[bulb].at;
        drag(&mut world, bulb, here);
        assert_eq!(world.moves, 1);
    }
}

#[test]
fn two_bulbs_are_never_on_top_of_each_other() {
    let mut world = ready(5, 4, 1);
    for bulb in 0..world.bulbs.len() {
        let other = (bulb + 1) % world.bulbs.len();
        let to = world.bulbs[other].at;
        drag(&mut world, bulb, to);
        for a in 0..world.bulbs.len() {
            for b in 0..a {
                let apart = world.bulbs[a].at.distance(world.bulbs[b].at);
                assert!(apart > 2.0 * BULB, "bulbs {a} and {b}: {apart}");
            }
        }
    }
}

#[test]
fn a_bulb_cannot_leave_the_field() {
    let mut world = ready(1, 5, 1);
    for to in [vec2(-500.0, -500.0), vec2(9_000.0, 9_000.0)] {
        drag(&mut world, 0, to);
        let at = world.bulbs[0].at;
        assert!(
            at.cmpge(Vec2::ZERO).all() && at.cmple(FIELD).all(),
            "{at:?}"
        );
    }
}

#[test]
fn the_keys_choose_pick_up_move_and_put_down() {
    let mut world = ready(1, 6, 1);
    let before = places(&world);
    for press in WAYS {
        world.step(&way(press), DT);
    }
    assert_eq!(places(&world), before, "choosing moved a bulb");

    let chosen = world.chosen;
    world.step(&space(), DT);
    let (across, upward) = if before[chosen].x < FIELD.x / 2.0 {
        (1.0, 0.0)
    } else {
        (-1.0, 0.0)
    };
    let hold = Input {
        across,
        upward,
        ..Input::default()
    };
    for _ in 0..30 {
        world.step(&hold, DT);
    }
    world.step(&space(), DT);
    let moved = world.bulbs[chosen].at.x - before[chosen].x;
    assert!(moved * across > 20.0, "it moved by {moved}");
    assert_eq!(world.moves, 1);
}

#[test]
fn the_arrows_can_choose_every_loose_bulb() {
    for level in SKILLS {
        for seed in 1..=10 {
            let world = ready(level, seed, 1);
            let mut seen = vec![world.chosen];
            let mut next = 0;
            while let Some(&here) = seen.get(next) {
                for press in WAYS {
                    let mut there = world.clone();
                    there.chosen = here;
                    there.step(&way(press), DT);
                    if !seen.contains(&there.chosen) {
                        seen.push(there.chosen);
                    }
                }
                next += 1;
            }
            let loose = world.bulbs.iter().filter(|bulb| !bulb.nailed).count();
            assert_eq!(seen.len(), loose, "skill {level}, seed {seed}");
        }
    }
}

// --- hints ----------------------------------------------------------------------------

/// This is also the proof that every tangle can be solved, and within its moves.
#[test]
fn following_the_hints_always_lights_the_village() {
    for level in SKILLS {
        for seed in 1..=12 {
            for village in 1..=VILLAGES {
                let mut world = ready(level, seed, village);
                let fuses = world.fuses;
                follow_hints(&mut world);
                assert_eq!(world.fuses, fuses, "skill {level}, seed {seed}");
            }
        }
    }
}

#[test]
fn the_hints_still_work_after_a_muddle() {
    for level in 1..=3 {
        for seed in 1..=12 {
            let mut world = ready(level, seed, 1);
            for step in 0..10 {
                // Onto one another's places, and into the corners.
                let bulb = (step * 3 + seed as usize) % world.bulbs.len();
                let to = world.bulbs[(bulb + 2) % world.bulbs.len()].at;
                if world.phase == Phase::Untangling {
                    drag(&mut world, bulb, to + vec2(9.0, 0.0));
                }
            }
            if world.phase == Phase::Untangling {
                follow_hints(&mut world);
            }
        }
    }
}

#[test]
fn hints_cost_points_after_skill_1_and_never_a_move() {
    for level in SKILLS {
        let earned = |hints: bool| {
            let mut guide = ready(level, 7, 1);
            let mut world = guide.clone();
            while world.phase == Phase::Untangling {
                guide.step(&hint(), DT);
                let (bulb, to) = guide.hint.unwrap();
                if hints {
                    let moves = world.moves;
                    world.step(&hint(), DT);
                    assert_eq!(world.moves, moves);
                }
                drag(&mut guide, bulb, to);
                drag(&mut world, bulb, to);
            }
            points(&world.take_events()).unwrap()
        };
        let (none, some) = (earned(false), earned(true));
        assert!(some > 0, "skill {level}");
        if level == 1 {
            assert_eq!(none, some);
        } else {
            assert!(none > some, "skill {level}: {none} and {some}");
        }
    }
}

// --- points and fuses -----------------------------------------------------------------

#[test]
fn fewer_moves_are_worth_more() {
    for level in SKILLS {
        let earned = |wasted: usize| {
            let mut world = ready(level, 8, 1);
            // Away and straight back, so that the tangle is as it was.
            let bulb = world.bulbs.iter().position(|bulb| !bulb.nailed).unwrap();
            let home = world.bulbs[bulb].at;
            for step in 0..wasted {
                let to = if step % 2 == 0 { Vec2::ZERO } else { home };
                drag(&mut world, bulb, to);
            }
            assert_eq!(world.moves, wasted as u32);
            follow_hints(&mut world)
        };
        assert!(earned(0) > earned(4), "skill {level}");
        assert!(earned(4) > 0, "skill {level}");
    }
}

#[test]
fn running_out_of_moves_costs_one_fuse_and_brings_a_new_tangle() {
    for level in 4..=5 {
        let mut world = ready(level, 9, 2);
        assert_eq!(world.fuses, 3);
        for left in (0..3).rev() {
            let before = places(&world);
            let allowed = world.moves_left().unwrap();
            dither(&mut world, 10_000);
            assert_eq!(world.moves, allowed, "skill {level}");
            assert_eq!(world.fuses, left, "skill {level}");
            wait(&mut world);
            if left > 0 {
                assert_eq!((world.number, world.moves), (2, 0));
                assert_ne!(places(&world), before, "the same tangle");
            }
        }
        assert_eq!(world.phase, Phase::Lost, "skill {level}");
    }
}

#[test]
fn skills_1_to_3_cannot_be_lost() {
    for level in 1..=3 {
        let mut world = ready(level, 10, 1);
        let fuses = world.fuses;
        dither(&mut world, 1_000);
        assert_eq!((world.fuses, world.phase), (fuses, Phase::Untangling));
        follow_hints(&mut world);
    }
}

#[test]
fn there_is_no_clock() {
    for level in SKILLS {
        let mut world = ready(level, 11, 1);
        let fuses = world.fuses;
        for _ in 0..60 * 900 {
            world.step(&Input::default(), DT);
        }
        assert_eq!((world.fuses, world.phase), (fuses, Phase::Untangling));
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
fn eight_villages_make_a_game() {
    assert_eq!(VILLAGES, 8);
    let world = play(Player::steady(1, 1), 1, 1);
    assert_eq!((world.number, world.phase), (8, Phase::Won));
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
        assert_eq!(world.phase, Phase::Won, "seed {seed}");
    }
}

#[test]
fn doing_nothing_or_pressing_one_key_never_wins_and_never_scores() {
    for level in SKILLS {
        let held = Input {
            pointer: Some(FIELD / 2.0),
            press: true,
            button: true,
            ..Input::default()
        };
        let presses = WAYS.map(way);
        let others = [hint(), space(), held, Input::default()];
        for input in presses.into_iter().chain(others) {
            let mut world = World::new(level, 1);
            for step in 0..60 * 300 {
                let pressed = if step % 15 == 0 {
                    input
                } else {
                    Input::default()
                };
                world.step(&pressed, DT);
                world.take_events();
            }
            assert_ne!(world.phase, Phase::Won, "skill {level}, {input:?}");
            assert_eq!(world.score, 0, "skill {level}, {input:?}");
        }
    }
}
