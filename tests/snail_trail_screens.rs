//! Snail Trail's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::snail_trail::{FIELD, Order, PICTURES, Phase};
use retro2d::snail_trail_view::{Props, SnailTrail, place};

/// Middles of buttons in the picture, and the middle of the dial.
const LEFT: Vec2 = vec2(1_085.0, 110.0);
const FORWARD: Vec2 = vec2(1_154.0, 110.0);
const RIGHT: Vec2 = vec2(1_223.0, 110.0);
const LESS: Vec2 = vec2(1_082.0, 415.0);
const MORE: Vec2 = vec2(1_226.0, 415.0);
const REPEAT: Vec2 = vec2(1_105.0, 464.0);
const FEWER_TIMES: Vec2 = vec2(1_185.0, 464.0);
const MORE_TIMES: Vec2 = vec2(1_233.0, 464.0);
const RUB: Vec2 = vec2(1_100.0, 672.0);
const CLEAR: Vec2 = vec2(1_205.0, 672.0);
const GO: Vec2 = vec2(917.0, 682.0);
const LIST_UP: Vec2 = vec2(942.0, 98.0);
const LIST_DOWN: Vec2 = vec2(994.0, 98.0);
const LIST_TOP: Vec2 = vec2(860.0, 100.0);
const DIAL: Vec2 = vec2(1_154.0, 296.0);

/// The button for a length, from 1 to 9.
fn length(long: u8) -> Vec2 {
    vec2(1_053.0 + 202.0 / 9.0 * (f32::from(long) - 0.5), 172.0)
}

/// The button for a digit at skill 5.
fn digit(digit: u8) -> Vec2 {
    let k = (digit + 9) % 10;
    vec2(1_072.0, 510.0) + vec2(41.0 * f32::from(k % 5), 33.0 * f32::from(k / 5))
}

