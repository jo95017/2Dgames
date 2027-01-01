//! The keyboard on the screen, for whoever would rather use the mouse. A key of the real
//! keyboard pushes the one here down too.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::dial;
use super::palette::{AMBER, CREAM, EMERALD, GOLD, PINE, RUBY, SLATE, SOOT, VIOLET, WHITE};
use super::tokens::{arrow, cap, colour, head, plate, turn};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::snail_trail::{Edit, Order, World};

const BOARD: Rect = Rect::new(806.0, 392.0, 466.0, 320.0);
/// The corner of the first key, and how far apart they are.
const FIRST: Vec2 = vec2(817.0, 403.0);
const ACROSS: f32 = 72.0;
const DOWN: f32 = 58.0;
const GAP: f32 = 6.0;
/// The left edge of the digits.
const DIGITS: f32 = 1_051.0;

#[derive(Debug, Clone, Copy)]
pub struct Button {
    pub place: Rect,
    pub edit: Edit,
}

/// How far down something is, in rows of keys. Without brackets the letters and the arrows
/// have their room as well.
fn rows(world: &World) -> [f32; 2] {
    if world.skill.nesting > 0 {
        [1.0, 2.0]
    } else {
        [1.5, 1.5]
    }
}

/// Every key there is at a skill.
pub fn buttons(world: &World) -> Vec<Button> {
    let mut all = Vec::new();
    // From a column and a row, so many of them wide and tall.
    let mut add = |left: f32, [x, y, w, h]: [f32; 4], edit: Edit| {
        all.push(Button {
            place: Rect::new(
                left + ACROSS * x,
                FIRST.y + DOWN * y,
                ACROSS * w - GAP,
                DOWN * h - GAP,
            ),
            edit,
        });
    };
    let [letters, arrows] = rows(world);
    for (x, key) in [(0.0, 'F'), (1.0, 'L'), (2.0, 'R')] {
        add(FIRST.x, [x, 0.0, 1.0, letters], Edit::Type(key));
    }
    for (x, key, by) in [(0.0, '(', -1), (1.0, ')', 1)] {
        if world.skill.nesting > 0 {
            add(FIRST.x, [x, 1.0, 1.0, 1.0], Edit::Type(key));
        }
        add(FIRST.x, [x, arrows, 1.0, 3.0 - arrows], Edit::Move(by));
    }
    add(FIRST.x, [0.0, 3.0, 1.5, 1.0], Edit::Rub);
    add(FIRST.x, [1.5, 3.0, 1.5, 1.0], Edit::Clear);
    for (k, key) in ('1'..='9').enumerate() {
        let (x, y) = ((k % 3) as f32, (k / 3) as f32);
        add(DIGITS, [x, y, 1.0, 1.0], Edit::Type(key));
    }
    add(DIGITS, [0.0, 3.0, 3.0, 1.0], Edit::Type('0'));
    all.push(Button {
        place: Rect::new(FIRST.x, FIRST.y + DOWN * 4.0 + 2.0, 444.0, 60.0),
        edit: Edit::Go,
    });
    all
}

/// How the keyboard is being used.
pub struct Look {
    pub pointer: Vec2,
    /// Whether the programme will be cleared if it is asked for once more.
    pub sure: bool,
    /// A key to press next, for whoever has never played.
    pub lesson: Option<Edit>,
    /// What was pressed last, and how long ago.
    pub pressed: (Option<Edit>, f32),
    pub time: f32,
}

pub fn controls(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look) {
    for (out, shift, paint) in [
        (0.0, 7.0, mix(PINE, SOOT, 0.6)),
        (0.0, 0.0, GOLD),
        (-3.0, 0.0, PINE),
    ] {
        let corner = BOARD.point() + vec2(shift, shift) - Vec2::splat(out);
        let size = BOARD.size() + Vec2::splat(2.0 * out);
        ink.convex(&plate(corner, size, 10.0), paint);
    }
    let all = buttons(world);
    for button in &all {
        let wanted = look.lesson == Some(button.edit);
        if wanted {
            let grow = 4.0 + 1.5 * (look.time * 5.0).sin();
            let corner = button.place.point() - Vec2::splat(grow);
            let size = button.place.size() + Vec2::splat(grow * 2.0);
            ink.convex(&plate(corner, size, 9.0), GOLD);
        }
        face(ink, letters, world, look, button);
    }
    let [_, arrows] = rows(world);
    // Beside the brackets and the arrows.
    let top = if world.skill.nesting > 0 { 1.0 } else { arrows };
    let middle = vec2(
        FIRST.x + ACROSS * 2.5 - GAP / 2.0,
        FIRST.y + DOWN * (top + 3.0) / 2.0 - GAP / 2.0,
    );
    dial::dial(ink, world, middle, look.time);

    let wanted = all.iter().find(|button| look.lesson == Some(button.edit));
    if let Some(button) = wanted {
        let place = button.place;
        let nod = 4.0 + 4.0 * (look.time * 5.0).sin();
        // Higher on the lowest key, so that the glove stays in the picture.
        let low = if button.edit == Edit::Go { 0.0 } else { 0.7 };
        let tip = place.point() + place.size() * vec2(0.62, low);
        hand(ink, tip + vec2(nod * 0.6, nod));
    }
}

