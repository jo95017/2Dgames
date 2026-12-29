//! What the player asked for: line up gems, watch them fall, and always have a move.
//!
//! Boards are written as rows of letters, top row first. R, G, B and Y are laid so that
//! nothing lines up; V and W are the gems each test is about.

use retro2d::gem_drop::board::{Board, Cell, Kind, Line, Way};
use retro2d::gem_drop::levels::{LEVELS, Target};
use retro2d::gem_drop::{Event, Input, Phase, World};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

/// A board on which no gem lines up, and no swap can change that.
const STUCK: [&str; 8] = [
    "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG", "RGBYRGBY", "BYRGBYRG",
];

/// The stuck board with some of its lowest rows changed.
fn board(lowest: &[&str]) -> Board {
    let mut rows = STUCK;
    let kept = rows.len() - lowest.len();
    rows[kept..].copy_from_slice(lowest);
    Board::drawn(&rows)
}

fn at(col: usize, row: usize) -> Cell {
    Cell { col, row }
}

fn step(world: &mut World, input: &Input) -> Vec<Event> {
    world.step(input, DT);
    world.take_events()
}

/// Lets everything come to rest. Returns what happened.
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

/// A game whose first level has the given board, ready for a move.
fn game(skill: u8, board: Board) -> World {
    let mut world = World::laid(skill, 1, 0, board);
    settle(&mut world);
    world
}

fn press(cell: Cell) -> Input {
    Input {
        press: Some(cell),
        drag: Some(cell),
        ..Input::default()
    }
}

fn arrow(way: Way) -> Input {
    Input {
        arrow: Some(way),
        ..Input::default()
    }
}

const PICK: Input = Input {
    pick: true,
    arrow: None,
    press: None,
    drag: None,
};

/// Swaps two neighbours with two clicks, and lets everything come to rest.
fn swap(world: &mut World, from: Cell, to: Cell) -> Vec<Event> {
    let mut events = Vec::new();
    for input in [press(from), Input::default(), press(to)] {
        events.extend(step(world, &input));
    }
    events.extend(settle(world));
    events
}

/// The gems cleared by the first match of a move.
fn first_wave(events: &[Event]) -> u32 {
    events
        .iter()
        .find_map(|event| match event {
            Event::Wave { chain: 1, gems, .. } => Some(*gems),
            _ => None,
        })
        .unwrap_or(0)
}

/// Plays a whole game on autopilot, thinking for `pause` seconds before each move.
fn watch(skill: u8, seed: u64, pause: f32, mut look: impl FnMut(&World, &[Event])) -> World {
    let mut world = World::new(skill, seed);
    while !world.is_finished() && world.time < 1_800.0 {
        let input = world.autopilot(pause);
        let events = step(&mut world, &input);
        look(&world, &events);
    }
    assert!(world.is_finished(), "skill {skill}: the game never ended");
    world
}

// --- lining up -------------------------------------------------------------------

#[test]
fn three_in_a_row_clear_at_skills_one_to_three() {
    for skill in 1..=3 {
        let mut world = game(skill, board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]));
        let events = swap(&mut world, at(2, 5), at(2, 6));
        assert_eq!(first_wave(&events), 3, "skill {skill}");
    }
}

#[test]
fn skills_four_and_five_need_four_in_a_row() {
    for skill in 4..=5 {
        let mut world = game(skill, board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]));
        let events = swap(&mut world, at(2, 5), at(2, 6));
        assert_eq!(first_wave(&events), 0, "skill {skill}: three were enough");

        let mut world = game(skill, board(&["BYVGBYRG", "VVBVRGBY", "BYRGBYRG"]));
        let events = swap(&mut world, at(2, 5), at(2, 6));
        assert_eq!(first_wave(&events), 4, "skill {skill}");
    }
}

#[test]
fn a_swap_that_matches_nothing_slides_back_and_costs_nothing() {
    for skill in SKILLS {
        let mut world = game(skill, board(&["BYVGBYRG", "VVBVRGBY", "BYRGBYRG"]));
        let before = world.board.letters();
        let moves = world.moves;
        let events = swap(&mut world, at(5, 1), at(6, 1));
        assert!(events.iter().any(|e| matches!(e, Event::SlidBack { .. })));
        assert_eq!(world.board.letters(), before);
        assert_eq!(world.moves, moves);
    }
}

#[test]
fn a_swap_that_matches_costs_one_move() {
    let mut world = game(1, board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]));
    let moves = world.moves;
    swap(&mut world, at(2, 5), at(2, 6));
    assert_eq!(world.moves, moves - 1);
}

