//! The list of orders, on the artist's own sketch pad.

use macroquad::math::{Rect, Vec2, vec2};

use super::palette::{
    AMBER, CREAM, GOLD, KERB, PAPER, PINE, PINK, PLUM, RUBY, SLATE, SOOT, TEAL, VIOLET, WHITE,
};
use super::tokens::{cap, colour, degrees, head, picture, plate};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::snail_trail::{Order, World, end_of};

/// The pad, and the place on it where the orders are written.
pub const PAD: Rect = Rect::new(808.0, 66.0, 218.0, 582.0);
const TOP: f32 = 118.0;
const LOW: f32 = 642.0;
/// The line above the first order, which puts the cursor there.
pub const BEGIN: Rect = Rect::new(816.0, 86.0, 96.0, 28.0);

/// How far each Repeat sets in what it holds.
const SET_IN: f32 = 15.0;

/// How high a line is, and how many are in view.
pub fn lines(world: &World) -> (f32, usize) {
    let high = ((LOW - TOP) / world.spaces() as f32).clamp(30.0, 40.0);
    (high, ((LOW - TOP) / high) as usize)
}

/// The place of an order, if the pad is turned to where `top` is the first in view.
pub fn row(world: &World, top: usize, index: usize) -> Option<Rect> {
    let (high, shown) = lines(world);
    (top..top + shown).contains(&index).then(|| {
        Rect::new(
            PAD.x + 10.0,
            TOP + high * (index - top) as f32,
            PAD.w - 20.0,
            high,
        )
    })
}

/// Where a click on the pad puts the cursor: after the order that is clicked.
pub fn cursor_at(world: &World, top: usize, at: Vec2) -> Option<usize> {
    if BEGIN.contains(at) {
        return Some(0);
    }
    (top..world.spaces())
        .find(|&index| row(world, top, index).is_some_and(|row| row.contains(at)))
        .map(|index| (index + 1).min(world.list.len()))
}

/// Turns the pad as little as will bring an order into view, with one more on each side.
pub fn follow(world: &World, top: usize, index: usize) -> usize {
    let (_, shown) = lines(world);
    let last = world.spaces().saturating_sub(shown);
    top.min(index.saturating_sub(1))
        .max((index + 2).saturating_sub(shown))
        .min(last)
}

/// What is special about the list just now.
pub struct Look {
    pub top: usize,
    /// How long ago an order was written.
    pub written: f32,
    /// How long ago one was refused.
    pub refused: f32,
    pub writing: bool,
    /// Whether all of it was right, and something is missing at the end.
    pub unfinished: bool,
    pub time: f32,
}

pub fn pad(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look) {
    // It shakes its head.
    let no = if look.refused < 0.35 {
        5.0 * (1.0 - look.refused / 0.35) * (look.refused * 36.0).sin()
    } else {
        0.0
    };
    let corner = vec2(PAD.x + no, PAD.y);
    let size = vec2(PAD.w, PAD.h);
    ink.rect(
        corner.x + 7.0,
        corner.y + 8.0,
        size.x,
        size.y,
        fade(SOOT, 0.5),
    );
    for k in [3.0, 0.0] {
        ink.rect(
            corner.x + k,
            corner.y + k,
            size.x,
            size.y,
            if k > 0.0 {
                mix(PAPER, KERB, 0.4)
            } else {
                CREAM
            },
        );
    }
    ink.rect(corner.x, corner.y, size.x, 13.0, RUBY);
    for k in 0..9 {
        let x = corner.x + 17.0 + 23.0 * k as f32;
        ink.rect(x, corner.y - 5.0, 5.0, 15.0, mix(SLATE, WHITE, 0.55));
    }

    begin(ink, letters, world);
    brackets(ink, world, look.top);
    let (_, shown) = lines(world);
    for index in look.top..(look.top + shown).min(world.spaces()) {
        let Some(row) = row(world, look.top, index) else {
            continue;
        };
        match world.list.get(index) {
            Some(&order) => line(ink, letters, world, look, index, order, row),
            None => {
                // A space that is left.
                let y = row.y + row.h - 5.0;
                for k in 0..12 {
                    ink.hard = true;
                    ink.rect(row.x + 6.0 + 15.6 * k as f32, y, 9.0, 2.0, fade(KERB, 0.42));
                    ink.hard = false;
                }
            }
        }
    }
    let end = world.list.len().min(world.spaces() - 1);
    if look.unfinished
        && let Some(row) = row(world, look.top, end)
    {
        let style = Style::new(row.h * 0.68, RUBY).weight(0.24).centred();
        letters.write(ink, "? ? ?", row.point() + vec2(row.w / 2.0, 3.0), &style);
    }
    if look.writing {
        cursor(ink, world, look);
    }
    // There is more above, or below.
    let more = [
        (look.top > 0, TOP - 2.0, -1.0),
        (look.top + shown < world.spaces(), LOW + 1.0, 1.0),
    ];
    for (_, y, way) in more.into_iter().filter(|(shows, ..)| *shows) {
        for x in [-34.0, 0.0, 34.0] {
            let tip = vec2(PAD.x + PAD.w / 2.0 + x, y + 3.0 * way);
            head(ink, tip, vec2(0.0, way), 6.0, KERB);
        }
    }
}

