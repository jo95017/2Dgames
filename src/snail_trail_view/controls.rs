//! The buttons, for the mouse, with the key that does the same on each. They stand on a dark
//! panel with the score, the dial and the artist's portrait of himself.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::artist::bust;
use super::dial;
use super::palette::{
    AMBER, CORAL, CREAM, EMERALD, GOLD, LIME, PINE, RUBY, SILVER, SKY, SLATE, SOOT, TEAL, VIOLET,
    WHITE, pen,
};
use super::tokens::{arrow, cap, colour, degrees, plate, round, turn};
use crate::shared::face::{Mood, Pose};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::panel;
use crate::snail_trail::{Edit, Order, World};

const PANEL: Rect = Rect::new(1_036.0, 8.0, 236.0, 704.0);
const LEFT: f32 = 1_053.0;
const WIDE: f32 = 202.0;

/// Something that the player asks for. The game knows what it comes to just then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Do(Edit),
    /// A digit, typed or clicked.
    Digit(u8),
    /// A Repeat, for the number of times shown.
    Repeat,
    /// One time more, or one fewer.
    Times(i32),
    /// Clears the whole list, if it is asked for twice.
    Clear,
}

#[derive(Debug, Clone, Copy)]
pub struct Button {
    pub place: Rect,
    pub press: Press,
}

/// Every button there is at a skill.
pub fn buttons(world: &World) -> Vec<Button> {
    let mut all = Vec::new();
    let mut add = |x: f32, y: f32, w: f32, h: f32, press: Press| {
        all.push(Button {
            place: Rect::new(x, y, w, h),
            press,
        });
    };
    for (k, edit) in [Edit::Left, Edit::Forward, Edit::Right]
        .into_iter()
        .enumerate()
    {
        add(LEFT + 69.0 * k as f32, 80.0, 64.0, 66.0, Press::Do(edit));
    }
    for k in 0..9 {
        let x = LEFT + WIDE / 9.0 * f32::from(k);
        add(x, 156.0, WIDE / 9.0, 34.0, Press::Do(Edit::Length(k + 1)));
    }
    add(LEFT, 398.0, 58.0, 36.0, Press::Do(Edit::Nudge(-1)));
    add(LEFT + 144.0, 398.0, 58.0, 36.0, Press::Do(Edit::Nudge(1)));
    if world.skill.nesting > 0 {
        add(LEFT, 444.0, 106.0, 42.0, Press::Repeat);
        add(LEFT + 110.0, 444.0, 44.0, 42.0, Press::Times(-1));
        add(LEFT + 158.0, 444.0, 44.0, 42.0, Press::Times(1));
    }
    if world.skill.any_turn {
        for k in 0..10 {
            let (x, y) = (f32::from(k % 5), f32::from(k / 5));
            add(
                LEFT + 41.0 * x,
                496.0 + 33.0 * y,
                38.0,
                29.0,
                Press::Digit((k + 1) % 10),
            );
        }
    }
    add(LEFT, 652.0, 98.0, 42.0, Press::Do(Edit::Rub));
    add(LEFT + 104.0, 652.0, 98.0, 42.0, Press::Clear);
    add(808.0, 656.0, 218.0, 54.0, Press::Do(Edit::Go));
    all
}

/// What the panel shows besides the rules' own numbers.
pub struct Look {
    pub pointer: Vec2,
    /// How many times the next Repeat will go round.
    pub times: u8,
    /// Digits that are not yet a number.
    pub pending: Option<u16>,
    /// Whether the list will be cleared if it is asked for once more.
    pub sure: bool,
    /// A button to press next, for whoever has never played.
    pub lesson: Option<Edit>,
    /// What was pressed last, and how long ago.
    pub pressed: (Option<Press>, f32),
    pub mood: Mood,
    pub gaze: Vec2,
    pub time: f32,
}

