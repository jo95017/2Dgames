//! The title, both endings, the icon, and a sheet of all the pictures.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::book::{self, GOLD, PAPER, RED, SHADE, WORDS, magnifier, rays, tweezers};
use super::collection::{self, Browse};
use super::game::StampMystery;
use super::kit::{INK, WHITE};
use super::pictures;
use super::props::Props;
use super::robin::{self, Mood, Pose, robin, stamper};
use super::stamps::{Face, STAMP, Shown};
use super::words;
use crate::shared::carved;
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::hash;
use crate::stamp_mystery::facts::{self, Clue};
use crate::stamp_mystery::{Album, LETTERS, World, map};

/// The country whose clue has this picture, with nothing truer drawn for it.
fn shows(clue: Clue, kind: &str) -> usize {
    let has = |&country: &usize| {
        facts::picture(clue, country) == Some(kind) && !pictures::is_special(clue, country)
    };
    (0..facts::countries().len()).find(has).unwrap_or(0)
}

fn scene(ink: &mut Ink, dark: Color, light: Color, from: Vec2, turn: f32) {
    ink.rect(-20.0, -20.0, 1_320.0, 760.0, dark);
    rays(ink, from, 13, turn, light);
}

/// An open book seen from in front, with a stack of pages on each side. `at` is the lower end
/// of its fold.
fn open_book(ink: &mut Ink, at: Vec2, size: f32, cover: Color) {
    let p = |x: f32, y: f32| at + vec2(x, -y) * size;
    let shadow = [
        p(-420.0, -34.0),
        p(420.0, -34.0),
        p(380.0, 40.0),
        p(-380.0, 40.0),
    ];
    ink.convex(&shadow, fade(INK, 0.45));
    for side in [-1.0, 1.0] {
        let quad = |points: [(f32, f32); 4]| points.map(|(x, y)| p(x * side, y));
        ink.convex(
            &quad([(0.0, -22.0), (412.0, -14.0), (366.0, 140.0), (0.0, 116.0)]),
            cover,
        );
        ink.convex(
            &quad([(0.0, -22.0), (412.0, -14.0), (410.0, -4.0), (0.0, -10.0)]),
            mix(cover, WHITE, 0.3),
        );
        for k in 0..4 {
            let up = 5.0 * k as f32;
            let colour = if k % 2 == 0 { SHADE } else { PAPER };
            ink.convex(
                &quad([
                    (0.0, -10.0 + up),
                    (398.0, up),
                    (356.0, 138.0 + up),
                    (0.0, 114.0 + up),
                ]),
                colour,
            );
        }
        // The page curls up out of the fold, in planes.
        let tones = if side < 0.0 {
            [0.5, 0.0, 0.0]
        } else {
            [0.95, 0.5, 0.2]
        };
        let bends = [
            (0.0, 6.0, 128.0),
            (90.0, 30.0, 150.0),
            (230.0, 32.0, 160.0),
            (394.0, 20.0, 154.0),
        ];
        for k in 0..3 {
            let ((x0, low0, high0), (x1, low1, high1)) = (bends[k], bends[k + 1]);
            let back = |x: f32| x * 0.9;
            ink.convex(
                &quad([(x0, low0), (x1, low1), (back(x1), high1), (back(x0), high0)]),
                mix(PAPER, SHADE, tones[k]),
            );
        }
    }
}

/// Little stamps that rain down for joy.
pub fn confetti(ink: &mut Ink, time: f32, count: usize) {
    let colours = [
        RED,
        GOLD,
        hex(0x20a8a0),
        hex(0x8c48d8),
        hex(0x3c78e8),
        hex(0xf078b0),
    ];
    for k in 0..count {
        let salt = |n: i64| hash(77, k as i64 * 4 + n);
        let speed = 60.0 + 70.0 * salt(0);
        let y = (salt(1) * 800.0 + time * speed) % 800.0 - 50.0;
        let x = salt(2) * 1_280.0 + 24.0 * (time * 1.7 + salt(3) * TAU).sin();
        let turn = Vec2::from_angle(time * (1.0 + 2.0 * salt(3)) + salt(1) * TAU);
        let quad = |half: f32| {
            [(-1.0, -1.1), (1.0, -1.1), (1.0, 1.1), (-1.0, 1.1)]
                .map(|(a, b)| vec2(x, y) + turn.rotate(vec2(a, b) * half))
        };
        ink.convex(&quad(9.0), WHITE);
        ink.convex(&quad(6.2), colours[k % colours.len()]);
    }
}

