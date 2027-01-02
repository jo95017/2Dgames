//! Gem Drop's rules at their edges, and whole games played by good and bad players.

use retro2d::gem_drop::board::{Board, Cell, Colour, Kind, Line, Swap, Way};
use retro2d::gem_drop::levels::{Goal, LEVELS, Target};
use retro2d::gem_drop::{Event, Input, Phase, World};
use retro2d::shared::random::Random;

const DT: f32 = 1.0 / 60.0;

const STUCK: [&str; 8] = [
    "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG",
];

/// Ready for V to go down from (2, 5) and make a line of four.
const READY: [&str; 8] = [
    "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYVGBYRG", "VVBVRGBY", "BYRGBYRG",
];

fn at(col: usize, row: usize) -> Cell {
    Cell { col, row }
}

fn press(cell: Cell) -> Input {
    Input {
        press: Some(cell),
        drag: Some(cell),
        ..Input::default()
    }
}

fn step(world: &mut World, input: &Input) -> Vec<Event> {
    world.step(input, DT);
    world.take_events()
}

fn settle(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..60 * 30 {
        events.extend(step(world, &Input::default()));
        if world.phase == Phase::Ready {
            return events;
        }
    }
    panic!("the board never came to rest: {:?}", world.phase);
}

fn game(skill: u8, board: Board) -> World {
    let mut world = World::laid(skill, 1, 0, board);
    settle(&mut world);
    world
}

fn swap(world: &mut World, from: Cell, to: Cell) -> Vec<Event> {
    let mut events = step(world, &press(from));
    events.extend(step(world, &Input::default()));
    events.extend(step(world, &press(to)));
    events.extend(settle(world));
    events
}

fn cleared(events: &[Event]) -> u32 {
    events
        .iter()
        .find_map(|event| match event {
            Event::Wave { chain: 1, gems, .. } => Some(*gems),
            _ => None,
        })
        .unwrap_or(0)
}

/// Plays a whole game.
fn play(skill: u8, seed: u64, mut choose: impl FnMut(&World) -> Input) -> World {
    let mut world = World::new(skill, seed);
    while !world.is_finished() {
        assert!(world.time < 3_600.0, "skill {skill}, seed {seed}: no end");
        let input = choose(&world);
        step(&mut world, &input);
    }
    world
}

// --- whole games -----------------------------------------------------------------

#[test]
fn a_good_player_wins() {
    // Over 60 seeds this player won 60, 60, 52, 49 and 37 games, by skill.
    for (skill, least) in [(1, 12), (2, 12), (3, 8), (4, 8), (5, 6)] {
        let won = (1..=12)
            .filter(|&seed| play(skill, seed, |world| world.autopilot(0.5)).is_won())
            .count();
        assert!(won >= least, "skill {skill}: {won} games of 12");
    }
}

#[test]
fn a_clumsy_child_wins_at_skill_one() {
    // Waits, then makes any move at all, after two swaps out of three that do nothing.
    for seed in 1..=8 {
        let mut luck = Random::new(seed);
        let mut frame = 0;
        let world = play(1, seed, |world| {
            frame += 1;
            if frame % 40 != 0 {
                return Input::default();
            }
            if luck.unit() < 0.66 {
                let cell = at((luck.unit() * 8.0) as usize, (luck.unit() * 8.0) as usize);
                return press(cell);
            }
            world.rambler()
        });
        assert!(
            world.is_won(),
            "seed {seed} stopped at level {}",
            world.level
        );
    }
}

#[test]
fn the_same_seed_plays_the_same_game() {
    let game = || play(3, 9, |world| world.autopilot(0.0));
    let (a, b) = (game(), game());
    assert_eq!((a.score, a.board.letters()), (b.score, b.board.letters()));
}

