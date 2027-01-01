//! Picnic Chess' screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::picnic_chess::{
    Board, Ending, Event, Kind, LESSONS, Mode, Phase, Side, Square, Way, World,
};
use retro2d::picnic_chess_view::{BACK, CARDS, LEAVE, PicnicChess, Props, middle};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

const E2: Square = 12;
const E4: Square = 28;
const E7: Square = 52;

fn on(screen: &str, skill: u8) -> Shell<PicnicChess> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

fn wait(shell: &mut Shell<PicnicChess>) {
    let keys = Keys {
        pointer: vec2(1.0, 1.0),
        ..Keys::default()
    };
    while !matches!(
        shell.act().world().phase,
        Phase::Turn | Phase::Promoting | Phase::Over
    ) {
        shell.answer(&keys, 1);
    }
}

/// A game with somebody to move.
fn ready(screen: &str, skill: u8) -> Shell<PicnicChess> {
    let mut shell = on(screen, skill);
    wait(&mut shell);
    shell
}

fn mouse(at: Vec2, click: bool, button: bool) -> Keys {
    Keys {
        pointer: at,
        click,
        button,
        ..Keys::default()
    }
}

fn click(shell: &mut Shell<PicnicChess>, at: Vec2) {
    shell.answer(&mouse(at, true, true), 1);
    shell.answer(&mouse(at, false, false), 1);
}

fn press(way: Way) -> Keys {
    Keys {
        way: Some(way),
        ..Keys::default()
    }
}

const SPACE: fn() -> Keys = || Keys {
    space: true,
    confirm: true,
    fire: true,
    ..Keys::default()
};

fn backspace() -> Keys {
    Keys {
        back: true,
        backspace: true,
        ..Keys::default()
    }
}

fn escape() -> Keys {
    Keys {
        back: true,
        escape: true,
        ..Keys::default()
    }
}

#[test]
fn two_clicks_move_a_piece() {
    let mut shell = ready("two", 1);
    click(&mut shell, middle(E2));
    assert_eq!(shell.act().world().picked, Some(E2));
    click(&mut shell, middle(E4));
    assert!(shell.act().world().board.at(E4).is_some());
    assert_eq!(shell.act().world().board.turn, Side::Barbarians);
}

#[test]
fn a_second_click_puts_a_piece_back() {
    let mut shell = ready("two", 1);
    click(&mut shell, middle(E2));
    click(&mut shell, middle(E2));
    assert_eq!(shell.act().world().picked, None);
}

#[test]
fn a_piece_can_be_dragged() {
    let mut shell = ready("two", 1);
    shell.answer(&mouse(middle(E2), true, true), 1);
    shell.answer(&mouse(middle(20), false, true), 1);
    assert_eq!(shell.act().world().picked, Some(E2));
    shell.answer(&mouse(middle(E4), false, false), 1);
    assert!(shell.act().world().board.at(E4).is_some());
}

#[test]
fn one_that_was_picked_up_by_a_click_can_still_be_dragged() {
    let mut shell = ready("two", 1);
    click(&mut shell, middle(E2));
    shell.answer(&mouse(middle(E2), true, true), 1);
    shell.answer(&mouse(middle(E4), false, false), 1);
    assert!(shell.act().world().board.at(E4).is_some());
}

#[test]
fn a_drag_in_frames_with_no_steps_is_not_lost() {
    let mut shell = ready("two", 1);
    shell.answer(&mouse(middle(E2), true, true), 0);
    shell.answer(&mouse(middle(E4), false, false), 0);
    shell.answer(&mouse(vec2(900.0, 300.0), false, false), 2);
    assert!(shell.act().world().board.at(E4).is_some());
}

#[test]
fn a_piece_let_go_beside_the_board_goes_back() {
    let mut shell = ready("two", 1);
    shell.answer(&mouse(middle(E2), true, true), 1);
    shell.answer(&mouse(vec2(900.0, 300.0), false, false), 1);
    let world = shell.act().world();
    assert_eq!(world.picked, None);
    assert!(world.board.at(E2).is_some());
}

