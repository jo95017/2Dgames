//! What the player asked for in Picnic Chess.
//!
//! The counts of legal positions are those published at
//! <https://www.chessprogramming.org/Perft_Results>, read on 1 January 2027.

use std::thread;

use retro2d::picnic_chess::autopilot::Player;
use retro2d::picnic_chess::{
    Board, Ending, Event, Input, Kind, LESSONS, Move, Phase, Side, Square, Way, World, opponent,
};

const DT: f32 = 1.0 / 60.0;
const SKILLS: std::ops::RangeInclusive<u8> = 1..=5;

fn square(name: &str) -> Square {
    let name = name.as_bytes();
    (name[0] - b'a') + 8 * (name[1] - b'1')
}

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

fn click(name: &str) -> Input {
    Input {
        click: Some(square(name)),
        ..Input::default()
    }
}

fn take_back() -> Input {
    Input {
        back: true,
        ..Input::default()
    }
}

/// Waits until somebody at the keyboard may move, or the game is over.
fn wait(world: &mut World) {
    for _ in 0..60 * 60 {
        if matches!(world.phase, Phase::Turn | Phase::Promoting | Phase::Over) {
            return;
        }
        world.step(&Input::default(), DT);
    }
    panic!("nobody may move: {:?}", world.phase);
}

/// Picks up a piece and puts it down.
fn go(world: &mut World, from: &str, to: &str) {
    wait(world);
    world.step(&click(from), DT);
    world.step(&click(to), DT);
}

/// A game against the barbarians from a position, with the Romans to move.
fn playing(level: u8, fen: &str) -> World {
    let mut world = World::from_board(level, 1, board(fen));
    wait(&mut world);
    world.take_events();
    world
}

/// A game for two people from a position.
fn two(fen: &str) -> World {
    let mut world = World::two_from_board(board(fen));
    wait(&mut world);
    world.take_events();
    world
}

fn piece(world: &World, name: &str) -> Option<(Side, Kind)> {
    world
        .board
        .at(square(name))
        .map(|piece| (piece.side, piece.kind))
}

// --- the rules of chess ---------------------------------------------------------------

fn count(board: &Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = board.legal_moves();
    if depth == 1 {
        return moves.len() as u64;
    }
    moves
        .iter()
        .map(|&next| count(&board.after(next), depth - 1))
        .sum()
}

#[test]
fn the_legal_moves_match_the_published_counts() {
    let positions: [(&str, &[u64]); 6] = [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            &[20, 400, 8_902, 197_281],
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            &[48, 2_039, 97_862, 4_085_603],
        ),
        (
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            &[14, 191, 2_812, 43_238, 674_624],
        ),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            &[6, 264, 9_467, 422_333],
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            &[44, 1_486, 62_379, 2_103_487],
        ),
        (
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            &[46, 2_079, 89_890, 3_894_594],
        ),
    ];
    for (fen, counts) in positions {
        for (depth, &wanted) in (1..).zip(counts) {
            assert_eq!(count(&board(fen), depth), wanted, "{fen} at {depth}");
        }
    }
}

