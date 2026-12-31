//! Tile Palace's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::{Keys, Way};
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::tile_palace::{Cell, Phase, WALLS};
use retro2d::tile_palace_view::{Props, TilePalace};

fn on(screen: &str, skill: u8) -> Shell<TilePalace> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// A game with tiles to slide.
fn ready(skill: u8) -> Shell<TilePalace> {
    let mut shell = on("play", skill);
    while shell.act().world().phase != Phase::Sliding {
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

fn click(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        click: true,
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

/// The middle of a place on the wall, in the picture.
fn middle(shell: &Shell<TilePalace>, cell: Cell) -> Vec2 {
    let size = 588.0 / shell.act().world().board.side() as f32;
    vec2(346.0, 36.0) + vec2(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5) * size
}

fn moves(shell: &Shell<TilePalace>) -> u32 {
    shell.act().world().moves
}

/// A way that a tile can go now, and the way back.
fn open_way(shell: &Shell<TilePalace>) -> (Way, Way) {
    let board = &shell.act().world().board;
    let ways = [
        (Way::Up, Way::Down),
        (Way::Down, Way::Up),
        (Way::Left, Way::Right),
        (Way::Right, Way::Left),
    ];
    ways.into_iter()
        .find(|&(way, _)| board.clone().slide(way))
        .unwrap()
}

#[test]
fn a_key_slides_the_tile_beside_the_gap() {
    for way in [Way::Up, Way::Down, Way::Left, Way::Right] {
        let mut shell = ready(2);
        let mut board = shell.act().world().board.clone();
        let slides = board.slide(way);
        shell.answer(&press(way), 1);
        assert_eq!(shell.act().world().board, board, "{way:?}");
        assert_eq!(moves(&shell), u32::from(slides), "{way:?}");
    }
}

#[test]
fn a_press_in_a_frame_with_no_steps_or_two_counts_once() {
    let mut shell = ready(2);
    let (way, back) = open_way(&shell);
    shell.answer(&press(way), 0);
    assert_eq!(moves(&shell), 0);
    shell.answer(&press(back), 0);
    shell.answer(&Keys::default(), 2);
    assert_eq!(moves(&shell), 2, "both presses were kept");
    shell.answer(&press(way), 2);
    assert_eq!(moves(&shell), 3, "one press in two steps");
}

#[test]
fn quick_presses_are_not_held_up_by_sliding_tiles() {
    let mut shell = ready(3);
    let (way, back) = open_way(&shell);
    for k in 0..10 {
        shell.answer(&press(if k % 2 == 0 { way } else { back }), 1);
    }
    assert_eq!(moves(&shell), 10);
}

#[test]
fn a_click_slides_the_whole_line_and_no_other_place_does() {
    for skill in [1, 4] {
        let mut shell = ready(skill);
        let board = shell.act().world().board.clone();
        let (gap, side) = (board.gap(), board.side() as i32);
        let far = (if gap.0 == 0 { side - 1 } else { 0 }, gap.1);
        let off = ((gap.0 + 1) % side, (gap.1 + 1) % side);
        shell.answer(&click(middle(&shell, off)), 1);
        shell.answer(&click(vec2(150.0, 500.0)), 1);
        assert_eq!(moves(&shell), 0, "skill {skill}");
        shell.answer(&click(middle(&shell, far)), 1);
        assert_eq!(moves(&shell), far.0.abs_diff(gap.0), "skill {skill}");
        assert_eq!(shell.act().world().board.gap(), far, "skill {skill}");
    }
}

#[test]
fn the_key_and_the_button_give_a_hint_that_can_be_clicked() {
    for ask in [h(), click(vec2(1_228.0, 604.0))] {
        let mut shell = ready(4);
        shell.answer(&ask, 1);
        let world = shell.act().world();
        let at = world.hint.expect("a hint");
        assert_eq!((world.hints, world.moves), (1, 0));
        shell.answer(&click(middle(&shell, at)), 1);
        assert_eq!(moves(&shell), 1);
        assert_eq!(shell.act().world().hint, None);
    }
    // A key that is held types its letter again, and is not a fresh press.
    let mut shell = ready(4);
    shell.answer(
        &Keys {
            fresh: false,
            ..h()
        },
        1,
    );
    assert_eq!(shell.act().world().hint, None);
}

#[test]
fn the_autopilot_wins_through_the_keys_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
    }
}

#[test]
fn a_game_can_be_lost_from_skill_3() {
    for skill in 3..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.act().world().phase, Phase::Lost, "skill {skill}");
    }
}

/// How many corners a frame of play takes, without a window.
fn corners(game: &TilePalace, letters: &Lettering, props: &Props) -> usize {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    scene.corners() + front.corners()
}

#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let props = TilePalace::props(true);
    let letters = Lettering::new();
    for skill in [2, 3, 4, 5] {
        for wall in 1..=WALLS {
            let mut worst = [0; 6];
            // One game goes well, and stops for a hint. In the other each trowel is spent.
            for hopeless in [false, true] {
                if hopeless && skill == 2 {
                    continue;
                }
                let mut game = TilePalace::at_wall(skill, 1, wall);
                let (mut step, mut before) = (0, Phase::Arriving);
                loop {
                    let world = game.world();
                    let phase = world.phase;
                    let done = match hopeless {
                        false => phase == Phase::Won || world.number > wall,
                        true => phase == Phase::Lost && world.phase_time > 1.9,
                    };
                    if done {
                        break;
                    }
                    // Long games of plain sliding are looked at now and then.
                    let every = if phase == Phase::Sliding && world.hint.is_none() {
                        11
                    } else {
                        3
                    };
                    if step % every == 0 || phase != before {
                        let kind = match phase {
                            Phase::Sliding if world.hint.is_some() => 2,
                            Phase::Arriving => 0,
                            Phase::Sliding => 1,
                            Phase::Mended | Phase::Won => 3,
                            Phase::Spent => 4,
                            Phase::Lost => 5,
                        };
                        worst[kind] = worst[kind].max(corners(&game, &letters, &props));
                    }
                    before = phase;
                    let keys = match phase {
                        Phase::Sliding if hopeless => press([Way::Up, Way::Down][step % 2]),
                        Phase::Sliding if world.phase_time < 1.0 => h(),
                        _ => game.autopilot(),
                    };
                    game.play(&keys, 1, &mut Audio::silent());
                    step += 1;
                }
            }
            let most = worst.into_iter().max().unwrap();
            assert!(most <= 40_000, "skill {skill}, wall {wall}: {worst:?}");
        }
    }
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_or_an_ending() {
    let props = TilePalace::props(true);
    let letters = Lettering::new();
    // Long enough for two pictures to be shown on the title.
    for k in 0..90 {
        let time = 0.2 * k as f32;
        let title = Print::new(1.5, |ink| {
            TilePalace::draw_title(ink, &letters, &props, time);
        });
        assert!(
            title.corners() <= 38_000,
            "title at {time}: {}",
            title.corners()
        );
    }
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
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
        }
    }
}

#[test]
fn there_is_a_picture_and_a_room_for_every_wall() {
    let props = TilePalace::props(true);
    assert_eq!((props.cuts.len(), props.rooms.len()), (WALLS, WALLS));
    for (k, cuts) in props.cuts.iter().enumerate() {
        let corners = cuts.whole().corners();
        assert!(
            (3_000..=12_000).contains(&corners),
            "picture {k}: {corners}"
        );
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/tile_palace_view/sound.rs")).unwrap();
    let mut names: Vec<&str> = code.split('"').skip(1).step_by(2).collect();
    assert!(names.len() > 18, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/tile-palace/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}
