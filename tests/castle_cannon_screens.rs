//! Castle Cannon's screens, worked with the keys and the mouse. No window is needed.

use macroquad::math::{Vec2, vec2};
use retro2d::castle_cannon::Phase;
use retro2d::castle_cannon_view::CastleCannon;
use retro2d::shared::arcade::Shell;
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

fn on(screen: &str) -> Shell<CastleCannon> {
    let options = Options {
        screen: Some(screen.into()),
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game whose cannon is ready to be aimed.
fn ready() -> Shell<CastleCannon> {
    let mut shell = on("play");
    while phase(&shell) != Phase::Aiming {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn phase(shell: &Shell<CastleCannon>) -> Phase {
    shell.act().world().phase
}

fn space() -> Keys {
    Keys {
        confirm: true,
        space: true,
        ..Keys::default()
    }
}

fn mouse(at: Vec2, click: bool, button: bool) -> Keys {
    Keys {
        pointer: at,
        click,
        button,
        ..Keys::default()
    }
}

#[test]
fn space_fires_once_even_in_a_frame_with_no_steps_or_two() {
    let mut shell = ready();
    let waiting = shell.act().world().pumpkins();
    shell.answer(&space(), 0);
    assert_eq!(phase(&shell), Phase::Aiming);
    shell.answer(&Keys::default(), 2);
    assert_eq!(phase(&shell), Phase::Flying);
    assert_eq!(shell.act().world().pumpkins(), waiting - 1);
}

#[test]
fn space_pressed_before_the_cannon_is_ready_fires_nothing_later() {
    let mut shell = on("play");
    shell.answer(&space(), 1);
    shell.answer(&Keys::default(), 200);
    assert_eq!(phase(&shell), Phase::Aiming);
}

#[test]
fn a_tap_between_steps_still_turns_the_barrel() {
    let mut shell = ready();
    let before = shell.act().world().aim;
    let tap = Keys {
        upward: 1.0,
        ..Keys::default()
    };
    shell.answer(&tap, 0);
    shell.answer(&Keys::default(), 1);
    assert_eq!(shell.act().world().aim.angle, before.angle + 1.0);
}

#[test]
fn pulling_the_mouse_back_aims_and_letting_go_fires() {
    let mut shell = ready();
    let from = vec2(500.0, 300.0);
    shell.answer(&mouse(from, true, true), 1);
    // Down and to the left, so up and to the right: 45 degrees, 200 units.
    let back = from + vec2(-141.4, 141.4);
    shell.answer(&mouse(back, false, true), 1);
    let aim = shell.act().world().aim;
    assert_eq!((aim.angle, aim.power), (45.0, 80.0));
    assert_eq!(phase(&shell), Phase::Aiming);
    shell.answer(&mouse(back, false, false), 1);
    assert_eq!(phase(&shell), Phase::Flying);
}

#[test]
fn a_click_without_a_pull_fires_nothing() {
    let mut shell = ready();
    let at = vec2(500.0, 300.0);
    shell.answer(&mouse(at, true, true), 1);
    shell.answer(&mouse(at + vec2(3.0, 2.0), false, false), 1);
    assert_eq!(phase(&shell), Phase::Aiming);
}

#[test]
fn a_pull_the_wrong_way_still_gives_an_aim_the_cannon_can_take() {
    for way in [
        vec2(200.0, 0.0),
        vec2(200.0, 200.0),
        vec2(-200.0, -200.0),
        vec2(200.0, -200.0),
        vec2(-900.0, 900.0),
    ] {
        let mut shell = ready();
        let from = vec2(640.0, 300.0);
        shell.answer(&mouse(from, true, true), 1);
        shell.answer(&mouse(from + way, false, true), 1);
        let aim = shell.act().world().aim;
        assert!((5.0..=85.0).contains(&aim.angle), "{way}: {aim:?}");
        assert!((20.0..=100.0).contains(&aim.power), "{way}: {aim:?}");
    }
}

#[test]
fn both_endings_can_be_reached() {
    assert_eq!(on("won").showing(), "won");
    assert_eq!(on("lost").showing(), "lost");
}

#[test]
fn a_pull_let_go_during_a_pause_does_not_fire() {
    let mut shell = ready();
    let waiting = shell.act().world().pumpkins();
    shell.answer(&mouse(vec2(400.0, 300.0), true, true), 1);
    let pulled = mouse(vec2(350.0, 340.0), false, true);
    shell.answer(&pulled, 1);
    let pause = |keys: Keys| Keys {
        pause: true,
        ..keys
    };
    shell.answer(&pause(pulled), 1);
    assert_eq!(shell.showing(), "pause");
    let away = mouse(vec2(900.0, 100.0), false, false);
    shell.answer(&away, 1);
    shell.answer(&pause(away), 1);
    assert_eq!(shell.showing(), "play");
    shell.answer(&away, 2);
    assert_eq!(phase(&shell), Phase::Aiming);
    assert_eq!(shell.act().world().pumpkins(), waiting);
}
