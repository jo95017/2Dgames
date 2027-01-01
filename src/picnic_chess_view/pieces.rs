//! The twelve pieces. Each is a big head in a bigger hat, and the hat is the piece's outline.
//! A square is 100 units wide, and a piece stands at the middle of its near edge.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::looks::{eye, mouth};
use super::palette::{
    BLUSH, BRONZE, CHESTNUT, CRIMSON, EYE, GILT, GINGER, INDIGO, IVORY, LIPS, Nest, PEACOCK, SKINS,
    SNOW, SOOT, SWEAT, WHEAT, WHITE, disc, spots,
};
use crate::picnic_chess::{Kind, Piece, Side};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Shape, mix};
use crate::shared::model::{Pen, curve};

/// Width of the line round a piece, which keeps it clear of a square of any colour.
const RIM: f32 = 2.6;

/// How somebody is just now.
#[derive(Debug, Clone, Copy)]
pub struct Figure {
    pub piece: Piece,
    pub pose: Pose,
    pub sweats: bool,
    /// Has a napkin on, for the picnic.
    pub dines: bool,
}

impl Figure {
    pub fn new(piece: Piece, mood: Mood, look: Vec2, time: f32) -> Self {
        Self {
            piece,
            pose: Pose {
                mood,
                look,
                time,
                hands: [Vec2::ZERO; 2],
            },
            sweats: false,
            dines: false,
        }
    }
}

/// What a side is dressed in.
struct Cloth {
    hat: Color,
    trim: Color,
    metal: Color,
    hair: Color,
    skin: Color,
    rim: Color,
}

impl Cloth {
    fn of(piece: Piece) -> Self {
        let kind = piece.kind as usize;
        match piece.side {
            Side::Romans => Self {
                hat: IVORY,
                trim: CRIMSON,
                metal: GILT,
                hair: CHESTNUT,
                skin: SKINS[[0, 1, 2, 3, 0, 2][kind]],
                rim: SOOT,
            },
            Side::Barbarians => Self {
                hat: INDIGO,
                trim: PEACOCK,
                metal: BRONZE,
                hair: [GINGER, WHEAT, SNOW, CHESTNUT, WHEAT, GINGER][kind],
                skin: SKINS[[2, 0, 0, 2, 0, 0][kind]],
                rim: IVORY,
            },
        }
    }
}

/// Where a face is, and how wide and high.
fn face_of(kind: Kind) -> (Vec2, Vec2) {
    match kind {
        Kind::Pawn => (vec2(0.0, 31.0), vec2(21.0, 19.0)),
        Kind::Knight => (vec2(6.0, 29.0), vec2(18.0, 16.0)),
        Kind::Bishop => (vec2(0.0, 31.0), vec2(20.5, 18.5)),
        Kind::Rook => (vec2(0.0, 32.0), vec2(23.0, 20.0)),
        Kind::Queen => (vec2(0.0, 31.0), vec2(20.0, 18.5)),
        Kind::King => (vec2(0.0, 31.0), vec2(23.0, 19.0)),
    }
}

const MITRE: [(f32, f32); 11] = [
    (-20.0, 42.0),
    (20.0, 42.0),
    (26.0, 55.0),
    (24.0, 66.0),
    (17.0, 77.0),
    (7.0, 87.0),
    (0.0, 92.0),
    (-7.0, 87.0),
    (-17.0, 77.0),
    (-24.0, 66.0),
    (-26.0, 55.0),
];
const CROWN: [(f32, f32); 10] = [
    (-19.0, 46.0),
    (19.0, 46.0),
    (29.0, 58.0),
    (31.0, 66.0),
    (26.0, 74.0),
    (13.0, 79.0),
    (-13.0, 79.0),
    (-26.0, 74.0),
    (-31.0, 66.0),
    (-29.0, 58.0),
];
/// The tips of the queen's points, from the left, and how low it is between them.
const POINTS: [(f32, f32); 5] = [
    (-33.0, 76.0),
    (-17.5, 84.0),
    (0.0, 87.0),
    (17.5, 84.0),
    (33.0, 76.0),
];
const DIP: f32 = 61.0;
/// A hobby horse's head and neck, looking to the left.
const HORSE: [(f32, f32); 20] = [
    (-17.0, 13.0),
    (25.0, 13.0),
    (30.0, 32.0),
    (29.0, 50.0),
    (23.0, 66.0),
    (14.0, 77.0),
    (11.0, 92.0),
    (2.0, 82.0),
    (-3.0, 91.0),
    (-9.0, 79.0),
    (-19.0, 71.0),
    (-29.0, 60.0),
    (-37.0, 51.0),
    (-38.0, 43.0),
    (-33.0, 37.0),
    (-25.0, 38.0),
    (-17.0, 44.0),
    (-12.0, 42.0),
    (-15.0, 32.0),
    (-19.0, 22.0),
];

