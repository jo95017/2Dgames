//! Moon Cheese's screens, worked with the keys. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::moon_cheese::{Cat, Crumb, HEIGHT, Lump, PATCHES, Phase, Size, WIDTH, Wool, World};
use retro2d::moon_cheese_view::{MoonCheese, Props};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

fn on(screen: &str, skill: u8) -> Shell<MoonCheese> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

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

const FIRE: Keys = Keys { fire: true, ..NONE };

#[test]
fn left_and_right_turn_and_only_up_thrusts() {
    let mut shell = on("play", 3);
    let turned = |shell: &Shell<MoonCheese>| shell.act().world().rocket.nose().x;
    let right = Keys {
        across: 1.0,
        ..NONE
    };
    shell.answer(&right, 10);
    assert!(turned(&shell) > 0.3);
    let left = Keys {
        across: -1.0,
        ..NONE
    };
    shell.answer(&left, 20);
    assert!(turned(&shell) < -0.3);

    let down = Keys {
        upward: -1.0,
        ..NONE
    };
    shell.answer(&down, 10);
    assert_eq!(shell.act().world().rocket.velocity, Vec2::ZERO);
    let up = Keys {
        upward: 1.0,
        ..NONE
    };
    shell.answer(&up, 10);
    let rocket = &shell.act().world().rocket;
    assert!(rocket.velocity.dot(rocket.nose()) > 20.0);
}

#[test]
fn space_fires_and_goes_on_firing_while_it_is_held() {
    let mut shell = on("play", 1);
    shell.answer(&FIRE, 1);
    assert_eq!(shell.act().world().crackers.len(), 1);
    shell.answer(&FIRE, 30);
    assert!(shell.act().world().crackers.len() >= 3);
}

#[test]
fn a_tap_in_a_frame_with_no_steps_fires_once() {
    let mut shell = on("play", 1);
    shell.answer(&FIRE, 0);
    shell.answer(&NONE, 0);
    assert_eq!(shell.act().world().crackers.len(), 0);
    shell.answer(&NONE, 40);
    assert_eq!(shell.act().world().crackers.len(), 1);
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
fn corners(game: &MoonCheese, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

/// The hardest skill in each patch: once flown well, and once by somebody who sprays crackers
/// at everything and scoops up nothing, which fills the sky.
#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let props = MoonCheese::props(true);
    let letters = Lettering::new();
    for patch in 1..=PATCHES {
        let mut worst = (0, String::new());
        for sprays in [false, true] {
            let mut game = MoonCheese::at_patch(5, 3, patch);
            for step in 0..60 * 60 {
                let world = game.world();
                if game.is_finished() || world.patch > patch {
                    break;
                }
                let count = if step % 3 == 0 {
                    corners(&game, &letters, &props)
                } else {
                    0
                };
                if count > worst.0 {
                    let seen = format!(
                        "{} lumps, {} crumbs, cat {}, {:?}",
                        world.lumps.len(),
                        world.crumbs.len(),
                        world.cat.is_some(),
                        world.phase
                    );
                    worst = (count, seen);
                }
                let keys = if sprays {
                    Keys {
                        across: 0.3,
                        ..FIRE
                    }
                } else {
                    game.autopilot()
                };
                game.play(&keys, 1, &mut Audio::silent());
            }
        }
        println!("patch {patch}: {worst:?}");
        // The most that the rules allow is well over what these games came to.
        assert!(worst.0 <= 33_000, "patch {patch}: {worst:?}");
    }
}

/// More than the rules are ever likely to come to: every lump on an edge, and crumbs everywhere.
#[test]
fn nor_is_the_fullest_sky_there_could_be() {
    let props = MoonCheese::props(true);
    let letters = Lettering::new();
    for patch in 1..=PATCHES {
        for (count, size, crumbs) in [
            (9, Size::Big, 0),
            (18, Size::Middling, 20),
            (36, Size::Small, 60),
        ] {
            let mut world = World::at_patch(5, 1, patch);
            let along = |k: usize| (k as f32 + 0.5) / count as f32;
            world.lumps = (0..count)
                .map(|k| Lump {
                    at: vec2(
                        WIDTH * along(k),
                        if k % 2 == 0 { 2.0 } else { HEIGHT / 2.0 },
                    ),
                    velocity: Vec2::ZERO,
                    size,
                    angle: k as f32,
                    spin: 0.0,
                    id: k as u32 + 1,
                })
                .collect();
            world.crumbs = (0..crumbs)
                .map(|k| Crumb {
                    at: vec2(20.0 + 20.0 * k as f32, 500.0),
                    velocity: Vec2::ZERO,
                    left: 5.0,
                })
                .collect();
            world.cat = Some(Cat::new(vec2(400.0, 300.0), Vec2::X));
            world.wools = (0..3)
                .map(|k| Wool {
                    at: vec2(300.0 * k as f32, 1.0),
                    velocity: vec2(200.0, 40.0),
                    left: 2.0,
                })
                .collect();
            let mut game = MoonCheese::going_on(world, 1);
            game.play(&FIRE, 30, &mut Audio::silent());
            let count = corners(&game, &letters, &props);
            println!("patch {patch}, {size:?}: {count}");
            assert!(count <= 38_000, "patch {patch}, {size:?}: {count}");
        }
    }
}

#[test]
fn nor_is_the_title_or_an_ending() {
    let props = MoonCheese::props(true);
    let letters = Lettering::new();
    for k in 0..40 {
        let time = 0.2 * k as f32;
        let title = Print::new(1.5, |ink| {
            MoonCheese::draw_title(ink, &letters, &props, time);
        });
        assert!(title.corners() <= 30_000, "title: {}", title.corners());
    }
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        for k in 0..20 {
            let age = 0.2 * k as f32;
            let end = Print::new(1.5, |ink| {
                shell.act().draw_end(ink, &letters, &props, age);
            });
            assert!(end.corners() <= 30_000, "{screen}: {}", end.corners());
        }
    }
}

#[test]
fn a_lump_that_crosses_an_edge_is_drawn_at_both() {
    let props = MoonCheese::props(true);
    let letters = Lettering::new();
    let mut game = MoonCheese::at_patch(3, 1, 1);
    let mut before = None;
    for _ in 0..60 * 40 {
        let count = corners(&game, &letters, &props);
        // By how much of its own radius the lump that is nearest to an edge is inside.
        let inside = |lump: &Lump| {
            let far = lump.at.min(vec2(WIDTH, HEIGHT) - lump.at).min_element();
            far / lump.size.radius()
        };
        let nearest = game.world().lumps.iter().map(inside).fold(9.0, f32::min);
        let quiet = game.world().phase == Phase::Flying;
        if quiet && nearest > 1.4 {
            before = Some(count);
        } else if quiet
            && nearest < 0.9
            && let Some(whole) = before
        {
            assert!(count > whole + 150, "{count} after {whole}");
            return;
        }
        game.play(&NONE, 1, &mut Audio::silent());
    }
    panic!("nothing crossed an edge");
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/moon_cheese_view/sound.rs")).unwrap();
    let mut names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert!(names.len() > 16, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/moon-cheese/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
