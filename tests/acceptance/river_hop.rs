//! What the player asked for in River Hop.
//!
//! The figures here are the promises. How fast, how wide and how long are settings, in
//! `skill.rs`.

use retro2d::river_hop::autopilot::Player;
use retro2d::river_hop::{
    BASKETS, COLUMN, Event, FARMS, HOME, Hop, Input, LIVES, MIDDLE, Phase, START, World,
};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;
const LONGEST: f32 = 3_600.0;

const STILL: Input = Input { hop: None };

fn press(hop: Hop) -> Input {
    Input { hop: Some(hop) }
}

fn steps(world: &mut World, count: u32) {
    for _ in 0..count {
        world.step(&STILL, DT);
    }
}

/// Waits until the kitten may hop.
fn wait(world: &mut World) {
    for _ in 0..60 * 20 {
        if world.phase == Phase::Hopping || world.is_finished() {
            return;
        }
        world.step(&STILL, DT);
    }
    panic!("the kitten was never ready: {:?}", world.phase);
}

fn ready(level: u8, seed: u64, farm: usize) -> World {
    let mut world = World::at_farm(level, seed, farm);
    wait(&mut world);
    world.take_events();
    world
}

/// Follows the way home until `enough`. False if the kitten comes to grief.
fn follow(world: &mut World, basket: usize, enough: impl Fn(&World) -> bool) -> bool {
    let way = world.way_home(basket).expect("there is no way home");
    let lives = world.lives;
    for hop in way {
        if enough(world) {
            break;
        }
        world.step(&Input { hop }, DT);
    }
    world.lives == lives
}

/// Stands on the first track until something bumps the kitten.
fn be_bumped(world: &mut World) {
    wait(world);
    let lives = world.lives;
    world.step(&press(Hop::Up), DT);
    for _ in 0..60 * 60 {
        world.step(&STILL, DT);
        if world.lives < lives {
            return;
        }
        // Ran home for lack of a clock: not possible while standing on a track.
        assert_eq!(world.phase, Phase::Hopping);
    }
    panic!("nothing ever came along the track");
}

/// Plays a whole game, showing the world and its events to `watch` after every step.
fn play(player: Player, level: u8, seed: u64, mut watch: impl FnMut(&World, &[Event])) -> World {
    let mut world = World::new(level, seed);
    while !world.is_finished() {
        assert!(world.time < LONGEST, "skill {level}, seed {seed}: no end");
        let input = player.decide(&world);
        world.step(&input, DT);
        let events = world.take_events();
        watch(&world, &events);
    }
    world
}

// --- hopping -----------------------------------------------------------------------

#[test]
fn one_press_is_one_hop() {
    let mut world = ready(1, 1, 1);
    let (row, x) = (world.kitten.row, world.kitten.x);
    assert_eq!(row, START);
    for (hop, across) in [(Hop::Left, -1.0), (Hop::Right, 0.0), (Hop::Right, 1.0)] {
        world.step(&press(hop), DT);
        steps(&mut world, 60);
        assert_eq!(world.kitten.row, row);
        assert_eq!(world.kitten.x, x + across * COLUMN);
    }
    world.step(&press(Hop::Up), DT);
    steps(&mut world, 10);
    assert_eq!(world.kitten.row, START + 1);
    world.step(&press(Hop::Down), DT);
    steps(&mut world, 10);
    assert_eq!(world.kitten.row, START);
}

#[test]
fn the_kitten_cannot_leave_the_grass_at_the_sides_or_below() {
    for hop in [Hop::Left, Hop::Right, Hop::Down] {
        let mut world = ready(1, 1, 1);
        for _ in 0..40 {
            world.step(&press(hop), DT);
            steps(&mut world, 12);
            assert!((0.0..=1280.0).contains(&world.kitten.x));
            assert_eq!(world.kitten.row, START);
        }
        assert_eq!(world.lives, LIVES);
    }
}

// --- the way across ------------------------------------------------------------------

/// For any basket that is still empty, and whenever the kitten sets out.
#[test]
fn there_is_always_a_way_home() {
    for level in SKILLS {
        for farm in 1..=FARMS {
            for seed in 1..=2 {
                let mut start = ready(level, seed, farm);
                for moment in 0..3 {
                    let basket = (moment * 2 + farm + seed as usize) % BASKETS;
                    let name = format!(
                        "skill {level}, farm {farm}, seed {seed}, moment {moment}, basket {basket}"
                    );
                    let mut world = start.clone();
                    assert!(follow(&mut world, basket, |_| false), "{name}: it fails");
                    steps(&mut world, 5);
                    assert!(world.home[basket], "{name}: it leads elsewhere");
                    steps(&mut start, 200 + 37 * moment as u32);
                }
            }
        }
    }
}

