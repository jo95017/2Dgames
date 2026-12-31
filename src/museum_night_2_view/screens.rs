//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::armour::{Sleeper, teddy};
use super::brush::{Brush, CREAM, DARK, GOLD};
use super::building::wall;
use super::dinosaurs::{Kit, Stand};
use super::exhibits::{attic, gifts, music, tea, toys};
use super::goose::Goose;
use super::halls::{ALL, Paper};
use super::kid::{Doing, Kid, beam};
use crate::museum_night::{HALLS, World};
use crate::shared::carved::museum_night;
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::hash;

const NIGHT: Color = hex(0x241668);
const SKY: Color = hex(0x7cc8ff);

/// The pictures that keep still, and the bones that are in them.
pub struct Stages {
    title: Print,
    /// Drawn facing right, as they all are, and shown the other way round.
    tall: Kit,
    parade: Print,
    cabinet: Print,
    bedtime: Print,
    skull: Kit,
}

/// The one on the title and the icon, which is Parasaurolophus: nobody else has such a crest.
const TITLE: usize = 4;

/// Where it stands.
const PLACE: Vec2 = vec2(908.0, 596.0);

impl Stages {
    pub fn new() -> Self {
        Self {
            title: Print::new(1.5, house),
            tall: Kit::new(TITLE, Stand::new(TITLE, PLACE, vec2(740.0, 440.0))),
            parade: Print::new(1.5, parade),
            cabinet: Print::new(1.5, cabinet),
            bedtime: Print::new(1.5, bedtime),
            skull: Kit::new(
                TITLE,
                Stand::new(TITLE, vec2(150.0, 836.0), vec2(1_580.0, 3_000.0)),
            ),
        }
    }
}

/// A board that a storey stands on.
fn board(ink: &mut Ink, left: f32, right: f32, y: f32) {
    let trim = hex(0xe04860);
    ink.rect(left, y + 18.0, right - left, 14.0, fade(DARK, 0.4));
    ink.rect(left, y - 2.0, right - left, 22.0, DARK);
    ink.rect(left, y, right - left, 18.0, trim);
    ink.rect(left, y + 12.0, right - left, 6.0, mix(trim, DARK, 0.45));
    ink.rect(left, y, right - left, 6.0, CREAM);
}

/// The museum cut open: small rooms all round, and a great one in the middle.
fn house(ink: &mut Ink) {
    ink.rect(-20.0, -20.0, 1_320.0, 760.0, hex(0x16104c));
    // The room behind the name, and the one behind the menu.
    wall(
        ink,
        &(560.0, hex(0x6a1c78), Paper::Checks),
        -20.0,
        -10.0,
        296.0,
    );
    wall(
        ink,
        &(560.0, hex(0x0c5c74), Paper::Stripes),
        -20.0,
        296.0,
        620.0,
    );
    // The great hall, with a round window.
    let hall = hex(0x3a2a9c);
    wall(ink, &(1_120.0, hall, Paper::Checks), 560.0, -10.0, 620.0);
    let moon = vec2(850.0, 190.0);
    ink.circle(moon, 172.0, GOLD);
    ink.circle(moon, 160.0, hex(0x101050));
    ink.circle(moon, 128.0, hex(0x1c2c80));
    ink.circle(moon, 96.0, hex(0xffecb0));
    ink.circle(moon + vec2(-30.0, -24.0), 17.0, hex(0xf0d08c));
    ink.circle(moon + vec2(26.0, 20.0), 24.0, hex(0xf0d08c));
    ink.circle(moon + vec2(34.0, -44.0), 10.0, hex(0xf0d08c));
    for turn in [0.0, 1.0] {
        let way = Vec2::from_angle(turn * std::f32::consts::FRAC_PI_2);
        ink.line(moon - way * 160.0, moon + way * 160.0, 6.0, GOLD);
    }
    // Rooms like shelves at the right.
    let rooms: [(Color, Paper, f32, f32); 4] = [
        (hex(0xa01c50), Paper::Stripes, -10.0, 146.0),
        (hex(0x0c7850), Paper::Stripes, 146.0, 302.0),
        (hex(0xb8641c), Paper::Checks, 302.0, 458.0),
        (hex(0x1c50b8), Paper::Stripes, 458.0, 620.0),
    ];
    for (colour, paper, top, foot) in rooms {
        wall(ink, &(1_300.0, colour, paper), 1_120.0, top, foot);
    }
    gifts::globe(&mut Brush::small(ink, vec2(1_162.0, 146.0), 1.0));
    toys::kite(&mut Brush::small(ink, vec2(1_232.0, 74.0), 1.0));
    toys::house(&mut Brush::small(ink, vec2(1_172.0, 302.0), 1.0));
    toys::top(&mut Brush::small(ink, vec2(1_246.0, 302.0), 0.9));
    // The tail comes through the third.
    tea::teapot(&mut Brush::small(ink, vec2(1_190.0, 458.0), 0.8));
    music::cello(&mut Brush::small(ink, vec2(1_156.0, 596.0), 1.0));
    toys::blocks(&mut Brush::small(ink, vec2(1_232.0, 596.0), 1.0));
    ink.rect(1_120.0, -20.0, 180.0, 640.0, fade(hex(0x180c48), 0.24));
    tea::menu(&mut Brush::small(ink, vec2(494.0, 420.0), 1.0));
    attic::lamp(&mut Brush::small(ink, vec2(494.0, 596.0), 1.2));
    for y in [146.0, 302.0, 458.0] {
        board(ink, 1_114.0, 1_300.0, y);
    }
    board(ink, -20.0, 566.0, 296.0);
    ink.rect(556.0, -20.0, 12.0, 640.0, DARK);
    ink.rect(559.0, -20.0, 4.0, 640.0, GOLD);
    ink.rect(1_112.0, -20.0, 12.0, 640.0, DARK);
    ink.rect(1_115.0, -20.0, 4.0, 640.0, GOLD);
    board(ink, -20.0, 1_300.0, 594.0);
}