fn begin(ink: &mut Ink, letters: &Lettering, world: &World) {
    let at = vec2(BEGIN.x + 14.0, BEGIN.y + 14.0);
    ink.circle(at, 9.0, SLATE);
    ink.circle(at, 7.0, GOLD);
    ink.circle(at, 2.8, SLATE);
    let left = world.spaces() - world.list.len();
    let style = Style::new(12.0, KERB).weight(0.2).spread(0.03).light();
    let number = Style::new(19.0, if left == 0 { RUBY } else { PINE })
        .weight(0.2)
        .light();
    let wide = letters.write(ink, &left.to_string(), at + vec2(16.0, -9.5), &number);
    letters.write(ink, "LEFT", at + vec2(23.0 + wide, -5.0), &style);
}

fn depth(list: &[Order], index: usize) -> usize {
    (0..index)
        .filter(|&at| matches!(list[at], Order::Repeat(_)) && end_of(list, at) > index)
        .count()
}

/// A Repeat holds whatever is inside it, as a clamp does.
fn brackets(ink: &mut Ink, world: &World, top: usize) {
    let (high, shown) = lines(world);
    for (at, order) in world.list.iter().enumerate() {
        if !matches!(order, Order::Repeat(_)) {
            continue;
        }
        let end = end_of(&world.list, at);
        let (from, to) = (at.max(top), end.min(top + shown - 1));
        if from > to {
            continue;
        }
        let deep = depth(&world.list, at);
        let x = PAD.x + 10.0 + SET_IN * deep as f32;
        let y = TOP + high * (from - top) as f32 + 3.0;
        let low = TOP + high * (to + 1 - top) as f32 - 3.0;
        let paint = if deep == 0 { VIOLET } else { TEAL };
        ink.rect(
            x,
            y,
            PAD.w - 20.0 - SET_IN * deep as f32,
            low - y,
            fade(paint, 0.2),
        );
        ink.rect(x, y, 9.0, low - y, paint);
    }
}

