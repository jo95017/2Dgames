//! Moon Guard's rules, and whole games by players of several sorts.

use std::collections::VecDeque;

use macroquad::math::vec2;
use retro2d::moon_guard::{
    Bomb, Event, Input, Kind, PODS, Phase, Power, Shot, Skill, WAVES, World, waves,
};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

/// Somebody who sees everything but their own cannon late, and presses the wrong key at
/// times.
struct Player {
    /// Steps between seeing and pressing.
    delay: usize,
    /// The share of half seconds spent pressing something else.
    slips: f32,
    seen: VecDeque<World>,
    slip: Option<f32>,
    until_choice: u32,
    random: Random,
}

impl Player {
    fn new(delay: usize, slips: f32, seed: u64) -> Self {
        Self {
            delay,
            slips,
            seen: VecDeque::new(),
            slip: None,
            until_choice: 0,
            random: Random::new(seed + 99),
        }
    }

    /// Somebody used to games.
    fn decent(seed: u64) -> Self {
        Self::new(8, 0.08, seed)
    }

    /// Slow to react, often wrong, and with a thumb that never leaves Space.
    fn clumsy(seed: u64) -> Self {
        Self::new(24, 0.35, seed)
    }

    fn press(&mut self, world: &World) -> Input {
        self.seen.push_back(world.clone());
        if self.until_choice == 0 {
            self.until_choice = 30;
            let ways = [-1.0, 0.0, 1.0];
            let way = ways[(self.random.unit() * 3.0) as usize];
            self.slip = (self.random.unit() < self.slips).then_some(way);
        }
        self.until_choice -= 1;
        if self.seen.len() <= self.delay {
            return Input::default();
        }
        let mut late = self.seen.pop_front().unwrap_or_else(|| world.clone());
        late.cannon = world.cannon;
        let seen = late.autopilot();
        Input {
            across: self.slip.unwrap_or(seen.across),
            fire: seen.fire || self.slips > 0.2,
        }
    }
}

#[derive(Debug)]
struct Game {
    won: bool,
    wave: usize,
    minutes: f32,
    lost: u32,
    /// The longest time with one invader left.
    chase: f32,
    waves: Vec<f32>,
    score: u32,
}