/// The game's name, carved, with its top left corner here.
fn name(ink: &mut Ink, at: Vec2, across: f32) {
    carved::carved(
        ink,
        "THE",
        at + vec2(4.0, 0.0),
        across * 0.13,
        hex(0x8ce0e8),
    );
    let first = across / carved::wide("STAMP", 1.0);
    let second = across / carved::wide("MYSTERY", 1.0);
    let y = across * 0.165;
    carved::carved(ink, "STAMP", at + vec2(0.0, y), first, hex(0xffc838));
    carved::carved(
        ink,
        "MYSTERY",
        at + vec2(0.0, y + first * 1.1),
        second,
        WHITE,
    );
}

pub fn title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    let heart = vec2(872.0, 500.0);
    scene(ink, hex(0x241468), hex(0x3c2090), heart, time * 0.012);
    // The light that comes out of the book.
    for (radius, share) in [(420.0, 0.12), (300.0, 0.16), (190.0, 0.22)] {
        ink.circle(heart - vec2(0.0, 60.0), radius, fade(hex(0xff7850), share));
    }
    ink.rect(-20.0, 556.0, 1_320.0, 80.0, hex(0x5c1440));
    ink.rect(-20.0, 556.0, 1_320.0, 4.0, hex(0xa82c5c));
    open_book(ink, vec2(872.0, 606.0), 1.0, hex(0xb01c44));

    // Stamps fly up out of it, the furthest first.
    let stamps = [
        (Clue::Landmark, "volcano", 624.0, 262.0, 0.96, 0.22),
        (Clue::Taste, "toucan", 1_176.0, 226.0, 1.0, -0.24),
        (Clue::Landmark, "castle", 706.0, 116.0, 0.86, 0.12),
        (Clue::Taste, "panda", 1_050.0, 104.0, 0.86, -0.12),
        (Clue::Taste, "tiger", 772.0, 276.0, 1.2, 0.08),
        (Clue::Landmark, "tomb", 1_004.0, 290.0, 1.16, -0.07),
    ];
    for (k, (clue, kind, x, y, scale, lean)) in stamps.into_iter().enumerate() {
        let sway = time * 0.9 + k as f32 * 1.7;
        let at = vec2(x, y + 7.0 * sway.sin());
        Shown::new(at, scale)
            .turned(lean + 0.02 * (sway * 0.7).cos())
            .lifted(14.0)
            .draw(
                ink,
                letters,
                &props.prints,
                Face::Clue(clue, shows(clue, kind)),
            );
    }

    // He rides his rubber stamp over the open pages.
    let bounce = (time * 2.2).sin().abs();
    let at = vec2(886.0, 566.0 - 26.0 * bounce);
    ink.ellipse(
        vec2(890.0, 566.0),
        vec2(82.0 - 14.0 * bounce, 13.0),
        fade(INK, 0.4),
    );
    stamper(ink, at, 1.12, RED);
    let pose = Pose {
        mood: Mood::Glad,
        look: vec2(-0.3, 0.3),
        time,
    };
    let feet = at - vec2(0.0, 111.0);
    robin::figure(&mut super::kit::Art::moving(ink, feet, 1.16), &pose);
    magnifier(ink, vec2(1_176.0, 522.0), 46.0, 0.5);
    tweezers(ink, vec2(500.0, 588.0), -0.3, 170.0);

    name(ink, vec2(52.0, 32.0), 440.0);
    let style = Style::new(18.0, hex(0xffd8b0)).weight(0.2).spread(0.05);
    for (k, line) in ["EIGHT LETTERS. NO COUNTRIES.", "CAN YOU HELP?"]
        .into_iter()
        .enumerate()
    {
        letters.write(ink, line, vec2(56.0, 314.0 + 27.0 * k as f32), &style);
    }
}