#[test]
fn no_input_at_any_time_breaks_the_rules() {
    for skill in 1..=5 {
        let mut luck = Random::new(u64::from(skill));
        for level in 0..LEVELS.len() {
            let mut world = World::at_level(skill, 5, level);
            for _ in 0..4_000 {
                let mut any = |chance: f32| {
                    (luck.unit() < chance)
                        .then(|| at((luck.unit() * 8.0) as usize, (luck.unit() * 8.0) as usize))
                };
                let (press, drag, key) = (any(0.3), any(0.5), any(0.3));
                let ways = [Way::Up, Way::Down, Way::Left, Way::Right];
                let input = Input {
                    arrow: key.map(|cell| ways[cell.col % 4]),
                    pick: key.is_some_and(|cell| cell.row < 4),
                    press,
                    drag,
                };
                step(&mut world, &input);
                assert!(world.board.is_open(world.hand.cursor) || !world.hand.by_keys);
                for cell in Cell::all() {
                    assert!(world.board.is_open(cell) || world.board.at(cell).is_none());
                }
            }
        }
    }
}

// --- the board -------------------------------------------------------------------

#[test]
fn every_level_starts_with_a_move_and_nothing_lined_up() {
    for skill in 1..=5 {
        for level in 0..LEVELS.len() {
            for seed in 0..10 {
                let world = World::at_level(skill, seed, level);
                let need = world.skill.need;
                assert!(world.board.clusters(need).is_empty());
                assert!(!world.board.moves(need).is_empty());
                assert!(world.goals.len() <= 4 && !world.goals.is_empty());
            }
        }
    }
}

#[test]
fn a_board_too_small_to_line_up_still_gets_a_move() {
    let mut board = Board::bare(|cell| cell.row == 7 && cell.col < 2);
    board.deal(3, 5, &mut Random::new(1));
    assert_eq!(board.moves(3).len(), 1);
}

#[test]
fn gems_fall_past_rock() {
    let mut board = Board::bare(|cell| cell.col == 0 && !(3..6).contains(&cell.row));
    let mut random = Random::new(1);
    board.deal(3, 5, &mut random);
    let above = board.at(at(0, 2)).unwrap().serial;
    board.remove(at(0, 6));
    board.collapse(5, &mut random);
    let fallen = board.at(at(0, 6)).unwrap();
    assert_eq!((fallen.serial, fallen.lift), (above, 4.0));
}

#[test]
fn a_swap_needs_two_neighbours() {
    let mut board = Board::drawn(&READY);
    let allows = |board: &Board, from, to| board.allows(Swap { from, to }, 3);
    assert!(allows(&board, at(2, 5), at(2, 6)));
    assert!(!allows(&board, at(2, 5), at(2, 7)));
    assert!(!allows(&board, at(2, 5), at(2, 5)));
    board.remove(at(2, 6));
    assert!(!allows(&board, at(2, 5), at(2, 6)));
}

#[test]
fn two_special_gems_set_each_other_off() {
    let mut board = Board::drawn(&STUCK);
    board.set(at(3, 3), Kind::Beam(Colour::Ruby, Line::Across));
    board.set(at(4, 3), Kind::Beam(Colour::Topaz, Line::Down));
    let events = swap(&mut game(3, board), at(3, 3), at(4, 3));
    assert_eq!(cleared(&events), 15);

    let mut board = Board::drawn(&STUCK);
    board.set(at(3, 3), Kind::Prism);
    board.set(at(4, 3), Kind::Prism);
    let events = swap(&mut game(3, board), at(3, 3), at(4, 3));
    assert_eq!(cleared(&events), 64);
}

#[test]
fn a_burst_clears_the_squares_around_it() {
    let mut board = Board::drawn(&READY);
    board.set(at(1, 6), Kind::Burst(Colour::Amethyst));
    // Thirteen squares round it less one below the board, and one more of the line.
    let events = swap(&mut game(3, board), at(2, 5), at(2, 6));
    let expected = Cell::all()
        .filter(|c| c.col.abs_diff(1) + c.row.abs_diff(6) <= 2)
        .count() as u32;
    assert_eq!(cleared(&events), expected);
}

