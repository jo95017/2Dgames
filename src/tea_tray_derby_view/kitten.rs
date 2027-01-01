//! The five kittens, always seen from in front, and whatever each could find to slide on.
//! Everything is in the mountain's own units, with the middle of the tray at the origin.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    COCOA, CORAL, GOLD, IRON, PAPER, PINK, RUBY, SKY, SOOT, TEAL, TIN, VIOLET, WHITE,
};
use super::view::TILT;
use crate::shared::ink::{Ink, hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::shared::nest::Nest;
use crate::tea_tray_derby::TRAY;

/// The player's kitten. The others are numbered as the rules number them.
pub const YOU: usize = 4;

pub struct Cat {
    pub name: &'static str,
    fur: Color,
    belly: Color,
    stripe: Color,
    eye: Color,
    /// How it looks when nothing is happening.
    pub nature: Mood,
    /// The colour of its things.
    pub colour: Color,
}

pub const CATS: [Cat; 5] = [
    // Falls asleep on the way down.
    Cat {
        name: "PUDDING",
        fur: hex(0x94a4dc),
        belly: hex(0xf0f4ff),
        stripe: hex(0x5664b0),
        eye: hex(0xffb020),
        nature: Mood::Sleepy,
        colour: TEAL,
    },
    // Is only here because one was asked.
    Cat {
        name: "LADY FLUFF",
        fur: hex(0xfff0d8),
        belly: hex(0xffffff),
        stripe: hex(0xeaa880),
        eye: hex(0x2f7ce0),
        nature: Mood::Snooty,
        colour: VIOLET,
    },
    // Worked out the risks, and wishes it had not.
    Cat {
        name: "RIVET",
        fur: hex(0xb8683c),
        belly: hex(0xffe4c0),
        stripe: hex(0x68302c),
        eye: hex(0x50c880),
        nature: Mood::Gritted,
        colour: GOLD,
    },
    // Knows no fear, or anything else.
    Cat {
        name: "BOLT",
        fur: hex(0x4a3e94),
        belly: hex(0xffeedd),
        stripe: hex(0x2c2262),
        eye: hex(0xffe03c),
        nature: Mood::Glee,
        colour: hex(0x38c864),
    },
    Cat {
        name: "MARMALADE",
        fur: hex(0xff9430),
        belly: hex(0xfff0d2),
        stripe: hex(0xd0561c),
        eye: hex(0x2ca86a),
        nature: Mood::Keen,
        colour: RUBY,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Keen,
    Gritted,
    Glee,
    /// Eyes shut with joy.
    Merry,
    Horror,
    Dizzy,
    Cross,
    Sleepy,
    Snooty,
    Smug,
    /// Up to the neck in snow.
    Frozen,
}

impl Mood {
    pub const ALL: [Mood; 11] = [
        Mood::Keen,
        Mood::Gritted,
        Mood::Glee,
        Mood::Merry,
        Mood::Horror,
        Mood::Dizzy,
        Mood::Cross,
        Mood::Sleepy,
        Mood::Snooty,
        Mood::Smug,
        Mood::Frozen,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paws {
    /// On the edge of the tray.
    Hold,
    /// Both in the air.
    Up,
    /// Over its eyes, nearly.
    Cheeks,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub mood: Mood,
    /// Where the eyes turn, each way from -1 to 1. Up is 1.
    pub look: Vec2,
    pub paws: Paws,
    pub time: f32,
    /// How hard the wind blows what it wears, from 0 to 1.
    pub wind: f32,
}

impl Pose {
    pub fn still(mood: Mood, time: f32) -> Self {
        Self {
            mood,
            look: Vec2::ZERO,
            paws: match mood {
                Mood::Glee | Mood::Merry => Paws::Up,
                Mood::Horror => Paws::Cheeks,
                _ => Paws::Hold,
            },
            time,
            wind: 0.15,
        }
    }
}

const HEAD: Vec2 = vec2(0.0, 33.0);

/// Fur in the light. Its shaded side takes the colour of the stripes, which keeps it warm.
fn fur(pen: &mut Pen, points: &[Vec2], cat: &Cat) {
    let points = pen.all(points);
    let way = pen.lamp.way;
    let tones = pen.lamp.tones(cat.fur);
    pen.ink.convex(&points, cat.fur);
    let shade = mix(cat.fur, cat.stripe, 0.5);
    pen.ink.facet(&points, -way, 0.3, f32::MAX, shade);
    // An ear or an arm is too small to show more, except close to.
    if points.len() < 10 && pen.place.scale.y < 1.5 {
        return;
    }
    pen.ink.facet(&points, way, 0.2, f32::MAX, tones.light);
    pen.ink.facet(&points, way, 0.3, 2.4, tones.rim);
}

/// Small markings that lie inside something with a soft edge of its own. Close to, they get
/// soft edges too.
fn marks(pen: &mut Pen, draw: impl FnOnce(&mut Pen)) {
    let before = pen.ink.hard;
    pen.ink.hard = before || pen.place.scale.y < 2.1;
    draw(pen);
    pen.ink.hard = before;
}

/// Something round that will be looked at closely: an eye, a cheek or a paw.
fn disc(pen: &mut Pen, at: Vec2, radii: Vec2, colour: Color) {
    let size = radii.max_element() * pen.place.scale.y;
    let count = (size.sqrt() * 4.2).clamp(9.0, 30.0) as usize;
    let ring: Vec<Vec2> = (0..count)
        .map(|k| at + Vec2::from_angle(k as f32 / count as f32 * TAU) * radii)
        .collect();
    pen.flat(&ring, colour);
}

fn mirrored(points: &[(f32, f32)], side: f32) -> Vec<Vec2> {
    points.iter().map(|&(x, y)| vec2(x * side, y)).collect()
}

/// A kitten on its tray. `rim` is the colour of the line round it.
pub fn rider(pen: &mut Pen, who: usize, pose: &Pose, rim: Color) {
    tray(pen, who);
    kitten(pen, who, pose, rim);
}

/// What it slides on, as wide as the rules say a tray is.
pub fn tray(pen: &mut Pen, who: usize) {
    let round = |size: f32| vec2(TRAY, TRAY * TILT) * size;
    let under = vec2(0.0, -2.6);
    let dark = [
        mix(IRON, SOOT, 0.4),
        hex(0x7c8cc0),
        hex(0x54689c),
        hex(0x0e5c40),
        mix(GOLD, COCOA, 0.55),
    ];
    if who != 3 {
        pen.dot(under, round(1.0), dark[who]);
    }
    match who {
        // A frying pan, with its handle behind.
        0 => {
            pen.rope(&[vec2(12.0, 8.0), vec2(31.0, 25.0)], |_| 5.0, IRON);
            pen.dot(vec2(30.0, 24.0), vec2(1.6, 1.6), WHITE);
            pen.ball(Vec2::ZERO, round(1.0), IRON);
            pen.dot(vec2(0.0, -0.6), round(0.82), mix(IRON, SOOT, 0.55));
        }
        // The best silver.
        1 => {
            pen.ball(Vec2::ZERO, round(1.0), hex(0xe8f0ff));
            pen.dot(vec2(0.0, -0.4), round(0.8), TIN);
            for side in [-1.0, 1.0] {
                let gleam = mirrored(&[(9.0, 9.0), (13.0, 7.6), (8.0, -7.0), (4.0, -7.6)], side);
                pen.flat(&gleam, WHITE);
            }
        }
        // A dustbin lid, with ridges.
        2 => {
            pen.ball(Vec2::ZERO, round(1.0), hex(0x98a8cc));
            for size in [0.84, 0.6] {
                pen.dot(vec2(0.0, 0.4), round(size), hex(0x6c80b0));
                pen.dot(vec2(0.0, -0.8), round(size - 0.05), hex(0x98a8cc));
            }
        }
        // Somebody's front door.
        3 => {
            let (wide, deep) = (17.0, TRAY * TILT);
            let board = |x: f32, y: f32| (x * wide, y * deep);
            let green = hex(0x18a058);
            let all = [
                board(-1., 1.),
                board(1., 1.),
                board(1., -1.),
                board(-1., -1.),
            ];
            pen.plain(&all.map(|(x, y)| (x, y - 3.0)), mix(green, SOOT, 0.5));
            pen.cut(&all, green);
            for side in [-1.0, 1.0] {
                let inner = [(0.14, 0.84), (0.84, 0.84), (0.84, -0.3), (0.14, -0.3)];
                let inner = inner.map(|(x, y)| board(x * side, y));
                pen.plain(&inner, mix(green, SOOT, 0.35));
            }
            pen.plain(
                &[
                    board(-0.4, -0.52),
                    board(0.4, -0.52),
                    board(0.4, -0.78),
                    board(-0.4, -0.78),
                ],
                GOLD,
            );
            pen.ball(vec2(13.0, -6.0), vec2(2.3, 2.3), GOLD);
        }
        // The tea tray itself, red lacquer with a gold edge.
        _ => {
            for side in [-1.0, 1.0] {
                let handle = [
                    vec2(15.0 * side, 7.0),
                    vec2(21.0 * side, 3.0),
                    vec2(18.0 * side, -5.0),
                ];
                pen.ribbon(&handle, |_| 2.6, GOLD);
            }
            pen.ball(Vec2::ZERO, round(1.0), GOLD);
            pen.ball(vec2(0.0, -0.4), round(0.85), RUBY);
        }
    }
}

/// The kitten without its tray, sitting.
pub fn kitten(pen: &mut Pen, who: usize, pose: &Pose, rim: Color) {
    let cat = &CATS[who];
    let round = if who == 0 { 16.5 } else { 13.0 };
    let swish = (pose.time * 3.4).sin();
    let head = HEAD + vec2(0.0, 0.6 * (pose.time * 2.6).sin());
    outline(pen, who, pose, head, rim);

    let tail = curve(
        vec2(9.0, 6.0),
        vec2(27.0, 5.0),
        vec2(22.0 + 3.0 * swish, 27.0 + 5.0 * pose.wind),
        6,
    );
    pen.ribbon(&tail, |t| 9.4 - 2.0 * t, rim);
    pen.rope(&tail, |t| 6.4 - 2.0 * t, mix(cat.fur, cat.stripe, 0.2));
    scarf(pen, who, pose);

    fur(pen, &pen.oval(vec2(0.0, 13.0), vec2(round, 13.0)), cat);
    marks(pen, |pen| {
        disc(pen, vec2(0.0, 11.0), vec2(round * 0.55, 8.6), cat.belly)
    });
    for side in [-1.0, 1.0] {
        pen.ball(vec2(7.0 * side, 2.0), vec2(5.4, 3.7), cat.belly);
    }
    if matches!(who, 2..) {
        let band = pen.oval(vec2(0.0, 20.0), vec2(12.0, 4.4));
        pen.form(&band, cat.colour);
    }
    face(pen, who, head, pose);
    paws(pen, cat, pose, round);
}

/// A line right round, which keeps a kitten clear of any ground.
fn outline(pen: &mut Pen, who: usize, pose: &Pose, head: Vec2, rim: Color) {
    let round = if who == 0 { 16.5 } else { 13.0 };
    disc(pen, vec2(0.0, 13.0), vec2(round + 1.7, 14.7), rim);
    disc(pen, head, vec2(21.7, 18.2), rim);
    for side in [-1.0, 1.0] {
        let tip = if pose.mood == Mood::Horror {
            [(-20.5, 2.0), (-32.0, 13.0), (-5.0, 17.5)]
        } else {
            [(-20.5, 2.0), (-18.3, 27.0), (0.0, 16.5)]
        };
        let ear: Vec<Vec2> = mirrored(&tip, side).iter().map(|&at| head + at).collect();
        pen.flat(&ear, rim);
    }
}

fn paws(pen: &mut Pen, cat: &Cat, pose: &Pose, round: f32) {
    for side in [-1.0, 1.0] {
        let shoulder = vec2((round - 2.0) * side, 17.0);
        let wave = 2.0 * (pose.time * 9.0 + side).sin();
        let paw = match pose.paws {
            Paws::Hold => vec2(18.0 * side, 4.0),
            Paws::Up => vec2(25.0 * side, 36.0 + wave),
            Paws::Cheeks => vec2(18.0 * side, 27.0 + 0.3 * wave),
        };
        fur(pen, &limb(shoulder, paw, 3.8, 3.6), cat);
        pen.ball(paw, vec2(4.3, 4.3), cat.belly);
    }
}

/// What the wind takes: a long scarf, or the end of one.
fn scarf(pen: &mut Pen, who: usize, pose: &Pose) {
    let long = match who {
        YOU => 1.0,
        2 | 3 => 0.72,
        _ => return,
    };
    let cat = &CATS[who];
    let paler = mix(cat.colour, WHITE, 0.3);
    for (k, colour) in [(0.0, paler), (1.0, cat.colour)] {
        let flap = (pose.time * (7.0 + 3.0 * pose.wind) + k).sin();
        let hangs = vec2(-25.0, 13.0 - 5.0 * k);
        let flies = vec2(-34.0 + 3.0 * flap + 6.0 * k, 44.0 + 9.0 * k);
        let end = hangs.lerp(flies, pose.wind) * long;
        let by = vec2(-27.0, 20.0 + 5.0 * flap * pose.wind) * long;
        let path = curve(vec2(-8.0, 20.0), by, end, 5);
        pen.rope(&path, |t| 5.0 + 1.6 * t, colour);
        pen.ribbon(&path[4..], |_| 6.8, PAPER);
    }
}

/// A whole head, with what it wears.
pub fn face(pen: &mut Pen, who: usize, head: Vec2, pose: &Pose) {
    let cat = &CATS[who];
    let outer = pen.place;
    // The nose goes up in the air.
    let tip = if pose.mood == Mood::Snooty { 2.4 } else { 0.0 };
    pen.place.at = outer.apply(head);

    feather(pen, who, pose);
    for side in [-1.0, 1.0] {
        ear(pen, cat, side, pose.mood == Mood::Horror);
    }
    if who == 1 {
        // Long fur at the cheeks.
        for side in [-1.0, 1.0] {
            let tuft = mirrored(
                &[
                    (12.0, 4.0),
                    (25.0, -1.0),
                    (21.0, -4.0),
                    (24.0, -9.0),
                    (10.0, -12.0),
                ],
                side,
            );
            pen.form(&tuft, cat.fur);
        }
    }
    fur(pen, &pen.oval(Vec2::ZERO, vec2(20.0, 16.5)), cat);
    if who != 1 {
        marks(pen, |pen| {
            for side in [-1.0, 1.0] {
                for y in [-1.5, -6.5] {
                    let mark = [(19.4, y + 1.8), (18.9, y - 2.2), (13.2, y - 0.6)];
                    pen.flat(&mirrored(&mark, side), cat.stripe);
                }
            }
        });
    }

    if pose.mood == Mood::Frozen {
        for side in [-1.0, 1.0] {
            pen.dot(vec2(13.0 * side, -6.0), vec2(3.8, 2.6), SKY);
        }
    } else if matches!(pose.mood, Mood::Merry | Mood::Glee) {
        for side in [-1.0, 1.0] {
            pen.dot(
                vec2(13.0 * side, -6.0),
                vec2(3.6, 2.4),
                mix(cat.fur, CORAL, 0.6),
            );
        }
    }
    for side in [-1.0, 1.0] {
        disc(pen, vec2(4.0 * side, -7.0 + tip), vec2(6.0, 4.9), cat.belly);
        eye(pen, cat, vec2(8.6 * side, 1.6 + tip * 0.5), pose);
    }
    mouth(pen, cat, vec2(0.0, -6.6 + tip), pose);
    pen.flat(
        &[
            vec2(-3.0, -2.6 + tip),
            vec2(3.0, -2.6 + tip),
            vec2(0.0, -6.0 + tip),
        ],
        CORAL,
    );
    hat(pen, who, pose);
    pen.place = outer;
}

fn ear(pen: &mut Pen, cat: &Cat, side: f32, flat: bool) {
    let (out, lining) = if flat {
        (
            [(-18.5, 3.0), (-28.5, 12.0), (-6.0, 15.0)],
            [(-16.0, 7.0), (-24.0, 11.0), (-10.0, 12.5)],
        )
    } else {
        (
            [(-18.8, 3.0), (-16.8, 23.5), (-3.0, 14.5)],
            [(-15.4, 8.0), (-14.6, 18.5), (-7.6, 13.0)],
        )
    };
    fur(pen, &mirrored(&out, side), cat);
    marks(pen, |pen| pen.flat(&mirrored(&lining, side), PINK));
}

fn eye(pen: &mut Pen, cat: &Cat, at: Vec2, pose: &Pose) {
    let side = at.x.signum();
    let arc = |up: f32| {
        curve(
            at - vec2(5.0, 0.0),
            at + vec2(0.0, up),
            at + vec2(5.0, 0.0),
            6,
        )
    };
    let open = |pen: &mut Pen, size: Vec2, pupil: Vec2| {
        disc(pen, at, size + 0.9, SOOT);
        marks(pen, |pen| disc(pen, at, size, mix(cat.eye, WHITE, 0.12)));
        let ball = at + pose.look * (size - pupil) * 0.8;
        disc(pen, ball, pupil, SOOT);
        disc(pen, ball + vec2(-1.1, 2.1), vec2(1.4, 1.6), WHITE);
    };
    // A lid that comes down to `inner` by the nose and `outer` at the far side.
    let lid = |pen: &mut Pen, inner: f32, outer: f32| {
        let (near, far) = (at.x - 6.4 * side, at.x + 6.4 * side);
        let cut = [
            vec2(near, at.y + 7.6),
            vec2(near, at.y + inner),
            vec2(far, at.y + outer),
            vec2(far, at.y + 7.6),
        ];
        pen.flat(&cut, mix(cat.fur, cat.stripe, 0.25));
        pen.ribbon(&[cut[1], cut[2]], |_| 1.9, SOOT);
    };
    let blinks = (pose.time + 0.7 * cat.name.len() as f32) % 3.3 < 0.12;
    match pose.mood {
        Mood::Merry => pen.ribbon(&arc(8.0), |_| 2.3, SOOT),
        Mood::Snooty => {
            pen.ribbon(&arc(-6.0), |_| 2.1, SOOT);
            let lash = [at + vec2(5.0 * side, 0.0), at + vec2(7.4 * side, 2.0)];
            pen.ribbon(&lash, |_| 1.5, SOOT);
        }
        Mood::Dizzy => {
            disc(pen, at, vec2(6.2, 6.8), WHITE);
            let coil: Vec<Vec2> = (0..14)
                .map(|k| {
                    let turn = k as f32 * 0.85 - pose.time * 7.0 * side;
                    at + Vec2::from_angle(turn) * (0.5 + 0.37 * k as f32)
                })
                .collect();
            pen.ribbon(&coil, |_| 1.5, SOOT);
        }
        Mood::Horror => {
            disc(pen, at, vec2(7.6, 8.9), SOOT);
            disc(pen, at, vec2(6.6, 7.9), WHITE);
            disc(pen, at + pose.look * vec2(2.4, 3.6), vec2(1.9, 2.1), SOOT);
        }
        _ if blinks => pen.ribbon(&arc(-3.0), |_| 2.1, SOOT),
        Mood::Keen => open(pen, vec2(5.2, 6.2), vec2(2.7, 4.6)),
        Mood::Glee => open(pen, vec2(5.9, 6.8), vec2(3.8, 5.0)),
        Mood::Frozen => open(pen, vec2(5.4, 6.0), vec2(1.9, 2.4)),
        Mood::Gritted => {
            open(pen, vec2(5.2, 5.8), vec2(2.1, 3.4));
            lid(pen, 2.4, 4.8);
        }
        Mood::Cross => {
            open(pen, vec2(5.2, 5.8), vec2(2.3, 3.8));
            lid(pen, -0.4, 4.4);
        }
        Mood::Sleepy => {
            // Nods off now and then.
            let droop = (pose.time * 0.9).sin();
            if droop > 0.6 {
                pen.ribbon(&arc(-4.4), |_| 2.1, SOOT);
            } else {
                open(pen, vec2(5.2, 5.6), vec2(2.8, 4.0));
                lid(pen, 0.6, 0.0);
            }
        }
        Mood::Smug => {
            open(pen, vec2(5.2, 5.6), vec2(2.5, 4.0));
            lid(pen, 1.6, 1.0);
        }
    }
}

fn mouth(pen: &mut Pen, cat: &Cat, at: Vec2, pose: &Pose) {
    let gape = |pen: &mut Pen, wide: f32, deep: f32| {
        let bowl: Vec<Vec2> = (0..=9)
            .map(|k| {
                let turn = -std::f32::consts::PI * k as f32 / 9.0;
                at + Vec2::from_angle(turn) * vec2(wide, deep)
            })
            .collect();
        pen.flat(&bowl, hex(0x6c1038));
        disc(
            pen,
            at - vec2(0.0, deep * 0.72),
            vec2(wide * 0.52, deep * 0.24),
            CORAL,
        );
        for side in [-1.0, 1.0] {
            let fang = [(wide * 0.78, 0.2), (wide * 0.42, 0.2), (wide * 0.6, -2.8)];
            let fang: Vec<Vec2> = mirrored(&fang, side).iter().map(|&p| at + p).collect();
            pen.flat(&fang, WHITE);
        }
    };
    let teeth = |pen: &mut Pen, shift: f32| {
        let box_ = |x: f32, y: f32| at + vec2(x * 8.0, y * 2.7 - 1.9 + shift);
        let rim = [
            box_(-1., 1.),
            box_(1., 1.),
            box_(0.84, -1.),
            box_(-0.84, -1.),
            box_(-1., 1.),
        ];
        pen.flat(&rim[..4], WHITE);
        for x in [-0.5, 0.0, 0.5] {
            pen.ribbon(&[box_(x, 1.0), box_(x, -1.0)], |_| 0.9, SOOT);
        }
        pen.ribbon(&[box_(-0.95, 0.0), box_(0.95, 0.0)], |_| 0.8, SOOT);
        pen.ribbon(&rim, |_| 1.4, SOOT);
    };
    match pose.mood {
        Mood::Glee => gape(pen, 7.8, 8.4 + 0.8 * (pose.time * 13.0).sin()),
        Mood::Merry => gape(pen, 6.8, 6.4),
        Mood::Gritted => teeth(pen, 0.0),
        Mood::Frozen => teeth(pen, 0.5 * (pose.time * 40.0).sin()),
        Mood::Horror => {
            disc(pen, at - vec2(0.0, 2.6), vec2(4.6, 5.9), hex(0x6c1038));
            disc(pen, at - vec2(0.0, 6.0), vec2(2.8, 1.9), CORAL);
        }
        Mood::Dizzy => {
            let wave: Vec<Vec2> = (0..=8)
                .map(|k| at + vec2(k as f32 * 1.8 - 7.2, -3.0 + 1.5 * (k as f32 * 1.6).sin()))
                .collect();
            pen.ribbon(&wave, |_| 1.7, SOOT);
        }
        Mood::Cross => pen.ribbon(
            &curve(
                at + vec2(-5.4, -4.6),
                at + vec2(0.0, 1.4),
                at + vec2(5.4, -4.6),
                6,
            ),
            |_| 1.9,
            SOOT,
        ),
        Mood::Sleepy => disc(pen, at - vec2(0.0, 2.8), vec2(2.2, 1.7), hex(0x6c1038)),
        Mood::Snooty => {
            let prim = curve(
                at + vec2(-2.6, -2.4),
                at + vec2(0.0, -1.0),
                at + vec2(2.6, -2.4),
                4,
            );
            pen.ribbon(&prim, |_| 1.6, SOOT);
        }
        Mood::Smug => {
            let smirk = curve(
                at + vec2(-4.2, -2.4),
                at + vec2(3.0, -5.6),
                at + vec2(7.2, 0.6),
                6,
            );
            pen.ribbon(&smirk, |_| 1.8, mix(SOOT, cat.stripe, 0.2));
        }
        Mood::Keen => {
            for side in [-1.0, 1.0] {
                let half = curve(
                    at,
                    at + vec2(1.4 * side, -4.0),
                    at + vec2(5.0 * side, -2.0),
                    4,
                );
                pen.ribbon(&half, |_| 1.6, SOOT);
            }
        }
    }
}

/// The plume on Lady Fluff's hat, which is behind her head.
fn feather(pen: &mut Pen, who: usize, pose: &Pose) {
    if who != 1 {
        return;
    }
    let sway = 2.0 * (pose.time * 3.0).sin() * (0.4 + pose.wind);
    let plume = curve(
        vec2(7.0, 17.0),
        vec2(13.0, 41.0),
        vec2(30.0 + sway, 29.0),
        8,
    );
    pen.rope(&plume, |t| 5.0 + 6.0 * (t * 3.0).sin().abs(), PINK);
}

fn hat(pen: &mut Pen, who: usize, pose: &Pose) {
    // A fright lifts it off.
    let hop = match pose.mood {
        Mood::Horror => 5.0 + 0.8 * (pose.time * 18.0).sin(),
        _ => 0.0,
    };
    let up = |x: f32, y: f32| vec2(x, y + hop);
    let dome = |wide: f32, low: f32, tall: f32| -> Vec<Vec2> {
        (0..=9)
            .map(|k| {
                let turn = std::f32::consts::PI * k as f32 / 9.0;
                up(turn.cos() * wide, low + turn.sin() * tall)
            })
            .collect()
    };
    let bar = |wide: f32, low: f32, high: f32| {
        [
            up(-wide, low),
            up(wide, low),
            up(wide - 0.8, high),
            up(-wide + 0.8, high),
        ]
    };
    match who {
        // A tea cosy.
        0 => {
            pen.form(&dome(16.0, 8.0, 17.0), TEAL);
            for x in [-9.0, 0.0, 9.0] {
                let tall = 22.0 - x * x * 0.06;
                pen.flat(
                    &[up(x - 2.0, 9.0), up(x + 2.0, 9.0), up(x * 0.7, tall)],
                    PAPER,
                );
            }
            pen.form(&bar(17.0, 6.4, 11.0), GOLD);
            pen.ball(up(0.0, 27.0), vec2(4.4, 4.4), CORAL);
        }
        // A hat for being looked at in.
        1 => {
            pen.form(&dome(11.5, 12.0, 14.0), VIOLET);
            pen.form(&bar(12.0, 11.4, 15.4), GOLD);
            pen.ball(up(0.0, 11.4), vec2(21.0, 3.9), VIOLET);
        }
        // A flying helmet and goggles.
        2 => {
            pen.form(&dome(14.6, 9.0, 11.6), COCOA);
            pen.ribbon(
                &[up(-17.0, 10.6), up(17.0, 10.6)],
                |_| 3.2,
                mix(COCOA, SOOT, 0.5),
            );
            for side in [-1.0, 1.0] {
                pen.ball(up(6.6 * side, 12.4), vec2(6.6, 5.6), GOLD);
                pen.dot(up(6.6 * side, 12.4), vec2(4.6, 3.8), SKY);
                let shine = [(5.0, 15.0), (7.6, 15.4), (5.4, 10.2), (3.4, 10.4)];
                let shine = shine.map(|(x, y)| up(x + if side < 0.0 { -13.0 } else { 0.0 }, y));
                pen.flat(&shine, WHITE);
            }
        }
        // A colander.
        3 => {
            for side in [-1.0, 1.0] {
                let handle = [
                    up(14.0 * side, 9.0),
                    up(22.0 * side, 11.0),
                    up(15.0 * side, 15.0),
                ];
                pen.ribbon(&handle, |_| 2.6, TIN);
            }
            pen.form(&dome(15.6, 7.6, 16.4), TIN);
            marks(pen, |pen| {
                for (x, y) in [
                    (-9.0, 13.0),
                    (-3.0, 13.6),
                    (3.0, 13.6),
                    (9.0, 13.0),
                    (-5.6, 18.6),
                    (0.4, 19.4),
                    (6.0, 18.6),
                ] {
                    pen.dot(up(x, y), vec2(1.5, 1.5), mix(IRON, SOOT, 0.3));
                }
            });
            pen.form(&bar(17.0, 6.0, 9.4), mix(TIN, WHITE, 0.5));
        }
        // A bobble hat.
        _ => {
            pen.form(&dome(13.6, 9.0, 16.0), RUBY);
            let zig: Vec<Vec2> = (0..=6)
                .map(|k| up(k as f32 * 3.7 - 11.1, 15.0 + 2.8 * (k % 2) as f32))
                .collect();
            pen.ribbon(&zig, |_| 1.9, GOLD);
            pen.form(&bar(15.6, 6.8, 12.0), WHITE);
            let bob = 1.4 * (pose.time * 8.0).sin() * pose.wind;
            pen.ball(up(bob, 28.0), vec2(5.6, 5.4), WHITE);
        }
    }
}

/// A ring and an arrow in the colour of the tray, which say "this one is you".
pub const MARK: Color = hex(0xffe14a);
/// What goes round the others.
pub const RIM: Color = hex(0x23123c);

/// A head as small as a coin, `size` from its middle to its cheek.
pub fn token(ink: &mut Ink, at: Vec2, who: usize, size: f32) {
    let cat = &CATS[who];
    let scale = size / 11.0;
    let point = |x: f32, y: f32| at + vec2(x, -y) * scale;
    let radii = vec2(11.0, 9.2) * scale;
    for (grow, colour) in [(1.8, if who == YOU { MARK } else { RIM }), (0.0, cat.fur)] {
        for side in [-1.0, 1.0] {
            let ear = [
                point((-10.4 - grow) * side, 1.0),
                point((-9.4 - grow * 0.7) * side, 12.6 + grow),
                point(-0.6 * side, 7.6),
            ];
            ink.convex(&ear, colour);
        }
        ink.ellipse(at, radii + grow * scale, colour);
    }
    ink.hard = true;
    ink.ellipse(point(0.0, -3.6), vec2(5.0, 3.4) * scale, cat.belly);
    for side in [-1.0, 1.0] {
        ink.ellipse(point(4.6 * side, 0.6), vec2(1.9, 2.6) * scale, SOOT);
    }
    ink.hard = false;
    let hat = [
        point(-8.0, 5.0),
        point(8.0, 5.0),
        point(5.4, 11.0),
        point(0.0, 13.0),
        point(-5.4, 11.0),
    ];
    let colour = match who {
        2 => COCOA,
        3 => TIN,
        _ => cat.colour,
    };
    ink.convex(&hat, colour);
}
