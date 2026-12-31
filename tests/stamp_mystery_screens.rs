//! The Stamp Mystery's screens, worked with the keys and the mouse. No window is needed.

use std::path::Path;

use macroquad::math::{Vec2, vec2};
use retro2d::shared::arcade::{Act, Shell};
use retro2d::shared::audio::Audio;
use retro2d::shared::ink::{Ink, Print};
use retro2d::shared::keys::{Keys, Way};
use retro2d::shared::lettering::Lettering;
use retro2d::shared::options::Options;
use retro2d::shared::screens::Sheets;
use retro2d::stamp_mystery::facts::{self, Clue};
use retro2d::stamp_mystery::{Album, Phase, flags, map};
use retro2d::stamp_mystery_view::{
    MAP, Page, Props, Spot, StampMystery, Why, beside, chart_at, in_picture, leaves, on_leaf,
    place, take_fitted,
};

fn on(screen: &str, skill: u8) -> Shell<StampMystery> {
    let options = Options {
        screen: Some(screen.into()),
        skill: Some(skill),
        seed: 1,
        ..Options::default()
    };
    Shell::new(&options, Audio::silent()).unwrap()
}

/// One frame of a game, with so many steps.
fn frame(keys: &Keys, steps: u32, game: &mut StampMystery) {
    game.play(keys, steps, &mut Audio::silent());
}

fn wait(game: &mut StampMystery, seconds: f32) {
    frame(&Keys::default(), (seconds * 60.0) as u32, game);
}

/// A letter that can be answered.
fn ready(skill: u8, number: usize) -> StampMystery {
    let mut game = StampMystery::at_letter(skill, 1, number, &StampMystery::props(true));
    wait(&mut game, 1.6);
    assert_eq!(game.world().phase, Phase::Reading);
    game
}

