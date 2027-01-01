//! Museum Night's screens, worked with the keys. No window is needed.

use macroquad::math::Vec2;
use retro2d::museum_night::{
    Bumper, Goose, HALLS, Input, Keeper, Phase, WIDTH, World, autopilot::Player,
};
use retro2d::museum_night_2_view::{MuseumNight, Props};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

/// Corners that reach the GPU in one batch, less a few for the one that is cut off.
const LIMIT: usize = 39_500;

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

const JUMP: Keys = Keys { fire: true, ..NONE };
const ENTER: Keys = Keys {
    enter: true,
    confirm: true,
    ..NONE
};
const RIGHT: Keys = Keys {
    across: 1.0,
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

/// A game in which the player can move.
fn started(skill: u8) -> Shell<MuseumNight> {
    let mut shell = on("play", skill);
    shell.answer(&NONE, 120);
    assert_eq!(shell.act().world().phase, Phase::Playing);
    shell
}

/// Any hall with every bone found, on the page of its dinosaur.
fn finished(skill: u8, hall: usize) -> World {
    let mut world = World::in_museum(2, skill, 1, hall);
    for _ in 0..120 {
        world.step(&Input::default(), 1.0 / 60.0);
    }
    for bone in &mut world.bones {
        bone.found = true;
    }
    world.step(&Input::default(), 1.0 / 60.0);
    assert_eq!(world.phase, Phase::Showing);
    world
}

#[test]
fn the_keys_walk_and_climb_and_jump() {
    let mut shell = started(1);
    let door = shell.act().world().keeper.at;
    shell.answer(&RIGHT, 30);
    let walked = shell.act().world().keeper.at;
    assert!(walked.x > door.x + 40.0 && walked.y == door.y);
    let left = Keys {
        across: -1.0,
        ..NONE
    };
    shell.answer(&left, 15);
    assert!(shell.act().world().keeper.at.x < walked.x);

    // To the ladder, and up it, and down again.
    let ladder = shell.act().world().layout().ladders.iter();
    let x = ladder
        .filter(|it| it.bottom == door.y)
        .map(|it| it.x)
        .fold(WIDTH, f32::min);
    while shell.act().world().keeper.at.x < x - 4.0 {
        shell.answer(&RIGHT, 1);
    }
    let up = Keys {
        upward: 1.0,
        ..NONE
    };
    shell.answer(&up, 40);
    let high = shell.act().world().keeper.at.y;
    assert!(high < door.y - 50.0);
    let down = Keys {
        upward: -1.0,
        ..NONE
    };
    shell.answer(&down, 20);
    assert!(shell.act().world().keeper.at.y > high + 20.0);

    let mut shell = started(1);
    shell.answer(&JUMP, 12);
    assert!(shell.act().world().keeper.at.y < door.y - 50.0);
}

#[test]
fn a_tap_in_a_frame_with_no_steps_is_not_lost() {
    let mut shell = started(1);
    let door = shell.act().world().keeper.at;
    shell.answer(&JUMP, 0);
    shell.answer(&NONE, 0);
    assert_eq!(shell.act().world().keeper.at, door);
    shell.answer(&NONE, 12);
    assert!(shell.act().world().keeper.at.y < door.y - 40.0);
    // And it is one jump only.
    shell.answer(&NONE, 90);
    assert_eq!(shell.act().world().keeper.at, door);
}

#[test]
fn space_and_enter_both_go_on_from_a_dinosaur() {
    for key in [JUMP, ENTER] {
        for steps in [0, 1] {
            let mut game = MuseumNight::going_on(finished(1, 1), 1);
            let audio = &mut Audio::silent();
            game.play(&key, 1, audio);
            assert_eq!(game.world().phase, Phase::Showing, "too soon");
            game.play(&NONE, 90, audio);
            assert_eq!(game.world().hall, 1, "it waits for a key");
            game.play(&key, steps, audio);
            game.play(&NONE, 1, audio);
            assert_eq!(game.world().hall, 2);
        }
    }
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

/// The start of every hall at every skill, with every bone there and a goose on its way, and
/// then a game played by somebody who often gets it wrong.
#[test]
fn no_hall_is_too_much_for_a_raspberry_pi() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    let mut heavy = Vec::new();
    for hall in 1..=HALLS {
        let mut worst = (0, 0, Phase::Arriving, 0.0);
        for skill in 1..=5 {
            let mut world = World::in_museum(2, skill, 1, hall);
            let mut player = Player::clumsy(3);
            for _ in 0..100 {
                world.step(&Input::default(), 1.0 / 60.0);
            }
            if skill >= 4 {
                let at = Vec2::new(300.0, 360.0);
                world.goose = Some(Goose {
                    honking: 1.4,
                    ..Goose::charging(at, 1.0, 170.0)
                });
            }
            let mut game = MuseumNight::going_on(world, 1);
            let audio = &mut Audio::silent();
            for step in 0..60 * 40 {
                if game.is_finished() || game.world().hall > hall {
                    break;
                }
                if step % 10 == 0 {
                    let count = corners(&game, &letters, &props);
                    if count > worst.0 {
                        worst = (count, skill, game.world().phase, game.world().phase_time);
                    }
                }
                let input = player.decide(game.world());
                let keys = Keys {
                    across: input.across,
                    upward: input.climb,
                    fire: input.jump,
                    ..NONE
                };
                game.play(&keys, 1, audio);
            }
        }
        println!("hall {hall}: {worst:?}");
        // A pause is drawn over the hall, and adds about 1,500.
        if worst.0 > LIMIT - 2_500 {
            heavy.push(hall);
        }
    }
    assert!(heavy.is_empty(), "halls {heavy:?}");
}

#[test]
fn nor_is_any_dinosaur() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    for hall in 1..=HALLS {
        let mut game = MuseumNight::going_on(finished(5, hall), 1);
        let mut worst = 0;
        for _ in 0..80 {
            worst = worst.max(corners(&game, &letters, &props));
            game.play(&NONE, 3, &mut Audio::silent());
        }
        println!("dinosaur {hall}: {worst}");
        assert!(worst <= LIMIT, "dinosaur {hall}: {worst}");
    }
}

