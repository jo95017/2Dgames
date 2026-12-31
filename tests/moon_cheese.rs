//! Moon Cheese's working parts, and how hard it is for players made of code.

use macroquad::math::{Vec2, vec2};
use retro2d::moon_cheese::autopilot::Player;
use retro2d::moon_cheese::{Cat, Input, Phase, Rocket, World};

const DT: f32 = 1.0 / 60.0;
const GAMES: u64 = 40;

struct Tally {
    won: u64,
    score: u64,
    patch: f32,
    seconds: f32,
}

fn tally(level: u8, mut player: impl FnMut(u64) -> Box<dyn FnMut(&World) -> Input>) -> Tally {
    let mut tally = Tally {
        won: 0,
        score: 0,
        patch: 0.0,
        seconds: 0.0,
    };
    for seed in 1..=GAMES {
        let mut world = World::new(level, seed);
        let mut press = player(seed);
        while !world.is_finished() && world.time < 3_600.0 {
            let input = press(&world);
            world.step(&input, DT);
            world.take_events();
        }
        tally.won += u64::from(world.phase == Phase::Won);
        tally.score += u64::from(world.score) / GAMES;
        tally.patch += world.patch as f32 / GAMES as f32;
        tally.seconds += world.time / GAMES as f32;
    }
    tally
}

fn show(name: &str, level: u8, tally: &Tally) {
    println!(
        "skill {level} {name:>7}: won {:2} of {GAMES}, {:5} points, patch {:.1}, {:4.0} s",
        tally.won, tally.score, tally.patch, tally.seconds
    );
}

#[test]
fn steady_players_usually_win_and_ones_who_keep_still_never_do() {
    for level in 1..=5 {
        let steady = tally(level, |seed| {
            let mut player = Player::steady(level, seed);
            Box::new(move |world| player.decide(world))
        });
        show("steady", level, &steady);
        let hold = |turn: f32| {
            move |_: u64| -> Box<dyn FnMut(&World) -> Input> {
                Box::new(move |_| Input {
                    turn,
                    thrust: false,
                    fire: true,
                })
            }
        };
        let still = tally(level, hold(0.0));
        show("still", level, &still);
        let spinning = tally(level, hold(1.0));
        show("spinner", level, &spinning);
        assert!(steady.won * 2 > GAMES, "skill {level}: won {}", steady.won);
        assert_eq!(still.won, 0, "skill {level}");
        // The lumps are so slow at skill 1 that spinning round and firing gets a beginner
        // through, but with little to show for it.
        assert!(level == 1 || spinning.won * 4 < GAMES, "skill {level}");
        assert!(spinning.score * 3 < steady.score, "skill {level}");
    }
}

/// A quiet patch, with the rocket here and the cat there.
fn meeting(rocket: Vec2, cat: Vec2) -> World {
    let mut world = World::at_patch(2, 1, 1);
    while world.phase != Phase::Flying {
        world.step(&Input::default(), DT);
    }
    world.lumps.truncate(1);
    world.lumps[0].at = vec2(400.0, 100.0);
    world.lumps[0].velocity = Vec2::ZERO;
    world.wools.clear();
    world.rocket = Rocket::new(rocket, 0.0);
    world.cat = Some(Cat::new(cat, Vec2::X));
    world.rocket.safe = 0.0;
    world.step(&Input::default(), DT);
    world
}

#[test]
fn a_cat_beyond_one_side_does_not_bump_a_rocket_at_the_other() {
    let far = meeting(vec2(1_225.0, 400.0), vec2(-60.0, 400.0));
    assert_eq!(far.phase, Phase::Flying);
    let near = meeting(vec2(640.0, 400.0), vec2(640.0, 400.0));
    assert_eq!(near.phase, Phase::Floating);
}