/// The hollow shapes, cut once.
pub struct Cuts {
    horse: Shape,
}

impl Cuts {
    pub fn new() -> Self {
        Self {
            horse: Shape::new(&HORSE),
        }
    }
}

fn bar(left: f32, low: f32, right: f32, high: f32) -> Vec<Vec2> {
    spots(&[(left, low), (right, low), (right, high), (left, high)])
}

/// The round helmet of a pawn: a dome on a brim.
fn dome() -> Vec<Vec2> {
    (0..=10)
        .map(|k| vec2(0.0, 40.0) + Vec2::from_angle(k as f32 / 10.0 * PI) * vec2(24.0, 25.0))
        .collect()
}

fn foot(kind: Kind) -> Vec<Vec2> {
    let wide = if kind == Kind::Pawn { 26.0 } else { 31.0 };
    spots(&[
        (-wide, 2.0),
        (wide, 2.0),
        (wide + 2.0, 7.0),
        (wide - 5.0, 15.0),
        (5.0 - wide, 15.0),
        (-wide - 2.0, 7.0),
    ])
}

/// Every solid part of a hat that shows against the square, except the horse.
fn hat_parts(kind: Kind) -> Vec<Vec<Vec2>> {
    match kind {
        Kind::Pawn => vec![
            disc(vec2(0.0, 69.0), vec2(7.5, 7.5), 10),
            dome(),
            bar(-28.0, 37.0, 28.0, 44.0),
        ],
        Kind::Knight => Vec::new(),
        Kind::Bishop => vec![disc(vec2(0.0, 93.0), vec2(5.0, 5.0), 8), spots(&MITRE)],
        Kind::Rook => vec![
            bar(-32.0, 68.0, -17.0, 86.0),
            bar(-7.5, 68.0, 7.5, 86.0),
            bar(17.0, 68.0, 32.0, 86.0),
            spots(&[(-23.0, 43.0), (23.0, 43.0), (22.0, 62.0), (-22.0, 62.0)]),
            spots(&[(-25.0, 59.0), (25.0, 59.0), (32.0, 72.0), (-32.0, 72.0)]),
        ],
        Kind::Queen => {
            let mut parts: Vec<Vec<Vec2>> = Vec::new();
            for (k, &(x, y)) in POINTS.iter().enumerate() {
                let (left, right) = (-29.0 + 11.6 * k as f32, -17.4 + 11.6 * k as f32);
                let low = |x: f32| vec2(x * 0.62, 46.0);
                parts.push(vec![
                    low(left),
                    low(right),
                    vec2(right, DIP),
                    vec2(x, y),
                    vec2(left, DIP),
                ]);
                parts.push(disc(vec2(x, y + 2.0), vec2(5.0, 5.0), 8));
            }
            parts
        }
        Kind::King => vec![
            bar(-4.0, 76.0, 4.0, 99.0),
            bar(-11.0, 85.0, 11.0, 92.0),
            spots(&CROWN),
        ],
    }
}

/// Moves every corner of a polygon with no hollows outwards.
fn grown(points: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = points.len();
    let area: f32 = (0..count)
        .map(|k| points[k].perp_dot(points[(k + 1) % count]))
        .sum();
    let out = -area.signum() * by;
    (0..count)
        .map(|k| {
            let (a, b) = (points[(k + count - 1) % count], points[(k + 1) % count]);
            let first = (points[k] - a).normalize_or_zero().perp();
            let second = (b - points[k]).normalize_or_zero().perp();
            let middle = (first + second).normalize_or(first);
            points[k] + middle * out / middle.dot(first).max(0.6)
        })
        .collect()
}

/// The piece as one flat shape: the line round it, and all that is needed to know it by.
pub fn outline(pen: &mut Pen, cuts: &Cuts, piece: Piece, by: f32, colour: Color) {
    let (at, radii) = face_of(piece.kind);
    pen.flat(&grown(&foot(piece.kind), by), colour);
    pen.flat(&disc(at, radii + Vec2::splat(by), 14), colour);
    for part in hat_parts(piece.kind) {
        pen.flat(&grown(&part, by), colour);
    }
    if piece.kind == Kind::Knight {
        pen.ink.shape(&cuts.horse, &pen.place, colour);
        let wide = by * 2.0 * pen.place.scale.y;
        pen.ink.outline(&cuts.horse, &pen.place, wide, colour);
    }
    for part in hair(piece) {
        pen.flat(&grown(&part, by), colour);
    }
}