fn on(screen: &str, skill: u8) -> Shell<SnailTrail> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game with a list to write.
fn ready(skill: u8) -> Shell<SnailTrail> {
    let mut shell = on("play", skill);
    while shell.act().world().phase != Phase::Writing {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn click(shell: &mut Shell<SnailTrail>, pointer: Vec2) {
    let keys = Keys {
        pointer,
        click: true,
        button: true,
        ..Keys::default()
    };
    shell.answer(&keys, 1);
    let up = Keys {
        pointer,
        ..Keys::default()
    };
    shell.answer(&up, 1);
}

fn letter(shell: &mut Shell<SnailTrail>, letter: u8) {
    let keys = Keys {
        letter: Some(letter),
        fresh: true,
        ..Keys::default()
    };
    shell.answer(&keys, 1);
}

fn number(shell: &mut Shell<SnailTrail>, digits: &[u8]) {
    for &digit in digits {
        let keys = Keys {
            digit: Some(digit),
            fresh: true,
            ..Keys::default()
        };
        shell.answer(&keys, 1);
    }
}

fn up() -> Keys {
    Keys {
        up: true,
        ..Keys::default()
    }
}

fn left() -> Keys {
    Keys {
        left: true,
        ..Keys::default()
    }
}

fn right() -> Keys {
    Keys {
        right: true,
        ..Keys::default()
    }
}

fn rub() -> Keys {
    Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    }
}

fn enter() -> Keys {
    Keys {
        enter: true,
        confirm: true,
        ..Keys::default()
    }
}

fn list(shell: &Shell<SnailTrail>) -> &[Order] {
    &shell.act().world().list
}

#[test]
fn the_keys_make_every_edit() {
    use Order::{End, Forward, Left, Repeat, Right};
    let mut shell = ready(5);
    let game = &mut shell;
    // A number before there is any order is how far to go next.
    number(game, &[6]);
    game.answer(&up(), 1);
    assert_eq!(list(game), [Forward(6)]);
    letter(game, b'D');
    letter(game, b'A');
    letter(game, b'A');
    assert_eq!(list(game), [Forward(5)]);

    game.answer(&left(), 1);
    number(game, &[1, 8]);
    assert_eq!(list(game), [Forward(5), Left(18)]);
    game.answer(&rub(), 1);
    letter(game, b'R');
    number(game, &[1, 2]);
    game.answer(&right(), 1);
    number(game, &[7, 2]);
    assert_eq!(list(game), [Forward(5), Repeat(12), Right(72), End]);

    letter(game, b'W');
    assert_eq!(game.act().world().cursor, 2);
    letter(game, b'S');
    assert_eq!(game.act().world().cursor, 3);

    // One press of C only asks.
    letter(game, b'C');
    assert_eq!(list(game).len(), 4);
    letter(game, b'C');
    assert!(list(game).is_empty());
}

#[test]
fn the_mouse_makes_every_edit() {
    use Order::{End, Forward, Left, Repeat, Right};
    let mut shell = ready(5);
    let game = &mut shell;
    click(game, length(7));
    click(game, FORWARD);
    assert_eq!(list(game), [Forward(7)]);
    click(game, LESS);
    click(game, LESS);
    click(game, MORE);
    assert_eq!(list(game), [Forward(6)]);

    click(game, LEFT);
    click(game, digit(1));
    click(game, digit(0));
    click(game, digit(8));
    assert_eq!(list(game), [Forward(6), Left(108)]);
    click(game, RUB);

    click(game, MORE_TIMES);
    click(game, REPEAT);
    assert_eq!(list(game), [Forward(6), Repeat(5), End]);
    click(game, RIGHT);
    // The Repeat can be changed from inside it.
    click(game, FEWER_TIMES);
    click(game, FEWER_TIMES);
    assert!(matches!(list(game), [_, Repeat(3), Right(_), End]));

    click(game, LIST_UP);
    assert_eq!(game.act().world().cursor, 2);
    click(game, LIST_DOWN);
    assert_eq!(game.act().world().cursor, 3);
    click(game, LIST_TOP);
    assert_eq!(game.act().world().cursor, 0);
    // A click on an order puts the cursor after it.
    click(game, vec2(900.0, 118.0 + 20.0));
    assert_eq!(game.act().world().cursor, 1);

    click(game, CLEAR);
    assert_eq!(list(game).len(), 4);
    click(game, CLEAR);
    assert!(list(game).is_empty());
}

#[test]
fn the_dial_takes_the_angle_that_is_pointed_at() {
    let mut shell = ready(5);
    let at = |turn: f32| {
        let (sin, cos) = turn.to_radians().sin_cos();
        DIAL + vec2(sin, -cos) * 74.0
    };
    // The snail faces up, so the dial does too. Both sides turn by the same amount.
    for (turn, angle) in [
        (72.0, 72),
        (-72.0, 72),
        (18.0, 18),
        (-144.4, 144),
        (179.0, 180),
    ] {
        click(&mut shell, at(turn));
        assert_eq!(shell.act().world().angle, angle, "{turn}");
    }
    // Once he has turned to the right, straight on is to the right.
    click(&mut shell, RIGHT);
    click(&mut shell, at(90.0));
    assert_eq!(list(&shell), [Order::Right(90)]);
    click(&mut shell, FORWARD);
    click(&mut shell, at(90.0 + 45.0));
    assert_eq!(shell.act().world().angle, 45);
    assert_eq!(list(&shell)[0], Order::Right(90), "it is not in hand");
}

#[test]
fn a_hand_on_the_dial_turns_it() {
    let mut shell = ready(5);
    for (turn, click) in [(30.0_f32, true), (60.0, false), (90.0, false)] {
        let (sin, cos) = turn.to_radians().sin_cos();
        let keys = Keys {
            pointer: DIAL + vec2(sin, -cos) * 74.0,
            click,
            button: true,
            ..Keys::default()
        };
        shell.answer(&keys, 1);
        assert_eq!(f32::from(shell.act().world().angle), turn);
    }
}

#[test]
fn a_digit_at_skill_1_is_always_how_far() {
    let mut shell = ready(1);
    shell.answer(&right(), 1);
    number(&mut shell, &[5]);
    shell.answer(&up(), 1);
    assert_eq!(list(&shell), [Order::Right(90), Order::Forward(5)]);
}

#[test]
fn a_press_in_a_frame_with_no_steps_is_not_lost_or_doubled() {
    let mut shell = ready(2);
    shell.answer(&up(), 0);
    shell.answer(&right(), 0);
    assert!(list(&shell).is_empty());
    shell.answer(&Keys::default(), 5);
    assert_eq!(list(&shell).len(), 2);
}

#[test]
fn a_key_that_is_held_counts_once() {
    let mut shell = ready(4);
    let held = Keys {
        letter: Some(b'R'),
        fresh: false,
        ..Keys::default()
    };
    shell.answer(&held, 1);
    assert!(list(&shell).is_empty());
}

#[test]
fn enter_and_the_button_send_him_off_and_hurry_him() {
    for mouse in [false, true] {
        let mut shell = ready(2);
        let go = |shell: &mut Shell<SnailTrail>| {
            if mouse {
                click(shell, GO);
            } else {
                shell.answer(&enter(), 1);
            }
        };
        shell.answer(&up(), 1);
        go(&mut shell);
        assert_eq!(shell.act().world().phase, Phase::Drawing);
        assert!(!shell.act().world().hurried);
        go(&mut shell);
        assert!(shell.act().world().hurried);
    }
}

#[test]
fn an_impatient_enter_does_not_spend_another_try() {
    let mut shell = ready(2);
    shell.answer(&up(), 1);
    for _ in 0..40 {
        shell.answer(&enter(), 1);
        if shell.act().world().phase == Phase::Wrong {
            break;
        }
    }
    assert_eq!(shell.act().world().phase, Phase::Wrong);
    shell.answer(&enter(), 1);
    shell.answer(&Keys::default(), 120);
    assert_eq!(shell.act().world().phase, Phase::Writing);
    assert_eq!(shell.act().world().failures, 1);
}

#[test]
fn the_paving_is_all_in_view_and_a_step_is_the_same_each_way() {
    let (low, high) = (place(Vec2::ZERO), place(FIELD));
    assert!(low.cmpge(Vec2::ZERO).all() && high.x < 808.0 && high.y < 622.0);
    let step = (high - low) / FIELD;
    assert!((step.x - step.y).abs() < 1e-4);
}

#[test]
fn the_autopilot_wins_with_keys_and_mouse_at_every_skill() {
    for skill in 1..=5 {
        let shell = on("won", skill);
        assert_eq!(shell.showing(), "won", "skill {skill}");
        assert_eq!(shell.act().world().number, PICTURES);
    }
}

#[test]
fn a_lost_ending_shows_at_every_skill() {
    for skill in 1..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.showing(), "lost", "skill {skill}");
        let over = shell.act().world().phase == Phase::Lost;
        // Nobody can really lose at skill 1.
        assert_eq!(over, skill > 1, "skill {skill}");
    }
}

