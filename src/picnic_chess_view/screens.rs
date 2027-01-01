//! The title, the endings and the icon: one enormous pie, and everybody who wants it.

use std::f32::consts::PI;

use macroquad::math::{Vec2, vec2};

use super::cloth::evening;
use super::hosts::{self, custard, host};
use super::lessons::rosette;
use super::palette::{
    BERRY, CORAL, CREAM, CRIMSON, CRUST, GILT, GOLD, GRAPE, IVORY, JADE, MINT, Nest, PAPER, SKY,
    SOOT, STRAW, WHITE, disc, ease, pen,
};
use super::panel::{block, words};
use super::pieces::{Cuts, Figure, outline, piece};
use super::table::{DISHES, dish, goose};
use crate::picnic_chess::{Ending, Kind, Piece, Side};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::Pen;
use crate::shared::poster::{chip, raised};
use crate::shared::screens::SCENE;
use crate::shared::stage::WIDTH;

const ROMAN: Side = Side::Romans;
const BARBARIAN: Side = Side::Barbarians;

fn stand(
    ink: &mut Ink,
    cuts: &Cuts,
    (side, kind): (Side, Kind),
    at: Vec2,
    size: f32,
    (mood, look): (Mood, Vec2),
    time: f32,
) {
    ink.ellipse(
        at + vec2(4.0, -2.0) * size,
        vec2(36.0, 9.0) * size,
        fade(SOOT, 0.4),
    );
    let figure = Figure::new(Piece { side, kind }, mood, look, time);
    piece(&mut pen(ink, at, size), cuts, &figure);
}

/// The cloth laid out towards us, in squares that grow as they come.
fn cloth(ink: &mut Ink, top: f32, bottom: f32, middle: f32) {
    const ROWS: usize = 4;
    let y = |k: usize| {
        let t = k as f32 / ROWS as f32;
        top + (bottom - top) * (0.55 * t + 0.45 * t * t)
    };
    let x = |k: i32, y: f32| middle + k as f32 * (96.0 + 0.5 * (y - top));
    ink.rect(-4.0, top, WIDTH + 8.0, bottom - top + 4.0, STRAW);
    for row in 0..ROWS {
        let (high, low) = (y(row), y(row + 1));
        for k in -8..8 {
            if (k + row as i32).rem_euclid(2) == 0 {
                continue;
            }
            let points = [
                vec2(x(k, high), high),
                vec2(x(k + 1, high), high),
                vec2(x(k + 1, low), low),
                vec2(x(k, low), low),
            ];
            if points[1].x > -4.0 && points[0].x < WIDTH + 4.0 {
                ink.convex(&points, JADE);
            }
        }
    }
    ink.rect(-4.0, top, WIDTH + 8.0, 5.0, mix(STRAW, WHITE, 0.6));
}

/// The great pie, about 240 units wide, with steam.
fn great_pie(pen: &mut Pen, time: f32) {
    pen.dot(vec2(8.0, 0.0), vec2(136.0, 22.0), fade(SOOT, 0.4));
    pen.bold(
        &[
            vec2(-118.0, 62.0),
            vec2(118.0, 62.0),
            vec2(96.0, 2.0),
            vec2(-96.0, 2.0),
        ],
        GILT,
    );
    for k in -3..=3 {
        let x = 30.0 * k as f32;
        pen.line(
            &[(x * 1.06, 56.0), (x * 0.92, 8.0)],
            5.0,
            mix(GILT, SOOT, 0.25),
        );
    }
    let lid: Vec<Vec2> = (0..=14)
        .map(|k| vec2(0.0, 62.0) + Vec2::from_angle(k as f32 / 14.0 * PI) * vec2(112.0, 54.0))
        .collect();
    pen.bold(&lid, CRUST);
    for k in 0..9 {
        let at = vec2(-112.0 + 28.0 * k as f32, 62.0);
        pen.form(&disc(at, vec2(17.0, 12.0), 11), mix(CRUST, WHITE, 0.25));
    }
    for (x, y) in [(-46.0, 86.0), (0.0, 94.0), (46.0, 86.0)] {
        pen.line(&[(x, y), (x * 0.8, y + 14.0)], 8.0, BERRY);
    }
    for k in 0..3 {
        let t = (time * 0.22 + k as f32 / 3.0).fract();
        let at = vec2(
            -50.0 + 50.0 * k as f32 + 9.0 * (t * 6.0).sin(),
            120.0 + 70.0 * t,
        );
        let size = 15.0 * (t * PI).sin();
        pen.dot(at, vec2(size, size * 1.2), fade(WHITE, 0.85));
    }
}