#[test]
fn a_log_carries_the_kitten() {
    for level in SKILLS {
        let mut world = ready(level, 3, 1);
        let on_river =
            |world: &World| world.kitten.row > MIDDLE && world.kitten.row < HOME && !world.in_air();
        assert!(follow(&mut world, 2, on_river));
        assert!(on_river(&world), "skill {level}: never reached the river");
        let before = world.kitten.x;
        steps(&mut world, 12);
        assert_eq!(world.phase, Phase::Hopping, "skill {level}");
        assert!((world.kitten.x - before).abs() > 2.0, "skill {level}");
    }
}

/// On a log that never dives, the edge is the only danger.
#[test]
fn riding_off_the_edge_is_a_splash() {
    let mut world = ready(1, 5, 1);
    assert!(follow(&mut world, 2, |world| world.kitten.row
        == MIDDLE + 1
        && !world.in_air()));
    world.take_events();
    for _ in 0..60 * 90 {
        world.step(&STILL, DT);
        if world.lives < LIVES {
            let splashed = world
                .take_events()
                .iter()
                .any(|event| matches!(event, Event::Splashed { .. }));
            assert!(splashed);
            return;
        }
    }
    panic!("the log never left the picture");
}

#[test]
fn a_full_basket_takes_no_second_kitten() {
    let mut world = ready(1, 2, 1);
    assert!(follow(&mut world, 1, |_| false));
    wait(&mut world);
    assert!(world.home[1]);
    assert!(world.way_home(1).is_none());
    assert!(world.way_home(3).is_some());
}

// --- trouble -------------------------------------------------------------------------

#[test]
fn a_bump_costs_exactly_one_life_and_leads_back_to_the_start() {
    for level in SKILLS {
        let mut world = ready(level, 1, 1);
        assert_eq!(world.lives, 9);
        be_bumped(&mut world);
        assert_eq!(world.lives, 8, "skill {level}");
        wait(&mut world);
        assert_eq!(world.lives, 8, "skill {level}");
        assert_eq!(world.kitten.row, START);
    }
}

/// At skill 1 a splash leads back only to the grass in the middle.
#[test]
fn at_skill_1_trouble_leads_back_to_the_last_patch_of_grass() {
    for (level, back) in [(1, MIDDLE), (2, START)] {
        let mut world = ready(level, 5, 1);
        assert!(follow(&mut world, 2, |world| world.kitten.row > MIDDLE
            && !world.in_air()));
        while world.phase == Phase::Hopping {
            world.step(&STILL, DT);
        }
        assert_eq!(world.lives, 8);
        wait(&mut world);
        assert_eq!(world.kitten.row, back, "skill {level}");
    }
}

#[test]
fn the_game_is_lost_when_the_ninth_life_is_gone() {
    let mut world = ready(3, 1, 1);
    for left in (0..9).rev() {
        assert_eq!(world.phase, Phase::Hopping);
        be_bumped(&mut world);
        assert_eq!(world.lives, left);
        wait(&mut world);
    }
    steps(&mut world, 60 * 10);
    assert_eq!(world.phase, Phase::Lost);
    assert!(world.is_finished());
}

// --- the clock ------------------------------------------------------------------------

#[test]
fn there_is_no_clock_at_skills_1_and_2() {
    for level in 1..=2 {
        let mut world = ready(level, 1, 1);
        assert!(world.clock().is_none());
        steps(&mut world, 60 * 300);
        assert_eq!(world.lives, LIVES);
        assert_eq!(world.phase, Phase::Hopping);
    }
}

#[test]
fn from_skill_3_running_out_of_time_costs_one_life() {
    for level in 3..=5 {
        let mut world = ready(level, 1, 1);
        let left = world.clock().expect("there is a clock");
        steps(&mut world, (left * 60.0) as u32 - 5);
        assert_eq!(world.lives, LIVES);
        steps(&mut world, 10);
        assert_eq!(world.lives, LIVES - 1);
        wait(&mut world);
        assert!(
            world.clock().unwrap() > left - 1.0,
            "the clock starts again"
        );
    }
}

// --- points --------------------------------------------------------------------------

