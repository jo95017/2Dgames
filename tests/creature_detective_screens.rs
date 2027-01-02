//! Creature Detective's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::creature_detective::{Phase, Reply, facts};
use retro2d::creature_detective_view::pictures::{HELD, LARGE, Portrait, pictures};
use retro2d::creature_detective_view::{
    Badge, CreatureDetective, MYSTERIES, Props, Spot, mystery_of,
};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::Print;
use retro2d::shared::keys::{Keys, Way};
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::shared::run::Wish;

fn on(screen: &str, skill: u8) -> Shell<CreatureDetective> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// One frame of a game, with so many steps.
fn frame(keys: &Keys, steps: u32, game: &mut CreatureDetective) {
    game.play(keys, steps, &mut Audio::silent());
}

fn wait(game: &mut CreatureDetective, seconds: f32) {
    let still = Keys {
        pointer: Vec2::ZERO,
        ..Keys::default()
    };
    frame(&still, (seconds * 60.0) as u32, game);
}

/// A game in which the player can ask, or in a swapped case has the secret.
fn ready(skill: u8, number: usize) -> CreatureDetective {
    let mut game = CreatureDetective::at_case(skill, 1, number);
    wait(&mut game, 3.5);
    game
}

fn click(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        click: true,
        ..Keys::default()
    }
}

fn point(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        ..Keys::default()
    }
}

fn way(way: Way) -> Keys {
    Keys {
        way: Some(way),
        ..Keys::default()
    }
}

fn enter() -> Keys {
    Keys {
        confirm: true,
        enter: true,
        ..Keys::default()
    }
}

fn g() -> Keys {
    Keys {
        letter: Some(b'G'),
        fresh: true,
        ..Keys::default()
    }
}

fn wrong_card(game: &CreatureDetective) -> usize {
    let world = game.world();
    (0..world.wall.len())
        .find(|&card| card != world.secret && !world.wall[card].down)
        .unwrap()
}

#[test]
fn a_click_on_the_last_row_of_the_menu_quits() {
    let mut shell = on("title", 1);
    assert_eq!(
        shell.answer(&click(vec2(200.0, 540.0)), 1),
        Wish::Nothing,
        "that is the row of the high scores"
    );
    assert_eq!(shell.showing(), "scores");

    let mut shell = on("title", 1);
    assert_eq!(shell.answer(&click(vec2(200.0, 588.0)), 1), Wish::Quit);
}

#[test]
fn a_question_is_asked_with_a_click_or_with_enter() {
    for skill in [1, 3, 5] {
        let mut game = ready(skill, 1);
        let offered = game.world().offered.clone();
        for &question in &offered {
            // The strip under the pointer is the one that is chosen.
            frame(&point(game.question_at(question).unwrap()), 1, &mut game);
            let place = offered.iter().position(|&q| q == question).unwrap();
            assert_eq!(game.spot(), Spot::Question(place), "skill {skill}");
        }
        frame(&click(game.question_at(offered[3]).unwrap()), 1, &mut game);
        assert_eq!(game.world().asked[0].0, offered[3], "skill {skill}");

        let mut game = ready(skill, 1);
        assert_eq!(game.spot(), Spot::Question(0));
        frame(&way(Way::Down), 1, &mut game);
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().asked[0].0, offered[1], "skill {skill}");
    }
}

#[test]
fn the_arrows_reach_everything_and_do_not_leave_the_screen() {
    for skill in 1..=5 {
        let game = ready(skill, 1);
        let mut seen: Vec<Vec<Way>> = vec![Vec::new()];
        let mut spots = vec![game.spot()];
        let mut k = 0;
        // From every place, all four ways.
        while k < seen.len() {
            for step in [Way::Up, Way::Down, Way::Left, Way::Right] {
                let mut path = seen[k].clone();
                path.push(step);
                let mut game = ready(skill, 1);
                for &step in &path {
                    frame(&way(step), 1, &mut game);
                }
                if !spots.contains(&game.spot()) {
                    spots.push(game.spot());
                    seen.push(path);
                }
            }
            k += 1;
        }
        let world = game.world();
        let places = world.wall.len() + world.offered.len() + 1;
        assert_eq!(spots.len(), places, "skill {skill}");
    }
}