pub fn title(ink: &mut Ink, letters: &Lettering, cuts: &Cuts, time: f32) {
    evening(ink, vec2(858.0, 300.0));
    cloth(ink, 474.0, SCENE + 2.0, 858.0);

    // The chief and the general want the same pie.
    let lean = 5.0 * (time * 0.9).sin();
    for (side, x, way) in [
        (ROMAN, 656.0 - lean, 1.0),
        (BARBARIAN, 1_066.0 - lean, -1.0),
    ] {
        let pose = Pose {
            mood: if (time * 0.25).fract() < 0.72 {
                Mood::Keen
            } else {
                Mood::Cross
            },
            look: vec2(
                way * 0.8,
                if (time * 0.5).fract() < 0.6 {
                    -0.5
                } else {
                    0.1
                },
            ),
            time: time + x,
            hands: hosts::IDLE,
        };
        host(&mut pen(ink, vec2(x, 494.0), 1.42), side, &pose, 0.0);
    }
    // Somebody is in it already.
    let turn = (time * 0.3).fract() * 4.0;
    let peep = ease(turn.min(4.0 - turn));
    let at = vec2(858.0, 462.0 - 34.0 * peep);
    let figure = Figure::new(
        Piece {
            side: ROMAN,
            kind: Kind::Pawn,
        },
        Mood::Glad,
        vec2(0.0, 0.2),
        time,
    );
    piece(&mut pen(ink, at, 1.3), cuts, &figure);
    great_pie(&mut pen(ink, vec2(858.0, 524.0), 1.0), time);

    let bob = |k: f32| 4.0 * (time * 2.2 + k).sin().abs();
    for (who, x, size, look, k) in [
        ((ROMAN, Kind::Knight), 498.0, 1.36, 0.7, 0.0),
        ((ROMAN, Kind::Queen), 626.0, 1.42, 0.7, 1.1),
        ((BARBARIAN, Kind::Bishop), 1_090.0, 1.42, -0.7, 2.0),
        ((BARBARIAN, Kind::Rook), 1_218.0, 1.36, -0.7, 2.9),
    ] {
        let at = vec2(x, 604.0 - bob(k));
        stand(
            ink,
            cuts,
            who,
            at,
            size,
            (Mood::Calm, vec2(look, 0.1)),
            time + k,
        );
    }
    let gape = if (time * 0.4).fract() > 0.86 {
        1.0
    } else {
        0.0
    };
    goose(
        &mut pen(ink, vec2(986.0, 602.0), 0.9),
        gape,
        -0.8,
        time,
        CRIMSON,
    );

    let style = Style::new(88.0, CREAM).weight(0.21).spread(0.02);
    raised(ink, letters, "PICNIC", vec2(54.0, 54.0), &style, CRIMSON);
    let style = Style::new(118.0, GOLD).weight(0.21).spread(0.02);
    raised(ink, letters, "CHESS", vec2(54.0, 164.0), &style, CRIMSON);
    let style = words(17.0, CREAM);
    letters.write(
        ink,
        "NOBODY IS HURT. EVERYBODY IS FED.",
        vec2(58.0, 316.0),
        &style,
    );
}

/// How a game went, for its last picture.
pub struct Last {
    pub ending: Ending,
    pub two: bool,
    pub heading: String,
    pub meaning: String,
    pub score: Option<u32>,
    pub lesson: Option<Kind>,
    pub guests: Vec<Piece>,
}

pub fn end(ink: &mut Ink, letters: &Lettering, cuts: &Cuts, last: &Last, age: f32) {
    evening(ink, vec2(640.0, 330.0));
    if let Some(kind) = last.lesson {
        learned(ink, cuts, kind, age);
    } else {
        banquet(ink, cuts, last, age);
    }
    let style = Style::new(46.0, CREAM).weight(0.21).spread(0.02).centred();
    raised(
        ink,
        letters,
        &last.heading,
        vec2(640.0, 30.0),
        &style,
        CRIMSON,
    );
    block(
        ink,
        letters,
        &last.meaning,
        vec2(640.0, 114.0),
        1_180.0,
        &words(17.0, WHITE),
    );
    if let Some(score) = last.score {
        let style = Style::new(30.0, GOLD).weight(0.2).spread(0.04).centred();
        let text = format!("SCORE {score}");
        raised(ink, letters, &text, vec2(640.0, 152.0), &style, SOOT);
    }
}