/// How many corners a frame of play takes, without a window.
fn corners(game: &SnailTrail, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let props = SnailTrail::props(true);
    let letters = Lettering::new();
    let mut most = (0, 0, "", String::new());
    for skill in 1..=5 {
        for hopeless in [false, true] {
            let mut game = SnailTrail::new(skill, 1, &props);
            let (mut step, mut before) = (0, Phase::Arriving);
            // A whole game, with its wall full at the end.
            while !game.is_finished() && step < 60 * 900 {
                let phase = game.world().phase;
                if step % 37 == 0 || phase != before {
                    let count = corners(&game, &letters, &props);
                    let name = game.world().picture.name;
                    assert!(count <= 40_000, "skill {skill}, {name}, {phase:?}: {count}");
                    most = most.max((count, skill, name, format!("{phase:?}")));
                }
                before = phase;
                let keys = if hopeless {
                    game.give_up()
                } else {
                    game.autopilot()
                };
                game.play(&keys, 1, &mut Audio::silent());
                step += 1;
            }
        }
    }
    println!("most corners in a frame of play: {most:?}");
}

/// The longest walk that the rules allow, as far from the picture as it can be.
#[test]
fn nor_is_the_longest_trail() {
    let props = SnailTrail::props(true);
    let letters = Lettering::new();
    let mut most = 0;
    for number in 1..=PICTURES {
        let mut game = SnailTrail::at_picture(5, 1, number);
        let mut silence = Audio::silent();
        while game.world().phase != Phase::Writing {
            game.play(&Keys::default(), 1, &mut silence);
        }
        let digits = |game: &mut SnailTrail, digits: &[u8]| {
            for &digit in digits {
                let keys = Keys {
                    digit: Some(digit),
                    fresh: true,
                    ..Keys::default()
                };
                game.play(&keys, 1, &mut Audio::silent());
            }
        };
        let repeat = Keys {
            letter: Some(b'R'),
            fresh: true,
            ..Keys::default()
        };
        // As many orders as he will do, and no line of them twice: [36 [36 F2 R71]].
        for _ in 0..2 {
            game.play(&repeat, 1, &mut silence);
            digits(&mut game, &[3, 6]);
        }
        game.play(&up(), 1, &mut silence);
        digits(&mut game, &[2]);
        game.play(&right(), 1, &mut silence);
        digits(&mut game, &[7, 1]);
        game.play(&enter(), 1, &mut silence);
        let mut step = 0;
        while game.world().phase != Phase::Writing {
            if step % 20 == 0 {
                most = most.max(corners(&game, &letters, &props));
            }
            game.play(&Keys::default(), 1, &mut silence);
            step += 1;
        }
    }
    println!("most corners with a long trail: {most}");
    assert!(most <= 40_000, "{most}");
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_or_an_ending() {
    let props = SnailTrail::props(true);
    let letters = Lettering::new();
    let mut most = 0;
    for k in 0..60 {
        let time = 0.2 * k as f32;
        let title = Print::new(1.5, |ink| {
            SnailTrail::draw_title(ink, &letters, &props, time);
        });
        most = most.max(title.corners());
    }
    for (screen, skill) in [("won", 5), ("lost", 5)] {
        let shell = on(screen, skill);
        for k in 0..30 {
            let age = 0.2 * k as f32;
            let end = Print::new(1.5, |ink| {
                shell.act().draw_end(ink, &letters, &props, age);
            });
            most = most.max(end.corners());
        }
    }
    println!("most corners in a title or an ending: {most}");
    assert!(most <= 38_000, "{most}");
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = vec!["music_title", "music_play", "jingle_win", "jingle_lose"];
    names.extend(["ui_move", "ui_select", "forward", "left", "right", "repeat"]);
    let code = ["sound", "game"].map(|file| {
        let path = root.join(format!("src/snail_trail_view/{file}.rs"));
        std::fs::read_to_string(path).unwrap()
    });
    let played = code
        .iter()
        .flat_map(|code| code.split("audio.play(\"").skip(1));
    names.extend(played.map(|rest| rest.split('"').next().unwrap()));
    assert!(names.len() >= 24, "{names:?}");
    for name in names {
        let file = root.join(format!("assets/snail-trail/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
