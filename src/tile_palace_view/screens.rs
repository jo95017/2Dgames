//! The title, the endings and the icon.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::Props;
use super::mole::{self, Kit, bucket, mole};
use super::palette::{
    AMBER, CORAL, GOLD, MINT, NIGHT, Nest, PAPER, RUBY, SAPPHIRE, SKY, SOOT, TEAL, VIOLET, WARM,
    WHITE, pen,
};
use super::pictures::{SIDE, rings, star};
use super::queen::{self, Holds, head, queen, ruff};
use super::room;
use super::wall::{self, Look, Tiles, Wall, frame, plaque, tile, tray};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, panel, pressed, raised};
use crate::shared::random::hash;
use crate::tile_palace::{Board, WALLS, Way, World};

/// Seconds for one slide on the title, and for the finished picture to show itself off.
const BEAT: f32 = 0.5;
const SHOW: f32 = 3.0;

/// A wall that takes itself apart and mends itself, for ever.
fn demonstration(ink: &mut Ink, letters: &Lettering, props: &Props, wall: &Wall, time: f32) {
    // Three times round one corner brings every tile home.
    const ROUND: [Way; 4] = [Way::Down, Way::Right, Way::Up, Way::Left];
    let slides = ROUND.len() * 3;
    let whole = slides as f32 * BEAT + SHOW;
    let turn = (time / whole) as usize;
    let picture = (turn * 3 + 5) % WALLS;
    let cuts = &props.cuts[picture];
    let now = time % whole;
    if now > slides as f32 * BEAT {
        let time = now - slides as f32 * BEAT;
        cuts.alive(ink, picture, wall.corner, wall.wide, time);
        return;
    }
    let done = (now / BEAT) as usize;
    let mut board = Board::mended(wall.side);
    for k in 0..done {
        board.slide(ROUND[k % 4]);
    }
    let mut tiles = Tiles::mended(wall.side);
    tiles.slide(&board, 9.0);
    let before = tiles.clone();
    board.slide(ROUND[done % 4]);
    tiles.slide(&board, 9.0);
    // Each slide is quick, with a rest after it.
    let t = ((now / BEAT).fract() * 2.6).min(1.0);
    for (at, from) in tiles.at.iter_mut().zip(&before.at) {
        *at = from.lerp(*at, t * t * (3.0 - 2.0 * t));
    }
    tray(ink, wall, &tiles);
    for (home, &at) in tiles.at.iter().enumerate().take(wall.side * wall.side - 1) {
        let look = Look {
            number: None,
            lift: 0.0,
            whole: 0.0,
        };
        tile(ink, letters, cuts, wall, home, wall.at(at), &look);
    }
}

pub fn title(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) {
    ink.print(&props.halls[0]);
    let wall = Wall {
        corner: vec2(638.0, 60.0),
        wide: 396.0,
        side: 3,
    };
    demonstration(ink, letters, props, &wall, time);
    frame(ink, wall.corner, wall.wide, 24.0);

    let slides = 12.0 * BEAT;
    let shows = time % (slides + SHOW) > slides;
    let mood = if shows { Mood::Glad } else { Mood::Keen };
    let look = vec2(0.8, 0.8);
    let wave = 12.0 * (time * 11.0).sin();
    for (at, wide) in [(vec2(1_146.0, 612.0), 150.0), (vec2(548.0, 612.0), 90.0)] {
        ink.ellipse(at, vec2(wide, 13.0), fade(SOOT, 0.45));
    }
    let hop = |beat: f32| {
        if shows {
            18.0 * (time * 7.0 + beat).sin().abs()
        } else {
            0.0
        }
    };
    let mut hers = Pose {
        mood: if shows { Mood::Glad } else { Mood::Calm },
        look,
        time,
        hands: [vec2(56.0, 122.0), queen::REST[1]],
    };
    if shows {
        hers.hands = [vec2(58.0, 166.0 + wave), vec2(-54.0, 164.0 - wave)];
    }
    let holds = if shows { Holds::Nothing } else { Holds::Mirror };
    pen(ink, WARM, vec2(1_146.0, 612.0 - hop(0.0)), 2.0).within(
        Vec2::ZERO,
        0.0,
        vec2(-1.0, 1.0),
        |pen| queen(pen, &hers, RUBY, holds),
    );

    let hands = if shows {
        [vec2(52.0, 126.0 + wave), vec2(-50.0, 124.0 - wave)]
    } else {
        mole::REST
    };
    let his = Pose {
        mood,
        look,
        time,
        hands,
    };
    bucket(&mut pen(ink, WARM, vec2(468.0, 612.0), 1.2));
    mole(
        &mut pen(ink, WARM, vec2(552.0, 612.0 - hop(1.6)), 1.62),
        &his,
        Kit::Trowel,
    );

    for (text, y, colour) in [("TILE", 44.0, GOLD), ("PALACE", 166.0, WHITE)] {
        let style = Style::new(100.0, colour).weight(0.215).spread(0.02);
        raised(ink, letters, text, vec2(54.0, y), &style, SOOT);
    }
}