/// Everybody at one table, with whoever won in the middle of it.
fn banquet(ink: &mut Ink, cuts: &Cuts, last: &Last, age: f32) {
    let winner = match last.ending {
        Ending::Checkmate(side) => Some(side),
        _ => None,
    };
    // Those who were taken stand along the back, the first of them nearest.
    for side in [ROMAN, BARBARIAN] {
        let sign = if side == ROMAN { -1.0 } else { 1.0 };
        let theirs: Vec<Piece> = last
            .guests
            .iter()
            .copied()
            .filter(|one| one.side == side)
            .collect();
        for (k, &one) in theirs.iter().enumerate().rev() {
            let (row, along) = (k / 5, k % 5);
            let out = 284.0 + 74.0 * along as f32 + 36.0 * (row % 2) as f32;
            let y = 466.0 - 62.0 * row as f32;
            let hop = 12.0 * (age * 5.0 + k as f32 * 1.7).sin().abs();
            let mood = [Mood::Laugh, Mood::Glad][k % 2];
            let mut figure = Figure::new(one, mood, vec2(-0.5 * sign, 0.0), age + k as f32);
            figure.dines = true;
            let at = vec2(640.0 + sign * out, y - hop);
            piece(&mut pen(ink, at, 0.84), cuts, &figure);
        }
    }
    cloth(ink, 470.0, SCENE + 2.0, 640.0);

    let beat = (age * 5.0).sin();
    for (side, x, way) in [(ROMAN, 500.0, 1.0), (BARBARIAN, 780.0, -1.0)] {
        let wins = winner == Some(side);
        let mut pose = Pose {
            mood: Mood::Glad,
            look: vec2(0.6 * way, -0.2),
            time: age,
            hands: hosts::IDLE,
        };
        let mut at = vec2(x, 486.0);
        if wins {
            pose.mood = if (age * 0.4).fract() < 0.6 {
                Mood::Laugh
            } else {
                Mood::Glad
            };
            pose.hands = [
                vec2(104.0, 150.0 + 7.0 * beat),
                vec2(-104.0, 150.0 - 7.0 * beat),
            ];
            pose.look = Vec2::ZERO;
            at.y -= 9.0 * beat.abs();
        }
        let size = if wins { 1.32 } else { 1.16 };
        let face = vec2(0.0, if side == ROMAN { 108.0 } else { 104.0 });
        let mut drawing = pen(ink, at, size);
        host(&mut drawing, side, &pose, 0.0);
        if winner.is_some() && !wins {
            custard(&mut drawing, face, (age - 0.5).max(0.0));
        }
    }
    match winner {
        // The winner has the whole pie, for now.
        Some(side) => {
            let x = if side == ROMAN { 560.0 } else { 720.0 };
            great_pie(&mut pen(ink, vec2(x, 540.0), 0.86), age);
        }
        // Two halves of one pie, exactly the same.
        None => {
            for x in [500.0, 780.0] {
                great_pie(&mut pen(ink, vec2(x, 540.0), 0.62), age);
            }
        }
    }
    for k in 0..9 {
        let x = 76.0 + 141.0 * k as f32;
        if (x - 640.0).abs() > 250.0 && k != 1 && k != 7 {
            dish(
                &mut pen(ink, vec2(x, 566.0 + 16.0 * (k % 2) as f32), 1.9),
                k % DISHES,
                age,
            );
        }
    }
    let kings = [(ROMAN, 250.0), (BARBARIAN, 1_030.0)];
    for (side, x) in kings {
        let wins = winner == Some(side);
        let mood = if wins || winner.is_none() {
            Mood::Laugh
        } else {
            Mood::Glad
        };
        let hop = if wins { 14.0 * beat.abs() } else { 0.0 };
        let way = (640.0_f32 - x).signum();
        let look = (mood, vec2(0.6 * way, 0.0));
        stand(
            ink,
            cuts,
            (side, Kind::King),
            vec2(x, 594.0 - hop),
            1.3,
            look,
            age,
        );
    }
    goose(
        &mut pen(ink, vec2(640.0, 600.0), 0.8),
        0.0,
        (age * 0.7).sin(),
        age,
        CRIMSON,
    );
    if winner.is_some() && (last.two || winner == Some(ROMAN)) {
        confetti(ink, age);
    }
}