/// A sheet of paper with a heading and lines, for the endings.
fn notice(ink: &mut Ink, letters: &Lettering, place: Rect, head: &str, text: &str, score: u32) {
    let colour = hex(0x241058);
    ink.rect(
        place.x + 9.0,
        place.y + 11.0,
        place.w,
        place.h,
        fade(INK, 0.5),
    );
    ink.rect(place.x, place.y, place.w, place.h, PAPER);
    ink.convex(
        &[
            vec2(place.x, place.y),
            vec2(place.x + place.w * 0.55, place.y),
            vec2(place.x + place.w * 0.2, place.bottom()),
            vec2(place.x, place.bottom()),
        ],
        hex(0xfff8e6),
    );
    let edge = book::grown(place, -11.0);
    let line = [
        vec2(edge.x, edge.y),
        vec2(edge.right(), edge.y),
        vec2(edge.right(), edge.bottom()),
        vec2(edge.x, edge.bottom()),
    ];
    ink.stroke(&line, 3.0, RED, true);
    let middle = place.x + place.w / 2.0;
    let style = Style::new(58.0, RED).weight(0.21).centred();
    let wide = place.w - 64.0;
    let block = words::fit(letters, head, &style, vec2(wide, 142.0));
    block.write(ink, letters, vec2(middle, place.y + 38.0));
    let style = Style::new(24.0, WORDS).weight(0.18).centred();
    let y = place.y + 38.0 + block.tall + 28.0;
    words::fit(letters, text, &style, vec2(wide, 130.0)).write(ink, letters, vec2(middle, y));
    let small = Style::new(20.0, colour).weight(0.2).spread(0.08).centred();
    letters.write(ink, "SCORE", vec2(middle, place.bottom() - 148.0), &small);
    let large = Style::new(80.0, colour).weight(0.2).centred();
    letters.write(
        ink,
        &score.to_string(),
        vec2(middle, place.bottom() - 114.0),
        &large,
    );
}

pub fn won(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    let heart = vec2(904.0, 400.0);
    scene(ink, hex(0x0c6458), hex(0x18907c), heart, age * 0.02);
    ink.rect(-20.0, 556.0, 1_320.0, 80.0, hex(0x5c1440));
    ink.rect(-20.0, 556.0, 1_320.0, 4.0, hex(0xa82c5c));
    open_book(ink, vec2(904.0, 610.0), 0.94, hex(0x2844a8));
    // The stamps of this game, in a half circle over the book.
    for (k, &country) in world.letters.iter().enumerate() {
        let t = ((age - 0.1 * k as f32) / 0.5).clamp(0.0, 1.0);
        let grown = 1.0 - (1.0 - t) * (1.0 - t);
        let share = k as f32 / (LETTERS - 1) as f32;
        let turn = PI * (0.98 - 0.96 * share);
        let target = heart + vec2(turn.cos() * 290.0, 26.0 - turn.sin() * 296.0);
        let at = heart.lerp(target, grown) + vec2(0.0, 5.0 * (age * 1.4 + k as f32).sin());
        if t > 0.0 {
            Shown::new(at, 0.68 * grown.max(0.2))
                .turned((0.5 - share) * 0.7)
                .lifted(9.0)
                .draw(ink, letters, &props.prints, Face::Country(country));
        }
    }
    let feet = vec2(904.0, 560.0);
    ink.ellipse(feet, vec2(100.0, 14.0), fade(INK, 0.4));
    let pose = Pose {
        mood: Mood::Glad,
        look: vec2(0.0, 0.4),
        time: age,
    };
    robin(ink, feet, 1.9, &pose);
    confetti(ink, age, 40);
    let count = props.kept.album().count().max(world.album.count());
    let text = format!(
        "Every letter is on its way. {count} of {} stamps are in the album.",
        facts::countries().len()
    );
    let place = Rect::new(44.0, 40.0, 470.0, 530.0);
    notice(ink, letters, place, "ALL POSTED!", &text, world.score);
}