fn mirrored(at: Vec2) -> Vec2 {
    vec2(2.0 * PLACE.x - at.x, at.y)
}

pub fn title(ink: &mut Ink, letters: &Lettering, stages: &Stages, time: f32) {
    ink.print(&stages.title);
    let nod = 0.012 * (time * 1.3).sin();
    stages.tall.show(ink, |which| {
        let head = which == 0;
        Some(move |at: Vec2| {
            let at = mirrored(at);
            // Its head turns a little, as if it had heard something.
            if head {
                let neck = vec2(641.0, 338.0);
                neck + Vec2::from_angle(nod * 3.0).rotate(at - neck)
            } else {
                at
            }
        })
    });
    let walks = time % 16.0;
    let sleeper = Sleeper {
        facing: -1.0,
        turn: time * 0.8,
        snoring: !(3.0..12.0).contains(&walks),
        rattled: 0.0,
        time,
    };
    let x = 1_064.0 - 26.0 * (walks.clamp(3.0, 12.0) - 3.0) / 9.0;
    sleeper.draw(ink, vec2(x, 598.0), 176.0);
    let feet = vec2(664.0, 598.0);
    beam(ink, feet, 200.0, 1.0, 380.0);
    let doing = if time % 7.0 > 5.4 {
        Doing::Cheering
    } else {
        Doing::Waiting(time)
    };
    Kid::new(doing, 1.0, time).draw(ink, feet, 200.0, true);
    let honk = ((time * 0.9).sin() * 3.0 - 1.6).clamp(0.0, 1.0);
    let goose = Goose {
        facing: -1.0,
        time,
        honk,
        stands: true,
    };
    goose.draw(ink, vec2(846.0, 598.0), 96.0);
    if honk > 0.5 {
        let spot = |x: f32, y: f32| vec2(806.0 + x, 470.0 + y);
        let bubble = [
            spot(-62.0, -14.0),
            spot(-54.0, 26.0),
            spot(-6.0, 28.0),
            spot(4.0, 50.0),
            spot(14.0, 28.0),
            spot(62.0, 24.0),
            spot(56.0, -18.0),
        ];
        super::brush::fill(ink, &bubble, DARK);
        let style = Style::new(25.0, CREAM)
            .weight(0.2)
            .spread(0.05)
            .lightest()
            .centred();
        letters.write(ink, "HONK!", spot(0.0, -7.0), &style);
    }
    museum_night(
        ink,
        "II",
        vec2(48.0, 42.0),
        470.0,
        [CREAM, GOLD, hex(0x5fe0a0)],
    );
    let style = Style::new(14.0, CREAM)
        .weight(0.19)
        .spread(0.05)
        .narrow(0.92)
        .lightest();
    letters.write(
        ink,
        "THE DINOSAURS HAVE COME TO BITS.",
        vec2(56.0, 257.0),
        &style,
    );
    letters.write(
        ink,
        "EVERYBODY ELSE IS ASLEEP. NEARLY.",
        vec2(56.0, 277.0),
        &style,
    );
}