/// A raised button. `down` pushes it in.
fn key(ink: &mut Ink, place: Rect, paint: Color, over: bool, down: bool) -> Vec2 {
    let size = place.size() - vec2(0.0, 4.0);
    let sink = vec2(0.0, if down { 3.0 } else { 0.0 });
    ink.convex(
        &plate(place.point() + vec2(0.0, 4.0), size, 6.0),
        mix(paint, SOOT, 0.6),
    );
    let face = plate(place.point() + sink, size, 6.0);
    ink.convex(&face, mix(paint, WHITE, if over { 0.22 } else { 0.0 }));
    ink.facet(&face, vec2(-0.4, -0.9), 1.0, 2.6, mix(paint, WHITE, 0.55));
    place.point() + sink + size / 2.0
}

pub fn controls(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look) {
    panel(ink, PANEL.point(), PANEL.size(), PINE);
    tallies(ink, letters, world);
    portrait(ink, letters, world, look);
    for button in buttons(world) {
        let over = button.place.contains(look.pointer);
        let (last, age) = look.pressed;
        let down = last == Some(button.press) && age < 0.14;
        if let Some(lesson) = look.lesson
            && button.press == Press::Do(lesson)
        {
            beckon(ink, button.place, look.time);
        }
        face(ink, letters, world, look, &button, over, down);
    }
    readout(ink, letters, world, look);
    let hover = dial::under(world, look.pointer);
    dial::dial(ink, world, hover, look.time);
}

/// A slow glow round the button that is wanted.
fn beckon(ink: &mut Ink, place: Rect, time: f32) {
    let grow = 5.0 + 3.0 * (time * 5.0).sin();
    ink.convex(
        &plate(
            place.point() - Vec2::splat(grow),
            place.size() + Vec2::splat(grow * 2.0),
            9.0,
        ),
        GOLD,
    );
}

fn tallies(ink: &mut Ink, letters: &Lettering, world: &World) {
    let label = Style::new(12.0, SKY).weight(0.2).spread(0.05).light();
    let number = Style::new(24.0, WHITE).weight(0.19).right().light();
    letters.write(ink, "SCORE", vec2(LEFT + 4.0, 27.0), &label);
    letters.write(
        ink,
        &world.score.to_string(),
        vec2(LEFT + WIDE - 4.0, 21.0),
        &number,
    );
    let Some(left) = world.tries_left() else {
        return;
    };
    letters.write(ink, "TRIES", vec2(LEFT + 4.0, 55.0), &label);
    for k in 0..world.skill.tries.unwrap_or(0) {
        // A drop of silver for each.
        let at = vec2(LEFT + 80.0 + 22.0 * k as f32, 63.0);
        let paint = if k < left {
            SILVER
        } else {
            mix(PINE, SKY, 0.18)
        };
        let grow = if k < left { 1.0 } else { 0.72 };
        ink.convex(
            &[
                at + vec2(0.0, -13.0) * grow,
                at + vec2(6.0, -2.0) * grow,
                at + vec2(6.0, 4.0) * grow,
                at + vec2(0.0, 8.0) * grow,
                at + vec2(-6.0, 4.0) * grow,
                at + vec2(-6.0, -2.0) * grow,
            ],
            paint,
        );
        if k < left {
            ink.line(at + vec2(-2.4, -3.0), at + vec2(-2.4, 3.0), 2.4, WHITE);
        }
    }
}