/// Beards, and the queens' plaits, which give the two sides outlines of their own.
fn hair(piece: Piece) -> Vec<Vec<Vec2>> {
    let (at, radii) = face_of(piece.kind);
    let (wide, x) = (radii.x, at.x);
    match (piece.side, piece.kind) {
        (Side::Romans, Kind::Queen) => [-1.0, 1.0]
            .map(|side| disc(vec2(21.0 * side, 27.0), vec2(8.0, 12.0), 9))
            .to_vec(),
        (Side::Barbarians, Kind::Queen) => [-1.0, 1.0]
            .into_iter()
            .flat_map(|side| {
                (0..3).map(move |k| {
                    let down = k as f32;
                    let at = vec2((22.0 + 2.5 * down) * side, 33.0 - 10.0 * down);
                    disc(at, vec2(7.5, 7.0), 8)
                })
            })
            .collect(),
        (Side::Barbarians, _) => vec![
            // Three points, so that the chin is ragged.
            spots(&[
                (x - wide - 2.0, 30.0),
                (x - 2.0, 24.0),
                (x - 5.0, 9.0),
                (x - wide + 3.0, 5.0),
            ]),
            spots(&[
                (x + wide + 2.0, 30.0),
                (x + wide - 3.0, 5.0),
                (x + 5.0, 9.0),
                (x + 2.0, 24.0),
            ]),
            spots(&[(x - 14.0, 24.0), (x, 1.0), (x + 14.0, 24.0)]),
        ],
        _ => Vec::new(),
    }
}

/// Draws somebody, standing at the pen's place.
pub fn piece(pen: &mut Pen, cuts: &Cuts, figure: &Figure) {
    let Figure { piece, pose, .. } = figure;
    let cloth = Cloth::of(*piece);
    outline(pen, cuts, *piece, RIM, cloth.rim);

    pen.form(&foot(piece.kind), cloth.trim);
    let wide = if piece.kind == Kind::Pawn { 21.0 } else { 26.0 };
    pen.line(&[(-wide, 13.5), (wide, 13.5)], 3.0, cloth.metal);
    if piece.kind == Kind::Knight {
        horse(pen, cuts, &cloth, pose);
    }
    if piece.kind == Kind::Queen {
        for part in hair(*piece) {
            pen.form(&part, cloth.hair);
        }
    }
    face(pen, figure, &cloth);
    hat(pen, piece.kind, &cloth);
    if figure.dines {
        napkin(pen, piece.kind);
    }
    if figure.sweats {
        sweat(pen, piece.kind, pose.time);
    }
}

fn face(pen: &mut Pen, figure: &Figure, cloth: &Cloth) {
    let (piece, pose) = (figure.piece, &figure.pose);
    let (at, radii) = face_of(piece.kind);
    let round = if pen.place.scale.y < 0.7 { 11 } else { 14 };
    pen.form(&disc(at, radii, round), cloth.skin);
    let bearded = piece.side == Side::Barbarians && piece.kind != Kind::Queen;
    let scale = radii.x / 21.0;
    // Nobody far off has cheeks.
    let near = pen.place.scale.y > 0.7;
    for side in [-1.0, 1.0].into_iter().filter(|_| near) {
        let cheek = at + vec2(13.5 * side, -4.5) * scale;
        pen.dot(cheek, vec2(4.6, 3.4) * scale, mix(cloth.skin, BLUSH, 0.7));
    }
    if bearded {
        for part in hair(piece) {
            pen.form(&part, cloth.hair);
        }
    }

    for side in [-1.0, 1.0] {
        let place = at + vec2(8.2 * side, 3.6) * scale;
        eye(pen, place, vec2(6.6, 7.6) * scale, pose, cloth.skin);
        brow(pen, place, side, scale, piece, pose.mood, cloth.hair);
    }
    let lips = if piece.kind == Kind::Queen {
        LIPS
    } else {
        mix(cloth.skin, EYE, 0.72)
    };
    let low = if bearded { -10.5 } else { -9.5 };
    mouth(pen, at + vec2(0.0, low) * scale, 7.4 * scale, pose, lips);
    if bearded {
        // A moustache over the top of it.
        for side in [-1.0, 1.0] {
            let wing = [(0.0, -3.0), (8.0, -4.0), (15.0, -9.5), (5.0, -8.6)]
                .map(|(x, y)| at + vec2(x * side, y) * scale);
            pen.form(&wing, mix(cloth.hair, WHITE, 0.2));
        }
    }
    let nose = at + vec2(0.0, -2.4) * scale;
    let size = if piece.side == Side::Romans {
        vec2(4.2, 5.4)
    } else {
        vec2(5.6, 4.6)
    };
    let red = mix(cloth.skin, BLUSH, 0.45);
    pen.form(&disc(nose, size * scale, 9), red);
}