#[test]
fn choosing_an_animal_asks_first_and_yes_guesses_at_skills_1_to_3() {
    for skill in [1, 3] {
        for by_key in [false, true] {
            let mut game = ready(skill, 1);
            let secret = game.world().secret;
            frame(&click(game.card_at(secret)), 1, &mut game);
            assert_eq!(game.suspect(), Some(secret));
            assert_eq!(game.world().phase, Phase::Asking);
            // No goes back, and costs nothing.
            let left = game.world().questions_left;
            if by_key {
                frame(&way(Way::Right), 1, &mut game);
                frame(&enter(), 1, &mut game);
            } else {
                frame(&click(game.reply_at(Reply::No)), 1, &mut game);
            }
            assert_eq!((game.suspect(), game.world().questions_left), (None, left));
            assert_eq!(game.spot(), Spot::Card(secret));
            frame(&enter(), 1, &mut game);
            if by_key {
                frame(&enter(), 1, &mut game);
            } else {
                frame(&click(game.reply_at(Reply::Yes)), 1, &mut game);
            }
            assert_eq!(game.world().phase, Phase::Solved, "skill {skill}");
        }
    }
}

#[test]
fn choosing_an_animal_turns_it_over_and_back_at_skill_5() {
    let mut game = ready(5, 1);
    for down in [true, false] {
        frame(&click(game.card_at(7)), 1, &mut game);
        assert_eq!(game.world().wall[7].down, down);
        assert_eq!(game.suspect(), None);
    }
    frame(&enter(), 1, &mut game);
    assert!(game.world().wall[7].down);
}

#[test]
fn the_button_and_g_guess_at_every_skill() {
    for skill in [1, 3, 5] {
        for ask in [g(), click(CreatureDetective::know_at())] {
            let mut game = ready(skill, 1);
            let secret = game.world().secret;
            frame(&ask, 1, &mut game);
            assert!(game.is_guessing());
            assert!(
                matches!(game.spot(), Spot::Card(_)),
                "ready to point at one"
            );
            frame(&click(game.card_at(secret)), 1, &mut game);
            assert_eq!(game.suspect(), Some(secret));
            frame(&enter(), 1, &mut game);
            assert_eq!(game.world().phase, Phase::Solved, "skill {skill}");
            // The page waits, then goes on.
            wait(&mut game, 1.0);
            frame(&click(Vec2::splat(4.0)), 1, &mut game);
            assert_eq!(game.world().number, 1);
            frame(&click(game.next_at()), 1, &mut game);
            assert_eq!(game.world().number, 2);
        }
        // A key that is held types its letter again, and is not a fresh press.
        let mut game = ready(skill, 1);
        frame(
            &Keys {
                fresh: false,
                ..g()
            },
            1,
            &mut game,
        );
        assert!(!game.is_guessing());
    }
}

#[test]
fn a_wrong_guess_costs_a_question_and_the_game_goes_on() {
    for skill in [1, 3, 5] {
        let mut game = ready(skill, 1);
        let (left, card) = (game.world().questions_left, wrong_card(&game));
        frame(&g(), 1, &mut game);
        frame(&click(game.card_at(card)), 1, &mut game);
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().questions_left, left - 1);
        assert!(game.world().wall[card].down);
        // Enter ends its protest, and asks nothing.
        frame(&enter(), 1, &mut game);
        assert!(game.world().asked.is_empty());
        let question = game.world().offered[0];
        frame(&click(game.question_at(question).unwrap()), 2, &mut game);
        assert_eq!(game.world().asked.len(), 1, "skill {skill}");
    }
}

#[test]
fn a_tap_in_a_frame_with_no_steps_or_two_counts_once() {
    for skill in [1, 3, 5] {
        let mut game = ready(skill, 1);
        let offered = game.world().offered.clone();
        let taps = [offered[0], offered[1]].map(|q| click(game.question_at(q).unwrap()));
        frame(&taps[0], 0, &mut game);
        frame(&taps[1], 0, &mut game);
        assert!(game.world().asked.is_empty());
        frame(&point(taps[1].pointer), 2, &mut game);
        assert_eq!(game.world().asked.len(), 2, "both were kept");
        if skill == 5 {
            frame(&click(game.card_at(0)), 2, &mut game);
            assert!(game.world().wall[0].down, "one click in two steps");
        }
    }
}