/// Only a prism that is swapped clears the colour it is swapped with.
#[test]
fn a_prism_set_off_by_another_gem_clears_the_commonest_colour() {
    let mut board = Board::drawn(&STUCK);
    // One ruby fewer and one topaz more, so that topaz is the commonest.
    board.set(at(0, 0), Kind::Gem(Colour::Topaz));
    board.set(at(3, 3), Kind::Burst(Colour::Ruby));
    board.set(at(4, 3), Kind::Burst(Colour::Topaz));
    board.set(at(3, 5), Kind::Prism);
    let swap = Swap {
        from: at(3, 3),
        to: at(4, 3),
    };
    let (blast, _) = board.outcome(swap, 3);
    let prism = (at(3, 5), Kind::Prism, Some(Colour::Topaz));
    assert!(blast.fired.contains(&prism), "{:?}", blast.fired);
}

#[test]
fn nothing_clears_a_key() {
    let mut board = Board::drawn(&READY);
    board.set(at(6, 6), Kind::Key);
    board.set(at(0, 6), Kind::Beam(Colour::Amethyst, Line::Across));
    let mut world = game(1, board);
    let serial = world.board.at(at(6, 6)).unwrap().serial;
    let events = swap(&mut world, at(2, 5), at(2, 6));
    assert_eq!(cleared(&events), 7);
    assert!(world.board.find(serial).is_some());
}

// --- the hand --------------------------------------------------------------------

#[test]
fn clicking_a_picked_gem_again_puts_it_down() {
    let mut world = game(1, Board::drawn(&READY));
    step(&mut world, &press(at(4, 4)));
    step(&mut world, &Input::default());
    step(&mut world, &press(at(4, 4)));
    let events = step(&mut world, &Input::default());
    assert_eq!(world.hand.picked, None);
    assert!(events.contains(&Event::PutDown));
}

#[test]
fn a_gem_already_picked_can_still_be_dragged() {
    let mut world = game(1, Board::drawn(&READY));
    step(&mut world, &press(at(2, 5)));
    step(&mut world, &Input::default());
    step(&mut world, &press(at(2, 5)));
    let over = Input {
        drag: Some(at(2, 7)),
        ..Input::default()
    };
    step(&mut world, &over);
    assert_eq!(cleared(&settle(&mut world)), 4);
}

#[test]
fn clicking_far_away_picks_the_other_gem_instead() {
    let mut world = game(1, Board::drawn(&READY));
    step(&mut world, &press(at(2, 5)));
    step(&mut world, &Input::default());
    step(&mut world, &press(at(6, 1)));
    assert_eq!(world.hand.picked, Some(at(6, 1)));
}

#[test]
fn a_picked_gem_is_held_as_it_falls() {
    let mut world = game(3, Board::drawn(&READY));
    let serial = world.board.at(at(0, 3)).unwrap().serial;
    for input in [press(at(2, 5)), Input::default(), press(at(2, 6))] {
        step(&mut world, &input);
    }
    step(&mut world, &Input::default());
    step(&mut world, &press(at(0, 3)));
    settle(&mut world);
    step(&mut world, &Input::default());
    assert_eq!(world.hand.picked, world.board.find(serial));
    assert_ne!(world.hand.picked, Some(at(0, 3)));
}

/// The mouse has not moved, so nothing was dragged, though the gem is no longer under it.
#[test]
fn a_gem_that_falls_while_the_button_is_held_is_not_swapped() {
    let mut world = game(3, Board::drawn(&READY));
    let serial = world.board.at(at(0, 3)).unwrap().serial;
    for input in [press(at(2, 5)), Input::default(), press(at(2, 6))] {
        step(&mut world, &input);
    }
    step(&mut world, &Input::default());
    step(&mut world, &press(at(0, 3)));
    let held = Input {
        drag: Some(at(0, 3)),
        ..Input::default()
    };
    for _ in 0..40 {
        step(&mut world, &held);
        assert_eq!(world.queued(), None);
    }
    assert_ne!(world.board.find(serial), Some(at(0, 3)), "it never fell");
    assert_eq!(world.hand.picked, world.board.find(serial));
}