fn play(level: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> Game {
    let mut world = World::new(level, seed);
    let mut game = Game {
        won: false,
        wave: 1,
        minutes: 0.0,
        lost: 0,
        chase: 0.0,
        waves: vec![0.0; WAVES],
        score: 0,
    };
    let mut alone = 0.0;
    while !world.is_finished() {
        let input = press(&world);
        world.step(&input, DT);
        for event in world.take_events() {
            game.lost += u32::from(matches!(event, Event::CannonLost { .. }));
        }
        game.minutes += DT / 60.0;
        game.waves[world.wave - 1] += DT;
        alone = if world.invaders.len() == 1 && world.wave < WAVES {
            alone + DT
        } else {
            0.0
        };
        game.chase = game.chase.max(alone);
        assert!(game.minutes < 40.0, "skill {level}, seed {seed}: no end");
    }
    game.won = world.phase == Phase::Won;
    game.wave = world.wave;
    game.score = world.score;
    game
}

/// Prints how each player does. `cargo test --test moon_guard measure -- --ignored --nocapture`
#[test]
#[ignore = "prints figures to set the skills by"]
fn measure() {
    const SEEDS: u64 = 40;
    for name in ["autopilot", "decent", "clumsy"] {
        for level in 1..=5 {
            let games: Vec<Game> = (0..SEEDS)
                .map(|seed| {
                    let mut decent = Player::decent(seed);
                    let mut clumsy = Player::clumsy(seed);
                    play(level, seed, |world| match name {
                        "autopilot" => world.autopilot(),
                        "decent" => decent.press(world),
                        _ => clumsy.press(world),
                    })
                })
                .collect();
            let mean = |of: fn(&Game) -> f32| games.iter().map(of).sum::<f32>() / SEEDS as f32;
            let won = games.iter().filter(|g| g.won).count();
            let chase = games.iter().map(|g| g.chase).fold(0.0, f32::max);
            let waves: Vec<i32> = (0..WAVES)
                .map(|w| {
                    let times: Vec<f32> = games
                        .iter()
                        .map(|g| g.waves[w])
                        .filter(|&t| t > 0.0)
                        .collect();
                    (times.iter().sum::<f32>() / times.len().max(1) as f32) as i32
                })
                .collect();
            println!(
                "{name:9} skill {level}: won {won}/{SEEDS}, wave {:.1}, {:.1} min, lost {:.1}, chase {:.1}/{chase:.1} s, score {:.0}, {waves:?}",
                mean(|g| g.wave as f32),
                mean(|g| g.minutes),
                mean(|g| g.lost as f32),
                mean(|g| g.chase),
                mean(|g| g.score as f32),
            );
        }
    }
}

// --- whole games -----------------------------------------------------------------

#[test]
fn a_steady_player_wins_at_every_skill() {
    // Measured over 40 games: 40 won at skills 1 to 4, and 36 at skill 5.
    for level in 1..=5 {
        let games = (0..12).map(|seed| play(level, seed, World::autopilot));
        let won = games.filter(|game| game.won).count();
        let least = if level == 5 { 10 } else { 12 };
        assert!(won >= least, "skill {level}: {won} of 12");
    }
}

#[test]
fn skill_five_is_a_fight_for_a_decent_player_and_skill_one_is_not() {
    // Measured over 40 games: 40 won at skill 1, and 30 at skill 5.
    let won = |level| {
        let games = (0..20).map(|seed| {
            let mut player = Player::decent(seed);
            play(level, seed, |world| player.press(world))
        });
        games.filter(|game| game.won).count()
    };
    assert_eq!(won(1), 20);
    let hard = won(5);
    assert!((5..=17).contains(&hard), "{hard} of 20");
}

#[test]
fn a_clumsy_player_still_wins_at_skill_one() {
    // Measured over 40 games: all won, for about one of the five cannons.
    for seed in 0..12 {
        let mut player = Player::clumsy(seed);
        let game = play(1, seed, |world| player.press(world));
        assert!(game.won, "seed {seed}: {game:?}");
        assert!(game.chase < 25.0, "seed {seed}: {game:?}");
    }
}

#[test]
fn a_game_left_alone_ends_by_itself() {
    for level in [1, 5] {
        let game = play(level, 3, |_| Input::default());
        assert!(!game.won && game.score == 0);
    }
}

#[test]
fn the_same_seed_gives_the_same_game() {
    let [a, b] = [0, 1].map(|_| play(4, 11, World::autopilot));
    assert_eq!((a.score, a.minutes), (b.score, b.minutes));
}

// --- rules ---------------------------------------------------------------------------

fn fighting(level: u8, number: usize) -> World {
    let mut world = World::at_wave(level, 5, number);
    while world.phase == Phase::Arriving {
        world.step(&Input::default(), DT);
    }
    world.take_events();
    world
}

/// Runs for a while with the cannon out of danger.
fn run(world: &mut World, seconds: f32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..(seconds / DT) as u32 {
        world.cannon.safe = 1.0;
        world.step(&Input::default(), DT);
        events.extend(world.take_events());
    }
    events
}

#[test]
fn nonsense_from_the_keys_does_no_harm() {
    let mut world = fighting(3, 1);
    for across in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30] {
        for _ in 0..30 {
            world.step(&Input { across, fire: true }, DT);
            assert!((0.0..1280.0).contains(&world.cannon.x));
        }
    }
    assert_eq!(World::at_wave(9, 1, 99).wave, WAVES);
    assert_eq!(World::at_wave(0, 1, 0).skill, Skill::new(1));
}

#[test]
fn nobody_fires_while_a_wave_arrives() {
    let mut world = World::new(5, 1);
    while world.phase == Phase::Arriving {
        let fire = Input {
            across: 0.0,
            fire: true,
        };
        world.step(&fire, DT);
        assert!(world.shots.is_empty() && world.bombs.is_empty());
    }
}

#[test]
fn rows_that_cross_never_run_into_each_other() {
    for number in 1..WAVES {
        let mut world = fighting(5, number);
        // With gaps, so that the squads reach the edges at different times.
        let mut nth = 0;
        world.invaders.retain(|_| {
            nth += 1;
            nth % 3 != 0
        });
        for _ in 0..40 {
            run(&mut world, 0.5);
            if world.phase != Phase::Fighting {
                break;
            }
            let standing: Vec<_> = world.invaders.iter().filter(|i| i.dive.is_none()).collect();
            for a in &standing {
                for b in standing.iter().filter(|b| b.squad != a.squad) {
                    let apart = (world.place(a).y - world.place(b).y).abs();
                    assert!(apart > 40.0, "wave {number}: {apart}");
                }
            }
        }
    }
}

