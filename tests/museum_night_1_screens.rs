//! Museum Night's screens, worked with the keys. No window is needed.

use std::collections::BTreeSet;
use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::museum_night::{Footing, Goose, HALLS, Phase, World};
use retro2d::museum_night_1_view::{MuseumNight, Props};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::{Print, hex};
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

/// Corners in a frame of any kind, which is also what fits in two batches with room to spare.
const MOST: usize = 40_000;

const NONE: Keys = Keys {
    across: 0.0,
    upward: 0.0,
    fire: false,
    second: false,
    way: None,
    up: false,
    down: false,
    left: false,
    right: false,
    space: false,
    confirm: false,
    enter: false,
    back: false,
    escape: false,
    backspace: false,
    pause: false,
    mute: false,
    full_screen: false,
    fresh: false,
    letter: None,
    digit: None,
    text: [None; 4],
    pointer: Vec2::ZERO,
    click: false,
    button: false,
};
const RIGHT: Keys = Keys {
    across: 1.0,
    ..NONE
};
const LEFT: Keys = Keys {
    across: -1.0,
    ..NONE
};
const UP: Keys = Keys {
    upward: 1.0,
    ..NONE
};
const DOWN: Keys = Keys {
    upward: -1.0,
    ..NONE
};
const JUMP: Keys = Keys { fire: true, ..NONE };
const ENTER: Keys = Keys {
    enter: true,
    confirm: true,
    ..NONE
};

fn on(screen: &str, skill: u8) -> Shell<MuseumNight> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A hall in which play has begun.
fn under_way(level: u8, hall: usize) -> World {
    let mut world = World::at_hall(level, 3, hall);
    while world.phase == Phase::Arriving {
        world.step(&Default::default(), 1.0 / 60.0);
    }
    world
}

fn play(game: &mut MuseumNight, keys: &Keys, steps: u32) {
    game.play(keys, steps, &mut Audio::silent());
}

/// A hall with every bone found but the first, which the guard is standing on.
fn nearly_done(level: u8, hall: usize) -> MuseumNight {
    let mut world = under_way(level, hall);
    for bone in &mut world.bones[1..] {
        bone.found = true;
    }
    world.armours.clear();
    world.keeper.at = world.bones[0].at + vec2(0.0, 20.0);
    MuseumNight::going_on(world, 1)
}

#[test]
fn the_keys_walk_climb_and_jump() {
    let mut game = MuseumNight::going_on(under_way(1, 1), 1);
    let door = game.world().keeper.at;
    play(&mut game, &RIGHT, 40);
    assert!(game.world().keeper.at.x > door.x + 80.0);
    play(&mut game, &LEFT, 20);
    assert_eq!(game.world().keeper.facing, -1.0);

    let ladder = game.world().layout().ladders.iter();
    let ladder = *ladder.max_by(|a, b| a.bottom.total_cmp(&b.bottom)).unwrap();
    let mut world = game.world().clone();
    world.keeper.at = vec2(ladder.x, ladder.bottom);
    let mut game = MuseumNight::going_on(world, 1);
    play(&mut game, &UP, 40);
    assert_eq!(game.world().keeper.footing, Footing::Ladder);
    let high = game.world().keeper.at.y;
    assert!(high < ladder.bottom - 60.0);
    play(&mut game, &DOWN, 20);
    assert!(game.world().keeper.at.y > high + 30.0);

    let mut game = MuseumNight::going_on(under_way(1, 1), 1);
    play(&mut game, &JUMP, 10);
    assert_eq!(game.world().keeper.footing, Footing::Air);
    assert!(game.world().keeper.at.y < door.y - 40.0);
}

#[test]
fn a_tap_in_a_frame_with_no_steps_still_jumps_once() {
    let mut game = MuseumNight::going_on(under_way(1, 1), 1);
    let floor = game.world().keeper.at.y;
    play(&mut game, &JUMP, 0);
    play(&mut game, &NONE, 0);
    assert_eq!(game.world().keeper.at.y, floor);
    play(&mut game, &NONE, 10);
    assert!(game.world().keeper.at.y < floor - 40.0);
    play(&mut game, &NONE, 120);
    assert_eq!(game.world().keeper.at.y, floor, "it jumped again");
}

