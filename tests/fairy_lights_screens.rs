//! Fairy Lights' screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::fairy_lights::{FIELD, Phase, VILLAGES, Way};
use retro2d::fairy_lights_view::{FairyLights, Props};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::Keys;
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;

/// The field's top left corner in the picture, and the middle of the hint button.
const CORNER: Vec2 = vec2(80.0, 42.0);
const HINT: Vec2 = vec2(1_210.0, 667.0);

fn on(screen: &str, skill: u8) -> Shell<FairyLights> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game with lamps to move.
fn ready(skill: u8) -> Shell<FairyLights> {
    let mut shell = on("play", skill);
    while shell.act().world().phase != Phase::Untangling {
        shell.answer(&Keys::default(), 1);
    }
    shell
}

fn mouse(at: Vec2, click: bool, button: bool) -> Keys {
    Keys {
        pointer: CORNER + at,
        click,
        button,
        ..Keys::default()
    }
}

fn press(way: Way) -> Keys {
    Keys {
        way: Some(way),
        ..Keys::default()
    }
}

fn space() -> Keys {
    Keys {
        space: true,
        confirm: true,
        fire: true,
        ..Keys::default()
    }
}

fn h() -> Keys {
    Keys {
        letter: Some(b'H'),
        fresh: true,
        ..Keys::default()
    }
}

fn at(shell: &Shell<FairyLights>, bulb: usize) -> Vec2 {
    shell.act().world().bulbs[bulb].at
}

/// A bulb that can be moved, and an empty place for it that leaves the tangle a tangle.
fn errand(shell: &Shell<FairyLights>) -> (usize, Vec2) {
    let world = shell.act().world();
    let bulb = world.bulbs.iter().position(|bulb| !bulb.nailed).unwrap();
    let corners = [
        vec2(20.0, 20.0),
        vec2(FIELD.x - 20.0, 20.0),
        vec2(20.0, FIELD.y - 20.0),
    ];
    let place = corners
        .into_iter()
        .find(|&place| {
            world
                .bulbs
                .iter()
                .all(|other| other.at.distance(place) > 90.0)
        })
        .unwrap();
    (bulb, place)
}

#[test]
fn the_mouse_drags_a_lamp_to_exactly_where_it_is() {
    let mut shell = ready(3);
    let (bulb, to) = errand(&shell);
    let (from, grip) = (at(&shell, bulb), vec2(7.0, -5.0));
    shell.answer(&mouse(from + grip, true, true), 1);
    assert_eq!(shell.act().world().held(), Some(bulb));
    shell.answer(&mouse(from.lerp(to, 0.5) + grip, false, true), 1);
    assert!(at(&shell, bulb).distance(from.lerp(to, 0.5)) < 0.01);
    shell.answer(&mouse(to + grip, false, false), 1);
    assert_eq!(shell.act().world().held(), None);
    assert!(at(&shell, bulb).distance(to) < 0.01);
    assert_eq!(shell.act().world().moves, 1);
}

#[test]
fn a_drag_in_frames_with_no_steps_is_not_lost() {
    let mut shell = ready(3);
    let (bulb, to) = errand(&shell);
    shell.answer(&mouse(at(&shell, bulb), true, true), 0);
    shell.answer(&mouse(to, false, true), 0);
    shell.answer(&mouse(to, false, false), 0);
    // The mouse goes on elsewhere before the rules have run at all.
    shell.answer(&mouse(vec2(500.0, 300.0), false, false), 2);
    assert!(at(&shell, bulb).distance(to) < 0.01);
    assert_eq!(shell.act().world().moves, 1);
    assert_eq!(shell.act().world().held(), None);
}

#[test]
fn a_click_shorter_than_a_frame_does_not_stick_to_the_mouse() {
    let mut shell = ready(1);
    let (bulb, _) = errand(&shell);
    shell.answer(&mouse(at(&shell, bulb), true, false), 2);
    shell.answer(&mouse(vec2(400.0, 300.0), false, false), 2);
    assert_eq!(shell.act().world().held(), None);
    assert_eq!(shell.act().world().moves, 0);
}

#[test]
fn the_keys_choose_pick_up_carry_and_put_down() {
    let mut shell = ready(2);
    let first = shell.act().world().chosen;
    let way = [Way::Up, Way::Down, Way::Left, Way::Right]
        .into_iter()
        .find(|&way| {
            let mut other = ready(2);
            other.answer(&press(way), 1);
            other.act().world().chosen != first
        })
        .unwrap();
    shell.answer(&press(way), 1);
    let chosen = shell.act().world().chosen;
    assert_ne!(chosen, first);

    // One press counts once, even in a frame with two steps.
    shell.answer(&space(), 2);
    assert_eq!(shell.act().world().held(), Some(chosen));
    let from = at(&shell, chosen);
    let way = if from.x > FIELD.x / 2.0 { -1.0 } else { 1.0 };
    let carry = Keys {
        across: way,
        ..Keys::default()
    };
    shell.answer(&carry, 30);
    assert!((at(&shell, chosen).x - from.x) * way > 100.0);
    shell.answer(&space(), 0);
    assert_eq!(shell.act().world().held(), Some(chosen));
    shell.answer(&Keys::default(), 1);
    assert_eq!(shell.act().world().held(), None);
    assert_eq!(shell.act().world().moves, 1);
}