fn face(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    look: &Look,
    button: &Button,
    over: bool,
    down: bool,
) {
    let place = button.place;
    let small = Style::new(13.0, WHITE).weight(0.2).centred().light();
    match button.press {
        Press::Do(Edit::Left | Edit::Right | Edit::Forward) => {
            let (order, name) = match button.press {
                Press::Do(Edit::Left) => (Order::Left(world.angle), "LEFT"),
                Press::Do(Edit::Right) => (Order::Right(world.angle), "RIGHT"),
                _ => (Order::Forward(world.length), "UP"),
            };
            let at = key(ink, place, colour(order), over, down);
            let middle = at - vec2(0.0, 9.0);
            match order {
                Order::Left(angle) => turn(ink, middle, 23.0, -f32::from(angle), WHITE),
                Order::Right(angle) => turn(ink, middle, 23.0, f32::from(angle), WHITE),
                _ => arrow(
                    ink,
                    middle + vec2(0.0, 18.0),
                    middle - vec2(0.0, 21.0),
                    9.0,
                    WHITE,
                ),
            }
            cap(ink, letters, name, at + vec2(0.0, 21.0), 9.5);
        }
        Press::Do(Edit::Length(long)) => ruler(ink, letters, world, place, long, over),
        Press::Do(Edit::Nudge(by)) => {
            let at = key(ink, place, SLATE, over, down);
            let (sign, name) = if by < 0 { (-13.0, "A") } else { (13.0, "D") };
            ink.line(
                at + vec2(sign - 7.0, 0.0),
                at + vec2(sign + 7.0, 0.0),
                4.0,
                WHITE,
            );
            if by > 0 {
                ink.line(at + vec2(sign, -7.0), at + vec2(sign, 7.0), 4.0, WHITE);
            }
            cap(ink, letters, name, at - vec2(sign, 0.0), 11.0);
        }
        Press::Repeat => {
            let at = key(ink, place, VIOLET, over, down);
            cap(ink, letters, "R", at - vec2(37.0, 0.0), 11.0);
            round(ink, at - vec2(6.0, 0.0), 11.0, WHITE);
            let style = Style::new(18.0, WHITE).weight(0.2).light();
            letters.write(
                ink,
                &format!("×{}", look.times),
                at + vec2(12.0, -9.0),
                &style,
            );
        }
        Press::Times(by) => {
            let at = key(ink, place, VIOLET, over, down);
            ink.line(at - vec2(8.0, 0.0), at + vec2(8.0, 0.0), 4.0, WHITE);
            if by > 0 {
                ink.line(at - vec2(0.0, 8.0), at + vec2(0.0, 8.0), 4.0, WHITE);
            }
        }
        Press::Digit(digit) => {
            let at = key(ink, place, TEAL, over, down);
            let style = Style::new(16.0, WHITE).weight(0.2).centred().light();
            letters.write(ink, &digit.to_string(), at - vec2(0.0, 8.0), &style);
        }
        Press::Do(Edit::Rub) => {
            let at = key(ink, place, mix(CORAL, SOOT, 0.28), over, down);
            letters.write(ink, "RUB OUT", at - vec2(0.0, 14.0), &small);
            cap(ink, letters, "BACKSPACE", at + vec2(0.0, 9.0), 8.5);
        }
        Press::Clear => {
            let paint = if look.sure { RUBY } else { SLATE };
            let at = key(ink, place, paint, over, down);
            let text = if look.sure { "ALL OF IT?" } else { "CLEAR" };
            letters.write(ink, text, at - vec2(0.0, 14.0), &small);
            cap(ink, letters, "C", at + vec2(0.0, 9.0), 8.5);
        }
        Press::Do(Edit::Go) => {
            let away = world.running().is_some() && !world.skill.at_once;
            let paint = if away {
                AMBER
            } else {
                mix(EMERALD, SOOT, 0.12)
            };
            let at = key(ink, place, paint, over, down);
            let style = Style::new(if away { 22.0 } else { 28.0 }, WHITE)
                .weight(0.21)
                .centred()
                .light();
            let text = if away { "FASTER!" } else { "GO!" };
            letters.write(ink, text, at - vec2(36.0, style.size / 2.0), &style);
            cap(ink, letters, "ENTER", at + vec2(68.0, 0.0), 12.0);
        }
        Press::Do(_) => {}
    }
}

