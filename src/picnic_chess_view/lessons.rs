//! LEARN: a moving picture of how each piece goes, and the page where a lesson is chosen.

use macroquad::math::{Rect, Vec2, vec2};

use super::captions;
use super::cloth::{evening, plate, slice, treat};
use super::palette::{CRIMSON, GOLD, GRAPE, JADE, PAPER, PLUM, SOOT, STRAW, WHITE, ease, pen};
use super::pieces::{Cuts, Figure, piece};
use crate::picnic_chess::{Board, Kind, LESSONS, Move, Side, Square, file, row};
use crate::shared::face::Mood;
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::raised;

/// The button on the page that goes back to the title.
pub const BACK: Rect = Rect::new(56.0, 32.0, 148.0, 48.0);

/// Squares along each side of the small board.
const ACROSS: i32 = 5;
/// Seconds that a piece stands and shows where it can go, and that it takes to get there.
const SHOWS: f32 = 1.1;
const GOES: f32 = 0.6;
/// Seconds at the end, before it all begins again.
const RESTS: f32 = 1.0;

/// A small board, and the squares that the piece goes to on it. It ends on somebody to take.
fn script(kind: Kind) -> (&'static str, &'static [Square]) {
    match kind {
        Kind::Pawn => ("8/8/8/8/3p4/8/2P5/8 w - - 0 1", &[18, 27]),
        Kind::Rook => ("8/8/8/8/8/8/4p3/R7 w - - 0 1", &[24, 28, 12]),
        Kind::Bishop => ("8/8/8/8/8/p7/8/2B5 w - - 0 1", &[20, 34, 16]),
        Kind::Queen => ("8/8/8/8/8/8/1p6/2Q5 w - - 0 1", &[26, 12, 36, 9]),
        Kind::Knight => ("8/8/8/2p5/8/8/1PP5/1N6 w - - 0 1", &[18, 28, 34]),
        Kind::King => ("8/8/8/3p4/8/8/2K5/8 w - - 0 1", &[18, 27, 35]),
    }
}

/// How a piece moves, over and over, on a board of five squares by five.
pub fn demonstrate(ink: &mut Ink, cuts: &Cuts, kind: Kind, corner: Vec2, side: f32, time: f32) {
    let (fen, stops) = script(kind);
    let mut board = Board::from_fen(fen).expect("the small boards are written properly");
    let step = SHOWS + GOES;
    let whole = step * stops.len() as f32 + RESTS;
    let time = time.rem_euclid(whole);
    let done = ((time / step) as usize).min(stops.len());
    let mut from = board
        .pieces()
        .find(|(_, one)| one.side == Side::Romans && one.kind == kind);
    let go = |board: &Board, from: Square, to: Square| {
        let next = Move {
            from,
            to,
            promote: None,
        };
        board.after(next).with_turn(Side::Romans)
    };
    for &to in &stops[..done] {
        if let Some((at, one)) = from {
            board = go(&board, at, to);
            from = Some((to, one));
        }
    }
    let Some((from, mover)) = from else { return };

    let square = side / ACROSS as f32;
    let place = |at: Square| corner + vec2(file(at) as f32, (ACROSS - 1 - row(at)) as f32) * square;
    let foot = |at: Square| place(at) + vec2(square / 2.0, square * 0.97);
    ink.rect(
        corner.x - 6.0,
        corner.y - 6.0,
        side + 12.0,
        side + 12.0,
        PLUM,
    );
    for k in 0..ACROSS * ACROSS {
        let at = (k / ACROSS * 8 + k % ACROSS) as Square;
        let light = (file(at) + row(at)) % 2 == 1;
        let spot = place(at);
        ink.rect(
            spot.x,
            spot.y,
            square,
            square,
            if light { STRAW } else { JADE },
        );
    }

    let since = time - step * done as f32;
    let next = stops.get(done).copied();
    let going = next.is_some() && since > SHOWS;
    let mut treats = Vec::new();
    if next.is_some() && !going {
        let spot = place(from);
        ink.rect(spot.x, spot.y, square, square, GOLD);
        let moves = board.legal_moves().into_iter();
        for to in moves.filter(|m| m.from == from).map(|m| m.to) {
            if file(to) >= ACROSS || row(to) >= ACROSS {
                continue;
            }
            if board.at(to).is_some() {
                treat(ink, place(to), square);
                treats.push(to);
            } else {
                plate(ink, place(to) + Vec2::splat(square / 2.0), square / 80.0);
            }
        }
    }
    let size = square / 100.0 * 0.92;
    for (at, other) in board.pieces().filter(|&(at, _)| at != from) {
        let hit = going && next == Some(at) && since > SHOWS + GOES * 0.7;
        let mood = if treats.contains(&at) {
            Mood::Glad
        } else {
            Mood::Calm
        };
        if !hit {
            let figure = Figure::new(other, mood, vec2(0.0, 0.0), time + f32::from(at));
            piece(&mut pen(ink, foot(at), size), cuts, &figure);
        }
    }
    for at in treats {
        slice(ink, place(at), square, time);
    }
    let (mut at, mut mood) = (foot(from), Mood::Keen);
    if let Some(to) = next.filter(|_| going) {
        let t = ease((since - SHOWS) / GOES);
        let lift = if kind == Kind::Knight { 0.9 } else { 0.12 };
        at = super::effects::arc(at, foot(to), t, square * lift);
    } else if next.is_none() {
        mood = Mood::Laugh;
    }
    let look = next.map_or(Vec2::ZERO, |to| {
        let way = (foot(to) - foot(from)).normalize_or_zero();
        vec2(way.x, -way.y)
    });
    piece(
        &mut pen(ink, at, size),
        cuts,
        &Figure::new(mover, mood, look, time),
    );
}