#[test]
fn a_swapped_case_is_played_with_keys_or_with_clicks() {
    for skill in [1, 3, 5] {
        for by_key in [false, true] {
            let mut game = ready(skill, 3);
            assert_eq!(game.world().phase, Phase::Choosing);
            let next = game.next_at();
            frame(&if by_key { enter() } else { click(next) }, 1, &mut game);
            assert_eq!(game.world().phase, Phase::Quizzing);
            wait(&mut game, 1.0);
            let quiz = game.world().quiz;
            assert!(quiz.is_some());
            // Not sure, by two steps to the right.
            if by_key {
                frame(&way(Way::Right), 1, &mut game);
                frame(&way(Way::Right), 1, &mut game);
                frame(&enter(), 1, &mut game);
            } else {
                frame(&click(game.reply_at(Reply::NotSure)), 1, &mut game);
            }
            assert_eq!(game.world().unsure.len(), 1, "skill {skill}");
            wait(&mut game, 1.0);
            frame(&click(game.reply_at(Reply::No)), 1, &mut game);
            assert!(!game.world().asked[0].1);

            // Answered with nothing but yes and no, it names one or it gives up.
            for turn in 0..60 {
                match game.world().phase {
                    Phase::Quizzing if game.world().quiz.is_some() => {
                        let reply = [Reply::Yes, Reply::No][turn % 2];
                        frame(&click(game.reply_at(reply)), 1, &mut game);
                    }
                    Phase::Naming => frame(&click(game.reply_at(Reply::No)), 1, &mut game),
                    Phase::Showing => break,
                    _ => wait(&mut game, 0.95),
                }
            }
            assert_eq!(game.world().phase, Phase::Showing, "skill {skill}");
            if by_key {
                frame(&way(Way::Right), 1, &mut game);
                frame(&enter(), 1, &mut game);
            } else {
                frame(&click(game.card_at(1)), 1, &mut game);
            }
            assert_eq!((game.world().phase, game.world().secret), (Phase::Told, 1));
            wait(&mut game, 1.0);
            frame(&enter(), 1, &mut game);
            assert_eq!(game.world().number, 4);
        }
    }
}

#[test]
fn the_autopilot_wins_through_the_screen_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
    }
}

#[test]
fn a_game_can_be_lost_at_every_skill() {
    for skill in 1..=5 {
        let shell = on("lost", skill);
        assert_eq!(shell.act().world().phase, Phase::Lost, "skill {skill}");
    }
}

fn letter(letter: u8) -> Keys {
    Keys {
        letter: Some(letter),
        fresh: true,
        mute: letter == b'M',
        ..Keys::default()
    }
}

#[test]
fn a_new_detective_types_a_name_before_the_first_case_and_is_not_asked_again() {
    let mut shell = on("title", 1);
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "extra");
    for key in *b"MIAX" {
        shell.answer(&letter(key), 1);
    }
    // A key that is held down types no more.
    shell.answer(
        &Keys {
            fresh: false,
            ..letter(b'X')
        },
        1,
    );
    let rub = Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    };
    shell.answer(&rub, 1);
    assert_eq!(shell.showing(), "extra");
    assert_eq!(shell.props().badge.title(), "DETECTIVE MIA");
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "play");

    // To the title and back into a game, with no more questions.
    let escape = Keys {
        escape: true,
        back: true,
        pause: true,
        ..Keys::default()
    };
    shell.answer(&escape, 1);
    let up = Keys {
        up: true,
        ..Keys::default()
    };
    shell.answer(&up, 1);
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "title");
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "play");
}

#[test]
fn a_name_can_be_left_out_or_put_off() {
    let mut shell = on("title", 1);
    shell.answer(&enter(), 1);
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "play");
    assert_eq!(shell.props().badge.title(), "DETECTIVE: YOU");

    let mut shell = on("title", 1);
    shell.answer(&enter(), 1);
    let escape = Keys {
        escape: true,
        back: true,
        ..Keys::default()
    };
    shell.answer(&escape, 1);
    assert_eq!(shell.showing(), "title");
}

