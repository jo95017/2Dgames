//! Museum Night's screens, worked with the keys. No window is needed.

use macroquad::math::Vec2;
use retro2d::museum_night::{Armour, Bumper, Goose, HALLS, Input, Keeper, PARTS, Phase, World};
use retro2d::museum_night_3_view::{MUSEUM, MuseumNight, Props};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::shared::stage::STEP;

/// The most corners in a frame. A batch holds as many, so this also keeps to two batches.
const MOST: usize = 40_000;

fn on(screen: &str, skill: u8) -> Shell<MuseumNight> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// Nothing pressed.
fn none() -> Keys {
    Keys::default()
}

fn across(way: f32) -> Keys {
    Keys {
        across: way,
        ..none()
    }
}

fn upward(way: f32) -> Keys {
    Keys {
        upward: way,
        ..none()
    }
}

fn space() -> Keys {
    Keys {
        fire: true,
        space: true,
        confirm: true,
        ..none()
    }
}

fn enter() -> Keys {
    Keys {
        enter: true,
        confirm: true,
        ..none()
    }
}

/// A shell in which a hall has opened.
fn playing(skill: u8) -> Shell<MuseumNight> {
    let mut shell = on("play", skill);
    for _ in 0..60 * 5 {
        if shell.act().world().phase == Phase::Playing {
            return shell;
        }
        shell.answer(&none(), 2);
    }
    panic!("the hall never opened");
}

/// A game with nobody about but the player, and one bone left if `last`.
fn quiet(skill: u8, hall: usize, last: bool) -> MuseumNight {
    let mut world = World::in_museum(MUSEUM, skill, 1, hall);
    while world.phase != Phase::Playing {
        world.step(&Input::default(), STEP);
    }
    world.take_events();
    world.armours.clear();
    world.goose = None;
    if last {
        for bone in &mut world.bones[1..] {
            bone.found = true;
        }
    }
    MuseumNight::going_on(world, 1)
}

fn press(game: &mut MuseumNight, keys: &Keys, seconds: f32) {
    for _ in 0..(seconds / STEP).round() as usize {
        game.play(keys, 1, &mut Audio::silent());
    }
}

/// A game in which the last bone of a hall has just been found.
fn finished(skill: u8, hall: usize) -> MuseumNight {
    finished_with(skill, hall, &none())
}

fn finished_with(skill: u8, hall: usize, keys: &Keys) -> MuseumNight {
    let game = quiet(skill, hall, true);
    let mut world = game.world().clone();
    world.keeper = Keeper::new(world.bones[0].at + Vec2::new(0.0, 20.0));
    let mut game = MuseumNight::going_on(world, 1);
    press(&mut game, keys, 0.1);
    assert_eq!(game.world().phase, Phase::Showing, "hall {hall}");
    game
}

// --- keys -----------------------------------------------------------------------------

#[test]
fn left_and_right_walk() {
    let mut shell = playing(1);
    let start = shell.act().world().keeper.at;
    shell.answer(&across(1.0), 40);
    let there = shell.act().world().keeper.at;
    assert!(there.x > start.x + 50.0 && there.y == start.y);
    shell.answer(&across(-1.0), 60);
    assert!(shell.act().world().keeper.at.x < there.x - 50.0);
}

#[test]
fn up_and_down_climb() {
    let mut game = quiet(1, 1, false);
    let ladder = game.world().layout().ladders[0];
    let mut world = game.world().clone();
    let ladder = world
        .layout()
        .ladders
        .iter()
        .copied()
        .find(|it| it.bottom == 680.0)
        .unwrap_or(ladder);
    world.keeper = Keeper::new(Vec2::new(ladder.x, ladder.bottom));
    game = MuseumNight::going_on(world, 1);
    press(&mut game, &none(), 0.1);
    press(&mut game, &upward(1.0), 0.5);
    let high = game.world().keeper.at.y;
    assert!(high < ladder.bottom - 30.0, "{high}");
    assert!(game.world().keeper.is_climbing());
    press(&mut game, &upward(-1.0), 0.2);
    assert!(game.world().keeper.at.y > high + 10.0);
}

#[test]
fn space_jumps_and_enter_does_not() {
    let mut shell = playing(1);
    let start = shell.act().world().keeper.at.y;
    shell.answer(&enter(), 1);
    shell.answer(&none(), 10);
    assert_eq!(shell.act().world().keeper.at.y, start);
    shell.answer(&space(), 1);
    shell.answer(&none(), 10);
    assert!(shell.act().world().keeper.at.y < start - 30.0);
}