#[test]
fn gems_above_fall_and_new_ones_fill_the_board() {
    let mut world = game(1, board(&["BYRGBYRG", "RGVYRGBY", "VVRGBYRG"]));
    let above = world.board.at(at(0, 6)).unwrap().serial;
    step(&mut world, &press(at(2, 6)));
    step(&mut world, &Input::default());
    let mut fell = step(&mut world, &press(at(2, 7)));
    while !fell.iter().any(|e| matches!(e, Event::Landed { .. })) {
        fell = step(&mut world, &Input::default());
    }
    assert_eq!(world.board.at(at(0, 7)).unwrap().serial, above);
    settle(&mut world);
    assert!(Cell::all().all(|cell| world.board.at(cell).is_some()));
}

#[test]
fn chains_score_more() {
    // Clearing V V V drops W W beside the third W.
    let mut world = game(1, board(&["RGBYRGBY", "BWVGBYRG", "VVWWRGBY"]));
    let events = swap(&mut world, at(2, 6), at(2, 7));
    let each = |wanted: u32| {
        events.iter().find_map(|event| match *event {
            Event::Wave {
                chain,
                gems,
                points,
            } if chain == wanted => Some(points / gems),
            _ => None,
        })
    };
    let (first, second) = (each(1).unwrap(), each(2).expect("no chain followed"));
    assert!(second > first, "{second} a gem after {first}");
}

// --- special gems ----------------------------------------------------------------

/// What a swap turned its gem into.
fn made(skill: u8, lowest: &[&str], from: Cell, to: Cell) -> Option<Kind> {
    let mut world = game(skill, board(lowest));
    swap(&mut world, from, to)
        .iter()
        .find_map(|event| match event {
            Event::Made { kind, .. } => Some(*kind),
            _ => None,
        })
}

#[test]
fn bigger_matches_make_special_gems() {
    let beam = |kind| matches!(kind, Some(Kind::Beam(_, Line::Across)));
    let burst = |kind| matches!(kind, Some(Kind::Burst(_)));
    let prism = |kind| matches!(kind, Some(Kind::Prism));

    for skill in 1..=3 {
        let row = ["BYVGBYRG", "VVBVRGBY", "BYRGBYRG"];
        assert!(beam(made(skill, &row, at(2, 5), at(2, 6))));
        let row = ["BYVGBYRG", "VVBVVGBY", "BYRGBYRG"];
        assert!(prism(made(skill, &row, at(2, 5), at(2, 6))));
        let corner = ["BYVGBYRG", "VVBYRGBY", "BYVGBYRG", "RGVYRGBY"];
        assert!(burst(made(skill, &corner, at(2, 4), at(2, 5))));
    }
    // When four are needed, each special gem needs one more than it did.
    for skill in 4..=5 {
        let row = ["BYVGBYRG", "VVBVVGBY", "BYRGBYRG"];
        assert!(beam(made(skill, &row, at(2, 5), at(2, 6))));
        let row = ["BYRVBYRG", "VVVYVVBY", "BYRGBYRG"];
        assert!(prism(made(skill, &row, at(3, 5), at(3, 6))));
        let corner = ["BYVGBYRG", "VVBVRGBY", "BYVGBYRG", "RGVYRGBY"];
        assert!(burst(made(skill, &corner, at(2, 4), at(2, 5))));
    }
}

#[test]
fn a_beam_clears_its_whole_line() {
    let mut board = board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]);
    let colour = board.at(at(0, 6)).unwrap().kind.colour().unwrap();
    board.set(at(0, 6), Kind::Beam(colour, Line::Across));
    let mut world = game(1, board);
    let events = swap(&mut world, at(2, 5), at(2, 6));
    assert_eq!(first_wave(&events), 8);
}

#[test]
fn a_prism_clears_every_gem_of_the_colour_it_is_swapped_with() {
    let mut board = board(&["BYRGBYRG"]);
    board.set(at(3, 3), Kind::Prism);
    let red = board.at(at(2, 3)).unwrap().kind.colour().unwrap();
    let count = Cell::all()
        .filter(|&cell| board.at(cell).unwrap().kind.colour() == Some(red))
        .count() as u32;
    let mut world = game(1, board);
    let events = swap(&mut world, at(3, 3), at(2, 3));
    assert_eq!(first_wave(&events), count + 1);
}

// --- never stuck -----------------------------------------------------------------

#[test]
fn a_stuck_board_shuffles_itself_and_costs_nothing() {
    for skill in SKILLS {
        let mut world = World::laid(skill, 1, 0, board(&[]));
        let moves = world.moves;
        let events = settle(&mut world);
        assert!(events.iter().any(|e| matches!(e, Event::Shuffled)));
        assert!(!world.board.moves(world.skill.need).is_empty());
        assert_eq!(world.moves, moves);
    }
}

#[test]
fn there_is_always_a_possible_move() {
    for skill in SKILLS {
        watch(skill, 3, 0.0, |world, _| {
            if world.phase == Phase::Ready {
                assert!(!world.board.moves(world.skill.need).is_empty());
            }
        });
    }
}