#[test]
fn a_name_is_kept_and_a_damaged_one_is_nobodys() {
    let folder = std::env::temp_dir().join(format!("detective-{}", std::process::id()));
    let file = folder.join("new").join("name.txt");
    let mut badge = Badge::kept_in(Some(file.clone()));
    assert_eq!(badge.name(), None);
    for key in *b"BARTHOLOMEWWWWW" {
        assert!(badge.write(&letter(key), &mut Audio::silent()));
    }
    assert!(!badge.write(&enter(), &mut Audio::silent()));
    let again = Badge::kept_in(Some(file.clone()));
    assert_eq!(again.name(), Some("BARTHOLOMEWW"), "twelve letters fit");
    for damaged in [&b"mia"[..], b"MIA TOM", b"\xff\xfe", &[b'A'; 5_000]] {
        std::fs::write(&file, damaged).unwrap();
        assert_eq!(Badge::kept_in(Some(file.clone())).name(), None);
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_sheet_of_pictures_opens() {
    assert_eq!(on("cards", 1).showing(), "cards");
}

#[test]
fn every_animal_has_one_portrait_and_every_portrait_an_animal() {
    let mut drawn: Vec<_> = pictures().map(|(name, ..)| *name).collect();
    let mut animals: Vec<_> = facts::animals().iter().map(|a| a.species).collect();
    drawn.sort_unstable();
    animals.sort_unstable();
    assert_eq!(drawn, animals);
}

#[test]
fn every_portrait_is_light_enough() {
    for (animal, about) in facts::animals().iter().enumerate() {
        for (wide, most) in [(LARGE, 1_500), (HELD, 1_250), (84.0, 460)] {
            let corners = Portrait::new(animal, wide).corners();
            println!("{} at {wide}: {corners}", about.species);
            assert!(
                (20..=most).contains(&corners),
                "{} at {wide}: {corners}",
                about.species
            );
        }
    }
}

#[test]
fn no_mystery_comes_twice_in_a_game_or_names_an_animal() {
    for seed in 0..MYSTERIES.len() as u64 {
        // Eight cases, and two more walls for the glasses that can be spent.
        let asked: Vec<&str> = (0..10).map(|k| mystery_of(seed, k).question).collect();
        for (k, question) in asked.iter().enumerate() {
            assert!(!asked[..k].contains(question), "{question}");
        }
    }
    let words = |text: &str| -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .map(str::to_owned)
            .collect()
    };
    for mystery in &MYSTERIES {
        let said = words(&format!("{} {}", mystery.question, mystery.excuse));
        for animal in facts::animals() {
            let last = words(animal.everyday).pop().unwrap();
            assert!(!said.contains(&last), "{}: {last}", mystery.question);
        }
    }
}

#[test]
fn a_click_on_the_large_note_only_puts_it_away() {
    let mut game = CreatureDetective::at_case(1, 1, 1);
    wait(&mut game, 1.6);
    let card = click(Vec2::new(510.0, 250.0));
    frame(&card, 1, &mut game);
    assert_eq!(game.suspect(), None);
    frame(&card, 1, &mut game);
    assert!(game.suspect().is_some());
    // A question is not behind it, and is asked at once.
    let mut game = CreatureDetective::at_case(1, 1, 1);
    wait(&mut game, 1.6);
    let question = game.world().offered[2];
    frame(&click(game.question_at(question).unwrap()), 1, &mut game);
    assert_eq!(game.world().asked.len(), 1);
}

#[test]
fn a_culprit_behind_the_paper_is_seen_before_the_next_case_opens() {
    for skill in [1, 3, 5] {
        let mut game = ready(skill, 1);
        while game.world().phase != Phase::Missed {
            let card = wrong_card(&game);
            frame(&g(), 1, &mut game);
            frame(&click(game.card_at(card)), 1, &mut game);
            frame(&enter(), 1, &mut game);
            // The end of its protest.
            frame(&enter(), 1, &mut game);
            wait(&mut game, 0.1);
        }
        wait(&mut game, 0.7);
        frame(&enter(), 1, &mut game);
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Missed, "the paper comes down");
        wait(&mut game, 0.6);
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Arriving, "skill {skill}");
    }
}

