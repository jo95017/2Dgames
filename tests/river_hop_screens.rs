//! River Hop's screens, worked with the keys. No window is needed.

use retro2d::river_hop::{COLUMN, Phase, START};
use retro2d::river_hop_view::RiverHop;
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::{Keys, Way};
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

fn on(screen: &str) -> Shell<RiverHop> {
    let options = Options {
        screen: Some(screen.into()),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game whose kitten may hop.
fn ready() -> Shell<RiverHop> {
    let mut shell = on("play");
    while shell.act().world().phase != Phase::Hopping {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn press(way: Way) -> Keys {
    Keys {
        way: Some(way),
        ..Keys::default()
    }
}

#[test]
fn a_press_in_a_frame_with_no_steps_or_two_is_one_hop() {
    let mut shell = ready();
    shell.answer(&press(Way::Left), 0);
    assert_eq!(shell.act().world().hops, 0);
    shell.answer(&Keys::default(), 2);
    assert_eq!(shell.act().world().hops, 1);
    shell.answer(&Keys::default(), 30);
    shell.answer(&press(Way::Right), 2);
    shell.answer(&Keys::default(), 30);
    assert_eq!(shell.act().world().hops, 2);
}

#[test]
fn a_key_held_down_does_not_run_on() {
    let mut shell = ready();
    let first = Keys {
        across: 1.0,
        ..press(Way::Right)
    };
    let held = Keys {
        across: 1.0,
        ..Keys::default()
    };
    shell.answer(&first, 1);
    for _ in 0..120 {
        shell.answer(&held, 1);
    }
    assert_eq!(shell.act().world().hops, 1);
}

#[test]
fn each_way_goes_that_way() {
    for (way, row, across) in [
        (Way::Up, START + 1, 0.0),
        (Way::Down, START, 0.0),
        (Way::Left, START, -COLUMN),
        (Way::Right, START, COLUMN),
    ] {
        let mut shell = ready();
        let x = shell.act().world().kitten.x;
        shell.answer(&press(way), 1);
        let kitten = shell.act().world().kitten;
        assert_eq!((kitten.row, kitten.x), (row, x + across), "{way:?}");
    }
}

#[test]
fn both_endings_can_be_reached() {
    assert_eq!(on("won").showing(), "won");
    assert_eq!(on("lost").showing(), "lost");
}

/// The most corners in a frame of a game that plays itself, looked at now and then.
fn heaviest(skill: u8, seed: u64) -> usize {
    let props = RiverHop::props(true);
    let letters = Lettering::new();
    let audio = &mut Audio::silent();
    let mut game = RiverHop::new(skill, seed, &props);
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