#[test]
fn castling_en_passant_and_promotion_can_be_played() {
    let mut world = two("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    go(&mut world, "e1", "g1");
    go(&mut world, "e8", "c8");
    wait(&mut world);
    assert_eq!(piece(&world, "g1"), Some((Side::Romans, Kind::King)));
    assert_eq!(piece(&world, "f1"), Some((Side::Romans, Kind::Rook)));
    assert_eq!(piece(&world, "c8"), Some((Side::Barbarians, Kind::King)));
    assert_eq!(piece(&world, "d8"), Some((Side::Barbarians, Kind::Rook)));

    let mut world = two("4k3/3p4/8/4P3/8/8/8/4K3 b - - 0 1");
    go(&mut world, "d7", "d5");
    go(&mut world, "e5", "d6");
    wait(&mut world);
    assert_eq!(piece(&world, "d5"), None);
    assert_eq!(piece(&world, "d6"), Some((Side::Romans, Kind::Pawn)));
    assert_eq!(world.taken(Side::Barbarians), [Kind::Pawn]);

    for kind in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
        let mut world = two("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
        go(&mut world, "a7", "a8");
        wait(&mut world);
        assert_eq!(world.phase, Phase::Promoting);
        let choose = Input {
            promote: Some(kind),
            ..Input::default()
        };
        world.step(&choose, DT);
        wait(&mut world);
        assert_eq!(piece(&world, "a8"), Some((Side::Romans, kind)));
    }
}

#[test]
fn every_way_to_win_or_draw_is_seen() {
    let ends = |fen: &str, from: &str, to: &str| {
        let mut world = two(fen);
        go(&mut world, from, to);
        wait(&mut world);
        world.ending
    };
    let mate = ends("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", "a1", "a8");
    assert_eq!(mate, Some(Ending::Checkmate(Side::Romans)));
    let mate = ends("r5k1/8/8/8/8/8/5PPP/6K1 b - - 0 1", "a8", "a1");
    assert_eq!(mate, Some(Ending::Checkmate(Side::Barbarians)));
    let stuck = ends("7k/8/6K1/8/8/8/8/5Q2 w - - 0 1", "f1", "f7");
    assert_eq!(stuck, Some(Ending::Stalemate));
    let fifty = ends("4k3/8/8/8/8/8/4P3/R3K3 w - - 99 80", "a1", "a2");
    assert_eq!(fifty, Some(Ending::FiftyMoves));
    // A pawn's move starts the count again.
    let pawn = ends("4k3/8/8/8/8/8/4P3/R3K3 w - - 99 80", "e2", "e3");
    assert_eq!(pawn, None);

    for (fen, drawn) in [
        ("4k3/8/8/8/8/8/3r4/4K3 w - - 0 1", true),
        ("4k3/8/8/8/8/8/3r4/4KN2 w - - 0 1", true),
        ("4k3/8/8/8/8/8/3r4/4KB2 w - - 0 1", true),
        ("4k3/8/8/8/8/8/3r4/4KR2 w - - 0 1", false),
        ("4k3/p7/8/8/8/8/3r4/4K3 w - - 0 1", false),
    ] {
        let wanted = drawn.then_some(Ending::TooFewPieces);
        assert_eq!(ends(fen, "e1", "d2"), wanted, "{fen}");
    }
}

#[test]
fn the_same_position_three_times_is_a_draw() {
    let mut world = World::two();
    let there_and_back = [("g1", "f3"), ("g8", "f6"), ("f3", "g1"), ("f6", "g8")];
    for (from, to) in there_and_back {
        go(&mut world, from, to);
    }
    wait(&mut world);
    assert_eq!(world.ending, None);
    for (from, to) in there_and_back {
        go(&mut world, from, to);
    }
    wait(&mut world);
    assert_eq!(world.ending, Some(Ending::Repetition));
}

#[test]
fn a_move_that_is_not_allowed_is_put_back_with_a_reason() {
    for (fen, from, to) in [
        ("4k3/8/8/8/8/8/8/R3K3 w - - 0 1", "a1", "b3"),
        ("4k3/8/8/8/8/8/P7/R3K3 w - - 0 1", "a1", "a5"),
        // The rook shields the king.
        ("4r1k1/8/8/8/8/8/4R3/4K3 w - - 0 1", "e2", "a2"),
        // The king has lost the right to castle.
        ("4k3/8/8/8/8/8/8/R3K3 w - - 0 1", "e1", "c1"),
    ] {
        for level in SKILLS {
            let mut world = playing(level, fen);
            let (before, score) = (world.board.clone(), world.score);
            go(&mut world, from, to);
            let events = world.take_events();
            let told = events.iter().any(|e| matches!(e, Event::NotAllowed { .. }));
            assert!(told, "skill {level}: {from} to {to}: {events:?}");
            assert_eq!((&world.board, world.score), (&before, score));
            assert_eq!(world.phase, Phase::Turn);
        }
    }
}

// --- playing the barbarians -----------------------------------------------------------

#[test]
fn the_player_is_the_romans_and_moves_first_with_no_clock() {
    for level in SKILLS {
        let mut world = World::new(level, 1);
        for _ in 0..60 * 600 {
            world.step(&Input::default(), DT);
        }
        assert_eq!(world.phase, Phase::Turn);
        assert_eq!(world.board, Board::start());
        assert_eq!(world.board.turn, Side::Romans);
    }
}

#[test]
fn the_barbarians_answer_with_a_legal_move_within_two_seconds() {
    for level in SKILLS {
        let mut world = World::new(level, 2);
        go(&mut world, "e2", "e4");
        while world.board.turn == Side::Romans {
            world.step(&Input::default(), DT);
        }
        let before = world.board.clone();
        let mut waited = 0.0;
        while world.board == before {
            world.step(&Input::default(), DT);
            waited += DT;
        }
        assert!(waited < 2.1, "skill {level}: {waited}");
        let legal = before
            .legal_moves()
            .iter()
            .any(|&next| before.after(next) == world.board);
        assert!(legal, "skill {level}");
    }
}

/// Plays two strengths against each other. 1 is a win for the first, and -1 a loss.
fn match_of(strong: u8, weak: u8, seed: u64) -> i32 {
    let romans = seed.is_multiple_of(2);
    let mut board = Board::start();
    let mut past = vec![board.clone()];
    for step in 0..240 {
        if board.legal_moves().is_empty() {
            let lost = board.is_in_check(board.turn);
            let strong_to_move = (board.turn == Side::Romans) == romans;
            return match (lost, strong_to_move) {
                (false, _) => 0,
                (true, true) => -1,
                (true, false) => 1,
            };
        }
        let level = if (board.turn == Side::Romans) == romans {
            strong
        } else {
            weak
        };
        let next: Move = opponent::choose(&board, &past, level, seed * 1_000 + step);
        board = board.after(next);
        past.push(board.clone());
    }
    0
}

#[test]
fn each_skill_plays_better_than_the_one_below() {
    for strong in 2..=5 {
        let games: Vec<_> = (0..16)
            .map(|seed| thread::spawn(move || match_of(strong, strong - 1, seed)))
            .collect();
        let results: Vec<i32> = games.into_iter().map(|game| game.join().unwrap()).collect();
        let won = results.iter().filter(|&&r| r > 0).count();
        let lost = results.iter().filter(|&&r| r < 0).count();
        assert!(
            won > lost,
            "skill {strong}: won {won} and lost {lost} of 16"
        );
    }
}

// --- help -----------------------------------------------------------------------------

#[test]
fn where_a_piece_can_go_is_shown_except_at_skill_5() {
    for level in SKILLS {
        let mut world = World::new(level, 3);
        wait(&mut world);
        world.step(&click("b1"), DT);
        let mut shown = world.shown();
        shown.sort();
        let wanted = if level < 5 {
            vec![square("a3"), square("c3")]
        } else {
            Vec::new()
        };
        assert_eq!(shown, wanted, "skill {level}");
    }
}

/// The queen could take a pawn that is guarded.
const TEMPTING: &str = "4k3/2p5/3p4/8/8/8/3Q4/4K3 w - - 0 1";

#[test]
fn a_move_that_loses_a_piece_is_warned_of_only_at_skills_1_and_2() {
    for level in SKILLS {
        let mut world = playing(level, TEMPTING);
        let before = world.board.clone();
        go(&mut world, "d2", "d6");
        let events = world.take_events();
        let warned = events.iter().any(|e| matches!(e, Event::Warned { .. }));
        assert_eq!(warned, level <= 2, "skill {level}: {events:?}");
        assert_eq!(world.board == before, level <= 2, "skill {level}");
        if warned {
            // It is only a warning. The same move again is played.
            go(&mut world, "d2", "d6");
            assert_ne!(world.board, before, "skill {level}");
        }

        let mut world = playing(level, TEMPTING);
        go(&mut world, "d2", "d3");
        let events = world.take_events();
        let warned = events.iter().any(|e| matches!(e, Event::Warned { .. }));
        assert!(!warned, "skill {level}: a safe move was warned of");
    }
}

#[test]
fn moves_can_be_taken_back_as_often_as_the_skill_allows() {
    for level in SKILLS {
        let allowed = [u32::MAX, u32::MAX, 3, 0, 0][usize::from(level) - 1];
        let mut world = World::new(level, 4);
        for tried in 0..6 {
            go(&mut world, "b1", "c3");
            wait(&mut world);
            assert_eq!(world.phase, Phase::Turn);
            world.step(&take_back(), DT);
            let back = world.board == Board::start();
            assert_eq!(back, tried < allowed, "skill {level}, {tried}");
            if !back {
                break;
            }
        }
    }
}

// --- points ---------------------------------------------------------------------------

/// Gives mate with a rook, and says what that was worth.
fn won(level: u8, fen: &str) -> u32 {
    let mut world = playing(level, fen);
    go(&mut world, "a1", "a8");
    wait(&mut world);
    assert_eq!(world.ending, Some(Ending::Checkmate(Side::Romans)));
    world.score
}

#[test]
fn a_win_is_worth_most_and_more_at_higher_skills_and_with_pieces_kept() {
    let mut last = 0;
    for level in SKILLS {
        let few = won(level, "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1");
        let many = won(level, "6k1/5ppp/8/8/8/8/1PP5/RNB3K1 w - - 0 1");
        assert!(few > last, "skill {level}");
        assert!(many > few, "skill {level}");
        last = few;

        let mut world = playing(level, "7k/8/6K1/8/8/8/8/5Q2 w - - 0 1");
        for _ in 0..2 {
            // At the lower skills there may be a warning first.
            if world.ending.is_none() {
                go(&mut world, "f1", "f7");
                wait(&mut world);
            }
        }
        assert_eq!(world.ending, Some(Ending::Stalemate), "skill {level}");
        assert!(world.score > 0 && world.score < few, "skill {level}");
    }
}

#[test]
fn losing_is_worth_nothing() {
    for level in SKILLS {
        // One move is left, and mate follows whatever the barbarians play best.
        let mut world = playing(level, "7k/8/8/8/8/8/5PPP/r5K1 w - - 0 1");
        assert_eq!(world.ending, Some(Ending::Checkmate(Side::Barbarians)));
        assert_eq!(world.score, 0);
        world.step(&Input::default(), DT);
        assert!(!world.is_won());
    }
}

// --- lessons and two players ----------------------------------------------------------

#[test]
fn there_is_a_lesson_for_each_piece_and_each_can_be_finished() {
    let mut kinds: Vec<Kind> = LESSONS.to_vec();
    assert_eq!(kinds.len(), 6);
    kinds.sort();
    kinds.dedup();
    assert_eq!(kinds.len(), 6);
    for kind in LESSONS {
        for seed in 1..=6 {
            let mut world = World::lesson(kind, seed);
            let mut player = Player::steady(1, seed);
            while !world.is_finished() {
                assert!(world.time < 1_800.0, "{kind:?}, seed {seed}: no end");
                world.step(&player.decide(&world), DT);
            }
            assert!(world.is_won(), "{kind:?}, seed {seed}");
            assert_eq!(world.score, 0, "{kind:?} has points");
        }
    }
}

#[test]
fn the_lesson_for_the_pawn_is_a_battle_of_pawns_alone() {
    let world = World::lesson(Kind::Pawn, 1);
    for at in 0..64 {
        let kind = world.board.at(at).map(|piece| piece.kind);
        assert!(matches!(kind, None | Some(Kind::Pawn)), "{at}: {kind:?}");
    }
    for side in [Side::Romans, Side::Barbarians] {
        let mine = (0..64).filter(|&at| world.board.at(at).is_some_and(|p| p.side == side));
        assert_eq!(mine.count(), 8);
    }
}

#[test]
fn two_people_take_turns_and_no_score_is_kept() {
    let mut world = World::two();
    for (from, to, next) in [
        ("f2", "f3", Side::Barbarians),
        ("e7", "e5", Side::Romans),
        ("g2", "g4", Side::Barbarians),
    ] {
        go(&mut world, from, to);
        for _ in 0..60 * 5 {
            world.step(&Input::default(), DT);
        }
        // Nobody moves for the second player.
        assert_eq!((world.phase, world.board.turn), (Phase::Turn, next));
    }
    go(&mut world, "d8", "h4");
    wait(&mut world);
    assert_eq!(world.ending, Some(Ending::Checkmate(Side::Barbarians)));
    assert_eq!(world.score, 0);
}

// --- keys -----------------------------------------------------------------------------

#[test]
fn the_keys_alone_can_make_a_move() {
    let mut world = World::new(5, 5);
    wait(&mut world);
    let press = |way| Input {
        way: Some(way),
        ..Input::default()
    };
    let confirm = Input {
        confirm: true,
        ..Input::default()
    };
    // To the corner, along to the e file, and up to its pawn.
    for _ in 0..8 {
        world.step(&press(Way::Left), DT);
        world.step(&press(Way::Down), DT);
    }
    for _ in 0..4 {
        world.step(&press(Way::Right), DT);
    }
    world.step(&press(Way::Up), DT);
    world.step(&confirm, DT);
    world.step(&press(Way::Up), DT);
    world.step(&press(Way::Up), DT);
    world.step(&confirm, DT);
    while world.board.turn == Side::Romans {
        world.step(&Input::default(), DT);
    }
    assert_eq!(piece(&world, "e4"), Some((Side::Romans, Kind::Pawn)));
}

#[test]
fn doing_nothing_or_pressing_one_key_never_wins_and_never_scores() {
    let confirm = Input {
        confirm: true,
        ..Input::default()
    };
    let ways = [Way::Up, Way::Down, Way::Left, Way::Right].map(|way| Input {
        way: Some(way),
        ..Input::default()
    });
    for level in SKILLS {
        for input in ways
            .into_iter()
            .chain([confirm, take_back(), Input::default()])
        {
            let mut world = World::new(level, 6);
            for step in 0..60 * 200 {
                let pressed = if step % 15 == 0 {
                    input
                } else {
                    Input::default()
                };
                world.step(&pressed, DT);
            }
            assert!(!world.is_won(), "skill {level}, {input:?}");
            assert_eq!(world.score, 0, "skill {level}, {input:?}");
        }
    }
}