#[test]
fn a_hint_comes_after_a_pause_and_sooner_at_low_skill() {
    let mut waits = Vec::new();
    for skill in SKILLS {
        let mut world = World::new(skill, 1);
        settle(&mut world);
        let ready = world.time;
        while world.hint().is_none() {
            step(&mut world, &Input::default());
            assert!(world.time < ready + 60.0, "skill {skill}: no hint came");
        }
        let hint = world.hint().unwrap();
        assert!(world.board.moves(world.skill.need).contains(&hint));
        waits.push(world.time - ready);
    }
    assert!(waits.is_sorted(), "{waits:?}");
    assert!(waits[0] < 6.0 && waits[4] > waits[0] * 2.0, "{waits:?}");
}

// --- goals, levels and endings ---------------------------------------------------

#[test]
fn a_game_has_six_to_eight_levels_with_all_three_sorts_of_goal() {
    assert!((6..=8).contains(&LEVELS.len()));
    let mut seen = [false; 3];
    for level in 0..LEVELS.len() {
        for goal in &World::at_level(1, 1, level).goals {
            seen[match goal.target {
                Target::Gems(_) => 0,
                Target::Ice => 1,
                Target::Keys => 2,
            }] = true;
        }
    }
    assert_eq!(seen, [true; 3]);
}

#[test]
fn clearing_a_gem_breaks_the_ice_behind_it() {
    let mut board = board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]);
    board.set_ice(at(0, 6), 1);
    board.set_ice(at(1, 6), 2);
    let mut world = game(1, board);
    swap(&mut world, at(2, 5), at(2, 6));
    assert_eq!(world.board.ice(at(0, 6)), 0);
    assert!(world.board.ice(at(1, 6)) < 2);
}

#[test]
fn a_key_is_won_at_the_bottom_of_the_board() {
    let mut world = game(1, board(&["BYVGBYRG", "RKBYRGBY", "VVRGBYRG"]));
    let events = swap(&mut world, at(2, 5), at(2, 6));
    assert!(!events.iter().any(|e| matches!(e, Event::KeyWon { .. })));

    let mut world = game(1, board(&["BYRGBYRG", "RKVYRGBY", "VVRGBYRG"]));
    let events = swap(&mut world, at(2, 6), at(2, 7));
    assert!(events.iter().any(|e| matches!(e, Event::KeyWon { .. })));
}

#[test]
fn meeting_the_goals_opens_the_next_level_and_the_last_ends_the_game() {
    let mut won = 0;
    for seed in 1..=3 {
        let mut begun = Vec::new();
        let world = watch(1, seed, 0.0, |world, events| {
            for event in events {
                if let Event::LevelBegun { level, .. } = event {
                    begun.push(*level);
                }
                if matches!(event, Event::LevelWon { .. }) {
                    assert!(world.goals.iter().all(|goal| goal.left == 0));
                }
            }
        });
        begun.dedup();
        assert!(begun.iter().copied().eq(0..begun.len()), "{begun:?}");
        if world.is_won() {
            won += 1;
            assert_eq!(begun.len(), LEVELS.len());
        }
    }
    assert_eq!(won, 3);
}

/// Swaps whichever pair does least good.
fn squander(world: &mut World) -> Vec<Event> {
    let input = world.squanderer();
    step(world, &input)
}

#[test]
fn running_out_of_moves_costs_a_heart_and_tries_the_level_again() {
    let mut world = World::at_level(5, 1, 6);
    let hearts = world.hearts;
    let mut events = Vec::new();
    while !events.iter().any(|e| matches!(e, Event::OutOfMoves)) {
        events = squander(&mut world);
        assert!(world.time < 600.0);
    }
    settle(&mut world);
    assert_eq!(world.hearts, hearts - 1);
    assert_eq!(world.level, 6);
    assert!(world.moves > 0);
    assert!(world.goals.iter().all(|goal| goal.left == goal.total));
}

#[test]
fn the_game_ends_when_the_last_heart_is_gone() {
    let mut world = World::at_level(5, 1, 6);
    while !world.is_finished() {
        squander(&mut world);
        assert!(world.time < 1_800.0);
    }
    assert!(!world.is_won());
}

#[test]
fn no_clock_ticks_at_skill_one() {
    let mut world = World::new(1, 1);
    settle(&mut world);
    let (moves, hearts, letters) = (world.moves, world.hearts, world.board.letters());
    for _ in 0..60 * 600 {
        step(&mut world, &Input::default());
    }
    assert_eq!(world.phase, Phase::Ready);
    assert_eq!((world.moves, world.hearts), (moves, hearts));
    assert_eq!(world.board.letters(), letters);
}

