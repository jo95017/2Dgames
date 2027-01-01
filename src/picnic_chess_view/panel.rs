//! The words and buttons beside the board: what was just said, whose turn it is, taking back,
//! what a pawn becomes, and a lesson's picture.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::captions;
use super::lessons::{demonstrate, rosette};
use super::palette::{
    CORAL, CRIMSON, GOLD, GRAPE, INDIGO, JADE, MINT, PAPER, PLUM, SOOT, WHITE, ease, pen,
};
use super::pieces::{Cuts, Figure, piece};
use super::table::pie;
use crate::picnic_chess::{Kind, Piece, Side};
use crate::shared::face::Mood;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::button;

/// The button that takes back a move.
pub const BACK: Rect = Rect::new(1_004.0, 675.0, 260.0, 34.0);
/// Whose turn it is.
const TURN: Rect = Rect::new(708.0, 675.0, 284.0, 34.0);

/// What a pawn can become, and the card for each.
pub const CARDS: [(Kind, Rect); 4] = [
    (Kind::Queen, Rect::new(716.0, 262.0, 128.0, 168.0)),
    (Kind::Rook, Rect::new(854.0, 262.0, 128.0, 168.0)),
    (Kind::Bishop, Rect::new(992.0, 262.0, 128.0, 168.0)),
    (Kind::Knight, Rect::new(1_130.0, 262.0, 128.0, 168.0)),
];
/// Leaves the pawn where it was.
pub const LEAVE: Rect = Rect::new(856.0, 446.0, 262.0, 36.0);

/// Who a speech bubble points at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Speaker {
    Chief,
    /// One of the pieces, whose face is shown.
    One(Piece),
}

/// Something that is being said.
#[derive(Debug, Clone)]
pub struct Caption {
    pub text: String,
    pub speaker: Speaker,
    pub age: f32,
}

pub fn words(size: f32, colour: Color) -> Style {
    let style = Style::new(size, colour).weight(0.2).spread(0.03);
    if size < 18.0 {
        style.lightest()
    } else {
        style.light()
    }
}

/// Writes a text in lines, with the middle of them all at `middle`.
pub fn block(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    middle: Vec2,
    width: f32,
    style: &Style,
) {
    let lines = letters.lines(text, style, width);
    let pitch = style.size * 1.55;
    let top = middle.y - (pitch * (lines.len() as f32 - 1.0) + style.size) / 2.0;
    for (k, line) in lines.iter().enumerate() {
        letters.write(
            ink,
            line,
            vec2(middle.x, top + pitch * k as f32),
            &style.centred(),
        );
    }
}

fn sheet(ink: &mut Ink, at: Rect, colour: Color) {
    let cut = |grow: f32, down: f32| {
        let (a, b) = (
            vec2(at.x - grow, at.y - grow + down),
            vec2(at.x + at.w + grow, at.y + at.h + grow + down),
        );
        let n = 12.0;
        [
            vec2(a.x + n, a.y),
            vec2(b.x - n, a.y),
            vec2(b.x, a.y + n),
            vec2(b.x, b.y - n),
            vec2(b.x - n, b.y),
            vec2(a.x + n, b.y),
            vec2(a.x, b.y - n),
            vec2(a.x, a.y + n),
        ]
    };
    ink.convex(&cut(3.0, 5.0), fade(SOOT, 0.5));
    ink.convex(&cut(3.0, 0.0), SOOT);
    ink.convex(&cut(0.0, 0.0), colour);
}

/// A speech bubble in a space, with its tail towards whoever speaks.
pub fn bubble(
    ink: &mut Ink,
    letters: &Lettering,
    cuts: &Cuts,
    at: Rect,
    said: &Caption,
    time: f32,
) {
    let pop = 1.0 - 0.1 * (1.0 - ease(said.age / 0.15));
    let size = vec2(at.w, at.h) * pop;
    let corner = vec2(at.x, at.y) + (vec2(at.w, at.h) - size) / 2.0;
    let at = Rect::new(corner.x, corner.y, size.x, size.y);
    let tail = |grow: f32| match said.speaker {
        Speaker::Chief => [
            vec2(at.x + at.w - 4.0, at.y + at.h * 0.38 - grow),
            vec2(at.x + at.w + 24.0 + grow, at.y + at.h * 0.62),
            vec2(at.x + at.w - 4.0, at.y + at.h * 0.74 + grow),
        ],
        Speaker::One(_) => [
            vec2(at.x + 4.0, at.y + at.h * 0.38 - grow),
            vec2(at.x - 18.0 - grow, at.y + at.h * 0.62),
            vec2(at.x + 4.0, at.y + at.h * 0.74 + grow),
        ],
    };
    ink.convex(&tail(4.0), SOOT);
    sheet(ink, at, PAPER);
    ink.convex(&tail(0.0), PAPER);
    let (mut left, mut width) = (at.x + 16.0, at.w - 32.0);
    if let Speaker::One(one) = said.speaker {
        let foot = vec2(at.x + 44.0, at.y + at.h - 14.0);
        let mood = if one.side == Side::Romans {
            Mood::Shock
        } else {
            Mood::Calm
        };
        piece(
            &mut pen(ink, foot, 0.82),
            cuts,
            &Figure::new(one, mood, vec2(0.4, 0.0), time),
        );
        left += 72.0;
        width -= 72.0;
    }
    let mut style = words(16.0, PLUM);
    if letters.lines(&said.text, &style, width).len() > 3 {
        style = words(13.5, PLUM);
    }
    let middle = vec2(left + width / 2.0, at.y + at.h / 2.0);
    block(ink, letters, &said.text, middle, width, &style);
}