/// Where each lesson's card is on the page.
pub fn card(k: usize) -> Rect {
    let (x, y) = ((k % 3) as f32, (k / 3) as f32);
    Rect::new(56.0 + 396.0 * x, 128.0 + 286.0 * y, 376.0, 262.0)
}

/// The card under a place in the picture.
pub fn card_at(at: Vec2) -> Option<usize> {
    (0..LESSONS.len()).find(|&k| card(k).contains(at))
}

/// The page where a lesson is chosen. The one that is pointed at shows how its piece goes.
pub fn page(
    ink: &mut Ink,
    letters: &Lettering,
    cuts: &Cuts,
    chosen: usize,
    done: [bool; 6],
    pointer: Vec2,
    time: f32,
) {
    evening(ink, vec2(640.0, 10.0));
    let style = Style::new(44.0, PAPER).weight(0.2).centred();
    raised(
        ink,
        letters,
        "WHO WILL YOU LEARN?",
        vec2(640.0, 48.0),
        &style,
        PLUM,
    );
    let over = BACK.contains(pointer);
    ink.rect(BACK.x + 4.0, BACK.y + 5.0, BACK.w, BACK.h, fade(SOOT, 0.5));
    let paint = if over { GOLD } else { PAPER };
    ink.rect(BACK.x, BACK.y, BACK.w, BACK.h, paint);
    let middle = BACK.center();
    let point = vec2(BACK.x + 18.0, middle.y);
    ink.convex(
        &[point, point + vec2(18.0, -12.0), point + vec2(18.0, 12.0)],
        CRIMSON,
    );
    let style = Style::new(20.0, PLUM).weight(0.2);
    letters.write(ink, "BACK", vec2(BACK.x + 52.0, middle.y - 10.0), &style);
    for (k, &kind) in LESSONS.iter().enumerate() {
        let at = card(k);
        let lit = k == chosen;
        ink.rect(at.x + 6.0, at.y + 8.0, at.w, at.h, fade(SOOT, 0.5));
        if lit {
            ink.rect(at.x - 7.0, at.y - 7.0, at.w + 14.0, at.h + 14.0, GOLD);
        }
        ink.rect(
            at.x,
            at.y,
            at.w,
            at.h,
            if lit { PAPER } else { mix(PAPER, GRAPE, 0.22) },
        );
        // The one that is pointed at moves, and the rest wait as they begin.
        let side = 198.0;
        let clock = if lit { time } else { 0.0 };
        demonstrate(ink, cuts, kind, vec2(at.x + 20.0, at.y + 44.0), side, clock);
        let big = crate::picnic_chess::Piece {
            side: Side::Romans,
            kind,
        };
        let mood = match (done[k], lit) {
            (true, _) => Mood::Laugh,
            (_, true) => Mood::Glad,
            _ => Mood::Calm,
        };
        let hop = if lit {
            5.0 * (time * 4.0).sin().abs()
        } else {
            0.0
        };
        let foot = vec2(at.x + 298.0, at.y + 196.0 - hop);
        piece(
            &mut pen(ink, foot, 1.38),
            cuts,
            &Figure::new(big, mood, Vec2::ZERO, time + k as f32),
        );
        let style = Style::new(22.0, PLUM).weight(0.2).centred();
        letters.write(
            ink,
            captions::name(kind),
            vec2(at.x + 298.0, at.y + 220.0),
            &style,
        );
        let style = Style::new(17.0, mix(PLUM, PAPER, 0.15)).weight(0.2);
        letters.write(
            ink,
            &(k + 1).to_string(),
            vec2(at.x + 15.0, at.y + 15.0),
            &style,
        );
        if done[k] {
            rosette(ink, vec2(at.x + at.w - 30.0, at.y + 32.0), 1.0);
        }
    }
    let style = Style::new(15.0, PAPER)
        .weight(0.19)
        .spread(0.04)
        .centred()
        .light();
    letters.write(
        ink,
        "ARROWS AND SPACE, OR CLICK     ESC - BACK",
        vec2(640.0, 692.0),
        &style,
    );
}

/// A rosette with a tick, for a lesson that has been finished.
pub fn rosette(ink: &mut Ink, at: Vec2, size: f32) {
    for side in [-1.0, 1.0] {
        let tail = [
            (0.0, 8.0),
            (11.0 * side, 6.0),
            (18.0 * side, 42.0),
            (9.0 * side, 35.0),
        ]
        .map(|(x, y)| at + vec2(x, y) * size);
        ink.convex(&tail, mix(CRIMSON, SOOT, 0.2));
    }
    for k in 0..10 {
        let turn = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 10.0);
        ink.circle(at + turn * 17.0 * size, 7.5 * size, CRIMSON);
    }
    ink.circle(at, 16.0 * size, WHITE);
    let tick = [(-8.0, 0.0), (-2.0, 7.0), (9.0, -8.0)].map(|(x, y)| at + vec2(x, y) * size);
    ink.stroke(&tick, 5.0 * size, mix(JADE, SOOT, 0.2), false);
}