/// The panel of results at the ends, and its middle.
const SHEET: Vec2 = vec2(36.0, 40.0);
const SHEET_SIZE: Vec2 = vec2(507.0, 500.0);
const SHEET_MIDDLE: f32 = SHEET.x + SHEET_SIZE.x / 2.0;

fn sheet(ink: &mut Ink, letters: &Lettering, lines: &[(&str, f32, f32, Color)]) {
    panel(ink, SHEET, SHEET_SIZE, NIGHT);
    for &(text, y, size, colour) in lines {
        let style = Style::new(size, colour).weight(0.19).spread(0.04).centred();
        raised(ink, letters, text, vec2(SHEET_MIDDLE, y), &style, pressed());
    }
}

/// Where the picture hangs at both ends.
const HUNG: Vec2 = vec2(716.0, 46.0);
const HUNG_WIDE: f32 = 376.0;

/// The seventh picture, which nobody expected, is of the tiler.
pub fn won(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    ink.print(&props.halls[3]);
    portrait(ink, age);
    frame(ink, HUNG, HUNG_WIDE, 25.0);
    let foot = HUNG + vec2(HUNG_WIDE / 2.0, HUNG_WIDE + 13.0);
    plaque(ink, letters, foot, "OUR TILER", PAPER, 15.0);

    let hop = |beat: f32| 26.0 * (age * 6.5 + beat).sin().abs();
    let wave = 12.0 * (age * 13.0).sin();
    for (x, wide) in [(664.0, 116.0), (1_126.0, 84.0)] {
        ink.ellipse(vec2(x, 606.0), vec2(wide, 12.0), fade(SOOT, 0.45));
    }
    let glad = |hands| Pose {
        mood: Mood::Glad,
        look: vec2(0.7, 0.5),
        time: age,
        hands,
    };
    let hers = glad([vec2(60.0, 166.0 + wave), vec2(-54.0, 166.0 - wave)]);
    queen(
        &mut pen(ink, WARM, vec2(664.0, 604.0 - hop(0.0)), 1.5),
        &hers,
        CORAL,
        Holds::Nothing,
    );
    let his = glad([vec2(54.0, 128.0 - wave), vec2(-52.0, 126.0 + wave)]);
    pen(ink, WARM, vec2(1_126.0, 604.0 - hop(1.6)), 1.5).within(
        Vec2::ZERO,
        0.0,
        vec2(-1.0, 1.0),
        |pen| mole(pen, &his, Kit::Crown),
    );
    for k in 0..46_i64 {
        let chance = |i: i64| hash(71, k * 5 + i);
        let fall = (chance(0) + age * (0.12 + 0.1 * chance(1))).fract();
        let sway = 20.0 * (age * 2.0 + 6.0 * chance(4)).sin();
        let at = vec2(556.0 + 720.0 * chance(2) + sway, -20.0 + 650.0 * fall);
        let colour = [GOLD, CORAL, MINT, SKY, WHITE][k as usize % 5];
        chip(ink, at, 9.0 + 9.0 * chance(3), colour);
    }

    let shown = (world.score as f32 * (age / 1.4).min(1.0)) as u32;
    let trowels = match world.trowels {
        1 => "1 TROWEL LEFT".to_string(),
        left => format!("{left} TROWELS LEFT"),
    };
    sheet(
        ink,
        letters,
        &[
            ("THE PALACE", 96.0, 44.0, CORAL),
            ("IS MENDED", 162.0, 44.0, CORAL),
            ("THE QUEEN IS OVERCOME", 244.0, 21.0, PAPER),
            ("SCORE", 310.0, 18.0, SKY),
            (&shown.to_string(), 340.0, 56.0, WHITE),
            (&trowels, 446.0, 22.0, PAPER),
        ],
    );
    room::curtains(ink, 1.0 - age / 0.45, age);
}