#[test]
fn a_hawk_goes_back_to_its_place_in_line() {
    let number = waves::first_with(Kind::Hawk).unwrap();
    let mut world = fighting(4, number);
    world.invaders.retain(|i| i.kind == Kind::Hawk);
    world.invaders.truncate(1);
    let mut lowest: f32 = 0.0;
    let mut dived = false;
    for _ in 0..1_200 {
        dived |= run(&mut world, DT * 1.5)
            .iter()
            .any(|e| matches!(e, Event::Dived { .. }));
        let hawk = world.invaders[0];
        lowest = lowest.max(world.place(&hawk).y);
        if dived && hawk.dive.is_none() {
            assert!(lowest > 600.0, "it never came down: {lowest}");
            assert!(world.place(&hawk).y < 500.0);
            return;
        }
    }
    panic!("it never came back");
}

#[test]
fn a_shot_can_stop_an_enemy_shot() {
    let mut world = fighting(1, 1);
    let at = vec2(40.0, 500.0);
    world.shots = vec![Shot { at }];
    world.bombs = vec![Bomb {
        at: at - vec2(4.0, 60.0),
        speed: 200.0,
        from: Kind::Eye,
    }];
    let events = run(&mut world, 0.2);
    assert!(events.iter().any(|e| matches!(e, Event::Met { .. })));
    assert!(world.shots.is_empty() && world.bombs.is_empty());
}

#[test]
fn invaders_trample_the_shields_they_march_through() {
    let mut world = fighting(1, 1);
    let whole: u32 = world.shields.iter().map(|s| s.pieces()).sum();
    world.squads[0].at.y += 270.0;
    run(&mut world, 1.0);
    let left: u32 = world.shields.iter().map(|s| s.pieces()).sum();
    assert!(left < whole, "{left} of {whole}");
}

#[test]
fn the_march_waits_while_the_cannon_is_down() {
    let mut world = fighting(3, 1);
    world.bombs = vec![Bomb {
        at: world.cannon.place(),
        speed: 100.0,
        from: Kind::Eye,
    }];
    world.step(&Input::default(), DT);
    assert_eq!(world.phase, Phase::Down);
    let before = world.squads.clone();
    while world.phase == Phase::Down {
        world.step(&Input::default(), DT);
    }
    assert_eq!(world.squads, before);
}

#[test]
fn a_spare_cannon_is_only_offered_once_one_is_lost() {
    let mut spares = 0;
    for seed in 0..60 {
        let mut world = World::at_wave(2, seed, 1);
        if seed % 2 == 1 {
            world.cannons -= 1;
        }
        while world.ship.is_none() {
            world.cannon.safe = 1.0;
            world.step(&Input::default(), DT);
        }
        if world.ship.unwrap().cargo == Power::Spare {
            assert_eq!(seed % 2, 1);
            spares += 1;
        }
    }
    assert!(spares > 0);
}

#[test]
fn the_mothership_is_only_hurt_in_the_pods_and_then_in_the_core() {
    let mut world = fighting(2, WAVES);
    world.invaders.clear();
    let shoot = |world: &mut World, off: f32| {
        let at = world.mothership.as_ref().unwrap().at + vec2(off, 70.0);
        world.bombs.clear();
        world.shots = vec![Shot { at }];
        run(world, 0.1)
    };
    let whole = world.mothership.as_ref().unwrap().strength();
    let events = shoot(&mut world, 0.0);
    assert!(events.iter().any(|e| matches!(e, Event::Glanced { .. })));
    assert_eq!(world.mothership.as_ref().unwrap().strength(), whole);

    // A pod may shoot back and stop a shot, so a few more than its hits are needed.
    for (i, off) in PODS.into_iter().enumerate() {
        let mut shots = 0;
        while world.mothership.as_ref().unwrap().pods[i] > 0 {
            shoot(&mut world, off);
            shots += 1;
            assert!(shots < world.skill.pod + 5, "pod {i}");
        }
        assert!(shots >= world.skill.pod);
    }
    assert!(world.mothership.as_ref().unwrap().is_bare());
    let mut shots = 0;
    while world.phase == Phase::Fighting {
        shoot(&mut world, 0.0);
        shots += 1;
        assert!(shots < world.skill.core + 8, "the core");
    }
    assert_eq!(world.phase, Phase::Won);
}

#[test]
fn the_mothership_runs_out_of_reinforcements() {
    let mut world = fighting(3, WAVES);
    let mut sent = 0;
    for _ in 0..60 {
        world.invaders.clear();
        let events = run(&mut world, 1.0);
        sent += events.iter().filter(|e| **e == Event::Reinforced).count();
    }
    assert_eq!(sent, world.skill.reinforcements as usize);
}

#[test]
fn points_grow_with_the_skill() {
    let of = |level| Skill::new(level).points(10);
    assert_eq!([1, 2, 3, 4, 5].map(of), [10, 12, 14, 16, 18]);
}
