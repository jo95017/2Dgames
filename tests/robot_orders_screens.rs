//! Robot Orders' screens, worked with the keys and the mouse. No window is needed.

use macroquad::math::{Vec2, vec2};
use retro2d::robot_orders::Order::{self, Call, End, Forward, Repeat, TurnLeft, TurnRight};
use retro2d::robot_orders::Phase;
use retro2d::robot_orders_view::RobotOrders;
use retro2d::shared::arcade::Shell;
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

fn on(screen: &str, skill: u8) -> Shell<RobotOrders> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game with a list to write.
fn ready(skill: u8) -> Shell<RobotOrders> {
    let mut shell = on("play", skill);
    while shell.act().world().phase != Phase::Writing {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn list(shell: &Shell<RobotOrders>, which: usize) -> &[Order] {
    &shell.act().world().lists[which]
}

fn letter(letter: u8) -> Keys {
    Keys {
        letter: Some(letter),
        fresh: true,
        ..Keys::default()
    }
}

fn digit(digit: u8) -> Keys {
    Keys {
        digit: Some(digit),
        fresh: true,
        ..Keys::default()
    }
}

fn click(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        click: true,
        ..Keys::default()
    }
}

const UP: fn() -> Keys = || Keys {
    up: true,
    ..Keys::default()
};
const DOWN: fn() -> Keys = || Keys {
    down: true,
    ..Keys::default()
};
const LEFT: fn() -> Keys = || Keys {
    left: true,
    ..Keys::default()
};
const RIGHT: fn() -> Keys = || Keys {
    right: true,
    ..Keys::default()
};
const GO: Vec2 = vec2(1_150.0, 530.0);
const RUB: Vec2 = vec2(886.0, 530.0);
const CLEAR: Vec2 = vec2(990.0, 530.0);

#[test]
fn arrows_write_directions_and_then_turns() {
    let mut shell = ready(2);
    for key in [UP, DOWN, LEFT, RIGHT] {
        shell.answer(&key(), 1);
    }
    assert_eq!(
        list(&shell, 0),
        [Order::Up, Order::Down, Order::Left, Order::Right]
    );
    let mut shell = ready(3);
    for key in [UP, DOWN, LEFT, RIGHT] {
        shell.answer(&key(), 1);
    }
    assert_eq!(list(&shell, 0), [Forward, TurnLeft, TurnRight]);
}

#[test]
fn a_press_in_a_frame_with_no_steps_or_two_is_written_once() {
    let mut shell = ready(1);
    shell.answer(&UP(), 0);
    assert!(list(&shell, 0).is_empty());
    shell.answer(&LEFT(), 0);
    shell.answer(&Keys::default(), 2);
    assert_eq!(list(&shell, 0), [Order::Up, Order::Left]);
    shell.answer(&RIGHT(), 2);
    assert_eq!(list(&shell, 0).len(), 3);
}

#[test]
fn letters_and_digits_write_repeats_and_calls() {
    let mut shell = ready(5);
    for keys in [
        letter(b'R'),
        digit(4),
        letter(b'C'),
        letter(b'D'),
        letter(b'L'),
        UP(),
    ] {
        shell.answer(&keys, 1);
    }
    assert_eq!(list(&shell, 0), [Repeat(4), Call, End]);
    assert_eq!(list(&shell, 1), [Forward]);
    // A key that is held types its letter again, and is not a fresh press.
    let held = Keys {
        fresh: false,
        ..letter(b'X')
    };
    shell.answer(&held, 1);
    assert_eq!(list(&shell, 1), [Forward]);
    shell.answer(&letter(b'X'), 1);
    assert!(list(&shell, 1).is_empty());
}

#[test]
fn everything_can_be_done_with_the_mouse() {
    let mut shell = ready(4);
    // Turn left, forward, turn right and repeat, as they lie.
    for k in 0..4 {
        shell.answer(&click(vec2(890.0 + 103.5 * k as f32, 430.0)), 1);
    }
    assert_eq!(
        list(&shell, 0),
        [TurnLeft, Forward, TurnRight, Repeat(2), End]
    );
    // The cursor is just after the Repeat, so another click on it sends its number round.
    let tile = |k: usize| vec2(868.0 + 68.8 * k as f32, 92.0);
    shell.answer(&click(tile(3)), 1);
    assert_eq!(list(&shell, 0)[3], Repeat(3));
    // A click on the second order puts the cursor after it.
    shell.answer(&click(tile(1)), 1);
    shell.answer(&click(RUB), 1);
    assert_eq!(list(&shell, 0), [TurnLeft, TurnRight, Repeat(3), End]);
    shell.answer(&click(vec2(300.0, 300.0)), 1);
    assert_eq!(list(&shell, 0).len(), 4, "a click on the room does nothing");
    shell.answer(&click(CLEAR), 1);
    assert!(list(&shell, 0).is_empty());
    shell.answer(&click(GO), 1);
    assert_eq!(shell.act().world().phase, Phase::Writing, "an empty list");
    shell.answer(&click(vec2(890.0, 430.0)), 1);
    shell.answer(&click(GO), 1);
    assert_eq!(shell.act().world().phase, Phase::Running);
}

#[test]
fn the_autopilot_wins_through_the_keys_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
    }
}

#[test]
fn a_game_can_be_lost_from_skill_2() {
    for skill in 2..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.act().world().phase, Phase::Lost, "skill {skill}");
    }
}