#[test]
fn space_or_enter_goes_on_from_a_dinosaur_and_enter_does_not_jump() {
    for key in [JUMP, ENTER] {
        for steps in [0, 1] {
            let mut game = nearly_done(1, 1);
            play(&mut game, &NONE, 2);
            assert_eq!(game.world().phase, Phase::Showing);
            play(&mut game, &NONE, 60 * 20);
            assert_eq!(game.world().phase, Phase::Showing, "it left by itself");
            play(&mut game, &key, steps);
            play(&mut game, &NONE, 1);
            assert_eq!(game.world().hall, 2, "{steps} steps");
        }
    }
    let mut game = MuseumNight::going_on(under_way(1, 1), 1);
    play(&mut game, &ENTER, 5);
    assert!(game.world().keeper.is_standing());
}

#[test]
fn the_autopilot_wins_through_the_keys_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
    }
}

#[test]
fn a_game_can_be_lost_at_every_skill() {
    for skill in 1..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.showing(), "lost", "skill {skill}");
        assert_eq!(shell.act().world().phase, Phase::Over, "skill {skill}");
    }
}

/// How many corners a frame of play takes, without a window.
fn corners(game: &MuseumNight, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

#[test]
fn no_hall_is_too_much_for_a_raspberry_pi_at_any_skill() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    for hall in 1..=HALLS {
        for level in 1..=5 {
            let mut worst = 0;
            // As it is played, and then with everything going on at once.
            let mut game = MuseumNight::going_on(World::at_hall(level, 3, hall), 3);
            for step in 0..60 * 25 {
                if step % 7 == 0 {
                    worst = worst.max(corners(&game, &letters, &props));
                }
                let keys = game.autopilot();
                play(&mut game, &keys, 1);
            }
            let mut world = under_way(level, hall);
            for armour in &mut world.armours {
                armour.snoring = 5.0;
            }
            let (left, right) = (vec2(-40.0, 680.0), vec2(620.0, 680.0));
            world.goose = Some(Goose {
                honking: 1.2,
                ..Goose::charging(left, 1.0, 200.0)
            });
            world.keeper.at = right;
            if let Some(armour) = world.armours.first_mut() {
                armour.at = right;
            }
            world.keeper.safe = 0.0;
            let mut game = MuseumNight::going_on(world, 1);
            for _ in 0..90 {
                play(&mut game, &NONE, 1);
                worst = worst.max(corners(&game, &letters, &props));
            }
            println!("hall {hall}, skill {level}: {worst}");
            assert!(worst <= MOST, "hall {hall}, skill {level}: {worst}");
        }
    }
}

#[test]
fn nor_is_the_page_of_any_dinosaur() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    for hall in 1..=HALLS {
        let mut game = nearly_done(5, hall);
        let mut worst = 0;
        for step in 0..60 * 5 {
            play(&mut game, &NONE, 1);
            if step % 2 == 0 {
                worst = worst.max(corners(&game, &letters, &props));
            }
        }
        assert_eq!(game.world().phase, Phase::Showing);
        println!("{}: {worst}", game.world().dinosaur().name);
        assert!(worst <= MOST, "{}: {worst}", game.world().dinosaur().name);
    }
}

#[test]
fn nor_is_the_title_or_an_ending_or_the_icon() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    // The shell adds its menu, or the strip for signing, to these.
    const SHELL: usize = 4_000;
    let mut worst = 0;
    for k in 0..40 {
        let time = 0.2 * k as f32;
        let title = Print::new(1.5, |ink| {
            MuseumNight::draw_title(ink, &letters, &props, time);
        });
        worst = worst.max(title.corners());
    }
    println!("title: {worst}");
    assert!(worst + SHELL <= MOST, "title: {worst}");
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        let mut worst = 0;
        for k in 0..30 {
            let end = Print::new(1.5, |ink| {
                let act = shell.act();
                act.draw_end(ink, &letters, &props, 0.2 * k as f32);
            });
            worst = worst.max(end.corners());
        }
        println!("{screen}: {worst}");
        assert!(worst + SHELL <= MOST, "{screen}: {worst}");
    }
    let icon = Print::new(1.5, |ink| MuseumNight::draw_icon(ink, &letters, &props));
    assert!(icon.corners() <= MOST, "icon: {}", icon.corners());
}