/// What the chief is thinking about, which is mostly pie.
pub fn thought(ink: &mut Ink, cuts: &Cuts, at: Rect, age: f32) {
    let middle = vec2(at.x + at.w / 2.0, at.y + at.h / 2.0);
    let puffs = [
        (vec2(at.x + at.w + 24.0, at.y + at.h * 0.84), 6.0),
        (vec2(at.x + at.w + 4.0, at.y + at.h * 0.74), 10.0),
    ];
    for (grow, colour) in [(3.5, SOOT), (0.0, PAPER)] {
        for (place, size) in puffs {
            ink.circle(place, size + grow, colour);
        }
        for (x, y, w) in [(-0.32, 0.04, 0.2), (0.32, 0.04, 0.2), (0.0, -0.06, 0.3)] {
            let place = middle + vec2(x * at.w, y * at.h);
            ink.ellipse(
                place,
                vec2(w * at.w, 0.46 * at.h) + Vec2::splat(grow),
                colour,
            );
        }
    }
    // A pie, a pawn, and another pie.
    let king = Piece {
        side: Side::Romans,
        kind: Kind::King,
    };
    for k in 0..3 {
        let here = ease((age - 0.12 - 0.2 * k as f32) / 0.16);
        if here <= 0.0 {
            continue;
        }
        let place = middle + vec2(92.0 * (k as f32 - 1.0), 24.0);
        if k == 1 {
            let figure = Figure::new(king, Mood::Shock, vec2(0.0, 0.0), age);
            piece(
                &mut pen(ink, place + vec2(0.0, 12.0), 0.74 * here),
                cuts,
                &figure,
            );
        } else {
            pie(&mut pen(ink, place, 1.7 * here), age);
        }
    }
}

/// Whose turn it is, in words and with a hat.
pub fn turn(ink: &mut Ink, letters: &Lettering, text: &str, side: Side) {
    let (paper, ink_colour) = match side {
        Side::Romans => (PAPER, PLUM),
        Side::Barbarians => (INDIGO, PAPER),
    };
    sheet(ink, TURN, paper);
    let middle = vec2(TURN.x + TURN.w / 2.0, TURN.y + TURN.h / 2.0);
    block(ink, letters, text, middle, TURN.w, &words(15.0, ink_colour));
}

/// The button for taking back, with how many are left. `off` shakes it.
pub fn back(ink: &mut Ink, letters: &Lettering, left: Option<u32>, hot: bool, off: f32) {
    let none = left == Some(0);
    let colour = if none {
        mix(GRAPE, SOOT, 0.35)
    } else if hot {
        mix(JADE, WHITE, 0.2)
    } else {
        JADE
    };
    let corner = vec2(BACK.x + off, BACK.y);
    button(ink, corner, vec2(BACK.w, BACK.h), colour, none);
    let text = match left {
        None => "TAKE BACK".to_owned(),
        Some(0) => "NO TAKING BACK".to_owned(),
        Some(left) => format!("TAKE BACK - {left} LEFT"),
    };
    let paint = if none { fade(WHITE, 0.55) } else { WHITE };
    let middle = corner + vec2(BACK.w, BACK.h) / 2.0;
    let style = words(15.0, paint);
    block(
        ink,
        letters,
        &text,
        middle + vec2(10.0, 0.0),
        BACK.w,
        &style,
    );
    // An arrow that goes round and back.
    let wide = letters.width(&text, &style);
    let turn = middle + vec2(-wide / 2.0 - 12.0, 0.0);
    let arc: Vec<Vec2> = (0..=8)
        .map(|k| turn + Vec2::from_angle(-2.4 + 4.2 * k as f32 / 8.0) * 7.5)
        .collect();
    ink.stroke(&arc, 2.6, paint, false);
    let tip = arc[0];
    ink.convex(
        &[
            tip + vec2(-5.0, -5.0),
            tip + vec2(6.0, -2.0),
            tip + vec2(-4.0, 6.0),
        ],
        paint,
    );
}

