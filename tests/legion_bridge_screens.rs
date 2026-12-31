//! Legion Bridge's screens, worked with the keys and the mouse. No window is needed.

use macroquad::math::{Vec2, vec2};
use retro2d::legion_bridge::Phase;
use retro2d::legion_bridge_view::LegionBridge;
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

fn on(screen: &str) -> Shell<LegionBridge> {
    let options = Options {
        screen: Some(screen.into()),
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game with a sum to answer.
fn asked() -> Shell<LegionBridge> {
    let mut shell = on("play");
    while shell.act().world().phase != Phase::Asking {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn typed(digit: u8) -> Keys {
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

/// The middle of a key on the wall: its column and its row.
fn key(column: u8, row: u8) -> Vec2 {
    vec2(
        974.0 + 114.0 * f32::from(column),
        520.0 + 54.0 * f32::from(row),
    )
}

#[test]
fn digits_backspace_and_enter_give_an_answer() {
    let mut shell = asked();
    shell.answer(&typed(9), 1);
    shell.answer(&typed(8), 1);
    let rub = Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    };
    shell.answer(&rub, 1);
    assert_eq!(shell.showing(), "play", "backspace leaves nothing");
    assert_eq!(shell.act().world().typed(), "9");
    shell.answer(&rub, 1);

    let answer = shell.act().world().sum().answer;
    for byte in answer.to_string().bytes() {
        shell.answer(&typed(byte - b'0'), 1);
    }
    let enter = Keys {
        enter: true,
        confirm: true,
        ..Keys::default()
    };
    shell.answer(&enter, 1);
    assert_eq!(shell.act().world().stones, 1);
}

#[test]
fn a_digit_in_a_frame_with_no_steps_or_two_is_typed_once() {
    let mut shell = asked();
    shell.answer(&typed(4), 0);
    assert_eq!(shell.act().world().typed(), "");
    shell.answer(&Keys::default(), 2);
    assert_eq!(shell.act().world().typed(), "4");
    shell.answer(&typed(5), 2);
    assert_eq!(shell.act().world().typed(), "45");
}

#[test]
fn every_number_on_the_wall_can_be_clicked() {
    let places = [
        (1, 3),
        (0, 2),
        (1, 2),
        (2, 2),
        (0, 1),
        (1, 1),
        (2, 1),
        (0, 0),
        (1, 0),
        (2, 0),
    ];
    for (digit, (column, row)) in places.into_iter().enumerate() {
        let mut shell = asked();
        shell.answer(&click(key(column, row)), 1);
        assert_eq!(shell.act().world().typed(), digit.to_string());
        shell.answer(&click(key(0, 3)), 1);
        assert_eq!(shell.act().world().typed(), "");
    }
    // GO sends the answer, and a click on nothing does nothing.
    let mut shell = asked();
    shell.answer(&click(vec2(300.0, 100.0)), 1);
    assert_eq!(shell.act().world().phase, Phase::Asking);
    shell.answer(&click(key(2, 0)), 1);
    shell.answer(&click(key(2, 0)), 1);
    shell.answer(&click(key(2, 3)), 1);
    assert_eq!(shell.act().world().phase, Phase::Showing);
}

#[test]
fn a_right_answer_being_shown_can_be_hurried_but_not_missed() {
    let mut shell = asked();
    for _ in 0..3 {
        shell.answer(&click(key(2, 0)), 1);
    }
    let go = click(key(2, 3));
    shell.answer(&go, 1);
    shell.answer(&go, 1);
    assert_eq!(shell.act().world().phase, Phase::Showing, "too soon");
    shell.answer(&Keys::default(), 60);
    shell.answer(&click(vec2(300.0, 100.0)), 1);
    assert_eq!(shell.act().world().phase, Phase::Asking);
}

#[test]
fn both_endings_can_be_reached() {
    assert_eq!(on("won").showing(), "won");
    assert_eq!(on("lost").showing(), "lost");
}

#[test]
fn a_digit_held_down_is_typed_once() {
    let mut shell = asked();
    shell.answer(&typed(7), 1);
    let held = Keys {
        fresh: false,
        ..typed(7)
    };
    for _ in 0..3 {
        shell.answer(&held, 1);
    }
    assert_eq!(shell.act().world().typed(), "7");
}

/// The most corners in a frame of a game that plays itself, looked at now and then.
fn heaviest(skill: u8, seed: u64) -> usize {
    let props = LegionBridge::props(true);
    let letters = Lettering::new();
    let audio = &mut Audio::silent();
    let mut game = LegionBridge::new(skill, seed, &props);
    let mut most = 0;
    for frame in 0..60 * 900 {
        if game.is_finished() {
            break;
        }
        let keys = game.autopilot();
        game.play(&keys, 1, audio);
        if frame % 31 == 0 {
            let scene = Print::new(1.5, |ink| game.draw_scene(ink, &letters, &props));
            let front = Print::new(1.5, |ink| game.draw_front(ink, &letters, &props));
            most = most.max(scene.corners() + front.corners());
        }
    }
    most
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    for skill in 1..=5 {
        for seed in 1..=4 {
            let most = heaviest(skill, seed);
            println!("skill {skill}, seed {seed}: {most} corners");
            assert!(most <= 40_000, "skill {skill}, seed {seed}: {most}");
        }
    }
}