#[test]
fn the_keys_alone_move_and_take_back() {
    let mut shell = ready("two", 1);
    // From the king's square to the pawn before him.
    shell.answer(&press(Way::Up), 1);
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.act().world().picked, Some(E2));
    // The first press puts it down, and takes nothing back.
    shell.answer(&backspace(), 1);
    assert_eq!(shell.act().world().picked, None);
    shell.answer(&SPACE(), 1);
    shell.answer(&press(Way::Up), 1);
    shell.answer(&press(Way::Up), 1);
    shell.answer(&SPACE(), 1);
    wait(&mut shell);
    assert!(shell.act().world().board.at(E4).is_some());
    shell.answer(&backspace(), 1);
    assert_eq!(shell.act().world().board, Board::start());
}

#[test]
fn the_button_takes_back_as_often_as_the_skill_allows() {
    for (skill, left) in [(1, None), (3, Some(2)), (4, Some(0))] {
        let mut shell = ready("play", skill);
        click(&mut shell, middle(E2));
        click(&mut shell, middle(E4));
        wait(&mut shell);
        click(&mut shell, BACK.center());
        let world = shell.act().world();
        assert_eq!(world.take_backs, left, "skill {skill}");
        assert_eq!(world.board == Board::start(), skill < 4, "skill {skill}");
    }
}

#[test]
fn a_pawn_is_promoted_by_mouse_or_by_keys() {
    for (kind, card) in CARDS {
        let mut shell = on("promotion", 1);
        assert_eq!(shell.act().world().phase, Phase::Promoting);
        click(&mut shell, card.center());
        let piece = shell.act().world().board.at(58).unwrap();
        assert_eq!(piece.kind, kind);
    }
    let mut shell = on("promotion", 1);
    shell.answer(&press(Way::Right), 1);
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.act().world().board.at(58).unwrap().kind, Kind::Rook);

    let mut shell = on("promotion", 1);
    let four = Keys {
        digit: Some(4),
        fresh: true,
        ..Keys::default()
    };
    shell.answer(&four, 1);
    assert_eq!(shell.act().world().board.at(58).unwrap().kind, Kind::Knight);
}

#[test]
fn a_promotion_can_be_thought_better_of() {
    for how in [backspace(), mouse(LEAVE.center(), true, false)] {
        let mut shell = on("promotion", 1);
        shell.answer(&how, 1);
        let world = shell.act().world();
        assert_eq!(world.phase, Phase::Turn);
        assert_eq!(world.board.at(50).unwrap().kind, Kind::Pawn);
    }
}

#[test]
fn a_pause_lets_go_of_a_piece_that_was_being_dragged() {
    let mut shell = ready("two", 1);
    shell.answer(&mouse(middle(E2), true, true), 1);
    let pause = Keys {
        pause: true,
        ..mouse(middle(E4), false, true)
    };
    shell.answer(&pause, 1);
    assert_eq!(shell.showing(), "pause");
    shell.answer(&pause, 1);
    shell.answer(&mouse(middle(E4), false, false), 2);
    assert!(shell.act().world().board.at(E2).is_some());
}

/// Chooses LEARN from the title.
fn learn() -> Shell<PicnicChess> {
    let mut shell = on("title", 1);
    let down = Keys {
        down: true,
        ..Keys::default()
    };
    shell.answer(&down, 1);
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.showing(), "extra");
    shell
}

#[test]
fn a_lesson_is_chosen_taken_and_marked() {
    let mut shell = learn();
    shell.answer(&press(Way::Right), 1);
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.showing(), "play");
    assert_eq!(shell.act().world().mode, Mode::Lesson(Kind::Rook));
    // Nothing happens until the picture has been looked at.
    shell.answer(&Keys::default(), 200);
    assert!(!shell.act().is_introduced());
    assert_eq!(shell.act().world().phase, Phase::Ready);
    while shell.showing() == "play" {
        let keys = shell.act().autopilot();
        shell.answer(&keys, 1);
    }
    assert_eq!(shell.showing(), "won");
    assert!(!shell.act().is_scored());
    assert_eq!(
        shell.props().done(),
        [false, true, false, false, false, false]
    );
    shell.answer(&Keys::default(), 60);
    let enter = Keys {
        enter: true,
        confirm: true,
        ..Keys::default()
    };
    shell.answer(&enter, 1);
    assert_eq!(shell.showing(), "extra");
    shell.answer(&escape(), 1);
    assert_eq!(shell.showing(), "title");
}