/// What a pawn becomes: four to choose from, and a way out.
pub fn chooser(
    ink: &mut Ink,
    letters: &Lettering,
    cuts: &Cuts,
    chosen: usize,
    side: Side,
    time: f32,
) {
    sheet(ink, Rect::new(704.0, 204.0, 566.0, 292.0), GRAPE);
    let style = words(20.0, PAPER);
    block(
        ink,
        letters,
        "WHAT WILL THE PAWN BE?",
        vec2(987.0, 233.0),
        560.0,
        &style,
    );
    for (k, (kind, at)) in CARDS.into_iter().enumerate() {
        let lit = k == chosen;
        if lit {
            ink.rect(at.x - 5.0, at.y - 5.0, at.w + 10.0, at.h + 10.0, GOLD);
        }
        ink.rect(
            at.x,
            at.y,
            at.w,
            at.h,
            if lit { PAPER } else { mix(PAPER, GRAPE, 0.35) },
        );
        let hop = if lit {
            5.0 * (time * 4.0).sin().abs()
        } else {
            0.0
        };
        let mood = if lit { Mood::Glad } else { Mood::Calm };
        let foot = vec2(at.x + at.w / 2.0, at.y + 126.0 - hop);
        piece(
            &mut pen(ink, foot, 1.12),
            cuts,
            &Figure::new(Piece { side, kind }, mood, Vec2::ZERO, time),
        );
        let text = format!("{} {}", k + 1, captions::name(kind));
        let middle = vec2(at.x + at.w / 2.0, at.y + 148.0);
        block(ink, letters, &text, middle, at.w, &words(15.0, PLUM));
    }
    button(
        ink,
        vec2(LEAVE.x, LEAVE.y),
        vec2(LEAVE.w, LEAVE.h),
        CRIMSON,
        false,
    );
    let middle = vec2(LEAVE.x + LEAVE.w / 2.0, LEAVE.y + LEAVE.h / 2.0);
    block(
        ink,
        letters,
        "PUT IT BACK",
        middle,
        LEAVE.w,
        &words(15.0, WHITE),
    );
}

/// How a lesson stands.
pub struct Teaching {
    pub kind: Kind,
    /// Which stage it is, from 0, and how many there are.
    pub stage: usize,
    pub stages: usize,
    pub text: String,
    /// Whether the stage has just been done, or must be tried again.
    pub verdict: Option<bool>,
}

/// The picture of how the piece goes, beside its lesson.
pub fn teach(ink: &mut Ink, letters: &Lettering, cuts: &Cuts, lesson: &Teaching, time: f32) {
    let at = Rect::new(708.0, 18.0, 556.0, 312.0);
    sheet(ink, at, PAPER);
    demonstrate(ink, cuts, lesson.kind, vec2(730.0, 62.0), 246.0, time);
    let style = words(22.0, PLUM);
    letters.write(ink, captions::name(lesson.kind), vec2(728.0, 30.0), &style);
    for k in 0..lesson.stages {
        let place = vec2(1_240.0 - 34.0 * (lesson.stages - 1 - k) as f32, 42.0);
        let now = k == lesson.stage;
        ink.circle(place, if now { 14.0 } else { 11.0 }, PLUM);
        let colour = match k.cmp(&lesson.stage) {
            std::cmp::Ordering::Less => MINT,
            std::cmp::Ordering::Equal => GOLD,
            std::cmp::Ordering::Greater => mix(PAPER, GRAPE, 0.4),
        };
        ink.circle(place, if now { 11.0 } else { 8.5 }, colour);
        if k < lesson.stage {
            let tick = [vec2(-4.0, 0.0), vec2(-1.0, 4.0), vec2(5.0, -4.0)].map(|p| place + p);
            ink.stroke(&tick, 2.6, PLUM, false);
        }
    }
    let (text, colour) = match lesson.verdict {
        Some(true) => ("YES! THAT'S IT!", JADE),
        Some(false) => ("NOT QUITE. HAVE ANOTHER GO.", CORAL),
        None => (lesson.text.as_str(), PLUM),
    };
    block(
        ink,
        letters,
        text,
        vec2(1_124.0, 122.0),
        250.0,
        &words(16.0, mix(colour, SOOT, 0.2)),
    );
    if lesson.verdict == Some(true) {
        rosette(ink, vec2(1_220.0, 190.0), 1.3);
    }
}

/// The first page of a lesson, over the board: the piece at work, large, and a few words.
pub fn introduce(ink: &mut Ink, letters: &Lettering, cuts: &Cuts, kind: Kind, time: f32) {
    let at = Rect::new(38.0, 30.0, 640.0, 640.0);
    sheet(ink, at, PAPER);
    let style = Style::new(34.0, PLUM).weight(0.2).spread(0.04).centred();
    letters.write(ink, captions::name(kind), vec2(358.0, 46.0), &style);
    demonstrate(ink, cuts, kind, vec2(128.0, 98.0), 460.0, time);
    block(
        ink,
        letters,
        captions::manner(kind),
        vec2(358.0, 598.0),
        590.0,
        &words(17.0, PLUM),
    );
    let glow = 0.5 + 0.5 * (time * 3.0).sin();
    let style = words(14.0, mix(CRIMSON, PLUM, 0.5 * glow));
    block(
        ink,
        letters,
        "SPACE OR CLICK - MY TURN!",
        vec2(358.0, 650.0),
        590.0,
        &style,
    );
}
