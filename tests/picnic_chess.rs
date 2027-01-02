//! Picnic Chess' working parts: how well and how fast the barbarians play, and whatever can go
//! wrong at the keyboard.

use std::thread;
use std::time::Instant;

use retro2d::picnic_chess::autopilot::Player;
use retro2d::picnic_chess::{
    Board, Ending, Event, Input, Kind, LESSONS, Phase, Side, Why, World, opponent,
};

const DT: f32 = 1.0 / 60.0;

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

fn wait(world: &mut World) {
    while !matches!(world.phase, Phase::Turn | Phase::Promoting | Phase::Over) {
        world.step(&Input::default(), DT);
    }
}

fn click(at: u8) -> Input {
    Input {
        click: Some(at),
        ..Input::default()
    }
}

/// Positions from the opening, the middle and the end of a game.
const POSITIONS: [&str; 4] = [
    "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
];

#[test]
fn nobody_thinks_for_long() {
    for level in 1..=5 {
        let mut slowest = 0.0_f32;
        for fen in POSITIONS {
            let board = board(fen);
            let began = Instant::now();
            opponent::choose(&board, std::slice::from_ref(&board), level, 1);
            slowest = slowest.max(began.elapsed().as_secs_f32());
        }
        println!(
            "skill {level} thinks for {:.0} ms at most",
            slowest * 1_000.0
        );
        assert!(slowest < 2.0, "skill {level}: {slowest} s");
    }
    let mut slowest = 0.0_f32;
    for fen in POSITIONS {
        let board = board(fen);
        for next in board.legal_moves() {
            let began = Instant::now();
            opponent::blunder(&board, next, 200);
            slowest = slowest.max(began.elapsed().as_secs_f32());
        }
    }
    println!("a warning takes {:.0} ms at most", slowest * 1_000.0);
    assert!(slowest < 0.1, "a warning took {slowest} s");
}

#[test]
fn the_best_strength_sees_mate_in_two() {
    // The rooks give mate one row at a time.
    let mut now = board("7k/8/R7/1R6/8/8/8/6K1 w - - 0 1");
    for _ in 0..3 {
        let next = opponent::choose(&now, std::slice::from_ref(&now), 5, 1);
        now = now.after(next);
        if now.legal_moves().is_empty() {
            break;
        }
    }
    assert!(now.is_in_check(Side::Barbarians) && now.legal_moves().is_empty());
}

#[test]
fn positions_written_wrongly_are_refused() {
    for text in [
        "",
        "8/8/8/8 w - - 0 1",
        "9/8/8/8/8/8/8/8 w - - 0 1",
        "8/8/8/8/8/8/8/7 w - - 0 1",
        "8/8/8/8/8/8/8/x7 w - - 0 1",
        "ppppppppp/8/8/8/8/8/8/8 w - - 0 1",
        "8/8/8/8/8/8/8/8 x - - 0 1",
        "8/8/8/8/8/8/8/8 w - - zero 1",
    ] {
        assert_eq!(Board::from_fen(text), None, "{text}");
    }
}

#[test]
fn another_piece_of_ones_own_is_picked_up_instead() {
    let mut world = World::new(5, 1);
    wait(&mut world);
    for at in [1, 6, 12] {
        world.step(&click(at), DT);
        assert_eq!(world.picked, Some(at));
    }
    world.step(&click(12), DT);
    assert_eq!(world.picked, None);
    world.take_events();
    world.step(&click(60), DT);
    assert_eq!(world.take_events(), [Event::NotYours { at: 60 }]);
}

#[test]
fn a_warning_about_mate_points_at_the_king() {
    // Moving the rook away lets the barbarians give mate on the back row.
    let fen = "3r2k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1";
    let mut world = World::from_board(1, 1, board(fen));
    wait(&mut world);
    world.step(&click(0), DT);
    world.step(&click(48), DT);
    assert_eq!(world.warning.map(|(_, at)| at), Some(6));
}

#[test]
fn a_lost_game_can_be_taken_back_before_it_is_put_away() {
    let mut world = World::from_board(1, 1, board("7k/8/8/8/8/5n2/r4PPP/7K w - - 0 1"));
    wait(&mut world);
    world.step(&click(14), DT);
    world.step(&click(21), DT);
    world.step(&click(14), DT);
    world.step(&click(21), DT);
    wait(&mut world);
    let back = Input {
        back: true,
        ..Input::default()
    };
    world.step(&back, DT);
    assert_eq!((world.phase, world.ending), (Phase::Turn, None));
    assert!(world.taken(Side::Barbarians).is_empty());
    world.step(&back, DT);
    assert_eq!(world.take_events().last(), Some(&Event::CannotTakeBack));
}