pub fn lost(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    let heart = vec2(900.0, 210.0);
    scene(ink, hex(0x1c2468), hex(0x24307c), heart, 0.1);
    // The rain that began it all runs down the window.
    let glass = Rect::new(570.0, 34.0, 660.0, 390.0);
    ink.rect(
        glass.x - 12.0,
        glass.y - 12.0,
        glass.w + 24.0,
        glass.h + 24.0,
        hex(0x7c2c50),
    );
    ink.rect(glass.x, glass.y, glass.w, glass.h, hex(0x3c5cb0));
    ink.convex(
        &[
            vec2(glass.x, glass.y),
            vec2(glass.x + 420.0, glass.y),
            vec2(glass.x + 190.0, glass.bottom()),
            vec2(glass.x, glass.bottom()),
        ],
        hex(0x4c70c8),
    );
    for k in 0..34 {
        let salt = |n: i64| hash(31, k * 4 + n);
        let x = glass.x + 14.0 + salt(0) * (glass.w - 34.0);
        let y = glass.y + (salt(1) * 340.0 + age * (150.0 + 160.0 * salt(2))) % (glass.h - 44.0);
        let long = 16.0 + 18.0 * salt(3);
        ink.line(vec2(x + 5.0, y), vec2(x, y + long), 3.0, hex(0xa8d0ff));
    }
    let bar = hex(0x9c3c5c);
    ink.rect(glass.x + glass.w / 2.0 - 6.0, glass.y, 12.0, glass.h, bar);
    ink.rect(glass.x, glass.y + glass.h / 2.0 - 6.0, glass.w, 12.0, bar);
    ink.rect(
        glass.x - 26.0,
        glass.bottom() + 6.0,
        glass.w + 52.0,
        16.0,
        hex(0xb84c68),
    );

    ink.rect(-20.0, 500.0, 1_320.0, 140.0, hex(0x4c1448));
    ink.rect(-20.0, 500.0, 1_320.0, 4.0, hex(0x8c2c64));
    let letter = Rect::new(956.0, 430.0, 268.0, 164.0);
    book::envelope(ink, letters, letter, hex(0x3c64e0));
    Shown::new(vec2(660.0, 512.0), 0.76).turned(0.24).draw(
        ink,
        letters,
        &props.prints,
        Face::Country(world.secret),
    );
    // Three empty tins, and what was in them.
    let feet = vec2(850.0, 588.0);
    ink.ellipse(feet + vec2(6.0, -2.0), vec2(150.0, 21.0), hex(0x3048b8));
    ink.ellipse(feet + vec2(-22.0, -6.0), vec2(100.0, 11.0), hex(0x5c78e0));
    let pose = Pose {
        mood: Mood::Sad,
        look: vec2(-0.5, -0.4),
        time: age,
    };
    robin(ink, feet, 1.7, &pose);
    for (k, (x, y)) in [(586.0, 590.0), (736.0, 602.0), (948.0, 598.0)]
        .into_iter()
        .enumerate()
    {
        book::ink_pad(ink, vec2(x, y), 1.1 + 0.1 * k as f32, false);
    }
    let posted = world.number - 1;
    let text = format!(
        "{posted} of {LETTERS} letters went off today. The others can wait until tomorrow's post."
    );
    let place = Rect::new(44.0, 40.0, 470.0, 530.0);
    notice(ink, letters, place, "OUT OF INK", &text, world.score);
}

pub fn icon(ink: &mut Ink, letters: &Lettering, props: &Props) {
    let middle = vec2(640.0, 360.0);
    ink.rect(280.0, 0.0, 720.0, 720.0, hex(0x2c1880));
    for k in 0..12 {
        let way = |share: f32| Vec2::from_angle((k as f32 + share) / 12.0 * TAU + 0.12);
        // Cut to the square, so that nothing is painted beside it.
        let reach = |way: Vec2| way * 360.0 / way.abs().max_element();
        let (a, b) = (reach(way(0.0)), reach(way(0.5)));
        ink.convex(&[middle, middle + a, middle + b], hex(0x4428b0));
    }
    let shown = Shown::new(middle + vec2(-4.0, -6.0), 2.72)
        .turned(0.07)
        .lifted(10.0);
    shown.draw(ink, letters, &props.prints, Face::Robin);
}

/// Every picture on a stamp, a page at a time.
fn posters(ink: &mut Ink, letters: &Lettering, props: &Props, page: usize) {
    const ACROSS: usize = 9;
    const DOWN: usize = 3;
    ink.rect(0.0, 0.0, 1_280.0, 720.0, hex(0x241058));
    let mut faces: Vec<(String, Face)> = Vec::new();
    for clue in [Clue::Taste, Clue::Landmark] {
        for kind in facts::pictures(clue) {
            faces.push((kind.to_owned(), Face::Clue(clue, shows(clue, kind))));
        }
        for country in 0..facts::countries().len() {
            if pictures::is_special(clue, country) {
                let kind = facts::picture(clue, country).unwrap_or_default();
                let code = facts::countries()[country].code;
                faces.push((format!("{kind} {code}"), Face::Clue(clue, country)));
            }
        }
    }
    faces.push((
        "neighbours".to_owned(),
        Face::Clue(Clue::Neighbours, shows(Clue::Landmark, "tomb")),
    ));
    faces.push(("capital".to_owned(), Face::Clue(Clue::Capital, 0)));
    faces.push(("robin".to_owned(), Face::Robin));
    let some = faces.iter().skip(page * ACROSS * DOWN).take(ACROSS * DOWN);
    for (k, (name, face)) in some.enumerate() {
        let at = vec2(
            72.0 + 142.0 * (k % ACROSS) as f32,
            108.0 + 236.0 * (k / ACROSS) as f32,
        );
        Shown::new(at, 0.68).draw(ink, letters, &props.prints, *face);
        let style = Style::new(15.0, PAPER).weight(0.19).centred().light();
        letters.write(ink, name, at + vec2(0.0, STAMP.y * 0.34 + 14.0), &style);
    }
}