/// Mr Mudge as he would like to be remembered.
fn portrait(ink: &mut Ink, time: f32) {
    let size = HUNG_WIDE / SIDE;
    let mut pen = pen(ink, WARM, HUNG + vec2(0.0, HUNG_WIDE), size);
    let sky = [
        hex(0xfff2a0),
        hex(0xffc860),
        hex(0xf88a50),
        hex(0xdc4c68),
        hex(0x982c80),
    ];
    pen.plain(
        &[(0.0, 0.0), (600.0, 0.0), (600.0, 600.0), (0.0, 600.0)],
        hex(0x5c1c7c),
    );
    rings(&mut pen, vec2(300.0, 330.0), 90.0, 50.0, &sky);
    for (x, y) in [(80.0, 520.0), (520.0, 520.0), (70.0, 300.0), (536.0, 290.0)] {
        star(&mut pen, vec2(x, y), 26.0, GOLD);
    }
    pen.plain(
        &[(0.0, 0.0), (600.0, 0.0), (600.0, 120.0), (0.0, 120.0)],
        TEAL,
    );
    pen.plain(
        &[(0.0, 112.0), (600.0, 112.0), (600.0, 124.0), (0.0, 124.0)],
        GOLD,
    );
    let pose = Pose {
        mood: Mood::Calm,
        look: vec2(0.5, 0.6),
        time,
        hands: [vec2(60.0, 84.0), vec2(-40.0, 58.0)],
    };
    pen.within(vec2(280.0, 24.0), 0.0, Vec2::splat(2.75), |pen| {
        mole(pen, &pose, Kit::Trowel);
    });
}