#[test]
fn going_forward_scores_once_and_back_and_forth_does_not() {
    let hops = [
        Hop::Up,
        Hop::Down,
        Hop::Up,
        Hop::Down,
        Hop::Left,
        Hop::Right,
    ];
    // A game in which the first track stays clear for a moment.
    let (mut world, gained) = (1..200)
        .find_map(|seed| {
            let mut world = ready(1, seed, 1);
            let mut gained = Vec::new();
            for hop in hops {
                let before = world.score;
                world.step(&press(hop), DT);
                steps(&mut world, 9);
                gained.push(world.score - before);
            }
            (world.lives == LIVES).then_some((world, gained))
        })
        .expect("the first track is never clear");
    assert!(gained[0] > 0);
    assert!(gained[1..].iter().all(|&more| more == 0), "{gained:?}");

    // Nor does being bumped and going the same way again.
    let before = world.score;
    be_bumped(&mut world);
    wait(&mut world);
    world.step(&press(Hop::Up), DT);
    steps(&mut world, 9);
    assert_eq!(world.score, before);
}

#[test]
fn a_quick_crossing_earns_more() {
    for level in SKILLS {
        let earned = |late: u32| {
            let mut world = ready(level, 1, 1);
            steps(&mut world, late);
            assert!(follow(&mut world, 2, |_| false));
            steps(&mut world, 5);
            world.score
        };
        assert!(earned(0) > earned(60 * 9), "skill {level}");
    }
}

// --- the skills -----------------------------------------------------------------------

#[test]
fn skill_1_has_no_dog_and_nothing_dives() {
    for farm in 1..=FARMS {
        for seed in 1..=6 {
            let world = World::at_farm(1, seed, farm);
            assert!(!world.has_dog() && !world.has_divers());
        }
    }
    let any = |test: fn(&World) -> bool| (1..=FARMS).any(|farm| test(&World::at_farm(5, 1, farm)));
    assert!(any(World::has_dog) && any(World::has_divers));
}

#[test]
fn a_level_outside_the_five_is_moved_to_the_nearest() {
    assert_eq!(World::new(0, 1).skill.level, 1);
    assert_eq!(World::new(200, 1).skill.level, 5);
}

// --- whole games ----------------------------------------------------------------------

#[test]
fn five_kittens_make_a_farm_and_five_farms_make_a_game() {
    let (mut kittens, mut farms) = (0, 0);
    let seed = (1..40)
        .find(|&seed| play(Player::steady(1, seed), 1, seed, |_, _| {}).phase == Phase::Won)
        .expect("a steady player never wins at skill 1");
    let world = play(Player::steady(1, seed), 1, seed, |world, events| {
        for event in events {
            match event {
                Event::Home { .. } => kittens += 1,
                Event::FarmDone { .. } => {
                    farms += 1;
                    assert_eq!(kittens, farms * 5);
                    assert!(world.home.iter().all(|&home| home));
                }
                _ => {}
            }
        }
    });
    assert_eq!((kittens, farms), (25, 5));
    assert_eq!(world.farm, FARMS);
}

#[test]
fn a_steady_player_can_win_at_every_skill() {
    for level in SKILLS {
        let won = (1..=12)
            .filter(|&seed| {
                play(Player::steady(level, seed), level, seed, |_, _| {}).phase == Phase::Won
            })
            .count();
        assert!(won >= 5, "skill {level}: won {won} of 12");
    }
}

#[test]
fn a_slow_and_clumsy_player_wins_at_skill_1() {
    let won = (1..=12)
        .filter(|&seed| play(Player::clumsy(seed), 1, seed, |_, _| {}).phase == Phase::Won)
        .count();
    assert!(won >= 8, "won {won} of 12");
}

#[test]
fn doing_nothing_or_pressing_one_key_never_wins_and_never_piles_up_points() {
    for level in SKILLS {
        for hop in [None, Some(Hop::Up), Some(Hop::Left), Some(Hop::Down)] {
            for seed in 1..=4 {
                let fair = play(Player::steady(level, seed), level, seed, |_, _| {}).score;
                let mut world = World::new(level, seed);
                let mut step = 0;
                while !world.is_finished() && step < 60 * 600 {
                    let hop = hop.filter(|_| step % 20 == 0);
                    world.step(&Input { hop }, DT);
                    world.take_events();
                    step += 1;
                }
                let name = format!("skill {level}, {hop:?}, seed {seed}");
                assert_ne!(world.phase, Phase::Won, "{name}");
                assert!(world.score * 3 < fair, "{name}: {} of {fair}", world.score);
            }
        }
    }
}
