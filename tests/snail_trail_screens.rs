//! Snail Trail's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::snail_trail::{FIELD, PICTURES, Phase, write};
use retro2d::snail_trail_view::{Props, SnailTrail, place};

/// Middles of keys in the picture that are the same at every skill.
const FORWARD: Vec2 = vec2(850.0, 429.0);
const LEFT: Vec2 = vec2(922.0, 429.0);
const RIGHT: Vec2 = vec2(994.0, 429.0);
const BACK: Vec2 = vec2(850.0, 545.0);
const ON: Vec2 = vec2(922.0, 545.0);
const RUB: Vec2 = vec2(868.0, 603.0);
const CLEAR: Vec2 = vec2(976.0, 603.0);
const PLAY: Vec2 = vec2(1_039.0, 667.0);
const SPEAKER: Vec2 = vec2(1_245.0, 33.0);

/// The key on the screen for a character, if it is in the picture.
fn key(name: char) -> Vec2 {
    match name {
        'F' => FORWARD,
        'L' => LEFT,
        'R' => RIGHT,
        '(' => vec2(850.0, 487.0),
        ')' => vec2(922.0, 487.0),
        '0' => vec2(1_156.0, 603.0),
        _ => {
            let k = name.to_digit(10).expect("a key on the screen") - 1;
            vec2(
                1_084.0 + 72.0 * (k % 3) as f32,
                429.0 + 58.0 * (k / 3) as f32,
            )
        }
    }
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

/// A game with a programme to write.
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

/// What a real keyboard sends for a character.
fn typed(key: char) -> Keys {
    Keys {
        letter: key.is_ascii_alphabetic().then_some(key as u8),
        digit: key.to_digit(10).map(|digit| digit as u8),
        text: [Some(key), None, None, None],
        mute: key == 'M',
        pause: key == 'P',
        fresh: true,
        ..Keys::default()
    }
}

fn type_in(shell: &mut Shell<SnailTrail>, code: &str) {
    for key in code.chars() {
        shell.answer(&typed(key), 1);
    }
}

fn click_in(shell: &mut Shell<SnailTrail>, code: &str) {
    for name in code.chars() {
        click(shell, key(name));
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

fn code(shell: &Shell<SnailTrail>) -> &str {
    &shell.act().world().code
}

fn cursor(shell: &Shell<SnailTrail>) -> usize {
    shell.act().world().cursor
}

fn answer(shell: &Shell<SnailTrail>) -> String {
    write(shell.act().world().answer())
}

/// Waits until the snail has drawn all that he was told to.
fn watch(shell: &mut Shell<SnailTrail>) -> Phase {
    assert_eq!(shell.act().world().phase, Phase::Drawing);
    while shell.act().world().phase == Phase::Drawing {
        shell.answer(&Keys::default(), 1);
    }
    shell.act().world().phase
}

#[test]
fn the_keys_make_every_edit() {
    let mut shell = ready(5);
    let game = &mut shell;
    type_in(game, "F5L72");
    assert_eq!((code(game), cursor(game)), ("F5L72", 5));
    game.answer(&left(), 1);
    game.answer(&rub(), 1);
    type_in(game, "10");
    assert_eq!((code(game), cursor(game)), ("F5L102", 5));
    game.answer(&right(), 1);
    assert_eq!(cursor(game), 6);
    type_in(game, "2()");
    assert_eq!(code(game), "F5L1022()");

    // One press of C only asks, and any other key is an answer.
    type_in(game, "C");
    game.answer(&left(), 1);
    type_in(game, "C");
    assert_eq!(code(game).len(), 9);
    type_in(game, "C");
    assert!(code(game).is_empty());
}

#[test]
fn the_mouse_makes_every_edit() {
    let mut shell = ready(5);
    let game = &mut shell;
    click_in(game, "F5L72");
    assert_eq!((code(game), cursor(game)), ("F5L72", 5));
    click(game, BACK);
    click(game, RUB);
    click_in(game, "10");
    click(game, ON);
    assert_eq!((code(game), cursor(game)), ("F5L102", 6));
    click_in(game, "2(R)");
    assert_eq!(code(game), "F5L1022(R)");

    click(game, CLEAR);
    assert_eq!(code(game).len(), 10);
    click(game, CLEAR);
    assert!(code(game).is_empty());
}

#[test]
fn every_digit_has_its_key() {
    let mut shell = ready(2);
    for digit in '0'..='9' {
        click(&mut shell, key(digit));
        assert_eq!(code(&shell), digit.to_string());
        click(&mut shell, RUB);
    }
}

#[test]
fn a_click_on_the_programme_puts_the_cursor_there() {
    let mut shell = ready(5);
    let game = &mut shell;
    type_in(game, "F5RF2");
    // Left of it all, and right of it all.
    click(game, vec2(820.0, 160.0));
    assert_eq!(cursor(game), 0);
    click(game, vec2(1_265.0, 160.0));
    assert_eq!(cursor(game), 5);
    // From left to right it goes to every place in turn.
    let mut places = Vec::new();
    for x in 820..1_265 {
        click(game, vec2(x as f32, 160.0));
        places.push(cursor(game));
    }
    places.dedup();
    assert_eq!(places, [0, 1, 2, 3, 4, 5]);
}

/// A whole answer with a wrong number in the middle, which is mended after it has been tried.
#[test]
fn a_picture_can_be_drawn_with_either_hand_at_every_skill() {
    for skill in 1..=5 {
        for mouse in [false, true] {
            let mut shell = ready(skill);
            let game = &mut shell;
            let right_one = answer(game);
            let at = right_one.rfind('F').unwrap() + 1;
            let wrong = if &right_one[at..=at] == "9" { "8" } else { "9" };
            let mut spoilt = right_one.clone();
            spoilt.replace_range(at..=at, wrong);

            let write = if mouse { click_in } else { type_in };
            let play = |game: &mut Shell<SnailTrail>| {
                if mouse {
                    click(game, PLAY);
                } else {
                    game.answer(&enter(), 1);
                }
            };
            write(game, &spoilt);
            assert!(game.act().world().trail().is_empty());
            play(game);
            assert_eq!(watch(game), Phase::Wrong, "{spoilt}");
            game.answer(&Keys::default(), 120);
            assert_eq!(code(game), spoilt);

            while cursor(game) > at + 1 {
                if mouse {
                    click(game, BACK);
                } else {
                    game.answer(&left(), 1);
                }
            }
            if mouse {
                click(game, RUB);
            } else {
                game.answer(&rub(), 1);
            }
            write(game, &right_one[at..=at]);
            assert_eq!(code(game), right_one);
            play(game);
            assert_eq!(watch(game), Phase::Right, "{right_one}");
        }
    }
}

#[test]
fn there_are_no_brackets_before_skill_4() {
    for skill in 1..=5 {
        for mouse in [false, true] {
            let mut shell = ready(skill);
            if mouse {
                click_in(&mut shell, "()");
            } else {
                type_in(&mut shell, "()");
            }
            // In the same place as the brackets there are longer letters and arrows.
            let found = code(&shell).contains(['(', ')']);
            assert_eq!(found, skill > 3, "skill {skill}");
        }
    }
}

#[test]
fn letters_that_pause_and_mute_other_games_are_only_letters_here() {
    let mut shell = ready(2);
    type_in(&mut shell, "PMF");
    assert_eq!((shell.showing(), code(&shell)), ("play", "F"));
    click(&mut shell, SPEAKER);
    assert_eq!((shell.showing(), code(&shell)), ("play", "F"));
    let escape = Keys {
        escape: true,
        pause: true,
        back: true,
        ..Keys::default()
    };
    shell.answer(&escape, 1);
    assert_eq!(shell.showing(), "pause");
}

#[test]
fn space_does_not_play() {
    let mut shell = ready(2);
    type_in(&mut shell, "F5");
    let space = Keys {
        space: true,
        confirm: true,
        fire: true,
        text: [Some(' '), None, None, None],
        fresh: true,
        ..Keys::default()
    };
    shell.answer(&space, 1);
    assert_eq!(shell.act().world().phase, Phase::Writing);
    assert_eq!(code(&shell), "F5");
}

#[test]
fn what_is_typed_in_one_frame_keeps_its_order() {
    let mut shell = ready(5);
    let keys = Keys {
        letter: Some(b'F'),
        digit: Some(4),
        text: [Some('4'), Some('('), Some('F'), None],
        fresh: true,
        ..Keys::default()
    };
    shell.answer(&keys, 3);
    assert_eq!(code(&shell), "4(F");
}

#[test]
fn a_programme_that_makes_no_sense_is_not_played_and_can_be_mended() {
    let mut shell = ready(2);
    type_in(&mut shell, "F5R72");
    shell.answer(&enter(), 1);
    let world = shell.act().world();
    assert_eq!(world.phase, Phase::Writing);
    assert_eq!(world.fault.as_ref().unwrap().at, 2..5);
    assert_eq!(world.failures, 0);
    shell.answer(&rub(), 1);
    assert!(shell.act().world().fault.is_none());
}

#[test]
fn a_press_in_a_frame_with_no_steps_is_not_lost_or_doubled() {
    let mut shell = ready(2);
    shell.answer(&typed('F'), 0);
    shell.answer(&typed('5'), 0);
    assert!(code(&shell).is_empty());
    shell.answer(&Keys::default(), 5);
    assert_eq!(code(&shell), "F5");
}

#[test]
fn a_key_that_is_held_counts_once() {
    let mut shell = ready(4);
    type_in(&mut shell, "R");
    let held = Keys {
        fresh: false,
        ..typed('R')
    };
    shell.answer(&held, 1);
    assert_eq!(code(&shell), "R");
}

#[test]
fn enter_and_the_button_send_him_off_and_hurry_him() {
    for mouse in [false, true] {
        let mut shell = ready(2);
        let go = |shell: &mut Shell<SnailTrail>| {
            if mouse {
                click(shell, PLAY);
            } else {
                shell.answer(&enter(), 1);
            }
        };
        type_in(&mut shell, "F");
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
    type_in(&mut shell, "F");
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
        // As many orders as he will do, and no line of them twice.
        let long = if game.world().spaces() < 6 {
            "36(F2R71)"
        } else {
            "36(36(F2R71))"
        };
        for key in long.chars() {
            game.play(&typed(key), 1, &mut silence);
        }
        game.play(&enter(), 1, &mut silence);
        assert_eq!(game.world().phase, Phase::Drawing);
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