#[test]
fn a_tap_in_a_frame_with_no_steps_is_not_lost() {
    let mut shell = playing(1);
    let start = shell.act().world().keeper.at.y;
    shell.answer(&space(), 0);
    shell.answer(&none(), 0);
    assert_eq!(shell.act().world().keeper.at.y, start);
    shell.answer(&none(), 10);
    assert!(shell.act().world().keeper.at.y < start - 30.0);
}

#[test]
fn space_and_enter_go_on_from_a_dinosaur() {
    for keys in [space(), enter()] {
        for steps in [0, 1] {
            let mut game = finished(1, 1);
            press(&mut game, &none(), 30.0);
            assert_eq!(game.world().phase, Phase::Showing, "it waits to be read");
            game.play(&keys, steps, &mut Audio::silent());
            press(&mut game, &none(), 0.1);
            assert_eq!(game.world().hall, 2, "{steps} steps");
        }
    }
}

/// Whoever is still holding the key that they jumped with does not miss the dinosaur.
#[test]
fn a_key_that_is_held_does_not_go_on() {
    let mut game = finished_with(1, 1, &space());
    press(&mut game, &space(), 5.0);
    assert_eq!((game.world().phase, game.world().hall), (Phase::Showing, 1));
}

/// The way on is shown at the lower right, while a key would go there and no longer.
#[test]
fn the_last_dinosaur_asks_for_no_key_once_the_game_is_won() {
    let kit = Kit::new();
    let mut game = finished(1, HALLS);
    press(&mut game, &none(), 2.0);
    assert_eq!(game.world().phase, Phase::Showing);

    let asks = |game: &MuseumNight| {
        let front = Print::new(1.5, |ink| game.draw_front(ink, &kit.letters, &kit.props));
        let corner = front.piece(Vec2::new(1_092.0, 666.0), Vec2::new(82.0, 30.0));
        let paper = corner.colours().next().unwrap();
        corner.colours().any(|colour| colour != paper)
    };
    assert!(asks(&game), "nothing says how to go on");
    game.play(&space(), 1, &mut Audio::silent());
    assert!(game.is_won());
    assert!(!asks(&game), "SPACE does nothing now");
}

// --- whole games ----------------------------------------------------------------------

#[test]
fn the_autopilot_wins_through_the_keys_at_every_skill() {
    std::thread::scope(|scope| {
        for skill in 1..=5 {
            scope.spawn(move || assert_eq!(on("won", skill).showing(), "won", "skill {skill}"));
        }
    });
}

#[test]
fn a_game_can_be_lost_at_every_skill() {
    for skill in 1..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.showing(), "lost", "skill {skill}");
        assert_eq!(shell.act().world().phase, Phase::Over, "skill {skill}");
    }
}

// --- limits ---------------------------------------------------------------------------

struct Kit {
    letters: Lettering,
    props: Props,
}

impl Kit {
    fn new() -> Self {
        Self {
            letters: Lettering::new(),
            props: MuseumNight::props(true),
        }
    }

    /// How many corners a frame of play takes.
    fn corners(&self, game: &MuseumNight) -> usize {
        let scene = Print::new(1.5, |ink| game.draw_scene(ink, &self.letters, &self.props));
        let front = Print::new(1.5, |ink| game.draw_front(ink, &self.letters, &self.props));
        scene.corners() + front.corners()
    }
}

/// Every hall at every skill, played well for its first part.
#[test]
fn no_frame_of_play_is_too_much_for_a_raspberry_pi() {
    let kit = Kit::new();
    for hall in 1..=HALLS {
        for skill in 1..=5 {
            let mut game = MuseumNight::at_hall(skill, 3, hall);
            let mut worst = 0;
            for step in 0..60 * 40 {
                if game.is_finished() || game.world().hall != hall {
                    break;
                }
                if step % 4 == 0 {
                    worst = worst.max(kit.corners(&game));
                }
                let keys = game.autopilot();
                game.play(&keys, 1, &mut Audio::silent());
            }
            println!("hall {hall}, skill {skill}: {worst}");
            assert!(worst <= MOST, "hall {hall}, skill {skill}: {worst}");
        }
    }
}