#[test]
fn nonsense_from_the_keyboard_does_no_harm() {
    for level in [1, 5] {
        let mut world = World::new(level, 3);
        let mut at = 1_usize;
        for _ in 0..30_000 {
            at = (at * 31 + 7) % 10_007;
            let input = Input {
                click: at.is_multiple_of(3).then_some((at % 251) as u8),
                promote: at.is_multiple_of(5).then_some(Kind::King),
                cancel: at.is_multiple_of(41),
                back: at.is_multiple_of(97),
                confirm: at.is_multiple_of(7),
                way: None,
            };
            world.step(&input, DT);
            assert!(world.board.king(Side::Romans).is_some());
        }
    }
}

#[test]
fn a_better_player_beats_the_barbarians_and_games_come_to_an_end() {
    for level in 1..=5 {
        let games: Vec<_> = (0..10)
            .map(|seed| {
                thread::spawn(move || {
                    let mut world = World::new(level, seed);
                    let mut player = Player::steady(level, seed);
                    while !world.is_finished() {
                        assert!(world.time < 3_600.0, "no end");
                        world.step(&player.decide(&world), DT);
                    }
                    (world.ending, world.time, world.score)
                })
            })
            .collect();
        let results: Vec<_> = games.into_iter().map(|game| game.join().unwrap()).collect();
        let won = |ending| results.iter().filter(|r| r.0 == Some(ending)).count();
        let (wins, losses) = (
            won(Ending::Checkmate(Side::Romans)),
            won(Ending::Checkmate(Side::Barbarians)),
        );
        let seconds: f32 = results.iter().map(|r| r.1).sum::<f32>() / 10.0;
        println!("skill {level}: won {wins} and lost {losses} of 10, {seconds:.0} s a game");
        assert!(level == 5 || wins > losses, "skill {level}");
    }
}

#[test]
fn lessons_take_a_few_minutes_at_most() {
    for kind in LESSONS {
        let (mut seconds, mut again) = (0.0, 0);
        for seed in 1..=10 {
            let mut world = World::lesson(kind, seed);
            let mut player = Player::steady(1, seed);
            while !world.is_finished() {
                world.step(&player.decide(&world), DT);
                let events = world.take_events();
                again += events.iter().filter(|&&e| e == Event::StageAgain).count();
            }
            seconds += world.time / 10.0;
        }
        println!("{kind:?}: {seconds:.0} s, tried again {again} times in 10 lessons");
        assert!(seconds < 240.0, "{kind:?}: {seconds}");
    }
}

#[test]
fn a_blocked_pawn_says_that_somebody_is_in_the_way() {
    // From one square to another, both counted from a1 along each row.
    let why = |fen: &str, from: u8, to: u8| {
        let mut world = World::two_from_board(board(fen));
        wait(&mut world);
        world.step(&click(from), DT);
        world.take_events();
        world.step(&click(to), DT);
        world
            .take_events()
            .into_iter()
            .find_map(|event| match event {
                Event::NotAllowed { why, .. } => Some(why),
                _ => None,
            })
    };
    let facing = "4k3/8/8/4p3/4P3/8/8/4K3 w - - 0 1";
    assert_eq!(why(facing, 28, 36), Some(Why::InTheWay));
    assert_eq!(why(facing, 28, 27), Some(Why::NotItsWay));
    assert_eq!(why(facing, 28, 20), Some(Why::NotItsWay));
    assert_eq!(why(facing, 28, 44), Some(Why::NotItsWay));
    let theirs = facing.replace(" w ", " b ");
    assert_eq!(why(&theirs, 36, 28), Some(Why::InTheWay));

    // Two squares at once, with somebody on the first or on the second.
    let near = "4k3/8/8/8/8/4p3/4P3/4K3 w - - 0 1";
    let far = "4k3/8/8/8/4p3/8/4P3/4K3 w - - 0 1";
    assert_eq!(why(near, 12, 28), Some(Why::InTheWay));
    assert_eq!(why(far, 12, 28), Some(Why::InTheWay));
}

#[test]
fn a_move_that_there_was_no_time_to_look_at_is_not_played() {
    // So much can be taken here that the first look does not reach every move.
    let now = board("r2qkb1r/3np3/1p2bp2/pBppP1pp/P1PP2P1/1P2P2P/4N3/R1BQK1R1 b Qkq - 0 1");
    let next = opponent::choose(&now, std::slice::from_ref(&now), 4, 1);
    assert_eq!(
        (next.from, next.to),
        (45, 36),
        "the pawn on f6 takes the one on e5"
    );
}

#[test]
fn from_skill_three_the_chief_never_walks_into_mate_in_one_that_he_could_avoid() {
    let now = board("r1bqkb1r/1p1pp1p1/5p2/7p/2P1N2P/4QP2/P3P1P1/1K1R1B1R b k - 0 1");
    for level in 3..=5 {
        let allowed = (1..=40).filter(|&seed| {
            let next = opponent::choose(&now, std::slice::from_ref(&now), level, seed);
            let after = now.after(next);
            after.legal_moves().into_iter().any(|reply| {
                let last = after.after(reply);
                last.is_in_check(Side::Barbarians) && last.legal_moves().is_empty()
            })
        });
        assert_eq!(allowed.count(), 0, "skill {level}");
    }
}