/// There is more than one way to deal with a broken wall.
pub fn lost(ink: &mut Ink, letters: &Lettering, props: &Props, world: &World, age: f32) {
    ink.print(&props.halls[1]);
    let hung = Wall {
        corner: HUNG,
        wide: HUNG_WIDE,
        side: 3,
    };
    // What is behind the curtain shows at the foot.
    tray(ink, &hung, &Tiles::mended(3));
    let cuts = &props.cuts[world.picture()];
    for k in 0..3 {
        let look = Look {
            number: None,
            lift: 0.0,
            whole: 0.0,
        };
        let at = hung.at(wall::home(3, 6 + k)) + vec2(0.0, [0.0, 10.0, 4.0][k]);
        tile(ink, letters, cuts, &hung, [2, 4, 0][k], at, &look);
    }
    frame(ink, HUNG, HUNG_WIDE, 25.0);
    room::cover(ink, HUNG, HUNG_WIDE, age);

    for (x, wide) in [(664.0, 116.0), (1_120.0, 90.0)] {
        ink.ellipse(vec2(x, 606.0), vec2(wide, 12.0), fade(SOOT, 0.45));
    }
    let hers = Pose {
        mood: Mood::Calm,
        look: vec2(0.9, 0.2),
        time: age,
        hands: [vec2(56.0, 122.0), queen::REST[1]],
    };
    queen(
        &mut pen(ink, WARM, vec2(664.0, 604.0), 1.5),
        &hers,
        SAPPHIRE,
        Holds::Mirror,
    );
    // He finds it funny, and she must not know.
    let his = Pose {
        mood: if age % 4.0 < 2.6 {
            Mood::Laugh
        } else {
            Mood::Keen
        },
        look: vec2(0.8, 0.5),
        time: age,
        hands: [vec2(50.0, 82.0), vec2(-14.0, 60.0)],
    };
    pen(ink, WARM, vec2(1_126.0, 604.0), 1.45).within(Vec2::ZERO, 0.0, vec2(-1.0, 1.0), |pen| {
        mole(pen, &his, Kit::Bent)
    });
    bucket(&mut pen(ink, WARM, vec2(1_222.0, 606.0), 1.2));

    let walls = format!("WALLS MENDED {} OF {WALLS}", world.number - 1);
    sheet(
        ink,
        letters,
        &[
            ("NO MORE", 96.0, 50.0, CORAL),
            ("TROWELS", 164.0, 50.0, CORAL),
            (&walls, 250.0, 21.0, PAPER),
            ("THE QUEEN HAS HUNG A CURTAIN", 290.0, 18.0, PAPER),
            ("SCORE", 352.0, 18.0, SKY),
            (&world.score.to_string(), 382.0, 56.0, WHITE),
        ],
    );
    room::curtains(ink, 1.0 - age / 0.45, age);
}

/// The Queen's face on four tiles, one of which has slipped.
pub fn icon(ink: &mut Ink) {
    const HALF: f32 = 320.0;
    let whole = Print::new(1.5, |ink| {
        let mut pen = pen(ink, WARM, vec2(0.0, HALF * 2.0), 1.0);
        let sky = [
            hex(0xffe88c),
            hex(0xffbc48),
            hex(0xf67c40),
            hex(0xdc3c5c),
            hex(0x9c2478),
            hex(0x5c1c80),
        ];
        rings(&mut pen, vec2(330.0, 330.0), 170.0, 62.0, &sky);
        let pose = Pose {
            mood: Mood::Calm,
            look: vec2(0.6, 0.1),
            time: 1.0,
            hands: queen::REST,
        };
        pen.within(vec2(300.0, 178.0), 0.0, Vec2::splat(3.4), |pen| {
            pen.cut(
                &[(-70.0, -80.0), (-34.0, -30.0), (40.0, -30.0), (76.0, -80.0)],
                RUBY,
            );
            pen.within(vec2(0.0, -165.0), 0.0, Vec2::ONE, ruff);
            head(pen, &pose);
        });
    });
    ink.rect(280.0, 0.0, 720.0, 720.0, NIGHT);
    ink.rect(280.0, 0.0, 720.0, 720.0, mix(VIOLET, NIGHT, 0.5));
    let origin = vec2(306.0, 22.0);
    for k in [0, 1, 2, 3] {
        let place = vec2((k % 2) as f32, (k / 2) as f32);
        let slip = if k == 3 { vec2(26.0, 34.0) } else { Vec2::ZERO };
        let at = origin + place * (HALF + 8.0) + slip;
        let face = |off: Vec2| {
            [
                at + off,
                at + vec2(HALF, 0.0) + off,
                at + HALF + off,
                at + vec2(0.0, HALF) + off,
            ]
        };
        ink.convex(&face(vec2(16.0, 22.0)), SOOT);
        ink.convex(&face(vec2(9.0, 13.0)), mix(AMBER, RUBY, 0.55));
        let piece = whole.piece(place * HALF, Vec2::splat(HALF));
        ink.print_at(&piece, at, 1.0);
        ink.rect(at.x, at.y, HALF, 9.0, fade(WHITE, 0.75));
        ink.rect(at.x, at.y + 9.0, 9.0, HALF - 9.0, fade(WHITE, 0.45));
        ink.rect(at.x, at.y + HALF - 9.0, HALF, 9.0, fade(SOOT, 0.45));
    }
}