/// More at once than is ever likely: everybody about, a goose, a bone just found, no other
/// bone found yet, and a bump.
#[test]
fn nor_is_the_busiest_moment_there_could_be() {
    let kit = Kit::new();
    for hall in 1..=HALLS {
        for bumped in [false, true] {
            let mut world = World::in_museum(MUSEUM, 5, 1, hall);
            while world.phase != Phase::Playing {
                world.step(&Input::default(), STEP);
            }
            for armour in &mut world.armours {
                armour.snoring = 0.6;
            }
            world.keeper = Keeper::new(world.bones[4].at + Vec2::new(0.0, 20.0));
            world.goose = Some(Goose::charging(Vec2::new(640.0, 400.0), 1.0, 100.0));
            if bumped {
                let at = world.keeper.at;
                world
                    .armours
                    .push(Armour::new(at, at.x - 9.0, at.x + 9.0, 1.0));
            }
            let mut game = MuseumNight::going_on(world, 1);
            let mut worst = 0;
            for _ in 0..90 {
                game.play(&none(), 1, &mut Audio::silent());
                worst = worst.max(kit.corners(&game));
            }
            println!("hall {hall}, bumped {bumped}: {worst}");
            assert!(worst <= MOST, "hall {hall}: {worst}");
        }
    }
}

#[test]
fn nor_is_the_page_of_a_dinosaur() {
    let kit = Kit::new();
    for hall in 1..=HALLS {
        let mut game = finished(5, hall);
        let mut worst = 0;
        for _ in 0..12 * 20 {
            worst = worst.max(kit.corners(&game));
            press(&mut game, &none(), 0.05);
        }
        println!("dinosaur {hall}: {worst}");
        assert!(worst <= MOST, "dinosaur {hall}: {worst}");
    }
}

/// What the shell adds: its menu and the keys, or its strip for signing. Both were measured
/// with `--stats`, and rounded up.
const MENU: usize = 7_000;
const SIGNING: usize = 3_500;

#[test]
fn nor_is_the_title_or_an_ending() {
    let kit = Kit::new();
    let Kit { letters, props } = &kit;
    let mut titles = 0;
    for k in 0..60 {
        let time = 0.25 * k as f32;
        let title = Print::new(1.5, |ink| {
            MuseumNight::draw_title(ink, letters, props, time)
        });
        titles = titles.max(title.corners());
    }
    println!("title: {titles}");
    assert!(titles + MENU <= MOST, "title: {titles}");
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        let mut worst = 0;
        for k in 0..30 {
            let age = 0.2 * k as f32;
            let end = Print::new(1.5, |ink| shell.act().draw_end(ink, letters, props, age));
            worst = worst.max(end.corners());
        }
        println!("{screen}: {worst}");
        assert!(worst + SIGNING <= MOST, "{screen}: {worst}");
    }
}

#[test]
fn whatever_bumps_her_she_is_drawn_and_wakes_at_the_door() {
    let kit = Kit::new();
    for by in [Bumper::Armour, Bumper::Goose, Bumper::Fall, Bumper::Clock] {
        let game = quiet(5, 1, false);
        let mut world = game.world().clone();
        world.keeper = Keeper::new(Vec2::new(500.0, 520.0));
        let at = world.keeper.at;
        match by {
            Bumper::Armour => world
                .armours
                .push(Armour::new(at, at.x - 9.0, at.x + 9.0, 1.0)),
            Bumper::Goose => world.goose = Some(Goose::charging(at, 1.0, 100.0)),
            Bumper::Fall => {
                // Down two storeys of the Mask Room, where nothing is in the way.
                world = World::in_museum(MUSEUM, 5, 1, 1);
                world.keeper = Keeper::new(Vec2::new(600.0, 180.0));
            }
            Bumper::Clock => world.clock = Some(0.01),
        }
        let mut game = MuseumNight::going_on(world, 1);
        let torches = game.world().torches;
        let mut bumped = false;
        for _ in 0..60 * 5 {
            press(&mut game, &none(), 1.0 / 60.0);
            bumped |= game.world().phase == Phase::Bumped;
            assert!(kit.corners(&game) <= MOST);
            if bumped && game.world().phase == Phase::Playing {
                break;
            }
        }
        assert!(bumped, "{by:?}");
        assert_eq!(game.world().torches, torches - 1, "{by:?}");
        assert_eq!(game.world().keeper.at, game.world().layout().door, "{by:?}");
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/museum_night_3_view/sound.rs")).unwrap();
    // The names are the only texts in that file.
    let mut names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert!(names.len() > 25, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/museum-night-3/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}

/// A person's game never makes the autopilot learn a hall, which would stop it for a moment.
#[test]
fn a_game_that_a_person_plays_is_quick_to_open() {
    let world = World::in_museum(MUSEUM, 3, 1, 3);
    let began = std::time::Instant::now();
    let mut game = MuseumNight::going_on(world, 1);
    press(&mut game, &across(1.0), 1.0);
    let took = began.elapsed().as_secs_f32();
    assert!(took < 0.05, "{took} s");
    assert_eq!(game.world().bones.len(), PARTS.len());
}