fn click(at: Vec2) -> Keys {
    Keys {
        pointer: at,
        click: true,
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

fn typed(letter: u8) -> Keys {
    Keys {
        letter: Some(letter),
        fresh: true,
        ..Keys::default()
    }
}

fn escape() -> Keys {
    Keys {
        escape: true,
        back: true,
        pause: true,
        ..Keys::default()
    }
}

fn at(game: &StampMystery, spot: Spot) -> Vec2 {
    let mut targets = game.targets().into_iter();
    targets.find(|it| it.0 == spot).unwrap().1
}

/// The keys that lead from what is chosen to everything else there is.
fn paths(game: &StampMystery, step: impl Fn(&mut StampMystery, Way)) -> Vec<(Spot, Vec<Way>)> {
    let mut found = vec![(game.spot(), Vec::new())];
    let mut k = 0;
    while k < found.len() {
        for next in [Way::Up, Way::Down, Way::Left, Way::Right] {
            let mut path = found[k].1.clone();
            path.push(next);
            let mut copy = StampMystery::with_letter(5, 3, 0, Vec::new(), &Props::default());
            copy.wait(0.0);
            copy.look_at(game.chart());
            for &way in &path {
                step(&mut copy, way);
            }
            if !found.iter().any(|(spot, _)| *spot == copy.spot()) {
                found.push((copy.spot(), path));
            }
        }
        k += 1;
    }
    found
}

fn walk(game: &mut StampMystery, next: Way) {
    frame(&way(next), 0, game);
}

fn corners(draw: impl FnOnce(&mut Ink)) -> usize {
    Print::new(1.5, draw).corners()
}

/// The scene, what is in front of it, and the menu of a pause on top of both.
fn weight(game: &StampMystery, letters: &Lettering, props: &Props) -> usize {
    corners(|ink| game.draw_scene(ink, letters, props))
        + corners(|ink| {
            game.draw_front(ink, letters, props);
            let theme = StampMystery::THEME;
            Sheets { letters, theme }.pause(ink, 0);
        })
}

#[test]
fn a_country_is_chosen_with_a_click_or_with_the_arrows_and_enter() {
    for skill in 1..=5 {
        let mut game = ready(skill, 1);
        let page = game.world().page.clone();
        for k in 0..page.len() {
            let pointed = Keys {
                pointer: at(&game, Spot::Choice(k)),
                ..Keys::default()
            };
            frame(&pointed, 1, &mut game);
            assert_eq!(game.spot(), Spot::Choice(k), "skill {skill}");
        }
        assert!(game.world().tried.is_empty(), "pointing is not answering");
        let right = page.iter().position(|&it| it == game.world().secret);
        let right = Spot::Choice(right.unwrap());
        frame(&click(at(&game, right)), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Solved, "skill {skill}");

        // By keys alone, every place and the button are reached.
        let mut game = ready(skill, 1);
        let mut seen = vec![game.spot()];
        let mut paths = vec![Vec::new()];
        let mut k = 0;
        while k < paths.len() {
            for next in [Way::Up, Way::Down, Way::Left, Way::Right] {
                let mut path: Vec<Way> = paths[k].clone();
                path.push(next);
                let mut game = ready(skill, 1);
                for &way in &path {
                    walk(&mut game, way);
                }
                if !seen.contains(&game.spot()) {
                    seen.push(game.spot());
                    paths.push(path);
                }
            }
            k += 1;
        }
        assert_eq!(seen.len(), page.len() + 1, "skill {skill}");
        let path = &paths[seen.iter().position(|&it| it == right).unwrap()];
        for &way in path {
            walk(&mut game, way);
        }
        frame(&enter(), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Solved, "skill {skill}");
    }
}

#[test]
fn c_and_the_button_ask_for_a_clue_on_both_kinds_of_letter() {
    for number in [1, 3] {
        let mut game = ready(1, number);
        let shown = game.world().shown;
        frame(&typed(b'C'), 1, &mut game);
        assert_eq!(game.world().shown, shown + 1);
        frame(&click(at(&game, Spot::More)), 1, &mut game);
        assert_eq!(game.world().shown, shown + 2);
        // A key held down asks once.
        let held = Keys {
            fresh: false,
            ..typed(b'C')
        };
        frame(&held, 5, &mut game);
        assert_eq!(game.world().shown, shown + 2);
        assert!(game.world().tried.is_empty());
    }
}

#[test]
fn a_tap_in_a_frame_with_no_steps_is_not_lost() {
    let mut game = ready(1, 1);
    frame(&typed(b'C'), 0, &mut game);
    assert_eq!(game.world().shown, 1);
    frame(&Keys::default(), 1, &mut game);
    assert_eq!(game.world().shown, 2);

    let secret = game.world().secret;
    let place = game.world().page.iter().position(|&it| it == secret);
    let place = at(&game, Spot::Choice(place.unwrap()));
    frame(&click(place), 0, &mut game);
    let still = Keys {
        pointer: place,
        ..Keys::default()
    };
    frame(&still, 1, &mut game);
    assert_eq!(game.world().phase, Phase::Solved);

    wait(&mut game, 1.3);
    frame(&enter(), 0, &mut game);
    assert_eq!(game.world().number, 1);
    frame(&Keys::default(), 1, &mut game);
    assert_eq!(game.world().number, 2);
}

#[test]
fn a_wrong_country_costs_a_pad_and_cannot_be_tried_again() {
    let mut game = ready(2, 1);
    let secret = game.world().secret;
    let wrong = game.world().page.iter().position(|&it| it != secret);
    let wrong = click(at(&game, Spot::Choice(wrong.unwrap())));
    frame(&wrong, 1, &mut game);
    assert_eq!((game.world().pads, game.world().shown), (2, 2));
    frame(&wrong, 1, &mut game);
    assert_eq!((game.world().pads, game.world().shown), (2, 2));
}

/// Opens every chart in which a country can be pointed at, and points at it.
#[test]
fn every_country_is_found_on_the_map_by_mouse_alone() {
    let props = StampMystery::props(true);
    for country in 0..facts::countries().len() {
        let name = facts::countries()[country].name;
        let mut game = StampMystery::with_letter(5, 3, country, Vec::new(), &props);
        wait(&mut game, 1.6);
        let chart = map::best_chart(country);
        let place = at(&game, Spot::Chart(chart));
        assert_eq!(chart_at(place), Some(chart), "{name}");
        frame(&click(place), 1, &mut game);
        assert_eq!(game.chart(), chart, "{name}");
        assert_eq!(game.world().phase, Phase::Reading);
        let pin = in_picture(map::pin(chart, country).unwrap());
        assert!(MAP.contains(pin), "{name}");
        wait(&mut game, 0.6);
        frame(&click(pin), 1, &mut game);
        assert_eq!(game.world().phase, Phase::Solved, "{name}");
    }
}

#[test]
fn every_country_is_found_on_the_map_by_keys_alone() {
    let props = StampMystery::props(true);
    let fresh = |country: usize| {
        let mut game = StampMystery::with_letter(5, 3, country, Vec::new(), &props);
        wait(&mut game, 1.6);
        game
    };
    let to_charts = paths(&fresh(0), walk);
    for (chart, about) in map::charts().iter().enumerate().skip(1) {
        let found = to_charts.iter().find(|it| it.0 == Spot::Chart(chart));
        let to_chart = &found
            .unwrap_or_else(|| panic!("{} is not reached", about.name))
            .1;
        let mut opened = fresh(0);
        for &way in to_chart {
            walk(&mut opened, way);
        }
        frame(&enter(), 1, &mut opened);
        assert_eq!(opened.chart(), chart);
        let to_pins = paths(&opened, walk);
        for (spot, _) in opened.targets() {
            let reached = to_pins.iter().any(|it| it.0 == spot);
            assert!(reached, "{}: {spot:?} is not reached", about.name);
        }

        for pin in about
            .pins
            .iter()
            .filter(|pin| map::best_chart(pin.country) == chart)
        {
            let mut game = fresh(pin.country);
            for &way in to_chart {
                walk(&mut game, way);
            }
            frame(&enter(), 40, &mut game);
            let path = &to_pins
                .iter()
                .find(|it| it.0 == Spot::Pin(pin.country))
                .unwrap()
                .1;
            for &way in path {
                walk(&mut game, way);
            }
            frame(&enter(), 1, &mut game);
            let name = facts::countries()[pin.country].name;
            assert_eq!(game.world().phase, Phase::Solved, "{name}");
        }
    }
}

/// It is about 80 across, from one wing's end to the other's.
#[test]
fn the_plane_waits_on_the_map_clear_of_the_ring_and_of_every_small_country() {
    for (chart, about) in map::charts().iter().enumerate().skip(1) {
        for pin in about
            .pins
            .iter()
            .filter(|pin| MAP.contains(in_picture(pin.at)))
        {
            let name = facts::countries()[pin.country].name;
            let at = beside(chart, pin.country).unwrap();
            assert!(MAP.contains(at), "{name}");
            assert!(at.distance(in_picture(pin.at)) > 60.0, "{name}");
            if pin.small {
                let under = map::pick(chart, at - vec2(MAP.x, MAP.y));
                assert_ne!(under, Some(pin.country), "{name}");
            }
        }
    }
}

#[test]
fn a_chart_is_left_for_the_world_in_three_ways_and_the_sea_is_no_answer() {
    let out = Keys {
        backspace: true,
        back: true,
        ..Keys::default()
    };
    let mut game = ready(1, 3);
    for k in 0..3 {
        frame(&click(at(&game, Spot::Chart(1))), 1, &mut game);
        assert_eq!(game.chart(), 1);
        let keys = match k {
            0 => out,
            1 => typed(b'B'),
            _ => click(at(&game, Spot::Out)),
        };
        frame(&keys, 1, &mut game);
        assert_eq!(game.chart(), 0);
    }
    frame(&click(at(&game, Spot::Chart(1))), 1, &mut game);
    // The Atlantic.
    frame(&click(in_picture(vec2(60.0, 450.0))), 1, &mut game);
    assert_eq!(game.spot(), Spot::Nowhere);
    assert_eq!((game.world().pads, game.world().phase), (3, Phase::Reading));
    // The keys begin again from there.
    walk(&mut game, Way::Left);
    assert!(matches!(game.spot(), Spot::Pin(_)));
}

#[test]
fn the_autopilot_wins_and_a_game_can_be_lost_at_every_skill() {
    for skill in 1..=5 {
        assert_eq!(on("won", skill).showing(), "won", "skill {skill}");
        assert!(on("won", skill).act().score() > 0);
        assert_eq!(on("lost", skill).showing(), "lost", "skill {skill}");
    }
}

#[test]
fn escape_pauses_a_game_and_every_screen_opens() {
    let mut shell = on("play", 1);
    shell.answer(&Keys::default(), 100);
    shell.answer(&escape(), 1);
    assert_eq!(shell.showing(), "pause");
    for screen in ["title", "scores", "extra", "icon", "stamps"] {
        assert_eq!(on(screen, 1).showing(), screen);
    }
}

#[test]
fn the_album_opens_from_the_menu_and_is_paged_through_by_keys_and_by_mouse() {
    let mut shell = on("title", 1);
    let down = Keys {
        down: true,
        ..Keys::default()
    };
    shell.answer(&down, 1);
    shell.answer(&down, 1);
    shell.answer(&enter(), 1);
    assert_eq!(shell.showing(), "extra");
    shell.answer(&escape(), 1);
    assert_eq!(shell.showing(), "title");

    // Every place has the arrows come to it, in every part of the album.
    let mut props = Props::default();
    let mut seen = Vec::new();
    for leaf in 0..leaves() {
        props.browse.turn_to(leaf);
        for (k, &country) in on_leaf(leaf).iter().enumerate() {
            let pointed = Keys {
                pointer: place(k),
                ..Keys::default()
            };
            assert!(StampMystery::update_extra(
                &mut props,
                &pointed,
                &mut Audio::silent()
            ));
            assert_eq!(props.browse.spot(), Some(k));
            seen.push(country);
        }
    }
    seen.sort_unstable();
    let all: Vec<usize> = (0..facts::countries().len()).collect();
    assert_eq!(seen, all, "each country once");

    props.browse.turn_to(0);
    let mut turned = 0;
    for _ in 0..200 {
        StampMystery::update_extra(&mut props, &way(Way::Right), &mut Audio::silent());
        turned = turned.max(props.browse.leaf());
    }
    assert_eq!(turned, leaves() - 1);
    for _ in 0..200 {
        StampMystery::update_extra(&mut props, &way(Way::Left), &mut Audio::silent());
    }
    assert_eq!(props.browse.leaf(), 0);
}

#[test]
fn a_won_stamp_is_saved_at_once_and_can_be_read_again() {
    let folder = std::env::temp_dir().join(format!("stamp-album-{}", std::process::id()));
    let file = folder.join("new").join("album.txt");
    let mut props = Props::kept_in(Some(file.clone()));
    let country = on_leaf(0)[4];
    let mut game = StampMystery::with_letter(1, 1, country, vec![country], &props);
    wait(&mut game, 1.6);
    frame(&enter(), 1, &mut game);
    assert_eq!(game.world().phase, Phase::Solved);
    assert!(Album::load(&file).has(country));
    assert!(props.kept.album().has(country));
    // The next game knows of it, and so does the album after a new start.
    let next = StampMystery::new(1, 9, &props);
    assert_eq!(next.world().album.count(), 1);
    assert_eq!(Props::kept_in(Some(file.clone())).kept.album().count(), 1);

    let mut press =
        |keys: &Keys| StampMystery::update_extra(&mut props, keys, &mut Audio::silent());
    assert!(press(&click(place(4))));
    assert!(press(&click(place(4))), "closes the page, not the album");
    assert!(press(&click(place(4))));
    assert!(press(&escape()));
    assert!(!press(&escape()));
    // An empty place has nothing to read.
    press(&click(place(3)));
    assert_eq!(props.browse.reading(), None);

    // A folder that cannot be made does not stop the game.
    let nowhere = Props::kept_in(Some(file.join("album.txt")));
    nowhere.kept.add(country);
    assert!(nowhere.kept.album().has(country));
    std::fs::remove_dir_all(folder).unwrap();
}

fn full() -> Props {
    let props = Props::default();
    for country in 0..facts::countries().len() {
        props.kept.add(country);
    }
    props
}

#[test]
fn the_album_is_light_enough_empty_and_full() {
    let letters = Lettering::new();
    let mut worst = 0;
    for mut props in [Props::default(), full()] {
        for leaf in 0..leaves() {
            props.browse.turn_to(leaf);
            StampMystery::update_extra(&mut props, &way(Way::Down), &mut Audio::silent());
            let draw = |ink: &mut Ink| StampMystery::draw_extra(ink, &letters, &props, 1.0);
            let count = corners(draw);
            println!("album {leaf}: {count}");
            worst = worst.max(count);
        }
    }
    assert!(worst <= 40_000, "{worst}");
}

/// Every country has its page, its shape and its flag, which has up to 4000 points.
#[test]
fn every_countrys_own_page_is_light_enough() {
    let (letters, props) = (Lettering::new(), Props::default());
    let mut worst = (0, "");
    for (country, about) in facts::countries().iter().enumerate() {
        for why in [
            Why::Solved {
                points: 500,
                new: true,
            },
            Why::Missed,
            Why::Kept,
        ] {
            let page = Page::for_test(country, why, &props);
            // The gauges and what pops up come on top.
            let count = corners(|ink| page.draw(ink, &letters)) + 6_000;
            worst = worst.max((count, about.name));
        }
    }
    println!("own page: {worst:?}");
    assert!(worst.0 <= 40_000, "{worst:?}");
}

/// A text is made smaller until it is whole inside its room, so one that came out large enough
/// to read was neither cut nor out of its place.
#[test]
fn every_name_and_every_text_is_whole_and_large_enough_to_read() {
    let (letters, props) = (Lettering::new(), Props::default());
    let all = facts::countries();
    let mut small: Vec<(f32, String, String)> = Vec::new();
    let mut check = |least: f32, place: &str| {
        for (text, size) in take_fitted() {
            // Points and the names of keys have few letters in much room.
            if size < least && text.len() > 5 {
                small.push((size, place.to_owned(), text));
            }
        }
    };
    take_fitted();
    for secret in 0..all.len() {
        for (skill, choices, least) in [(1, 4, 23.0), (3, 9, 16.0), (4, 12, 15.0), (5, 16, 13.0)] {
            let page = (0..choices).map(|k| (secret + k) % all.len()).collect();
            let mut game = StampMystery::with_letter(skill, 1, secret, page, &props);
            game.wait(0.1);
            game.reveal(0);
            corners(|ink| game.draw_scene(ink, &letters, &props));
            check(least, "a page of countries");
        }
        let mut game = StampMystery::with_letter(5, 1, secret, vec![secret], &props);
        game.wait(0.1);
        for shown in 1..=game.world().clues.len() {
            game.reveal(shown);
            corners(|ink| game.draw_scene(ink, &letters, &props));
            check(12.0, "clues");
        }
        let mut game = StampMystery::with_letter(5, 3, secret, Vec::new(), &props);
        game.wait(0.1);
        game.look_at(map::best_chart(secret));
        game.reveal(3);
        corners(|ink| game.draw_scene(ink, &letters, &props));
        check(12.0, "a map letter");
        let page = Page::for_test(secret, Why::Missed, &props);
        corners(|ink| page.draw(ink, &letters));
        check(15.0, "its own page");
    }
    let mut props = full();
    for leaf in 0..leaves() {
        props.browse.turn_to(leaf);
        corners(|ink| StampMystery::draw_extra(ink, &letters, &props, 1.0));
        check(11.0, "the album");
    }
    small.sort_by(|a, b| a.0.total_cmp(&b.0));
    small.dedup();
    assert!(small.is_empty(), "{} are small: {small:?}", small.len());
}

/// The most detailed flags, the longest names and the longest texts together.
#[test]
fn a_page_with_everything_on_it_is_light_enough() {
    let (letters, props) = (Lettering::new(), Props::default());
    let all = facts::countries();
    let mut longest: Vec<usize> = (0..all.len()).collect();
    longest.sort_by_key(|&i| std::cmp::Reverse(all[i].name.len()));
    let mut heavy: Vec<usize> = (0..all.len()).collect();
    let points = |i: usize| -> usize {
        flags::large(i)
            .layers
            .iter()
            .map(|(_, points)| points.len())
            .sum()
    };
    heavy.sort_by_key(|&i| {
        let told = facts::text(Clue::Neighbours, i).len() * 20;
        std::cmp::Reverse(points(i) + told)
    });
    let mut worst = (0, "", 0);
    for (skill, choices) in [(5, 16), (4, 12), (3, 9)] {
        for &secret in &heavy[..12] {
            let mut page = longest[..choices - 1].to_vec();
            page.push(secret);
            let mut game = StampMystery::with_letter(skill, 1, secret, page, &props);
            game.wait(0.1);
            for shown in 1..=6 {
                game.reveal(shown);
                let count = weight(&game, &letters, &props);
                worst = worst.max((count, all[secret].name, shown));
            }
        }
    }
    println!("full page: {worst:?}");
    assert!(worst.0 <= 40_000, "{worst:?}");
}

#[test]
fn every_chart_is_light_enough_whatever_is_lit_up() {
    let (letters, props) = (Lettering::new(), Props::default());
    for chart in 0..map::charts().len() {
        let mut worst = (0, 0, "");
        for shown in 0..=3 {
            let mut game = StampMystery::with_letter(5, 3, 0, Vec::new(), &props);
            game.wait(0.1);
            game.reveal(shown);
            game.look_at(chart);
            for (spot, place) in game.targets() {
                let pointed = Keys {
                    pointer: place,
                    ..Keys::default()
                };
                frame(&pointed, 0, &mut game);
                assert_eq!(game.spot(), spot);
                let name = match spot {
                    Spot::Pin(country) => facts::countries()[country].name,
                    _ => "",
                };
                worst = worst.max((weight(&game, &letters, &props), shown, name));
            }
        }
        println!("{}: {worst:?}", map::charts()[chart].name);
        assert!(
            worst.0 <= 40_000,
            "{}: {worst:?}",
            map::charts()[chart].name
        );
    }
}

/// The words of the clues and the shape differ in weight from country to country.
#[test]
fn every_countrys_map_letter_is_light_enough_with_all_its_clues() {
    let (letters, props) = (Lettering::new(), Props::default());
    let sizes = (0..map::charts().len()).map(|chart| {
        let mut game = StampMystery::with_letter(5, 3, 0, Vec::new(), &props);
        game.wait(0.1);
        game.look_at(chart);
        (weight(&game, &letters, &props), chart)
    });
    let heaviest = sizes.max().unwrap().1;
    let mut worst = (0, "", "");
    for (secret, about) in facts::countries().iter().enumerate() {
        for chart in [heaviest, map::best_chart(secret)] {
            let mut game = StampMystery::with_letter(5, 3, secret, Vec::new(), &props);
            game.wait(0.1);
            for shown in 0..=3 {
                game.reveal(shown);
                game.look_at(chart);
                // Two wrong answers leave their crosses, and words that say what the last was.
                let wrong = game.targets().into_iter().filter(|(spot, _)| {
                    let Spot::Pin(country) = *spot else {
                        return false;
                    };
                    country != secret && facts::countries()[country].name.len() > 10
                });
                for (_, place) in wrong.take(if shown == 3 { 2 } else { 0 }) {
                    frame(&click(place), 1, &mut game);
                }
                for country in ["CN", "RU"].map(facts::by_code) {
                    let spot = country.map(Spot::Pin);
                    let place = game.targets().into_iter().find(|it| Some(it.0) == spot);
                    let pointed = Keys {
                        pointer: place.map_or(Vec2::ZERO, |it| it.1),
                        ..Keys::default()
                    };
                    frame(&pointed, 0, &mut game);
                    let count = weight(&game, &letters, &props);
                    worst = worst.max((count, about.name, map::charts()[chart].name));
                }
            }
        }
    }
    println!("map letter: {worst:?}");
    assert!(worst.0 <= 40_000, "{worst:?}");
}

/// Plays every letter, well and badly, and looks at a frame now and then.
#[test]
fn no_frame_of_a_game_is_too_much_for_a_raspberry_pi() {
    let (letters, props) = (Lettering::new(), Props::default());
    for skill in 1..=5 {
        let mut worst = (0, Phase::Arriving, 0);
        for badly in [false, true] {
            let mut game = StampMystery::new(skill, 3, &props);
            let mut step = 0;
            while !game.is_finished() {
                let keys = if badly {
                    game.give_up()
                } else {
                    game.autopilot()
                };
                frame(&keys, 1, &mut game);
                step += 1;
                if step % 29 == 0 || keys.click {
                    let world = game.world();
                    let count = weight(&game, &letters, &props);
                    worst = worst.max_by_count((count, world.phase, world.number));
                }
            }
        }
        println!("skill {skill}: {worst:?}");
        assert!(worst.0 <= 40_000, "skill {skill}: {worst:?}");
    }
}

trait ByCount {
    fn max_by_count(self, other: Self) -> Self;
}

impl ByCount for (usize, Phase, usize) {
    fn max_by_count(self, other: Self) -> Self {
        if other.0 > self.0 { other } else { self }
    }
}

/// The shell adds its menu or its strip for signing, so there must be room to spare.
#[test]
fn nor_is_the_title_an_ending_the_icon_or_the_sheet() {
    let props = StampMystery::props(true);
    let letters = Lettering::new();
    for k in 0..30 {
        let time = 0.93 * k as f32;
        let title = corners(|ink| StampMystery::draw_title(ink, &letters, &props, time));
        assert!(title <= 36_000, "title: {title}");
        let sheet = corners(|ink| StampMystery::draw_sheet(ink, &letters, &props, time));
        assert!(sheet <= 40_000, "sheet at {time}: {sheet}");
    }
    let icon = corners(|ink| StampMystery::draw_icon(ink, &letters, &props));
    assert!(icon <= 40_000, "icon: {icon}");
    for screen in ["won", "lost"] {
        let shell = on(screen, 3);
        for k in 0..12 {
            let age = 0.3 * k as f32;
            let end = corners(|ink| shell.act().draw_end(ink, &letters, &props, age));
            assert!(end <= 36_000, "{screen}: {end}");
        }
    }
}

#[test]
fn every_sound_that_the_code_names_has_its_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let code = std::fs::read_to_string(root.join("src/stamp_mystery_view/sound.rs")).unwrap();
    let mut names: Vec<&str> = code
        .lines()
        .filter(|line| line.contains("=> (\""))
        .filter_map(|line| line.split('"').nth(1))
        .collect();
    assert_eq!(names.len(), 13, "{names:?}");
    names.extend(["music_title", "music_play", "jingle_win", "jingle_lose"]);
    names.extend(["ui_move", "ui_select"]);
    for name in names {
        let file = root.join(format!("assets/stamp-mystery/audio/{name}.ogg"));
        assert!(file.is_file(), "{name}");
    }
}

#[test]
fn a_second_press_on_the_world_does_not_answer_on_the_chart() {
    let props = StampMystery::props(true);
    for secret in 0..facts::countries().len() {
        for (mouse, gap) in [(true, 9), (false, 9), (true, 20), (false, 20)] {
            let mut game = StampMystery::with_letter(5, 3, secret, Vec::new(), &props);
            wait(&mut game, 1.6);
            let place = at(&game, Spot::Chart(map::best_chart(secret)));
            frame(&click(place), gap, &mut game);
            assert!(game.chart() > 0);
            frame(&if mouse { click(place) } else { enter() }, 1, &mut game);
            assert_eq!(game.world().pads, 3);
            assert_eq!(game.world().phase, Phase::Reading);
        }
    }
}

#[test]
fn the_arrows_work_from_a_country_whose_pin_is_beyond_the_edge() {
    let props = StampMystery::props(true);
    for (name, code) in [("North America", "GY"), ("South America", "SN")] {
        let charts = map::charts().iter();
        let chart = charts.clone().position(|c| c.name == name).unwrap();
        let country = facts::by_code(code).unwrap();
        let mut game = StampMystery::with_letter(5, 3, country, Vec::new(), &props);
        wait(&mut game, 1.6);
        game.look_at(chart);

        let mut spots = (0..35_000).map(|i| vec2((i % 250) as f32, (i / 250) as f32) * 4.0 + 1.0);
        let sliver = spots.find(|&at| map::pick(chart, at) == Some(country));
        let pointer = in_picture(sliver.unwrap());
        let rest = Keys {
            pointer,
            ..Keys::default()
        };
        frame(&rest, 1, &mut game);
        assert_eq!(game.spot(), Spot::Pin(country));
        let press = Keys {
            way: Some(Way::Left),
            ..rest
        };
        frame(&press, 1, &mut game);
        assert_ne!(game.spot(), Spot::Pin(country), "{name}");
    }
}

#[test]
fn a_high_score_can_be_signed_with_the_mouse() {
    let mut shell = on("won", 1);
    let done = click(vec2(1_150.0, 684.0));
    let elsewhere = click(vec2(640.0, 300.0));
    // The last click of the game must not sign.
    shell.answer(&done, 6);
    for _ in 0..2 {
        shell.answer(&elsewhere, 60);
        assert_eq!(shell.showing(), "won");
    }
    // One click signs and shows the place, and the next goes on.
    shell.answer(&done, 1);
    assert_eq!(shell.showing(), "won");
    shell.answer(&elsewhere, 1);
    assert_eq!(shell.showing(), "title");
}