#[test]
fn whatever_bumps_the_guard_can_be_drawn_until_the_guard_is_back() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    for which in 0..4 {
        let mut world = under_way(5, 1);
        world.keeper.safe = 0.0;
        world.keeper.at = vec2(400.0, 680.0);
        match which {
            0 => world.armours[0].at = world.keeper.at,
            1 => world.goose = Some(Goose::charging(vec2(430.0, 680.0), -1.0, 200.0)),
            2 => {
                world.keeper = retro2d::museum_night::Keeper::new(vec2(400.0, 160.0));
                world.keeper.velocity = vec2(0.0, 1.0);
            }
            _ => world.clock = Some(0.02),
        }
        if which != 0 {
            world.armours.clear();
        }
        let torches = world.torches;
        world.take_events();
        let mut game = MuseumNight::going_on(world, 1);
        let mut bumped = false;
        for _ in 0..60 * 4 {
            play(&mut game, &NONE, 1);
            corners(&game, &letters, &props);
            bumped |= game.world().phase == Phase::Bumped;
        }
        // A fall in this hall is only to the next floor, and does no harm.
        assert_eq!(bumped, which != 2, "{which}");
        assert_eq!(game.world().torches, torches - u32::from(bumped));
        assert_eq!(game.world().phase, Phase::Playing);
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file_and_no_file_is_left_over() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/museum_night_1_view/sound.rs")).unwrap();
    // Whatever is in quotation marks there is the name of a sound.
    let mut names: BTreeSet<String> = code.split('"').skip(1).step_by(2).map(Into::into).collect();
    assert_eq!(names.len(), 18, "{names:?}");
    let shell = ["music_title", "music_play", "jingle_win", "jingle_lose"];
    names.extend(shell.map(Into::into));
    names.extend(["ui_move", "ui_select"].map(Into::into));
    let files: BTreeSet<String> = std::fs::read_dir(root.join("assets/museum-night-1/audio"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, files);
}

/// Corners drawn by a finished game's last page before the key that goes on, and just after.
#[test]
fn the_last_dinosaur_stays_built_when_the_game_is_won() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    let audio = &mut Audio::silent();
    let mut world = World::in_museum(1, 1, 1, HALLS);
    while world.phase == Phase::Arriving {
        world.step(&retro2d::museum_night::Input::default(), 1.0 / 60.0);
    }
    for bone in &mut world.bones {
        bone.found = true;
    }
    let mut game = MuseumNight::going_on(world, 1);
    game.play(&NONE, 300, audio);
    let draw = |game: &MuseumNight| {
        let scene = Print::new(1.5, |ink| game.draw_scene(ink, &letters, &props));
        let front = Print::new(1.5, |ink| game.draw_front(ink, &letters, &props));
        scene.corners() + front.corners()
    };
    let before = draw(&game);
    game.play(&Keys { fire: true, ..NONE }, 3, audio);
    assert!(game.is_won());
    let after = draw(&game);
    assert!(after as f32 > before as f32 * 0.9, "{before}, then {after}");
}

/// The way on is shown at the lower right, while a key would go there and no longer.
#[test]
fn the_last_dinosaur_asks_for_no_key_once_the_game_is_won() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    let mut game = nearly_done(1, HALLS);
    play(&mut game, &NONE, 300);
    assert_eq!(game.world().phase, Phase::Showing);

    // It blinks, so a whole second is looked at.
    let asks = |game: &mut MuseumNight| {
        (0..60).any(|_| {
            play(game, &NONE, 1);
            let scene = Print::new(1.5, |ink| game.draw_scene(ink, &letters, &props));
            let corner = scene.piece(vec2(1_180.0, 625.0), vec2(90.0, 45.0));
            corner.colours().any(|colour| colour == hex(0xffc848))
        })
    };
    assert!(asks(&mut game), "nothing says how to go on");
    play(&mut game, &JUMP, 1);
    assert!(game.is_won());
    assert!(!asks(&mut game), "SPACE does nothing now");
}