/// Pages of the sheet that show pictures.
const POSTERS: usize = 7;
/// And those that show letters.
const LETTER_PAGES: usize = 10;

/// The album with some of its stamps, and then with all.
fn albums(ink: &mut Ink, letters: &Lettering, props: &Props, page: usize, time: f32) {
    let full = page >= collection::leaves();
    let mut album = Album::default();
    for country in 0..facts::countries().len() {
        if full || hash(5, country as i64) < 0.4 {
            album.add(country);
        }
    }
    let mut browse = Browse::default();
    browse.turn_to(page % collection::leaves());
    collection::opened(ink, letters, props, (&browse, &album), time);
}

/// A page a second: all the pictures, then the pages of a letter at their fullest, every chart
/// and the album.
pub fn sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    let page = time as usize;
    if page < POSTERS {
        posters(ink, letters, props, page);
        return;
    }
    let find = |code: &str| facts::by_code(code).unwrap_or(0);
    let list = |codes: &str| codes.split(' ').map(find).collect::<Vec<_>>();
    let long = "CD VC FM CF ST BA CG AG KN AE TT GQ PG IE DO MK";
    let charts = map::charts().len();
    let albums_from = POSTERS + LETTER_PAGES + charts;
    if page >= albums_from {
        let page = (page - albums_from) % (collection::leaves() * 2);
        albums(ink, letters, props, page, time);
        return;
    }
    let mut game = match page - POSTERS {
        0 => StampMystery::with_letter(5, 1, find("CD"), list(long), props),
        1 => StampMystery::with_letter(5, 4, find("VC"), list(long), props),
        2 => StampMystery::with_letter(4, 5, find("CN"), list(long)[..12].to_vec(), props),
        3 => StampMystery::with_letter(3, 7, find("BR"), list("BR FR JP EG AU IN CA IT ES"), props),
        4 => StampMystery::with_letter(2, 8, find("NP"), list("NP CH FR JP BR PG"), props),
        5 => StampMystery::with_letter(1, 1, find("MX"), list("MX FR JP BR"), props),
        6 => StampMystery::with_letter(5, 1, find("CD"), list(long), props),
        7 => StampMystery::with_letter(5, 3, find("AT"), Vec::new(), props),
        8 => StampMystery::with_letter(3, 2, find("PE"), list("PE FR JP EG AU IN CA IT ES"), props),
        9 => StampMystery::with_letter(1, 2, find("JP"), list("JP FR IN BR"), props),
        k => {
            let k = k - LETTER_PAGES;
            let secret = [
                "CD", "CH", "BA", "SA", "KZ", "CN", "DZ", "RW", "ZW", "CA", "GT", "VC", "BR", "FM",
            ];
            StampMystery::with_letter(5, 3, find(secret[k % secret.len()]), Vec::new(), props)
        }
    };
    let shown = [1, 6, 3, 6, 5, 2, 1, 1, 1, 1].get(page - POSTERS).copied();
    game.wait(time.fract());
    // The letter has arrived.
    game.answer(&[], 0.02);
    game.reveal(shown.unwrap_or(page % 4));
    match page - POSTERS {
        // Wrong once, on both kinds of letter, for the third time, and right.
        6 => game.answer(&["VC"], time.fract()),
        7 => {
            game.look_at(map::best_chart(find("AT")));
            game.answer(&["HU"], time.fract());
        }
        8 => game.answer(&["FR", "JP", "EG"], time.fract() * 3.0),
        9 => game.answer(&["JP"], time.fract() * 4.0),
        k if k >= LETTER_PAGES => game.look_at(k - LETTER_PAGES),
        _ => {}
    }
    game.scene(ink, letters, props);
    game.front(ink, letters);
}