fn line(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    look: &Look,
    index: usize,
    order: Order,
    row: Rect,
) {
    let lit = world.running() == Some(index);
    let wrong = world.marked == Some(index);
    let now = look.writing && index + 1 == world.cursor;
    let inset = SET_IN * depth(&world.list, index) as f32;
    let hop = if now && look.written < 0.2 {
        3.0 * (1.0 - look.written / 0.2)
    } else {
        0.0
    };
    let corner = vec2(row.x + inset - hop, row.y + 2.0 - hop);
    let size = vec2(row.w - inset + 2.0 * hop, row.h - 5.0 + 2.0 * hop);
    let deep = depth(&world.list, index);
    let base = match order {
        Order::Repeat(_) | Order::End if deep > 0 => TEAL,
        _ => colour(order),
    };
    let (paper, paint) = if lit { (GOLD, SOOT) } else { (base, WHITE) };
    ink.convex(
        &plate(corner + vec2(0.0, 2.6), size, 5.0),
        mix(paper, SOOT, 0.55),
    );
    if lit || wrong || now {
        let (grow, edge) = match () {
            () if wrong => (3.4, PINK),
            () if lit => (3.4, SOOT),
            () => (2.4, SOOT),
        };
        ink.convex(
            &plate(
                corner - Vec2::splat(grow),
                size + Vec2::splat(grow * 2.0),
                6.0,
            ),
            edge,
        );
    }
    let face = plate(corner, size, 5.0);
    ink.convex(&face, paper);
    ink.facet(&face, vec2(0.0, -1.0), 1.0, 2.0, mix(paper, WHITE, 0.5));

    let high = size.y;
    let number = Style::new(high * 0.58, paint).weight(0.2).right().light();
    let at = corner + vec2(size.x - 9.0, high * 0.21);
    let left = corner + vec2(4.0, 0.0);
    match order {
        Order::Forward(long) => {
            picture(ink, order, left, size.x - 46.0, high, paint);
            letters.write(ink, &long.to_string(), at, &number);
        }
        Order::Left(angle) | Order::Right(angle) => {
            picture(ink, order, left + vec2(6.0, 0.0), high, high, paint);
            degrees(ink, letters, &angle.to_string(), at, &number);
        }
        Order::Repeat(times) => {
            picture(ink, order, left + vec2(8.0, 0.0), high, high, paint);
            letters.write(ink, &format!("×{times}"), at, &number);
        }
        Order::End => picture(ink, order, left + vec2(8.0, 0.0), high, high, paint),
    }
    if wrong {
        cross(
            ink,
            vec2(corner.x + size.x * 0.56, corner.y + high / 2.0),
            high * 0.3,
        );
    }
}

/// A mark that nobody could take for a good one.
fn cross(ink: &mut Ink, at: Vec2, size: f32) {
    for (wide, paint) in [(size * 1.05, PLUM), (size * 0.56, PINK)] {
        for side in [-1.0, 1.0] {
            let way = vec2(size, size * side) * if wide > size { 1.14 } else { 1.0 };
            ink.line(at - way, at + way, wide, paint);
        }
    }
}

/// A brush lies across the pad where the next order will go.
fn cursor(ink: &mut Ink, world: &World, look: &Look) {
    let (high, shown) = lines(world);
    if !(look.top..=look.top + shown).contains(&world.cursor) {
        return;
    }
    let y = TOP + high * (world.cursor - look.top) as f32 - 1.5;
    let (left, right) = (PAD.x - 4.0, PAD.x + PAD.w - 6.0);
    let sway = 2.0 * (look.time * 4.0).sin();
    for (grow, paint) in [(2.2, SOOT), (0.0, GOLD)] {
        ink.rect(
            left + 24.0 - grow,
            y - 2.2 - grow,
            right - left - 24.0 + grow,
            4.4 + grow * 2.0,
            paint,
        );
        let tip = left + 26.0 + sway;
        ink.convex(
            &[
                vec2(tip + 4.0 + grow * 1.5, y),
                vec2(tip - 12.0, y - 8.0 - grow),
                vec2(tip - 24.0 - grow, y - 6.0 - grow),
                vec2(tip - 24.0 - grow, y + 6.0 + grow),
                vec2(tip - 12.0, y + 8.0 + grow),
            ],
            if grow > 0.0 { SOOT } else { AMBER },
        );
    }
}

/// The buttons that move the cursor, for whoever has only a mouse.
pub const MOVES: [(Rect, i32, &str); 2] = [
    (Rect::new(918.0, 84.0, 48.0, 29.0), -1, "W"),
    (Rect::new(970.0, 84.0, 48.0, 29.0), 1, "S"),
];

pub fn moves(ink: &mut Ink, letters: &Lettering, pointer: Vec2) {
    for (place, by, key) in MOVES {
        let over = place.contains(pointer);
        let paper = mix(PINE, WHITE, if over { 0.25 } else { 0.0 });
        let (corner, size) = (place.point(), place.size());
        ink.convex(
            &plate(corner + vec2(0.0, 2.5), size, 5.0),
            mix(PINE, SOOT, 0.7),
        );
        ink.convex(&plate(corner, size, 5.0), paper);
        let way = vec2(0.0, by as f32);
        head(
            ink,
            corner + vec2(13.0, size.y / 2.0 + 6.0 * by as f32),
            way,
            8.0,
            GOLD,
        );
        cap(ink, letters, key, corner + vec2(34.0, 14.0), 11.0);
    }
}
