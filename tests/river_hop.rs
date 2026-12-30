//! River Hop's working parts: lanes, the way home, and the smaller rules of a crossing.

use retro2d::river_hop::autopilot::Player;
use retro2d::river_hop::{
    BASKETS, Event, FARMS, Farm, HOME, Hop, Input, Kind, MIDDLE, Phase, START, Skill, World,
};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

fn farm(number: usize, level: u8, seed: u64) -> Farm {
    Farm::new(number, &Skill::new(level), &mut Random::new(seed))
}

/// A game whose first kitten may move.
fn ready(level: u8, seed: u64) -> World {
    let mut world = World::new(level, seed);
    while world.phase != Phase::Hopping {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

fn press(world: &mut World, hop: Hop) {
    world.step(&Input { hop: Some(hop) }, DT);
}

#[test]
fn neighbouring_lanes_go_opposite_ways_and_each_keeps_its_own_kind() {
    for seed in 0..20 {
        let farm = farm(1, 3, seed);
        let rows = (START + 1..MIDDLE).chain(MIDDLE + 1..HOME);
        let lanes: Vec<_> = rows.clone().map(|row| farm.lane(row).unwrap()).collect();
        assert!(
            lanes
                .windows(2)
                .all(|pair| pair[0].speed * pair[1].speed < 0.0)
        );
        for (row, lane) in rows.zip(lanes) {
            assert_eq!(lane.kind.floats(), row > MIDDLE, "row {row}");
        }
        assert!(
            [START, MIDDLE, HOME, HOME + 5]
                .iter()
                .all(|&row| farm.lane(row).is_none())
        );
    }
}

#[test]
fn things_come_round_only_out_of_sight() {
    for seed in 0..10 {
        let farm = farm(5, 5, seed);
        for row in (START + 1..MIDDLE).chain(MIDDLE + 1..HOME) {
            let lane = farm.lane(row).unwrap();
            let most = lane.speed.abs() * DT + 0.1;
            for step in 0..2_000 {
                let now = step as f32 * DT;
                for ((before, _), (after, _)) in lane.things(now).zip(lane.things(now + DT)) {
                    let seen = |left: f32| left < 1_280.0 && left + lane.long > 0.0;
                    let jumped = (after - before).abs() > most;
                    assert!(
                        !jumped || !(seen(before - 1.0) && seen(after + 1.0)),
                        "row {row}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_turtle_under_the_water_carries_nobody() {
    let farm = farm(1, 5, 3);
    let row = (MIDDLE + 1..HOME)
        .find(|&row| farm.lane(row).unwrap().kind == Kind::Turtles)
        .unwrap();
    let lane = farm.lane(row).unwrap();
    let (mut dry, mut wet) = (0, 0);
    for tenth in 0..400 {
        let now = tenth as f32 / 10.0;
        for (left, under) in lane.things(now) {
            let middle = left + lane.long / 2.0;
            let carried = farm.carries(row, middle, 0.0, now);
            assert_eq!(carried.is_some(), under < 1.0);
            if carried.is_some() {
                dry += 1
            } else {
                wet += 1
            }
        }
    }
    assert!(dry > wet && wet > 0);
}

#[test]
fn the_dog_keeps_to_the_grass_and_faces_the_way_it_goes() {
    assert!(
        farm(1, 5, 1).dog(0.0).is_none(),
        "the first farm has no dog"
    );
    let farm = farm(2, 5, 1);
    for step in 0..3_000 {
        let now = step as f32 * DT;
        let ((x, way), (later, _)) = (farm.dog(now).unwrap(), farm.dog(now + DT).unwrap());
        assert!((0.0..=1_280.0).contains(&x));
        assert!((later - x) * way > -2.6, "it walks backwards at {x}");
        assert!(farm.bumps(MIDDLE, x, 0.0, now));
    }
}

#[test]
fn there_is_no_way_home_to_a_full_basket_or_one_that_is_not_there() {
    let mut world = ready(1, 1);
    assert!(world.way_home(2).is_some());
    assert!(world.way_home(BASKETS).is_none());
    world.home[2] = true;
    assert!(world.way_home(2).is_none());
}

#[test]
fn a_key_pressed_in_the_air_counts_on_landing() {
    let mut world = ready(1, 1);
    press(&mut world, Hop::Left);
    press(&mut world, Hop::Right);
    let home = world.kitten.x + 64.0;
    for _ in 0..20 {
        world.step(&Input::default(), DT);
    }
    assert_eq!((world.hops, world.kitten.x), (2, home));
}

#[test]
fn a_hop_with_nowhere_to_go_is_said_and_not_made() {
    let mut world = ready(1, 1);
    press(&mut world, Hop::Down);
    assert_eq!(world.take_events(), [Event::Blocked]);
    assert_eq!((world.hops, world.kitten.row), (0, START));
    for _ in 0..40 {
        press(&mut world, Hop::Left);
        for _ in 0..10 {
            world.step(&Input::default(), DT);
        }
    }
    assert!(world.kitten.x > 0.0, "it left the picture");
}

#[test]
fn a_farm_outside_the_five_is_moved_to_the_nearest() {
    assert_eq!(World::at_farm(3, 1, 0).farm, 1);
    assert_eq!(World::at_farm(3, 1, 99).farm, FARMS);
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let play = || {
        let player = Player::steady(4, 9);
        let mut world = World::new(4, 9);
        for _ in 0..60 * 90 {
            let input = player.decide(&world);
            world.step(&input, DT);
        }
        (world.score, world.lives, world.kitten)
    };
    assert_eq!(play(), play());
}