#[test]
fn the_mouse_can_leave_the_lessons() {
    let mut shell = learn();
    shell.answer(&mouse(vec2(130.0, 56.0), true, false), 1);
    assert_eq!(shell.showing(), "title");
    // And it is not remembered the next time.
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.showing(), "extra");
    shell.answer(&SPACE(), 1);
    assert_eq!(shell.showing(), "play");
}

#[test]
fn a_draw_is_not_played_out_as_a_loss() {
    let tune = |screen: &str| on(screen, 1).act().jingle();
    assert_eq!(tune("won"), Some("jingle_win"));
    assert_eq!(tune("lost"), Some("jingle_lose"));
    let mut drawn = on("stalemate", 1);
    for _ in 0..1_200 {
        drawn.answer(&Keys::default(), 1);
    }
    assert_ne!(drawn.showing(), "play");
    assert_eq!(drawn.act().jingle(), None);
}

#[test]
fn the_mouse_can_choose_any_lesson() {
    for (k, kind) in LESSONS.into_iter().enumerate() {
        let mut shell = learn();
        let at = vec2(
            240.0 + 396.0 * (k % 3) as f32,
            250.0 + 286.0 * (k / 3) as f32,
        );
        shell.answer(&mouse(at, true, false), 1);
        assert_eq!(shell.act().world().mode, Mode::Lesson(kind));
    }
}

#[test]
fn the_autopilot_finishes_every_lesson_and_a_game_for_two() {
    for screen in ["pawn", "rook", "bishop", "queen", "knight", "king", "two"] {
        let mut shell = on(screen, 1);
        let mut steps = 0;
        while shell.showing() == "play" {
            let keys = shell.act().autopilot();
            shell.answer(&keys, 1);
            steps += 1;
            assert!(steps < 60 * 3_000, "{screen} has no end");
        }
        assert_eq!(shell.showing(), "won", "{screen}");
    }
}

#[test]
fn a_game_can_be_won_and_lost_at_every_skill() {
    for skill in 1..=5 {
        let won = on("won", skill);
        let mate = |side| Some(Ending::Checkmate(side));
        assert_eq!(
            (won.showing(), won.act().world().ending),
            ("won", mate(Side::Romans)),
            "skill {skill}"
        );
        let lost = on("lost", skill);
        assert_eq!(
            lost.act().world().ending,
            mate(Side::Barbarians),
            "skill {skill}"
        );
    }
}

#[test]
fn the_scenes_show_what_they_are_named_for() {
    let check = on("check", 2);
    assert!(check.act().world().board.is_in_check(Side::Romans));
    assert!(on("warning", 2).act().world().warning.is_some());
    // There is no warning where the rules give none.
    assert!(on("warning", 3).act().world().warning.is_none());
    let mut drawn = on("stalemate", 1);
    wait(&mut drawn);
    assert_eq!(drawn.act().world().ending, Some(Ending::Stalemate));
}

fn corners(game: &PicnicChess, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let letters = Lettering::new();
    let mut most = (0, String::new());
    let mut props = PicnicChess::props(true);
    let scenes = [
        "pawn",
        "queen",
        "two",
        "check",
        "warning",
        "promotion",
        "hand",
        "late",
        "two-won",
    ];
    for name in scenes {
        assert!(PicnicChess::set_up(&mut props, name), "{name}");
        let mut game = PicnicChess::new(1, 1, &props);
        for step in 0..1_500 {
            if step % 13 == 0 {
                let count = corners(&game, &letters, &props);
                assert!(count <= 40_000, "{name} at step {step}: {count}");
                most = most.max((count, name.to_owned()));
            }
            let keys = game.autopilot();
            game.play(&keys, 1, &mut Audio::silent());
            if game.is_finished() {
                break;
            }
        }
    }
    println!("most corners in a frame of play: {most:?}");
}