/// A white glove, with one finger pointing up to the left.
fn hand(ink: &mut Ink, tip: Vec2) {
    let turn = Vec2::from_angle(-0.45);
    let at = |x: f32, y: f32| tip + turn.rotate(vec2(x, y));
    for (grow, paint) in [(3.0, SOOT), (0.0, WHITE)] {
        let limb = |ink: &mut Ink, from: Vec2, to: Vec2, wide: f32| {
            ink.line(from, to, wide + grow * 2.0, paint);
            ink.circle(from, wide / 2.0 + grow, paint);
            ink.circle(to, wide / 2.0 + grow, paint);
        };
        limb(ink, at(0.0, 7.0), at(0.0, 34.0), 13.0);
        limb(ink, at(-11.0, 36.0), at(-5.0, 44.0), 11.0);
        limb(ink, at(4.0, 40.0), at(20.0, 42.0), 27.0);
    }
    for x in [12.0, 21.0] {
        ink.line(at(x, 28.0), at(x, 40.0), 2.4, SOOT);
    }
    let cuff = [
        at(-8.0, 54.0),
        at(30.0, 56.0),
        at(30.0, 68.0),
        at(-8.0, 66.0),
    ];
    ink.convex(&cuff, SOOT);
    let cuff = [
        at(-5.0, 57.0),
        at(27.0, 59.0),
        at(27.0, 65.0),
        at(-5.0, 63.0),
    ];
    ink.convex(&cuff, RUBY);
}

/// A raised key. `down` pushes it in. Returns its middle.
fn key(ink: &mut Ink, place: Rect, paint: Color, over: bool, down: bool) -> Vec2 {
    const DEEP: f32 = 6.0;
    let size = place.size() - vec2(0.0, DEEP);
    let sink = vec2(0.0, if down { DEEP - 1.0 } else { 0.0 });
    let edge = mix(paint, SOOT, 0.55);
    ink.convex(&plate(place.point() + vec2(0.0, DEEP), size, 7.0), edge);
    let face = plate(place.point() + sink, size, 7.0);
    let light = if over && !down { 0.2 } else { 0.0 };
    ink.convex(&face, mix(paint, WHITE, light));
    ink.facet(&face, vec2(-0.4, -0.9), 1.0, 3.0, mix(paint, WHITE, 0.55));
    place.point() + sink + size / 2.0
}

fn face(ink: &mut Ink, letters: &Lettering, world: &World, look: &Look, button: &Button) {
    let place = button.place;
    let over = place.contains(look.pointer);
    let (last, age) = look.pressed;
    let down = last == Some(button.edit) && age < 0.14;
    let style = |size: f32, paint: Color| Style::new(size, paint).weight(0.21).centred().light();
    let middle = |at: Vec2, size: f32| at - vec2(0.0, size / 2.0);
    match button.edit {
        Edit::Type(name @ ('F' | 'L' | 'R')) => {
            let order = match name {
                'F' => Order::Forward(1),
                'L' => Order::Left(90),
                _ => Order::Right(90),
            };
            let at = key(ink, place, mix(colour(order), SOOT, 0.08), over, down);
            // The letter is above its picture, or beside it where there is less room.
            let (letter, picture, size, half) = if place.h > 70.0 {
                (vec2(0.0, -17.0), vec2(0.0, 17.0), 30.0, 14.0)
            } else {
                (vec2(-17.0, 0.0), vec2(14.0, 0.0), 27.0, 12.0)
            };
            let (letter, picture) = (at + letter, at + picture);
            letters.write(
                ink,
                &name.to_string(),
                middle(letter, size),
                &style(size, WHITE),
            );
            match order {
                Order::Left(_) => turn(ink, picture, half, -90.0, WHITE),
                Order::Right(_) => turn(ink, picture, half, 90.0, WHITE),
                _ => arrow(
                    ink,
                    picture + vec2(0.0, 14.0),
                    picture - vec2(0.0, 14.0),
                    6.0,
                    WHITE,
                ),
            }
        }
        Edit::Type(name) => {
            let bracket = matches!(name, '(' | ')');
            let (paper, paint) = if bracket {
                (VIOLET, WHITE)
            } else {
                (CREAM, SLATE)
            };
            let at = key(ink, place, paper, over, down);
            letters.write(
                ink,
                &name.to_string(),
                middle(at, 27.0),
                &style(27.0, paint),
            );
        }
        Edit::Move(by) => {
            let at = key(ink, place, SLATE, over, down);
            let way = vec2(by as f32, 0.0);
            head(ink, at + way * 11.0, way, 14.0, WHITE);
        }
        Edit::Rub => {
            let at = key(ink, place, SLATE, over, down);
            letters.write(ink, "RUB OUT", middle(at, 15.0), &style(15.0, WHITE));
        }
        Edit::Clear => {
            let paint = if look.sure { RUBY } else { SLATE };
            let at = key(ink, place, paint, over, down);
            let (text, size) = if look.sure {
                ("ALL OF IT?", 13.0)
            } else {
                ("CLEAR", 15.0)
            };
            letters.write(ink, text, middle(at, size), &style(size, WHITE));
        }
        Edit::Go => {
            let away = world.running().is_some();
            let paint = if away { AMBER } else { EMERALD };
            let at = key(
                ink,
                place,
                mix(paint, SOOT, 0.14),
                over,
                down || world.hurried && away,
            );
            let text = if away { "FASTER!" } else { "PLAY" };
            letters.write(ink, text, middle(at, 32.0), &style(32.0, WHITE));
            cap(ink, letters, "ENTER", at + vec2(176.0, 0.0), 12.0);
            let tip = at - vec2(172.0, 0.0);
            for k in 0..if away { 2 } else { 1 } {
                let tip = tip + vec2(20.0 * k as f32, 0.0);
                head(ink, tip, vec2(1.0, 0.0), 15.0, WHITE);
            }
        }
        Edit::Pick(_) => {}
    }
}
