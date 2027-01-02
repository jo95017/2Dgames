//! Rules, edge cases, and whole games played by a steady player and by a clumsy one.

use macroquad::math::{Vec2, vec2};
use retro2d::playground_tag::names::{LONGEST, Names};
use retro2d::playground_tag::playgrounds::PLANS;
use retro2d::playground_tag::world::{DASH_REST, Outcome};
use retro2d::playground_tag::yard::{Block, Cell, FAR, GIRTH, Yard};
use retro2d::playground_tag::{CHILDREN, Event, Input, PLAYER, Phase, World};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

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

/// Tells how a whole game went.
#[derive(Debug, Default)]
struct Report {
    won: bool,
    time: f32,
    score: u32,
    tagged: u32,
    tags: u32,
    others: u32,
    too_long: u32,
    all_marbles: u32,
    caught: u32,
    it_time: f32,
}

fn play_game(level: u8, seed: u64, mut press: impl FnMut(&World) -> Input) -> Report {
    let mut world = World::new(level, seed);
    let mut report = Report::default();
    while !world.is_finished() && world.time < 900.0 {
        let input = press(&world);
        world.step(&input, DT);
        if world.it == PLAYER {
            report.it_time += DT;
        }
        for event in world.take_events() {
            match event {
                Event::Tagged { who: PLAYER, .. } => report.tagged += 1,
                Event::Tagged { by: PLAYER, .. } => report.tags += 1,
                Event::Tagged { .. } => report.others += 1,
                Event::TooLong => report.too_long += 1,
                Event::Bell { outcome } => {
                    report.all_marbles += u32::from(outcome == Outcome::AllMarbles);
                    report.caught += u32::from(outcome == Outcome::Caught);
                }
                _ => {}
            }
        }
    }
    report.won = world.is_won();
    report.time = world.time;
    report.score = world.score;
    report
}

/// Notices things only twice a second, and presses the wrong way a third of the time.
fn clumsy(seed: u64) -> impl FnMut(&World) -> Input {
    let mut random = Random::new(seed);
    let mut input = Input::default();
    let mut until = 0.0;
    move |world| {
        if world.time >= until {
            until = world.time + 0.5;
            input = world.autopilot();
            input.dash = false;
            if random.unit() < 0.3 {
                let turn = (random.unit() * 4.0).floor() * std::f32::consts::FRAC_PI_2;
                input.want = Vec2::from_angle(turn);
            }
        }
        input
    }
}

#[test]
fn every_playground_is_sound() {
    for plan in PLANS {
        let yard = Yard::new(&plan);
        assert!(plan.iter().all(|row| row.len() == plan[0].len()));
        for &cell in yard.open() {
            assert_ne!(yard.steps(yard.open()[0], cell), FAR, "cut off: {cell:?}");
        }

        let squares = |blocks: &[Block]| {
            (0..yard.height())
                .flat_map(|y| (0..yard.width()).map(move |x| Cell::new(x, y)))
                .filter(|&cell| blocks.contains(&yard.block(cell)))
                .count() as i32
        };
        let covered: i32 = yard.things().iter().map(|t| t.size.x * t.size.y).sum();
        let things = [
            Block::Frame,
            Block::Bench,
            Block::Sand,
            Block::Pond,
            Block::Tree,
        ];
        assert_eq!(covered, squares(&things), "something is not a rectangle");
    }
}

#[test]
fn a_shortest_way_gets_there() {
    for plan in PLANS {
        let yard = Yard::new(&plan);
        for &from in yard.open() {
            let to = yard.farthest_from(from).unwrap();
            let (mut cell, mut ran) = (from, 0.0);
            while let Some(next) = yard.toward(cell, to) {
                ran += cell.centre().distance(next.centre());
                cell = next;
                assert!(ran < 60.0, "lost on the way");
            }
            assert_eq!(cell, to);
            assert!((ran - yard.steps(from, to)).abs() < 0.1);
        }
    }
}

#[test]
fn steering_gets_there_from_anywhere_without_running_into_things() {
    for plan in PLANS {
        let yard = Yard::new(&plan);
        let mut random = Random::new(4);
        let mut anywhere =
            || yard.open()[(random.unit() * yard.open().len() as f32) as usize].centre();
        for _ in 0..200 {
            let (mut at, to) = (anywhere(), anywhere());
            let mut steps = 0;
            while let Some(way) = yard.steer(at, to) {
                at = yard.settle(at + way * 0.06);
                steps += 1;
                assert!(steps < 900, "never got from {at} to {to}");
            }
            assert!(at.distance(to) < 0.1, "stopped at {at}, not {to}");
        }
    }
}