/// Eight rooms, each with its dinosaur.
fn cabinet(ink: &mut Ink) {
    ink.rect(-20.0, -20.0, 1_320.0, 760.0, hex(0x16104c));
    for hall in 1..=HALLS {
        let (column, row) = ((hall - 1) % 2, (hall - 1) / 2);
        let left = 566.0 + 356.0 * column as f32;
        let top = 6.0 + 150.0 * row as f32;
        let room = &ALL[hall - 1].storeys[1][row % 2];
        wall(ink, &(left + 350.0, room.1, room.2), left, top, top + 146.0);
        ink.rect(left, top, 350.0, 146.0, fade(DARK, 0.25));
        board(ink, left - 4.0, left + 354.0, top + 134.0);
    }
    for x in [556.0, 912.0, 1_268.0] {
        ink.rect(x, -20.0, 12.0, 650.0, DARK);
        ink.rect(x + 3.0, -20.0, 4.0, 650.0, GOLD);
    }
    wall(
        ink,
        &(556.0, hex(0x6a1c78), Paper::Stripes),
        -20.0,
        -10.0,
        620.0,
    );
}

fn parade(ink: &mut Ink) {
    for hall in 1..=HALLS {
        let (column, row) = ((hall - 1) % 2, (hall - 1) / 2);
        let foot = vec2(743.0 + 356.0 * column as f32, 139.0 + 150.0 * row as f32);
        let stand = Stand::new(hall, foot, vec2(290.0, 94.0));
        super::dinosaurs::draw(ink, hall, &stand, |_| true);
    }
}

type Line<'a> = (&'a str, f32, f32, Color);

fn sheet(ink: &mut Ink, letters: &Lettering, size: Vec2, lines: &[Line]) {
    panel(ink, vec2(30.0, 30.0), size, NIGHT);
    for &(text, y, high, colour) in lines {
        let style = Style::new(high, colour)
            .weight(0.19)
            .spread(0.03)
            .narrow(0.94)
            .centred();
        let style = if high < 30.0 {
            style.lightest()
        } else {
            style.light()
        };
        let wide = letters.width(text, &style);
        let style = style.narrow(0.94 * ((size.x - 50.0) / wide).min(1.0));
        raised(
            ink,
            letters,
            text,
            vec2(30.0 + size.x / 2.0, y),
            &style,
            pressed(),
        );
    }
}