#[test]
fn a_game_lasts_about_five_to_ten_minutes() {
    for skill in SKILLS {
        // Two and a half seconds to look for each move.
        let world = watch(skill, 1, 2.5, |_, _| {});
        let minutes = world.time / 60.0;
        assert!(
            !world.is_won() || (4.0..=12.0).contains(&minutes),
            "skill {skill}: {minutes} minutes"
        );
    }
}

// --- the mouse and the keyboard --------------------------------------------------

fn ready_to_match() -> World {
    game(1, board(&["BYVGBYRG", "VVBYRGBY", "BYRGBYRG"]))
}

fn moved(world: &mut World) -> bool {
    first_wave(&settle(world)) == 3
}

#[test]
fn a_gem_is_swapped_by_clicking_it_and_then_its_neighbour() {
    let mut world = ready_to_match();
    step(&mut world, &press(at(2, 5)));
    step(&mut world, &Input::default());
    assert_eq!(world.hand.picked, Some(at(2, 5)));
    step(&mut world, &press(at(2, 6)));
    assert!(moved(&mut world));
}

#[test]
fn a_gem_is_swapped_by_dragging_it() {
    let mut world = ready_to_match();
    step(&mut world, &press(at(2, 5)));
    step(
        &mut world,
        &Input {
            drag: Some(at(2, 6)),
            ..Input::default()
        },
    );
    assert!(moved(&mut world));
}

#[test]
fn a_gem_is_swapped_with_the_arrows_and_space() {
    let mut world = ready_to_match();
    while world.hand.cursor != at(2, 5) {
        let cursor = world.hand.cursor;
        let way = if cursor.col > 2 {
            Way::Left
        } else if cursor.col < 2 {
            Way::Right
        } else if cursor.row < 5 {
            Way::Down
        } else {
            Way::Up
        };
        step(&mut world, &arrow(way));
        assert_ne!(world.hand.cursor, cursor, "the cursor did not move");
    }
    step(&mut world, &PICK);
    assert_eq!(world.hand.picked, Some(at(2, 5)));
    step(&mut world, &arrow(Way::Down));
    assert!(moved(&mut world));
}

#[test]
fn the_mouse_and_the_keyboard_can_take_over_from_each_other() {
    // Picked with the mouse, swapped with an arrow.
    let mut world = ready_to_match();
    step(&mut world, &press(at(2, 5)));
    step(&mut world, &Input::default());
    step(&mut world, &arrow(Way::Down));
    assert!(moved(&mut world));

    // Picked with Space, swapped with a click.
    let mut world = ready_to_match();
    world.hand.cursor = at(2, 5);
    step(&mut world, &PICK);
    step(&mut world, &press(at(2, 6)));
    assert!(moved(&mut world));
}

#[test]
fn a_swap_made_while_gems_are_moving_is_kept() {
    // The first swap clears three on the left; the second is ready on the right.
    let mut world = game(1, board(&["BYVGBYVG", "VVBYRGBV", "BYRGBYVG"]));
    let inputs = [
        press(at(2, 5)),
        Input::default(),
        press(at(2, 6)),
        Input::default(),
        press(at(7, 6)),
        Input::default(),
        press(at(6, 6)),
    ];
    for input in inputs {
        step(&mut world, &input);
    }
    assert_ne!(world.phase, Phase::Ready, "nothing was moving");
    let moves = world.moves;
    let swaps = |events: &[Event]| {
        let swapped = |e: &&Event| matches!(e, Event::Swapped { .. });
        events.iter().filter(swapped).count()
    };
    let mut events = settle(&mut world);
    // The kept swap may begin just after that rest.
    events.extend((0..120).flat_map(|_| step(&mut world, &Input::default())));
    assert_eq!((swaps(&events), world.moves), (1, moves - 1));
}

// --- for everyone ----------------------------------------------------------------

#[test]
fn a_player_who_makes_any_move_at_all_usually_wins_at_skill_one() {
    let won = (1..=10)
        .filter(|&seed| {
            let mut world = World::new(1, seed);
            while !world.is_finished() {
                let input = world.rambler();
                step(&mut world, &input);
            }
            world.is_won()
        })
        .count();
    assert!(won >= 7, "{won} games of 10");
}

#[test]
fn a_careful_player_wins_most_games_at_skill_five_but_not_without_loss() {
    let worlds: Vec<World> = (1..=20)
        .map(|seed| watch(5, seed, 0.0, |_, _| {}))
        .collect();
    let won = worlds.iter().filter(|world| world.is_won()).count();
    let hearts_lost = worlds
        .iter()
        .filter(|world| world.hearts < world.skill.hearts)
        .count();
    assert!(won >= 11, "{won} games of 20");
    assert!(
        hearts_lost >= 4,
        "only {hearts_lost} games of 20 lost a heart"
    );
}