#[test]
fn a_kept_swap_is_forgotten_if_one_of_its_gems_goes() {
    let mut world = game(1, Board::drawn(&READY));
    let moves = world.moves;
    let inputs = [
        press(at(2, 5)),
        Input::default(),
        press(at(2, 6)),
        Input::default(),
        press(at(0, 6)),
        Input::default(),
        press(at(0, 7)),
    ];
    for input in inputs {
        step(&mut world, &input);
    }
    settle(&mut world);
    for _ in 0..30 {
        step(&mut world, &Input::default());
    }
    assert_eq!(world.moves, moves - 1);
    assert_eq!(world.queued(), None);
}

/// The gems are somewhere else afterwards, so the swap is no longer the one asked for.
#[test]
fn a_kept_swap_is_forgotten_when_the_board_shuffles() {
    for seed in 0..40 {
        let mut world = World::laid(1, seed, 0, Board::drawn(&READY));
        world.phase = Phase::Shuffling { age: 0.0 };
        let moves = world.moves;
        for input in [press(at(2, 5)), Input::default(), press(at(2, 6))] {
            step(&mut world, &input);
        }
        assert!(world.queued().is_some(), "seed {seed}");
        settle(&mut world);
        for _ in 0..30 {
            step(&mut world, &Input::default());
        }
        assert_eq!(world.moves, moves, "seed {seed}");
    }
}

/// A level may have rock where the cursor was.
#[test]
fn the_cursor_is_never_left_on_rock_when_a_level_begins() {
    let space = Input {
        pick: true,
        ..Input::default()
    };
    for level in 0..LEVELS.len() {
        let mut world = World::at_level(1, 1, level);
        step(&mut world, &space);
        let cursor = world.hand.cursor;
        assert!(world.board.is_open(cursor), "level {level}: {cursor:?}");
        assert_eq!(world.hand.picked, Some(cursor), "level {level}");
    }
}

// --- scores ----------------------------------------------------------------------

#[test]
fn quick_moves_multiply_points_only_at_the_top_skills() {
    for (skill, expected) in [(3, 1), (4, 2), (5, 2)] {
        let mut world = game(skill, Board::drawn(&READY));
        swap(&mut world, at(2, 5), at(2, 6));
        // The next move comes at once.
        while !matches!(world.phase, Phase::Swapping { .. }) {
            let input = world.autopilot(0.0);
            step(&mut world, &input);
        }
        assert_eq!(world.streak, expected, "skill {skill}");
    }
}

#[test]
fn trying_a_level_again_goes_back_to_the_score_it_began_with() {
    let mut world = World::at_level(5, 1, 6);
    while !matches!(world.phase, Phase::OutOfMoves { .. }) {
        let input = world.squanderer();
        step(&mut world, &input);
    }
    assert!(world.score > 0);
    settle(&mut world);
    assert_eq!(world.score, 0);
}

#[test]
fn moves_left_over_are_worth_points() {
    let mut world = game(1, Board::drawn(&READY));
    for goal in &mut world.goals {
        goal.left = 0;
    }
    let before = world.score;
    let events = swap(&mut world, at(2, 5), at(2, 6));
    let spared = events.iter().filter(|e| matches!(e, Event::Spared { .. }));
    // The line of four left a beam, which makes the eighth.
    assert_eq!(spared.count(), 7);
    assert!(world.score > before + 7 * 100);
    assert_eq!(world.level, 1);
}

#[test]
fn the_last_key_is_won_before_its_goal_is_met() {
    let mut board = Board::drawn(&READY);
    board.set(at(7, 7), Kind::Key);
    let mut world = World::laid(1, 1, 0, board);
    let goal = |target, left| Goal {
        target,
        left,
        total: left,
    };
    world.goals = vec![goal(Target::Keys, 1), goal(Target::Ice, 1)];
    let events = settle(&mut world);

    let won = events
        .iter()
        .position(|event| matches!(event, Event::KeyWon { .. }));
    let met = events
        .iter()
        .position(|event| matches!(event, Event::GoalMet { .. }));
    assert!(won.is_some() && won < met, "{won:?}, {met:?}");
}
