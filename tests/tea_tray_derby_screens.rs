//! Tea Tray Derby's screens, worked with the keys. No window is needed.

use std::path::Path;

use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::shared::stage::{HEIGHT, WIDTH};
use retro2d::tea_tray_derby::{Event, Phase, RUNS, World};
use retro2d::tea_tray_derby_view::{AHEAD, MOUNTAINS, TeaTrayDerby, View};

fn on(screen: &str, skill: u8) -> Shell<TeaTrayDerby> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game in which everyone is off.
fn racing(skill: u8) -> Shell<TeaTrayDerby> {
    let mut shell = on("play", skill);
    while shell.act().world().phase != Phase::Racing {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn hold(across: f32, upward: f32) -> Keys {
    Keys {
        across,
        upward,
        ..Keys::default()
    }
}

/// Where the player is after holding keys for a second, with the others out of the way.
fn after(keys: &Keys) -> (f32, f32) {
    let mut shell = racing(1);
    for _ in 0..120 {
        shell.answer(&hold(0.0, -1.0), 1);
    }
    for _ in 0..60 {
        shell.answer(keys, 1);
    }
    let player = &shell.act().world().player;
    (player.x, player.along)
}

#[test]
fn the_keys_steer_hurry_and_brake() {
    let (x, along) = after(&hold(0.0, 0.0));
    println!(
        "{x} {:?} {:?}",
        after(&hold(-1.0, 0.0)),
        after(&hold(1.0, 0.0))
    );
    assert!(after(&hold(-1.0, 0.0)).0 < x - 25.0);
    assert!(after(&hold(1.0, 0.0)).0 > x + 25.0);
    assert!(after(&hold(0.0, 1.0)).1 > along);
    assert!(after(&hold(0.0, -1.0)).1 < along);
}

/// The way down the picture is the way down the mountain, and left on one is left on the
/// other.
#[test]
fn the_picture_is_the_right_way_round() {
    let world = World::new(1, 1);
    let view = View::new(&world.course, 500.0);
    let here = view.at(640.0, 500.0);
    assert!(view.at(700.0, 500.0).x > here.x);
    assert!(view.at(640.0, 600.0).y > here.y);
}

#[test]
fn the_way_ahead_is_always_in_the_picture() {
    const { assert!(AHEAD >= 620.0) };
    for skill in 1..=5 {
        for seed in 1..=6 {
            for run in 1..=RUNS {
                let course = World::at_run(skill, seed, run).course;
                let mut along = 0.0;
                while along < course.length {
                    let view = View::new(&course, along);
                    assert!(view.at(0.0, along + 620.0).y <= HEIGHT);
                    for ahead in (0..=620).step_by(62) {
                        let place = along + ahead as f32;
                        let (left, right) = course.edges(place);
                        // With some of the deep snow on each side.
                        let (a, b) = (
                            view.at(left - 40.0, place).x,
                            view.at(right + 40.0, place).x,
                        );
                        let name =
                            format!("skill {skill}, seed {seed}, run {run}, {along} + {ahead}");
                        assert!(a > 0.0 && b < WIDTH, "{name}: {a} to {b}");
                    }
                    along += 50.0;
                }
            }
        }
    }
}

/// The picture glides: what stands on the snow never jumps from one step to the next.
#[test]
fn the_picture_never_jumps_within_a_run() {
    let mut shell = on("play", 5);
    let mut last: Option<(usize, macroquad::math::Vec2)> = None;
    for _ in 0..60 * 90 {
        let keys = shell.act().autopilot();
        shell.answer(&keys, 1);
        let world = shell.act().world();
        // A new run begins behind closed curtains.
        let fresh = world.phase == Phase::Ready && world.phase_time < 0.1;
        let post = View::new(&world.course, world.player.along).at(640.0, 1_000.0);
        if let Some((number, before)) = last
            && number == world.number
            && !fresh
        {
            assert!((post - before).length() < 9.0, "{:?}", world.phase);
        }
        last = Some((world.number, post));
    }
    assert!(shell.act().world().number > 1);
}

#[test]
fn the_autopilot_wins_through_the_keys() {
    for skill in 1..=3 {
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

/// How many corners a frame of play takes.
fn corners(game: &TeaTrayDerby, letters: &Lettering) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, &()));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, &()));
    scene.corners() + front.corners()
}