pub fn won(ink: &mut Ink, letters: &Lettering, stages: &Stages, world: &World, age: f32) {
    ink.print(&stages.cabinet);
    ink.print_by(&stages.parade, |at| {
        // Each room dances in its turn.
        let phase = (at.x / 356.0).floor() + (at.y / 150.0).floor() * 1.7;
        let floor = 139.0 + 150.0 * ((at.y - 6.0) / 150.0).floor();
        let beat = (age * 5.0 + phase).sin().max(0.0);
        vec2(
            at.x,
            floor + (at.y - floor) * (1.0 + 0.05 * beat) - 3.0 * beat,
        )
    });
    confetti(ink, age);
    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let torches = match world.torches {
        1 => "ONE TORCH STILL ON".to_owned(),
        left => format!("{left} TORCHES STILL ON"),
    };
    sheet(
        ink,
        letters,
        vec2(500.0, 344.0),
        &[
            ("EVERY BONE", 62.0, 50.0, GOLD),
            ("IN ITS PLACE", 124.0, 50.0, GOLD),
            ("NOBODY WILL EVER BELIEVE YOU", 200.0, 19.0, CREAM),
            ("SCORE", 238.0, 17.0, SKY),
            (&shown.to_string(), 264.0, 48.0, CREAM),
            (&torches, 334.0, 17.0, CREAM),
        ],
    );
    ink.rect(-20.0, 594.0, 576.0, 40.0, DARK);
    board(ink, -20.0, 562.0, 596.0);
    let sleeper = Sleeper {
        facing: 1.0,
        turn: age * 0.5,
        snoring: true,
        rattled: 0.0,
        time: age,
    };
    sleeper.draw(ink, vec2(110.0, 598.0), 168.0);
    Kid::new(Doing::Cheering, 1.0, age).draw(ink, vec2(290.0, 598.0), 164.0, true);
    // It is as near to pleased as it gets.
    let goose = Goose {
        facing: -1.0,
        time: age,
        honk: (age * 3.0).sin().max(0.0),
        stands: true,
    };
    goose.draw(ink, vec2(450.0, 598.0), 104.0);
}

fn confetti(ink: &mut Ink, age: f32) {
    for k in 0..30_i64 {
        let chance = |i: i64| hash(91, k * 5 + i);
        let fall = (chance(0) + age * (0.12 + 0.1 * chance(1))).fract();
        let sway = 20.0 * (age * 2.0 + 6.0 * chance(4)).sin();
        let at = vec2(1_280.0 * chance(2) + sway, -20.0 + 640.0 * fall);
        let colour = [GOLD, hex(0xff6470), hex(0x6cf0a0), hex(0x84c4ff), CREAM][k as usize % 5];
        chip(ink, at, 8.0 + 8.0 * chance(3), colour);
    }
}

/// The last torch is out, and so is the player.
fn bedtime(ink: &mut Ink) {
    wall(
        ink,
        &(1_300.0, hex(0x1c2c80), Paper::Stars),
        -20.0,
        -10.0,
        620.0,
    );
    ink.rect(-20.0, -20.0, 1_320.0, 640.0, fade(hex(0x100838), 0.34));
    // A window with a moon in it, which is light enough.
    let middle = vec2(1_060.0, 170.0);
    ink.rect(
        middle.x - 128.0,
        middle.y - 118.0,
        256.0,
        236.0,
        hex(0x8c3c78),
    );
    ink.rect(
        middle.x - 116.0,
        middle.y - 106.0,
        232.0,
        212.0,
        hex(0x141450),
    );
    ink.circle(middle + vec2(20.0, 4.0), 72.0, hex(0x2c3c98));
    ink.circle(middle + vec2(20.0, 4.0), 52.0, hex(0xffecb0));
    ink.circle(middle + vec2(6.0, -10.0), 9.0, hex(0xf0d08c));
    ink.circle(middle + vec2(36.0, 16.0), 13.0, hex(0xf0d08c));
    ink.rect(middle.x - 4.0, middle.y - 106.0, 8.0, 212.0, hex(0x8c3c78));
    ink.rect(middle.x - 116.0, middle.y - 4.0, 232.0, 8.0, hex(0x8c3c78));
    ink.convex(
        &[
            vec2(944.0, 280.0),
            vec2(1_176.0, 280.0),
            vec2(1_010.0, 600.0),
            vec2(620.0, 600.0),
        ],
        fade(hex(0xffecb0), 0.09),
    );
    board(ink, -20.0, 1_300.0, 594.0);
    let mut b = Brush::new(ink, vec2(820.0, 598.0), 3.3);
    b.outlined(&[(4.0, CREAM), (2.0, DARK)], tucked);
}