#[test]
fn the_key_and_the_button_give_a_hint() {
    let button = Keys {
        pointer: HINT,
        click: true,
        button: true,
        ..Keys::default()
    };
    for ask in [h(), button] {
        let mut shell = ready(4);
        shell.answer(&ask, 1);
        let world = shell.act().world();
        assert!(world.hint.is_some());
        assert_eq!((world.hints, world.moves), (1, 0));
    }
    // A key that is held types its letter again, and is not a fresh press.
    let mut shell = ready(4);
    let held = Keys {
        fresh: false,
        ..h()
    };
    shell.answer(&held, 1);
    assert_eq!(shell.act().world().hint, None);
}

#[test]
fn a_pause_puts_the_lamp_back() {
    let mut shell = ready(2);
    let (bulb, to) = errand(&shell);
    let from = at(&shell, bulb);
    shell.answer(&mouse(from, true, true), 1);
    shell.answer(&mouse(to, false, true), 1);
    let pause = Keys {
        pause: true,
        ..mouse(to, false, true)
    };
    shell.answer(&pause, 1);
    assert_eq!(shell.showing(), "pause");
    assert_eq!(shell.act().world().held(), None);
    assert_eq!(at(&shell, bulb), from);
    // The button is still down when the game goes on, and holds nothing.
    shell.answer(&pause, 1);
    shell.answer(&mouse(to, false, true), 2);
    assert_eq!(shell.act().world().held(), None);
    assert_eq!(shell.act().world().moves, 0);
}

#[test]
fn the_autopilot_wins_through_the_mouse_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
    }
}

#[test]
fn a_game_can_be_lost_from_skill_4() {
    for skill in [4, 5] {
        let shell = on("lost", skill);
        assert_eq!(shell.act().world().phase, Phase::Lost, "skill {skill}");
    }
}

/// How many corners a frame of play takes, without a window.
fn corners(game: &FairyLights, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let props = FairyLights::props(true);
    let letters = Lettering::new();
    let mut most = (0, 0, 0, String::new());
    for (skill, seed) in [(1, 1), (3, 1), (5, 1), (5, 2), (5, 3)] {
        for village in 1..=VILLAGES {
            // One game goes well, and stops for a hint. In the other each fuse is spent.
            for hopeless in [false, true] {
                if hopeless && skill < 4 {
                    continue;
                }
                let mut game = FairyLights::at_village(skill, seed, village);
                let (mut step, mut before, mut asked) = (0, Phase::Arriving, false);
                loop {
                    let world = game.world();
                    let phase = world.phase;
                    let over = matches!(phase, Phase::Won | Phase::Lost) && world.phase_time > 1.9;
                    if over || world.number > village {
                        break;
                    }
                    let every = if phase == Phase::Untangling { 17 } else { 5 };
                    if step % every == 0 || phase != before {
                        let count = corners(&game, &letters, &props);
                        assert!(
                            count <= 40_000,
                            "skill {skill}, village {village}, {phase:?}: {count}"
                        );
                        most = most.max((count, skill, village, format!("{phase:?}")));
                    }
                    before = phase;
                    let keys = if phase == Phase::Untangling && !asked {
                        asked = true;
                        h()
                    } else if hopeless && phase == Phase::Untangling {
                        fumble(step)
                    } else {
                        game.autopilot()
                    };
                    game.play(&keys, 1, &mut Audio::silent());
                    step += 1;
                }
            }
        }
    }
    println!("most corners in a frame of play: {most:?}");
}

/// Somebody who carries one lamp up and down for ever.
fn fumble(step: usize) -> Keys {
    if step.is_multiple_of(9) {
        return space();
    }
    // One way for as long as it is carried, and then the other.
    let up = (step / 18).is_multiple_of(2);
    Keys {
        upward: if up { 1.0 } else { -1.0 },
        ..Keys::default()
    }
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_or_an_ending() {
    let props = FairyLights::props(true);
    let letters = Lettering::new();
    let mut most = 0;
    // Long enough for the title to go all the way round.
    for k in 0..60 {
        let time = 0.2 * k as f32;
        let title = Print::new(1.5, |ink| {
            FairyLights::draw_title(ink, &letters, &props, time);
        });
        assert!(
            title.corners() <= 38_000,
            "title at {time}: {}",
            title.corners()
        );
        most = most.max(title.corners());
    }
    for (screen, skill) in [("won", 3), ("lost", 5)] {
        let shell = on(screen, skill);
        for k in 0..20 {
            let age = 0.2 * k as f32;
            let end = Print::new(1.5, |ink| {
                shell.act().draw_end(ink, &letters, &props, age);
            });
            assert!(
                end.corners() <= 38_000,
                "{screen} at {age}: {}",
                end.corners()
            );
            most = most.max(end.corners());
        }
    }
    println!("most corners in a title or an ending: {most}");
}

#[test]
fn every_village_has_a_door_for_its_people() {
    let props = FairyLights::props(true);
    assert_eq!(props.villages.len(), VILLAGES);
    for (k, village) in props.villages.iter().enumerate() {
        assert!(!village.doors.is_empty(), "village {k}");
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut names = vec!["music_title", "music_play", "jingle_win", "jingle_lose"];
    names.extend(["ui_move", "ui_select"]);
    let code = ["sound", "game"].map(|file| {
        let path = root.join(format!("src/fairy_lights_view/{file}.rs"));
        std::fs::read_to_string(path).unwrap()
    });
    let played = code
        .iter()
        .flat_map(|code| code.split("audio.play(\"").skip(1));
    names.extend(played.map(|rest| rest.split('"').next().unwrap()));
    assert!(names.len() >= 19, "{names:?}");
    for name in names {
        let file = root.join(format!("assets/fairy-lights/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