#[test]
fn the_page_still_says_that_it_got_away_once_the_last_glass_has_gone() {
    let props = CreatureDetective::props(true);
    let letters = Lettering::new();
    for skill in [1, 3, 5] {
        let mut game = ready(skill, 1);
        while game.world().phase != Phase::Missed || game.world().glasses > 0 {
            let keys = game.give_up();
            frame(&keys, 1, &mut game);
        }
        wait(&mut game, 5.0);
        let page = |game: &CreatureDetective| {
            let front = Print::new(1.5, |ink| game.draw_front(ink, &letters, &props));
            front.colours().map(|it| it.to_vec()).collect::<Vec<_>>()
        };
        let before = page(&game);
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Lost);
        let after = page(&game);
        assert_eq!(before.len(), after.len(), "skill {skill}");
        assert!(before == after, "skill {skill}: another colour");
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/creature_detective_view/sound.rs")).unwrap();
    let mut names: Vec<&str> = code
        .lines()
        .filter(|line| line.contains("=> (\""))
        .filter_map(|line| line.split('"').nth(1))
        .collect();
    assert_eq!(names.len(), 18, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/creature-detective/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}

/// The corners of a frame, which is drawn in two batches: the scene, then what is in front.
fn batches(game: &CreatureDetective, letters: &Lettering, props: &Props) -> [usize; 2] {
    let scene = Print::new(1.5, |ink| game.draw_scene(ink, letters, props));
    let front = Print::new(1.5, |ink| game.draw_front(ink, letters, props));
    [scene.corners(), front.corners()]
}

/// Plays every case, well and badly, and looks at a frame now and then.
#[test]
fn no_frame_is_too_much_for_a_raspberry_pi() {
    let props = CreatureDetective::props(true);
    let letters = Lettering::new();
    for skill in 1..=5 {
        let mut worst = (0, [0, 0], Phase::Arriving);
        for badly in [false, true] {
            let mut game = CreatureDetective::new(skill, 3, &props);
            let mut step = 0;
            while !game.is_finished() {
                let keys = if badly {
                    game.give_up()
                } else {
                    game.autopilot()
                };
                frame(&keys, 1, &mut game);
                step += 1;
                if step % 23 == 0 || keys.click {
                    let parts = batches(&game, &letters, &props);
                    let total = parts[0] + parts[1];
                    if total > worst.0 {
                        worst = (total, parts, game.world().phase);
                    }
                }
            }
        }
        println!("skill {skill}: {worst:?}");
        assert!(worst.0 <= 40_000, "skill {skill}: {worst:?}");
    }
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_an_ending_or_the_sheet() {
    let props = CreatureDetective::props(true);
    let letters = Lettering::new();
    for k in 0..30 {
        let time = 0.4 * k as f32;
        let title = Print::new(1.5, |ink| {
            CreatureDetective::draw_title(ink, &letters, &props, time);
        });
        assert!(title.corners() <= 37_000, "title: {}", title.corners());
        let sheet = Print::new(1.5, |ink| {
            CreatureDetective::draw_sheet(ink, &letters, &props, time);
        });
        assert!(sheet.corners() <= 40_000, "sheet: {}", sheet.corners());
    }
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        for k in 0..12 {
            let end = Print::new(1.5, |ink| {
                shell.act().draw_end(ink, &letters, &props, 0.3 * k as f32);
            });
            assert!(end.corners() <= 37_000, "{screen}: {}", end.corners());
        }
    }
}

#[test]
fn backspace_goes_back_to_the_card_that_was_looked_at() {
    let mut game = ready(1, 1);
    let place = game.card_at(2);
    frame(&click(place), 1, &mut game);
    assert_eq!(game.suspect(), Some(2));
    let back = Keys {
        backspace: true,
        back: true,
        ..point(place)
    };
    frame(&back, 1, &mut game);
    assert_eq!((game.suspect(), game.spot()), (None, Spot::Card(2)));
}

#[test]
fn space_does_not_end_a_name() {
    let mut badge = Badge::kept_in(None);
    let audio = &mut Audio::silent();
    let space = Keys {
        confirm: true,
        ..Keys::default()
    };
    assert!(badge.write(&letter(b'A'), audio));
    assert!(badge.write(&space, audio));
    assert!(badge.write(&letter(b'B'), audio));
    assert_eq!(badge.name(), Some("AB"));
    assert!(!badge.write(&enter(), audio));
}

#[test]
fn escape_leaves_the_name_as_it_was() {
    let mut badge = Badge::kept_in(None);
    let audio = &mut Audio::silent();
    for byte in *b"MIA" {
        assert!(badge.write(&letter(byte), audio));
    }
    assert!(!badge.write(&enter(), audio));

    let rub = Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    };
    let escape = Keys {
        escape: true,
        back: true,
        ..Keys::default()
    };
    assert!(badge.write(&rub, audio));
    assert_eq!(badge.name(), Some("MI"));
    assert!(!badge.write(&escape, audio));
    assert_eq!(badge.name(), Some("MIA"));
}