/// The player in a sleeping bag, with the slippers still on somewhere inside.
fn tucked(b: &mut Brush) {
    let bag = hex(0xff7a1f);
    b.coat(
        &[
            (-58.0, 0.0),
            (-60.0, 14.0),
            (-50.0, 26.0),
            (-20.0, 27.0),
            (14.0, 25.0),
            (28.0, 14.0),
            (28.0, 0.0),
        ],
        bag,
    );
    for x in [-44.0, -26.0, -8.0, 10.0] {
        b.line(&[(x, 1.0), (x + 4.0, 24.0)], 3.4, hex(0xffe08a));
    }
    b.coat(
        &[
            (20.0, 0.0),
            (18.0, 9.0),
            (38.0, 13.0),
            (66.0, 9.0),
            (64.0, 0.0),
        ],
        CREAM,
    );
    let (hair, skin) = (hex(0x4a2038), hex(0xb06a3c));
    b.ball((52.0, 17.0), 11.0, 10.0, hair);
    b.ball((40.0, 18.0), 13.0, 12.0, skin);
    b.coat(
        &[
            (28.0, 22.0),
            (31.0, 31.0),
            (46.0, 34.0),
            (58.0, 27.0),
            (54.0, 17.0),
            (46.0, 27.0),
        ],
        hair,
    );
    b.line(&[(33.0, 18.0), (36.0, 16.6), (39.0, 18.0)], 1.5, DARK);
    b.line(&[(43.0, 18.0), (46.0, 16.6), (49.0, 18.0)], 1.5, DARK);
    b.line(
        &[(37.0, 11.6), (41.0, 10.6), (44.0, 11.8)],
        1.4,
        hex(0x7a1838),
    );
}

pub fn lost(ink: &mut Ink, letters: &Lettering, stages: &Stages, world: &World, age: f32) {
    ink.print(&stages.bedtime);
    // The knight has given up its bear, and stands guard.
    let sleeper = Sleeper {
        facing: -1.0,
        turn: 0.0,
        snoring: true,
        rattled: 0.0,
        time: age,
    };
    sleeper.draw(ink, vec2(1_160.0, 598.0), 236.0);
    Brush::new(ink, vec2(806.0, 566.0), 2.5)
        .turned(0.12)
        .outlined(&[(3.0, CREAM), (1.6, DARK)], teddy);
    let goose = Goose {
        facing: 1.0,
        time: age * 0.3,
        honk: 0.0,
        stands: true,
    };
    let breath = 2.0 * (age * 1.8).sin();
    goose.draw(ink, vec2(672.0, 514.0 - breath), 100.0);
    for k in 0..3 {
        let t = (age * 0.4 + k as f32 / 3.0).fract();
        let style = Style::new(20.0 + 22.0 * t, fade(SKY, 1.0 - t))
            .weight(0.2)
            .centred();
        letters.write(
            ink,
            "Z",
            vec2(980.0 + 40.0 * t + 8.0 * (t * 9.0).sin(), 470.0 - 150.0 * t),
            &style,
        );
    }
    let built = world.hall - 1;
    let halls = match built {
        0 => format!("{} IS STILL IN BITS", world.dinosaur().name),
        1 => "ONE DINOSAUR BUILT".to_owned(),
        built => format!("{built} DINOSAURS BUILT"),
    };
    sheet(
        ink,
        letters,
        vec2(500.0, 380.0),
        &[
            ("OUT OF", 66.0, 54.0, SKY),
            ("TORCHES", 132.0, 54.0, SKY),
            (&halls, 216.0, 21.0, CREAM),
            ("SOMEBODY HAS TUCKED YOU IN", 250.0, 18.0, CREAM),
            ("SCORE", 290.0, 17.0, SKY),
            (&world.score.to_string(), 318.0, 50.0, CREAM),
        ],
    );
}

/// The player, very close, and somebody behind who has not noticed yet.
pub fn icon(ink: &mut Ink, stages: &Stages) {
    let (corner, size) = (vec2(280.0, 0.0), 720.0);
    ink.rect(corner.x, corner.y, size, size, hex(0x54208c));
    let sun = vec2(640.0, 350.0);
    for (radius, colour) in [
        (340.0, hex(0x6428a4)),
        (270.0, hex(0x7834bc)),
        (200.0, hex(0x8c44d4)),
    ] {
        ink.circle(sun, radius, colour);
    }
    stages
        .skull
        .show(ink, |which| (which == 0).then_some(|at| at));
    let feet = vec2(574.0, 1_136.0);
    Kid::new(Doing::Gazing, 1.0, 1.0).draw(ink, feet, 860.0, true);
}