/// The ruler for how far to go: as many steps as are filled.
fn ruler(ink: &mut Ink, letters: &Lettering, world: &World, place: Rect, long: u8, over: bool) {
    let chosen = long == world.length;
    let paper = match () {
        () if chosen => TEAL,
        () if over => WHITE,
        () if long < world.length => mix(CREAM, TEAL, 0.42),
        () => CREAM,
    };
    let (corner, size) = (place.point(), place.size());
    ink.rect(
        corner.x,
        corner.y + 4.0,
        size.x,
        size.y,
        mix(CREAM, SOOT, 0.72),
    );
    ink.rect(corner.x, corner.y, size.x - 1.2, size.y, paper);
    for (share, tall) in [(0.0, 9.0), (0.5, 5.0)] {
        ink.rect(corner.x + size.x * share, corner.y, 1.6, tall, SLATE);
    }
    let style = Style::new(15.0, if chosen { WHITE } else { SLATE })
        .weight(0.2)
        .centred()
        .light();
    letters.write(
        ink,
        &long.to_string(),
        corner + vec2(size.x / 2.0, 13.0),
        &style,
    );
}

/// The number that more and less will change, between the two of them.
fn readout(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look) {
    let at = vec2(LEFT + WIDE / 2.0, 404.0);
    let style = Style::new(24.0, GOLD).weight(0.2).centred().light();
    let last = world.list[..world.cursor].last();
    if let Some(digits) = look.pending {
        letters.write(ink, &format!("{digits}-"), at, &style);
        return;
    }
    match last {
        Some(Order::Forward(long)) => {
            letters.write(ink, &long.to_string(), at - vec2(12.0, 0.0), &style);
            let tip = at + vec2(26.0, 12.0);
            arrow(ink, tip - vec2(20.0, 0.0), tip, 5.0, GOLD);
        }
        Some(Order::Repeat(times)) => {
            letters.write(ink, &format!("×{times}"), at, &style);
        }
        _ => {
            degrees(ink, letters, &world.angle.to_string(), at, &style);
        }
    }
}

/// A self-portrait, and a very good one. It is as large as the buttons leave room for.
fn portrait(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look) {
    let top = match () {
        () if world.skill.any_turn => 568.0,
        () if world.skill.nesting > 0 => 498.0,
        () => 446.0,
    };
    // Where there is little room it is a small one, with a card beside it.
    let small = world.skill.any_turn;
    let wide = if small { 84.0 } else { WIDE };
    if small {
        let style = Style::new(12.0, GOLD).weight(0.2).light();
        for (k, line) in ["SELF-", "PORTRAIT.", "NOT FOR", "SALE."]
            .into_iter()
            .enumerate()
        {
            let at = vec2(LEFT + wide + 16.0, top + 4.0 + 17.0 * k as f32);
            letters.write(ink, line, at, &style);
        }
    }
    let (corner, size) = (vec2(LEFT, top), vec2(wide, 642.0 - top));
    let inner = corner + Vec2::splat(8.0);
    let inside = size - Vec2::splat(16.0);
    ink.convex(&plate(corner, size, 8.0), GOLD);
    ink.convex(
        &plate(corner + Vec2::splat(3.0), size - Vec2::splat(3.0), 7.0),
        mix(AMBER, SOOT, 0.35),
    );
    ink.rect(inner.x, inner.y, inside.x, inside.y, TEAL);
    let middle = inner + inside * vec2(0.5, 0.62);
    let reach = inside.y * 0.37;
    ink.circle(middle, reach, mix(TEAL, LIME, 0.45));
    ink.circle(middle, reach * 0.7, mix(TEAL, GOLD, 0.72));
    let pose = Pose {
        mood: look.mood,
        look: look.gaze,
        time: look.time,
        hands: super::artist::REST,
    };
    let scale = inside.y / 148.0;
    let at = inner + vec2(inside.x * 0.48, inside.y - 58.0 * scale);
    bust(&mut pen(ink, at, scale), &pose, 62.0);
    // The frame hides where he was cut off.
    let low = inner.y + inside.y;
    ink.rect(corner.x + 8.0, low, inside.x, 8.0, mix(GOLD, AMBER, 0.5));
    ink.rect(inner.x + 8.0, low + 8.0, inside.x - 16.0, 9.0, PINE);
}