/// The most in any frame of one run, looked at now and then.
fn heaviest(skill: u8, seed: u64, run: usize, press: fn(&TeaTrayDerby, usize) -> Keys) -> usize {
    let letters = Lettering::new();
    let mut game = TeaTrayDerby::at_run(skill, seed, run);
    let mut most = 0;
    for step in 0..60 * 75 {
        let world = game.world();
        if world.number != run || game.is_finished() {
            break;
        }
        let keys = press(&game, step);
        game.play(&keys, 1, &mut Audio::silent());
        if step % 9 == 0 {
            most = most.max(corners(&game, &letters));
        }
    }
    most
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    // One that goes well, and one that goes from side to side and into everything.
    let wild = |_: &TeaTrayDerby, step: usize| {
        let across = if (step / 70).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        hold(across, 1.0)
    };
    let mut top = 0;
    for skill in [1, 2, 3, 4, 5] {
        for run in 1..=RUNS {
            for seed in 1..=3 {
                let most = heaviest(skill, seed, run, |game, _| game.autopilot())
                    .max(heaviest(skill, seed, run, wild));
                assert!(
                    most <= 40_000,
                    "skill {skill}, seed {seed}, run {run}: {most}"
                );
                top = top.max(most);
            }
        }
    }
    println!("at most {top} corners");
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_or_an_ending() {
    let letters = Lettering::new();
    for k in 0..40 {
        let time = 0.3 * k as f32;
        let title = Print::new(1.5, |ink| {
            TeaTrayDerby::draw_title(ink, &letters, &(), time)
        });
        assert!(title.corners() <= 36_000, "title: {}", title.corners());
    }
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        for k in 0..30 {
            let age = 0.3 * k as f32;
            let end = Print::new(1.5, |ink| shell.act().draw_end(ink, &letters, &(), age));
            assert!(end.corners() <= 36_000, "{screen}: {}", end.corners());
        }
    }
}

#[test]
fn eight_mountains_are_printed_in_colours_of_their_own() {
    for (k, one) in MOUNTAINS.iter().enumerate() {
        for other in &MOUNTAINS[..k] {
            assert_ne!(one.name, other.name);
            let (a, b) = (one.bands[1], other.bands[1]);
            let apart = (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs();
            assert!(apart > 0.2, "{} and {}: {apart}", one.name, other.name);
        }
    }
}

/// Everything that the rules can tell of happens somewhere, and is drawn and heard.
#[test]
fn nothing_that_happens_upsets_the_picture() {
    let letters = Lettering::new();
    let mut world = World::new(5, 2);
    let mut seen = [false; 4];
    let mut game = TeaTrayDerby::at_run(5, 2, 1);
    for step in 0..60 * 60 {
        let across = if (step / 50) % 2 == 0 { 1.0 } else { -1.0 };
        game.play(&hold(across, 1.0), 1, &mut Audio::silent());
        let input = retro2d::tea_tray_derby::Input {
            across,
            upward: 1.0,
        };
        world.step(&input, 1.0 / 60.0);
        for event in world.take_events() {
            match event {
                Event::Tumbled { who: None, .. } => seen[0] = true,
                Event::IntoDeepSnow => seen[1] = true,
                Event::OvertakenBy { .. } => seen[2] = true,
                Event::FellShort => seen[3] = true,
                _ => {}
            }
        }
        if step % 7 == 0 {
            assert!(corners(&game, &letters) > 5_000);
        }
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/tea_tray_derby_view/sound.rs")).unwrap();
    let mut names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert!(names.len() > 20, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/tea-tray-derby/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