#[test]
fn nor_is_the_title_or_an_ending() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    // The shell adds its menu and its keys to the title, and to an ending
    // its strip: about 7,000 and 3,000 corners, by `--stats`.
    let (menu, strip) = (7_500, 4_000);
    let mut worst = 0;
    for k in 0..80 {
        let title = Print::new(1.5, |ink| {
            MuseumNight::draw_title(ink, &letters, &props, 0.2 * k as f32);
        });
        worst = worst.max(title.corners());
    }
    println!("title: {worst}");
    assert!(worst <= LIMIT - menu, "title: {worst}");
    for screen in ["won", "lost"] {
        let shell = on(screen, 5);
        let mut worst = 0;
        for k in 0..30 {
            let end = Print::new(1.5, |ink| {
                shell.act().draw_end(ink, &letters, &props, 0.2 * k as f32);
            });
            worst = worst.max(end.corners());
        }
        println!("{screen}: {worst}");
        assert!(worst <= LIMIT - strip, "{screen}: {worst}");
    }
}

/// Everything that can cost a torch, from the bump until the player is up again.
#[test]
fn every_kind_of_bump_is_drawn() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    for by in [Bumper::Armour, Bumper::Goose, Bumper::Fall, Bumper::Clock] {
        let mut world = World::in_museum(2, 5, 1, 6);
        for _ in 0..120 {
            world.step(&Input::default(), 1.0 / 60.0);
        }
        world.keeper.safe = 0.0;
        match by {
            Bumper::Armour => world.keeper = Keeper::new(world.armours[0].at),
            Bumper::Goose => {
                world.goose = Some(Goose::charging(world.keeper.at, 1.0, 170.0));
            }
            // From the roof, past the highest floor.
            Bumper::Fall => world.keeper = Keeper::new(Vec2::new(540.0, 50.0)),
            Bumper::Clock => world.clock = Some(0.01),
        }
        let torches = world.torches;
        let mut game = MuseumNight::going_on(world, 1);
        let mut bumped = false;
        for _ in 0..60 * 5 {
            let count = corners(&game, &letters, &props);
            assert!(count <= LIMIT, "{by:?}: {count}");
            game.play(&NONE, 1, &mut Audio::silent());
            bumped |= game.world().phase == Phase::Bumped;
        }
        assert!(bumped, "{by:?}");
        assert_eq!(game.world().torches, torches - 1, "{by:?}");
        assert_eq!(game.world().phase, Phase::Playing, "{by:?}");
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/museum_night_2_view/sound.rs")).unwrap();
    // Nothing but the names of sounds is in quotation marks there.
    let mut names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert_eq!(names.len(), 19, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/museum-night-2/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}

/// Corners drawn by a finished game's last page before the key that goes on, and just after.
#[test]
fn the_last_dinosaur_stays_built_when_the_game_is_won() {
    let props = MuseumNight::props(true);
    let letters = Lettering::new();
    let audio = &mut Audio::silent();
    let mut world = World::in_museum(2, 1, 1, HALLS);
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

#[test]
fn enter_does_not_jump() {
    let mut game = MuseumNight::new(1, 1, &MuseumNight::props(true));
    let audio = &mut Audio::silent();
    game.play(&NONE, 120, audio);
    let floor = game.world().keeper.at.y;
    let enter = Keys {
        enter: true,
        confirm: true,
        ..NONE
    };
    game.play(&enter, 6, audio);
    assert_eq!(game.world().keeper.at.y, floor);
    game.play(&JUMP, 6, audio);
    assert_ne!(game.world().keeper.at.y, floor);
}