fn brow(pen: &mut Pen, eye: Vec2, side: f32, scale: f32, piece: Piece, mood: Mood, hair: Color) {
    let (lift, tilt) = match mood {
        Mood::Shock => (12.5, -2.0),
        Mood::Keen | Mood::Glad | Mood::Laugh => (10.6, 0.5),
        Mood::Cross => (7.0, 4.0),
        Mood::Wince => (8.5, -3.0),
        // One up and one down, which is as smug as it gets.
        Mood::Calm => (9.0 + 1.3 * side, 0.6),
    };
    let wide = if piece.side == Side::Barbarians {
        4.4
    } else {
        2.8
    };
    let ends = [
        eye + vec2(-5.6 * side, lift - tilt) * scale,
        eye + vec2(6.0 * side, lift + tilt - 1.0) * scale,
    ];
    pen.ribbon(&ends, |_| wide * scale, mix(hair, SOOT, 0.35));
}

/// The large parts of a hat, in all five tones if it is seen from close by.
fn broad(pen: &mut Pen, points: &[Vec2], colour: Color) {
    if pen.place.scale.y > 1.0 {
        pen.solid(points, colour);
    } else {
        pen.form(points, colour);
    }
}

fn hat(pen: &mut Pen, kind: Kind, cloth: &Cloth) {
    let dark = mix(cloth.hat, SOOT, 0.72);
    let parts = hat_parts(kind);
    match kind {
        Kind::Pawn => {
            pen.form(&parts[0], cloth.metal);
            broad(pen, &parts[1], cloth.hat);
            pen.line(&[(0.0, 44.0), (0.0, 63.0)], 5.0, cloth.trim);
            pen.form(&parts[2], cloth.metal);
        }
        Kind::Rook => {
            for part in &parts[..3] {
                pen.form(part, cloth.hat);
            }
            broad(pen, &parts[3], cloth.hat);
            broad(pen, &parts[4], cloth.hat);
            pen.line(&[(-26.0, 60.0), (26.0, 60.0)], 2.6, cloth.metal);
            pen.line(&[(-31.0, 71.5), (31.0, 71.5)], 1.8, dark);
            pen.plain(
                &[(-4.0, 48.0), (4.0, 48.0), (4.0, 55.0), (-4.0, 55.0)],
                dark,
            );
            pen.line(&[(-22.5, 45.0), (22.5, 45.0)], 5.0, cloth.trim);
        }
        Kind::Bishop => {
            pen.form(&parts[0], cloth.metal);
            broad(pen, &parts[1], cloth.hat);
            pen.line(&[(-7.0, 48.0), (-7.0, 84.0)], 6.0, cloth.trim);
            for y in [55.0, 65.0, 75.0] {
                pen.dot(vec2(-7.0, y), vec2(1.9, 2.4), cloth.metal);
            }
            // The slit that every bishop has.
            pen.line(&[(8.0, 60.0), (20.0, 77.0)], 5.0, dark);
            pen.line(&[(-22.0, 45.0), (22.0, 45.0)], 6.0, cloth.metal);
        }
        Kind::Queen => {
            for pair in parts.chunks(2) {
                pen.form(&pair[0], cloth.hat);
                pen.form(&pair[1], cloth.metal);
            }
            pen.line(&[(-19.0, 47.0), (19.0, 47.0)], 7.0, cloth.metal);
            for (x, y) in [(-11.0, 47.0), (0.0, 47.0), (11.0, 47.0)] {
                pen.dot(vec2(x, y), vec2(2.6, 2.6), cloth.trim);
            }
        }
        Kind::King => {
            pen.form(&parts[0], cloth.metal);
            pen.form(&parts[1], cloth.metal);
            broad(pen, &parts[2], cloth.trim);
            for (from, by, to) in [
                (vec2(-18.0, 48.0), vec2(-40.0, 76.0), vec2(0.0, 77.0)),
                (vec2(18.0, 48.0), vec2(40.0, 76.0), vec2(0.0, 77.0)),
                (vec2(0.0, 48.0), vec2(0.0, 64.0), vec2(0.0, 77.0)),
            ] {
                pen.ribbon(&curve(from, by, to, 5), |_| 5.0, cloth.hat);
            }
            pen.line(&[(-22.0, 47.0), (22.0, 47.0)], 9.0, cloth.metal);
            for (x, y) in [(-13.0, 47.0), (0.0, 47.0), (13.0, 47.0)] {
                pen.dot(vec2(x, y), vec2(3.0, 3.0), cloth.hat);
            }
        }
        Kind::Knight => {}
    }
}

