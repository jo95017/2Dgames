//! Playground Tag on its screens, worked by keys, with no window.

use macroquad::math::vec2;
use macroquad::prelude::WHITE;
use retro2d::playground_tag::names::{LONGEST, Names};
use retro2d::playground_tag::{PLAYER, Phase};
use retro2d::playground_tag_view::PlaygroundTag;
use retro2d::playground_tag_view::front::WHO_IS_IT;
use retro2d::playground_tag_view::naming::Naming;
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::{Lettering, Style};
use retro2d::shared::options::Options;
use retro2d::shared::run::Wish;

fn on(screen: &str) -> Shell<PlaygroundTag> {
    let options = Options {
        screen: Some(screen.to_owned()),
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

fn enter() -> Keys {
    Keys {
        confirm: true,
        enter: true,
        ..Keys::default()
    }
}

fn typed(letter: u8) -> Keys {
    Keys {
        letter: Some(letter),
        fresh: true,
        // The same key means something else on other screens.
        mute: letter == b'M',
        pause: letter == b'P',
        second: letter == b'B',
        ..Keys::default()
    }
}

fn run(across: f32, upward: f32) -> Keys {
    Keys {
        across,
        upward,
        ..Keys::default()
    }
}

/// A game past its opening card.
fn playing() -> PlaygroundTag {
    let mut game = PlaygroundTag::new(1, 1, &Naming::new(None));
    while game.world().phase != Phase::Playing {
        game.play(&Keys::default(), 1, &mut Audio::silent());
    }
    game
}

#[test]
fn the_menu_opens_the_game_and_the_names() {
    let mut shell = on("title");
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "play");

    let mut shell = on("title");
    let down = Keys {
        down: true,
        ..Keys::default()
    };
    shell.answer(&down, 1);
    shell.answer(&down, 1);
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "extra");
    for letter in *b"PMP" {
        shell.answer(&typed(letter), 1);
        assert_eq!(shell.showing(), "extra");
    }
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "title");
}

#[test]
fn the_menu_quits_from_its_last_row() {
    let mut shell = on("title");
    let down = Keys {
        down: true,
        ..Keys::default()
    };
    for _ in 0..3 {
        shell.answer(&down, 1);
    }
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "scores");
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "title");

    // Closing the scores goes back to their row, one above the last.
    shell.answer(&down, 1);
    assert_eq!(shell.answer(&enter(), 1), Wish::Quit);
}

#[test]
fn every_letter_can_be_typed_in_a_name() {
    let mut naming = Naming::new(None);
    let mut silence = Audio::silent();
    for letters in [b"ABCDEFGH", b"IJKLMNOP", b"QRSTUVWX", b"YZYZYZYZ"] {
        for &letter in letters {
            assert!(naming.update(&typed(letter), &mut silence));
        }
        assert_eq!(naming.names.of(PLAYER).as_bytes(), letters);
        // A ninth does not fit.
        naming.update(&typed(b'Q'), &mut silence);
        assert_eq!(naming.names.of(PLAYER).as_bytes(), letters);
        // Leaving and coming back starts the name afresh.
        assert!(!naming.update(&enter(), &mut silence));
    }
}

#[test]
fn a_letter_held_down_is_typed_once() {
    let mut naming = Naming::new(None);
    naming.update(&typed(b'T'), &mut Audio::silent());
    let held = Keys {
        fresh: false,
        ..typed(b'T')
    };
    for _ in 0..10 {
        assert!(naming.update(&held, &mut Audio::silent()));
    }
    assert_eq!(naming.names.of(PLAYER), "T");
}

#[test]
fn a_name_can_be_chosen_with_the_arrows_alone() {
    let mut naming = Naming::new(None);
    let mut silence = Audio::silent();
    let key = |change: fn(&mut Keys)| {
        let mut keys = Keys::default();
        change(&mut keys);
        keys
    };
    naming.update(&key(|k| k.down = true), &mut silence);
    for _ in 0..4 {
        naming.update(&key(|k| (k.backspace, k.back) = (true, true)), &mut silence);
    }
    naming.update(&key(|k| k.right = true), &mut silence);
    naming.update(&key(|k| k.right = true), &mut silence);
    naming.update(
        &key(|k| (k.space, k.confirm, k.fire) = (true, true, true)),
        &mut silence,
    );
    naming.update(&key(|k| k.left = true), &mut silence);
    assert_eq!(naming.names.of(1), "BZ");

    let escape = key(|k| (k.escape, k.back, k.pause) = (true, true, true));
    assert!(!naming.update(&escape, &mut silence));
    assert_eq!(naming.names.of(1), "BZ");
}