/// Somebody who was taken comes back from the table, and the pawn that was a queen is a pawn.
#[test]
fn taking_back_can_be_drawn_at_every_step() {
    let (letters, props) = (Lettering::new(), PicnicChess::props(true));
    let mut shell = on("promotion", 1);
    click(&mut shell, CARDS[0].1.center());
    for _ in 0..3 {
        wait(&mut shell);
        shell.answer(&backspace(), 1);
        for _ in 0..40 {
            shell.answer(&Keys::default(), 1);
            assert!(corners(shell.act(), &letters, &props) <= 40_000);
        }
        let world = shell.act().world();
        assert_eq!(world.board.at(50).unwrap().kind, Kind::Pawn);
        click(&mut shell, middle(50));
        click(&mut shell, middle(59));
        click(&mut shell, CARDS[0].1.center());
        assert_eq!(shell.act().world().taken(Side::Barbarians), [Kind::Rook]);
    }
}

#[test]
fn the_card_under_the_mouse_is_the_one_that_space_chooses() {
    let mut shell = on("promotion", 1);
    shell.answer(&mouse(CARDS[2].1.center(), false, false), 1);
    let keys = Keys {
        pointer: CARDS[2].1.center(),
        ..SPACE()
    };
    shell.answer(&keys, 1);
    assert_eq!(shell.act().world().board.at(58).unwrap().kind, Kind::Bishop);
}

#[test]
fn nor_is_the_title_the_lesson_page_or_an_ending() {
    let props = PicnicChess::props(true);
    let letters = Lettering::new();
    let mut most = (0, String::new());
    let mut count = |name: &str, print: Print| {
        // The shell adds its menu or its strip for signing.
        assert!(print.corners() <= 38_000, "{name}: {}", print.corners());
        most = most.clone().max((print.corners(), name.to_owned()));
    };
    for k in 0..40 {
        let time = 0.25 * k as f32;
        count(
            "title",
            Print::new(1.5, |ink| {
                PicnicChess::draw_title(ink, &letters, &props, time);
            }),
        );
        count(
            "lessons",
            Print::new(1.5, |ink| {
                PicnicChess::draw_extra(ink, &letters, &props, time);
            }),
        );
    }
    for (screen, skill) in [("won", 1), ("lost", 1), ("won", 4)] {
        let shell = on(screen, skill);
        for k in 0..20 {
            let age = 0.2 * k as f32;
            count(
                screen,
                Print::new(1.5, |ink| {
                    shell.act().draw_end(ink, &letters, &props, age);
                }),
            );
        }
    }
    println!("most corners in any other picture: {most:?}");
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = ["music_title", "music_play", "jingle_win", "jingle_lose"]
        .map(str::to_owned)
        .to_vec();
    names.extend(["ui_move", "ui_select"].map(str::to_owned));
    let path = root.join("src/picnic_chess_view/sound.rs");
    let code = std::fs::read_to_string(path).unwrap();
    // Every short word in quotes there is the name of a sound.
    names.extend(code.split('"').skip(1).step_by(2).map(str::to_owned));
    assert!(names.len() >= 34, "{names:?}");
    for name in names {
        let file = root.join(format!("assets/picnic-chess/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}

/// The rules say what may be shown. The pictures must not know more.
#[test]
fn the_best_skill_is_given_no_help() {
    let mut shell = ready("play", 5);
    click(&mut shell, middle(E2));
    assert!(shell.act().world().shown().is_empty());
    let props = PicnicChess::props(true);
    let letters = Lettering::new();
    let count = |skill| {
        let mut shell = ready("play", skill);
        click(&mut shell, middle(E2));
        corners(shell.act(), &letters, &props)
    };
    assert!(count(4) > count(5));
}

#[test]
fn a_piece_of_the_other_side_is_not_picked_up() {
    let mut world = World::new(1, 1);
    while world.phase != Phase::Turn {
        world.step(&Default::default(), 1.0 / 60.0);
    }
    world.take_events();
    let mut shell = ready("play", 1);
    click(&mut shell, middle(E7));
    assert_eq!(shell.act().world().picked, None);
    world.step(
        &retro2d::picnic_chess::Input {
            click: Some(E7),
            ..Default::default()
        },
        1.0 / 60.0,
    );
    assert_eq!(world.take_events(), [Event::NotYours { at: E7 }]);
}