/// The hobby horse on a knight's head, which has opinions of its own.
fn horse(pen: &mut Pen, cuts: &Cuts, cloth: &Cloth, pose: &Pose) {
    let tones = pen.lamp.tones(cloth.hat);
    pen.ink.shape(&cuts.horse, &pen.place, tones.base);
    let jaw = [
        (-38.0, 43.0),
        (-33.0, 37.0),
        (-25.0, 38.0),
        (-17.0, 44.0),
        (-26.0, 47.0),
    ];
    pen.plain(&jaw, tones.shade);
    let brow = [(-9.0, 79.0), (-19.0, 71.0), (-29.0, 60.0), (-24.0, 60.0)];
    pen.plain(&brow, tones.rim);
    for (ear, colour) in [
        ([(-9.0, 79.0), (-3.0, 91.0), (2.0, 82.0)], tones.shade),
        ([(2.0, 82.0), (11.0, 92.0), (14.0, 77.0)], tones.shade),
    ] {
        pen.plain(&ear, colour);
    }
    // The mane, in locks down the back.
    for (k, (x, y)) in [(13.0, 76.0), (21.0, 66.0), (26.0, 53.0), (28.5, 39.0)]
        .into_iter()
        .enumerate()
    {
        let lean = 2.0 * k as f32;
        let lock = [
            (x - 7.0, y + 5.0),
            (x + 2.0, y + 2.0),
            (x + 2.0, y - 10.0),
            (x - 7.0 - lean * 0.3, y - 7.0),
        ];
        pen.cut(&lock, cloth.trim);
    }
    // The bridle.
    pen.line(
        &[(-28.0, 61.5), (-22.0, 50.0), (-18.0, 44.0)],
        3.2,
        cloth.metal,
    );
    pen.line(&[(-22.0, 51.0), (6.0, 62.0)], 2.8, cloth.metal);
    let wild = match pose.mood {
        Mood::Shock | Mood::Laugh => 1.3,
        _ => 1.0,
    };
    let eye = vec2(-8.0, 66.0);
    pen.dot(eye, vec2(5.4, 6.0) * wild, WHITE);
    pen.dot(eye + vec2(-1.6, -0.6), vec2(2.6, 3.0), EYE);
    pen.dot(vec2(-33.0, 48.0), vec2(1.9, 2.4), tones.deep);
    // Teeth, which it is proud of.
    pen.plain(
        &[(-36.0, 42.0), (-27.0, 42.5), (-27.0, 37.0), (-34.0, 36.0)],
        WHITE,
    );
    pen.line(&[(-31.0, 42.0), (-31.0, 37.0)], 1.0, tones.deep);
}

fn napkin(pen: &mut Pen, kind: Kind) {
    let (at, radii) = face_of(kind);
    let low = at.y - radii.y;
    let bib = [
        (at.x - 15.0, low + 4.0),
        (at.x, low + 1.0),
        (at.x + 15.0, low + 4.0),
        (at.x + 11.0, 4.0),
        (at.x, 1.0),
        (at.x - 11.0, 4.0),
    ];
    pen.cut(&bib, WHITE);
}

/// Two drops that fly off, slowly enough to be looked at.
fn sweat(pen: &mut Pen, kind: Kind, time: f32) {
    let (at, radii) = face_of(kind);
    for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
        let t = (time * 0.9 + 0.5 * k as f32).fract();
        let drop = at
            + vec2(
                (radii.x - 1.0 + 9.0 * t) * side,
                12.0 + 10.0 * t - 26.0 * t * t,
            );
        let size = 4.6 * (1.0 - 0.5 * t);
        pen.dot(drop, vec2(size + 1.6, size * 1.3 + 1.6), WHITE);
        pen.dot(drop, vec2(size, size * 1.3), SWEAT);
    }
}