fn confetti(ink: &mut Ink, age: f32) {
    for k in 0..44 {
        let x = (k * 151 % 1_280) as f32 + 20.0 * (age * 1.3 + k as f32).sin();
        let y = ((k * 97 % 640) as f32 + age * (62.0 + (k % 5) as f32 * 13.0)) % 660.0 - 30.0;
        let colour = [CORAL, GOLD, MINT, SKY, PAPER][k % 5];
        if y < SCENE - 8.0 {
            chip(ink, vec2(x, y), 11.0, colour);
        }
    }
}

/// The piece of a lesson that is finished, very pleased with itself.
fn learned(ink: &mut Ink, cuts: &Cuts, kind: Kind, age: f32) {
    cloth(ink, 470.0, SCENE + 2.0, 640.0);
    let hop = 20.0 * (age * 4.0).sin().abs();
    let others = [
        Kind::Pawn,
        Kind::Rook,
        Kind::Bishop,
        Kind::Queen,
        Kind::Knight,
        Kind::King,
    ];
    for (k, other) in others
        .into_iter()
        .filter(|&other| other != kind)
        .enumerate()
    {
        let x = [150.0, 290.0, 430.0, 1_000.0, 1_140.0][k];
        let way = (640.0_f32 - x).signum();
        let bob = 8.0 * (age * 4.0 + 1.3 * k as f32).sin().abs();
        let look = (Mood::Glad, vec2(0.8 * way, 0.3));
        stand(
            ink,
            cuts,
            (ROMAN, other),
            vec2(x, 540.0 - bob),
            1.3,
            look,
            age + k as f32,
        );
    }
    let at = vec2(660.0, 594.0 - hop);
    stand(
        ink,
        cuts,
        (ROMAN, kind),
        at,
        3.7,
        (Mood::Laugh, Vec2::ZERO),
        age,
    );
    let pinned = ease(age / 0.35);
    if pinned > 0.05 {
        rosette(ink, vec2(790.0, 470.0 - hop), 2.3 * pinned);
    }
    confetti(ink, age);
}

pub fn icon(ink: &mut Ink, cuts: &Cuts) {
    evening(ink, vec2(640.0, 300.0));
    cloth(ink, 520.0, 724.0, 640.0);
    stand(
        ink,
        cuts,
        (BARBARIAN, Kind::King),
        vec2(836.0, 640.0),
        4.6,
        (Mood::Calm, vec2(-0.9, -0.3)),
        0.0,
    );
    stand(
        ink,
        cuts,
        (ROMAN, Kind::Knight),
        vec2(486.0, 690.0),
        5.4,
        (Mood::Glad, vec2(0.6, 0.2)),
        0.0,
    );
}

/// All twelve, in several moods, and as outlines alone at the size that they are played.
pub fn cast(ink: &mut Ink, cuts: &Cuts, time: f32) {
    ink.rect(-4.0, -4.0, WIDTH + 8.0, 730.0, GRAPE);
    let kinds = [
        Kind::King,
        Kind::Queen,
        Kind::Rook,
        Kind::Bishop,
        Kind::Knight,
        Kind::Pawn,
    ];
    for (row, side) in [ROMAN, BARBARIAN].into_iter().enumerate() {
        for (k, kind) in kinds.into_iter().enumerate() {
            let one = Piece { side, kind };
            let x = 108.0 + 212.0 * k as f32;
            let y = 236.0 + 236.0 * row as f32;
            ink.rect(
                x - 102.0,
                y - 222.0,
                204.0,
                228.0,
                if (k + row) % 2 == 0 { STRAW } else { JADE },
            );
            let mood = [
                Mood::Calm,
                Mood::Keen,
                Mood::Glad,
                Mood::Shock,
                Mood::Laugh,
                Mood::Wince,
            ][k];
            let mut figure = Figure::new(one, mood, vec2(0.3, 0.1), time);
            figure.sweats = mood == Mood::Shock;
            piece(&mut pen(ink, vec2(x, y), 2.16), cuts, &figure);
            for (j, (paper, colour)) in [(STRAW, SOOT), (JADE, IVORY)].into_iter().enumerate() {
                let x = 50.0 + 100.0 * (k * 2 + j) as f32;
                let y = 580.0 + 90.0 * row as f32;
                ink.rect(x - 40.0, y - 80.0, 80.0, 80.0, paper);
                outline(
                    &mut pen(ink, vec2(x, y - 1.5), 0.76),
                    cuts,
                    one,
                    1.0,
                    colour,
                );
            }
        }
    }
}
