//! Brick Bounce's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::brick_bounce::Phase;
use retro2d::brick_bounce_view::BrickBounce;
use retro2d::shared::arcade::Shell;
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

fn on(screen: &str) -> Shell<BrickBounce> {
    let options = Options {
        screen: Some(screen.into()),
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

fn none() -> Keys {
    Keys::default()
}

fn mouse(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        ..none()
    }
}

fn space() -> Keys {
    Keys {
        confirm: true,
        space: true,
        ..none()
    }
}

fn phase(shell: &Shell<BrickBounce>) -> Phase {
    shell.act().world().phase
}

#[test]
fn space_enter_and_a_click_each_launch_the_ball() {
    let enter = Keys {
        confirm: true,
        enter: true,
        ..none()
    };
    let click = Keys {
        click: true,
        ..none()
    };
    for launch in [space(), enter, click] {
        let mut shell = on("play");
        shell.answer(&none(), 5);
        assert_eq!(phase(&shell), Phase::Serve);
        shell.answer(&launch, 1);
        assert_eq!(phase(&shell), Phase::Play);
    }
}

#[test]
fn a_tap_in_a_frame_with_no_steps_is_kept() {
    let mut shell = on("play");
    shell.answer(&space(), 0);
    assert_eq!(phase(&shell), Phase::Serve);
    shell.answer(&none(), 1);
    assert_eq!(phase(&shell), Phase::Play);

    let mut shell = on("play");
    let before = shell.act().world().bat.x;
    let tap = Keys {
        across: 1.0,
        ..none()
    };
    shell.answer(&tap, 0);
    shell.answer(&none(), 1);
    assert!(shell.act().world().bat.x > before);
}

#[test]
fn a_tap_in_a_frame_with_two_steps_acts_once() {
    let mut shell = on("play");
    shell.answer(&space(), 2);
    assert_eq!(phase(&shell), Phase::Play);

    // A key tapped between frames moves the bat for one step, not for both.
    let moved = |then: &Keys| {
        let mut shell = on("play");
        let tap = Keys {
            across: 1.0,
            ..none()
        };
        shell.answer(&tap, 0);
        shell.answer(then, 2);
        shell.answer(&none(), 30);
        shell.act().world().bat.x - 640.0
    };
    let held = Keys {
        across: 1.0,
        ..none()
    };
    assert!(moved(&none()) > 0.0);
    assert!(moved(&none()) < moved(&held) * 0.7);
}

#[test]
fn a_resting_mouse_leaves_the_bat_to_the_keys() {
    let mut shell = on("play");
    let bat = |shell: &Shell<BrickBounce>| shell.act().world().bat.x;
    // Where the mouse happens to be when play starts moves nothing.
    shell.answer(&mouse(vec2(200.0, 400.0)), 10);
    assert_eq!(bat(&shell), 640.0);

    shell.answer(&mouse(vec2(400.0, 400.0)), 10);
    assert!((bat(&shell) - 400.0).abs() < 1.0);

    let right = Keys {
        across: 1.0,
        ..mouse(vec2(400.5, 400.0))
    };
    for _ in 0..20 {
        shell.answer(&right, 1);
    }
    let there = bat(&shell);
    assert!(there > 600.0);
    shell.answer(&mouse(vec2(400.0, 400.0)), 60);
    assert!(bat(&shell) > there - 1.0, "the bat went back to the mouse");
}

#[test]
fn the_title_starts_a_game_at_the_chosen_skill_with_the_mouse_alone() {
    let mut shell = on("title");
    let click = |at: Vec2| Keys {
        click: true,
        ..mouse(at)
    };
    shell.answer(&click(vec2(200.0, 455.0)), 1);
    shell.answer(&click(vec2(200.0, 455.0)), 1);
    shell.answer(&click(vec2(200.0, 400.0)), 1);
    assert_eq!(shell.showing(), "play");
    assert_eq!(shell.act().world().skill.level, 3);
    // That click must not launch the ball as well.
    shell.answer(&mouse(vec2(200.0, 400.0)), 5);
    assert_eq!(phase(&shell), Phase::Serve);
}

#[test]
fn carrying_on_after_a_pause_does_not_launch_the_ball() {
    let mut shell = on("play");
    let pause = Keys {
        pause: true,
        ..none()
    };
    shell.answer(&pause, 1);
    assert_eq!(shell.showing(), "pause");
    shell.answer(&space(), 1);
    assert_eq!(shell.showing(), "play");
    shell.answer(&none(), 5);
    assert_eq!(phase(&shell), Phase::Serve);
}

#[test]
fn both_endings_can_be_reached() {
    assert_eq!(on("won").showing(), "won");
    assert_eq!(on("lost").showing(), "lost");
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/brick_bounce_view/sound.rs")).unwrap();
    // Every second piece lies between quotation marks.
    let names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert!(names.len() >= 17, "{names:?}");
    for name in names {
        let file = root.join(format!("assets/brick-bounce/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