#[test]
fn a_child_left_without_a_name_gets_the_usual_one() {
    let mut naming = Naming::new(None);
    let rub_out = Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    };
    for _ in 0..10 {
        naming.update(&rub_out, &mut Audio::silent());
    }
    assert_eq!(naming.names.of(PLAYER), "");
    naming.update(&enter(), &mut Audio::silent());
    assert_eq!(naming.names, Names::default());
}

#[test]
fn the_names_are_kept_between_games() {
    let folder = std::env::temp_dir().join(format!("playground-names-{}", std::process::id()));
    let file = folder.join("names.txt");
    let mut naming = Naming::new(Some(file.clone()));
    for letter in *b"MAP" {
        naming.update(&typed(letter), &mut Audio::silent());
    }
    naming.update(&enter(), &mut Audio::silent());
    let again = Naming::new(Some(file));
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(again.names.of(PLAYER), "MAP");
}

#[test]
fn the_widest_name_fits_the_board() {
    let letters = Lettering::new();
    let style = Style::new(21.0, WHITE).weight(0.21).spread(0.05);
    let widest = (b'A'..=b'Z')
        .map(|letter| char::from(letter).to_string().repeat(LONGEST) + " IS IT")
        .map(|text| letters.width(&text, &style))
        .fold(0.0, f32::max);
    assert!(widest < WHO_IS_IT, "{widest}");
}

#[test]
fn nothing_of_the_players_is_touched_while_testing() {
    assert!(PlaygroundTag::props(true).file.is_none());
}

#[test]
fn a_tap_between_steps_is_kept() {
    let mut game = playing();
    let mut silence = Audio::silent();
    // Let go again before the next step.
    let tap = Keys {
        left: true,
        ..run(-1.0, 0.0)
    };
    game.play(&tap, 0, &mut silence);
    game.play(&Keys::default(), 0, &mut silence);
    game.play(&Keys::default(), 1, &mut silence);
    assert_eq!(game.world().children[PLAYER].heading, Some(vec2(-1.0, 0.0)));
}

#[test]
fn a_tap_with_two_steps_acts_once() {
    let mut game = playing();
    let mut silence = Audio::silent();
    game.play(&run(-1.0, 0.0), 4, &mut silence);
    let dash = Keys {
        space: true,
        fire: true,
        ..run(-1.0, 0.0)
    };
    game.play(&dash, 2, &mut silence);
    let rest = game.world().dash_rest;
    assert!(rest > 0.0, "no dash");

    // Held down, it does not dash again as soon as it can.
    let held = Keys {
        fire: true,
        ..run(-1.0, 0.0)
    };
    let mut before = rest;
    for _ in 0..420 {
        game.play(&held, 1, &mut silence);
        assert!(game.world().dash_rest <= before, "it dashed twice");
        before = game.world().dash_rest;
    }
    assert_eq!(before, 0.0);
}

#[test]
fn two_keys_held_together_run_slantwise() {
    let mut game = playing();
    let mut silence = Audio::silent();
    let before = game.world().children[PLAYER].at;
    game.play(&run(-1.0, 1.0), 6, &mut silence);
    let ran = game.world().children[PLAYER].at - before;
    assert!(ran.x < 0.0 && ran.y < 0.0 && (ran.x - ran.y).abs() < 0.01);

    // Letting go stops at once.
    let stopped = game.world().children[PLAYER].at;
    game.play(&Keys::default(), 6, &mut silence);
    assert_eq!(game.world().children[PLAYER].at, stopped);
}

#[test]
fn a_pause_holds_the_chase_still() {
    let mut shell = on("play");
    shell.answer(&Keys::default(), 200);
    let pause = Keys {
        pause: true,
        ..Keys::default()
    };
    shell.answer(&pause, 1);
    let time = shell.act().world().time;
    shell.answer(&Keys::default(), 60);
    assert_eq!(shell.showing(), "pause");
    assert_eq!(shell.act().world().time, time);
}

#[test]
fn both_endings_are_reached() {
    assert_eq!(on("won").showing(), "won");
    assert_eq!(on("lost").showing(), "lost");
}