#[test]
fn a_steady_player_wins_most_games_at_every_skill() {
    for level in 1..=5 {
        let reports: Vec<Report> = (1..=8)
            .map(|seed| play_game(level, seed, World::autopilot))
            .collect();
        let wins = reports.iter().filter(|r| r.won).count();
        println!("skill {level}: {wins} of 8");
        assert!(
            wins >= if level < 5 { 8 } else { 6 },
            "skill {level}: {wins} of 8, {reports:?}"
        );
    }
}

#[test]
fn a_clumsy_beginner_nearly_always_wins() {
    let mut wins = 0;
    for seed in 1..=20 {
        let report = play_game(1, seed, clumsy(seed));
        wins += u32::from(report.won);
        // They had goes at both halves of the game.
        assert!(
            report.tags >= 2 && report.others >= 5,
            "seed {seed}: {report:?}"
        );
    }
    println!("a clumsy beginner: {wins} of 20");
    assert!(wins >= 19, "only {wins} of 20");
}

#[test]
fn giving_up_loses_at_every_skill() {
    for level in 1..=5 {
        let report = play_game(level, 1, World::give_up);
        assert!(!report.won, "skill {level}: {report:?}");
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let score = || play_game(3, 9, World::autopilot).score;
    assert_eq!(score(), score());
}

#[test]
fn a_player_slides_along_whatever_they_run_into() {
    let mut world = playing(1, 1);
    // Slantwise into the hedge along the top.
    world.children[PLAYER].put(Cell::new(1, 1));
    for _ in 0..60 {
        world.step(&press(1.0, -1.0), DT);
    }
    let at = world.children[PLAYER].at;
    assert!(at.x > 3.0, "stuck at {at}");
    assert!((at.y - (0.5 + GIRTH)).abs() < 0.02, "in the hedge at {at}");
}

#[test]
fn nobody_can_be_pushed_through_anything() {
    let mut world = playing(5, 1);
    let mut random = Random::new(8);
    for _ in 0..40 {
        let way = Vec2::from_angle(random.range(0.0, std::f32::consts::TAU));
        world.phase = Phase::Playing;
        for _ in 0..90 {
            let input = Input {
                want: way,
                dash: true,
            };
            world.step(&input, DT);
            for child in &world.children {
                assert!(world.yard.is_open(child.cell()), "at {}", child.at);
            }
        }
    }
}

#[test]
fn a_player_who_keeps_moving_is_not_noticed_as_one_who_stands_is() {
    let caught = |moves: bool| {
        let mut caught = 0;
        for seed in 1..=8 {
            let report = play_game(1, seed, |world| {
                if moves || world.it == PLAYER {
                    world.autopilot()
                } else {
                    Input::default()
                }
            });
            caught += report.tagged;
        }
        caught
    };
    let (moving, standing) = (caught(true), caught(false));
    assert!(
        moving * 4 < standing,
        "{moving} moving, {standing} standing"
    );
}

#[test]
fn a_dash_is_quick_and_needs_a_rest() {
    let mut world = playing(1, 1);
    world.children[PLAYER].put(Cell::new(1, 1));
    let dash = Input {
        want: vec2(1.0, 0.0),
        dash: true,
    };
    let mut dashes = 0;
    for _ in 0..120 {
        world.step(&dash, DT);
        let events = world.take_events();
        dashes += events.iter().filter(|e| **e == Event::Dash).count();
    }
    assert_eq!(dashes, 1);
    assert!(world.dash_rest > 0.0 && world.dash_rest < DASH_REST);
}

#[test]
fn being_it_too_long_costs_a_star() {
    let mut world = playing(5, 1);
    let stars = world.stars;
    world.make_it(PLAYER);
    world.finish_count();
    let mut steps = 0.0;
    loop {
        for child in &mut world.children[1..] {
            child.safe = 1.0;
        }
        world.step(&Input::default(), DT);
        steps += 1.0;
        if world.take_events().contains(&Event::TooLong) {
            break;
        }
    }
    assert_eq!(world.stars, stars - 1);
    assert!((steps * DT - world.skill.patience).abs() < 0.1);
}

#[test]
fn the_bell_gives_a_star_to_a_free_player_and_takes_one_from_it() {
    for (it, outcome) in [(PLAYER, Outcome::Caught), (1, Outcome::Free)] {
        let mut world = playing(1, 1);
        world.stars = 3;
        world.make_it(it);
        world.clock = DT / 2.0;
        world.step(&Input::default(), DT);
        assert_eq!(world.phase, Phase::Rest(outcome));
        assert_eq!(world.stars, if it == PLAYER { 2 } else { 4 });
    }
}

#[test]
fn the_last_star_ends_the_game() {
    let mut world = playing(1, 1);
    world.stars = 1;
    world.make_it(PLAYER);
    world.clock = DT / 2.0;
    world.step(&Input::default(), DT);
    assert_eq!(world.phase, Phase::Rest(Outcome::OutOfStars));
    for _ in 0..600 {
        world.step(&Input::default(), DT);
    }
    assert!(world.is_finished() && !world.is_won());
}

#[test]
fn a_player_is_not_noticed_at_once_in_the_next_playground() {
    for seed in 1..=10 {
        let mut world = World::on_playground(1, seed, 1);
        while world.phase != Phase::Playing {
            world.step(&Input::default(), DT);
        }
        // They stand about for longer than it takes to be noticed, until the bell rings.
        world.children[PLAYER].put(Cell::new(12, 9));
        world.make_it(1);
        for _ in 0..480 {
            world.children[PLAYER].safe = 1.0;
            world.step(&Input::default(), DT);
        }
        world.clock = DT / 2.0;
        world.step(&Input::default(), DT);
        assert_eq!(world.phase, Phase::Rest(Outcome::Free), "seed {seed}");

        while world.round != 2 || world.phase != Phase::Playing || world.counting().is_some() {
            world.step(&Input::default(), DT);
        }
        for _ in 0..60 {
            world.step(&Input::default(), DT);
            let target = world.children[world.it].mind.target;
            assert_ne!(target, Some(PLAYER), "seed {seed}");
        }
    }
}

#[test]
fn the_last_marble_ends_a_playtime_early() {
    let mut world = playing(1, 1);
    world.make_it(1);
    world.marbles.truncate(1);
    world.children[PLAYER].put(world.marbles[0]);
    world.step(&Input::default(), DT);
    assert_eq!(world.phase, Phase::Rest(Outcome::AllMarbles));
}

#[test]
fn whoever_starts_as_it_starts_far_from_the_player() {
    for seed in 0..40 {
        for round in [0, 2, 4] {
            let world = World::on_playground(3, seed, round);
            assert_ne!(world.it, PLAYER);
            let gap = world.yard.steps(
                world.children[world.it].cell(),
                world.children[PLAYER].cell(),
            );
            assert!(gap >= 8.0, "seed {seed}, round {round}: only {gap} away");
        }
    }
}

#[test]
fn a_damaged_file_of_names_costs_only_names() {
    let usual = Names::default();
    for text in [
        &b""[..],
        b"\n\n\n\n\n",
        b"toolonganame\nlower\nA B\n1234\n../../X",
        b"\xff\xfe\x00\n\x00",
    ] {
        assert_eq!(Names::parse(text), usual);
    }
    let some = Names::parse(b"MIA\nBAD NAME\r\nTOM\r\nNINELETRS\nEIGHTLET\nEXTRA\n");
    let read: Vec<&str> = (0..CHILDREN).map(|who| some.of(who)).collect();
    assert_eq!(read, ["MIA", usual.of(1), "TOM", usual.of(3), "EIGHTLET"]);
}

#[test]
fn a_name_takes_only_letters_and_only_eight() {
    let mut names = Names::default();
    names.clear(1);
    assert!(!names.push(1, b'3') && !names.push(1, b'a') && !names.push(9, b'A'));
    for _ in 0..12 {
        names.push(1, b'M');
    }
    assert_eq!(names.of(1).len(), LONGEST);
    while names.pop(1).is_some() {}
    names.fill_gaps();
    assert_eq!(names, Names::default());
}

#[test]
fn names_are_saved_and_read_again() {
    let folder = std::env::temp_dir().join(format!("playground-tag-{}", std::process::id()));
    let file = folder.join("deeper").join("names.txt");
    assert_eq!(Names::load(&file), Names::default());

    let names = Names::parse(b"PIP\nMO\nPAM\nMIM\nBO\n");
    names.save(&file).unwrap();
    assert_eq!(Names::load(&file), names);
    // Nothing half written is left behind.
    let left = std::fs::read_dir(file.parent().unwrap()).unwrap().count();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(left, 1);
}
