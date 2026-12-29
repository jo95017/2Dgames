//! Clean Plate's screens, worked with the keys a player presses. No window is needed.

use retro2d::clean_plate::{Phase, World};
use retro2d::clean_plate_view::CleanPlate;
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::keys::Keys;
use retro2d::shared::options::Options;

fn shell(screen: &str, skill: u8) -> Shell<CleanPlate> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

fn world(shell: &Shell<CleanPlate>) -> &World {
    shell.act().world()
}

fn enter() -> Keys {
    Keys {
        confirm: true,
        enter: true,
        ..Keys::default()
    }
}

/// Space as it is read on the frame it goes down.
fn tap() -> Keys {
    Keys {
        fire: true,
        space: true,
        confirm: true,
        ..Keys::default()
    }
}

#[test]
fn the_title_starts_a_dinner_at_the_chosen_skill() {
    let mut shell = shell("title", 1);
    let down = Keys {
        down: true,
        ..Keys::default()
    };
    let right = Keys {
        right: true,
        ..Keys::default()
    };
    let up = Keys {
        up: true,
        ..Keys::default()
    };
    for keys in [down, right, right, up, enter()] {
        shell.answer(&keys, 1);
    }
    assert_eq!(shell.showing(), "play");
    assert_eq!(world(&shell).skill.level, 3);
    assert_eq!(world(&shell).phase, Phase::Ready);
}

#[test]
fn a_tap_between_steps_is_kept_and_fires_one_bin() {
    for skill in [1, 5] {
        let mut shell = shell("play", skill);
        shell.answer(&tap(), 0);
        assert!(world(&shell).bins.is_empty());
        shell.answer(&Keys::default(), 1);
        assert_eq!(world(&shell).bins.len(), 1, "skill {skill}");
        shell.answer(&Keys::default(), 30);
        assert_eq!(world(&shell).bins.len(), 1, "skill {skill}");
    }
}

#[test]
fn a_tap_with_two_steps_fires_one_bin() {
    for skill in [1, 5] {
        let mut shell = shell("play", skill);
        shell.answer(&tap(), 2);
        shell.answer(&Keys::default(), 30);
        assert_eq!(world(&shell).bins.len(), 1, "skill {skill}");
    }
}

#[test]
fn the_arrows_move_the_plate() {
    let mut shell = shell("play", 1);
    let from = world(&shell).plate.pos;
    let keys = Keys {
        across: -1.0,
        upward: 1.0,
        ..Keys::default()
    };
    shell.answer(&keys, 20);
    let to = world(&shell).plate.pos;
    assert!(to.x < from.x - 60.0 && to.y < from.y - 40.0);
}

#[test]
fn a_pause_holds_everything_still() {
    let mut shell = shell("play", 1);
    shell.answer(&Keys::default(), 30);
    let pause = Keys {
        pause: true,
        ..Keys::default()
    };
    shell.answer(&pause, 1);
    assert_eq!(shell.showing(), "pause");
    let time = world(&shell).time;
    shell.answer(&Keys::default(), 60);
    assert_eq!(world(&shell).time, time);
    shell.answer(&pause, 1);
    shell.answer(&Keys::default(), 5);
    assert!(world(&shell).time > time);
}

#[test]
fn both_endings_can_be_reached_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(shell("won", skill).showing(), "won", "skill {skill}");
        assert_eq!(shell("lost", skill).showing(), "lost", "skill {skill}");
    }
}

#[test]
fn every_sound_the_game_asks_for_is_in_its_folder() {
    let folder = retro2d::shared::assets_dir(CleanPlate::FOLDER).join("audio");
    let source = include_str!("../src/clean_plate_view/sound.rs");
    let asked = source
        .split("audio.play(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next());
    let shell = [
        "music_title",
        "music_play",
        "jingle_win",
        "jingle_lose",
        "ui_move",
        "ui_select",
    ];
    for name in asked.chain(shell) {
        let file = folder.join(format!("{name}.ogg"));
        assert!(file.is_file(), "{} is missing", file.display());
    }
}
