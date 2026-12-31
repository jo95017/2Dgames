//! What lies on the desk: the questions, the buttons, and the strip of brass along the top
//! with the state of the case.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::office::{GOLD, JADE, NIGHT, RUBY, glass};
use super::pictures::kit::{CREAM, DARK};
use super::wall::Wall;
use crate::creature_detective::{CASES, NAMES, World, facts};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Align, Lettering, Style};
use crate::shared::poster::raised;

/// The button for guessing.
pub const KNOW: (Vec2, Vec2) = (vec2(1_024.0, 3.0), vec2(248.0, 38.0));

pub fn inside(at: Vec2, (corner, size): (Vec2, Vec2)) -> bool {
    at.cmpge(corner).all() && at.cmplt(corner + size).all()
}

/// Letters in the narrow hand of the case notes.
pub fn hand(size: f32, colour: Color) -> Style {
    Style::new(size, colour).weight(0.17).narrow(0.84)
}

/// The narrowest that letters are squeezed before they are made smaller instead.
const SQUEEZE: f32 = 0.86;

/// Writes a line, squeezed if it must be to fit, and smaller if that is not enough.
pub fn fit(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, style: &Style, most: f32) {
    let wide = letters.width(text, style);
    let ratio = (most / wide).min(1.0);
    let squeezed = ratio.max(SQUEEZE);
    let smaller = Style {
        size: style.size * ratio / squeezed,
        ..style.narrow(style.narrow * squeezed)
    };
    let down = vec2(0.0, (style.size - smaller.size) / 2.0);
    letters.write(ink, text, at + down, &smaller);
}

pub fn questions(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    wall: &Wall,
    chosen: Option<usize>,
    live: bool,
    time: f32,
) {
    for (place, &question) in world.offered.iter().enumerate() {
        let (corner, size) = wall.strip(place);
        let known = world.asked.iter().find(|(asked, _)| *asked == question);
        let here = chosen == Some(place);
        let paper = match known {
            Some((_, true)) => hex(0x1c7c5c),
            Some((_, false)) => hex(0x64284c),
            None if !live => mix(CREAM, NIGHT, 0.4),
            None => CREAM,
        };
        let nudge = if here {
            3.0 + 2.0 * (time * 6.0).sin()
        } else {
            0.0
        };
        if here {
            ink.rect(
                corner.x - 5.0,
                corner.y - 4.0,
                size.x + 10.0,
                size.y + 8.0,
                GOLD,
            );
            ink.rect(
                corner.x - 2.0,
                corner.y - 1.5,
                size.x + 4.0,
                size.y + 3.0,
                DARK,
            );
        }
        ink.rect(
            corner.x,
            corner.y,
            size.x,
            size.y,
            if here && known.is_none() {
                hex(0xffe49c)
            } else {
                paper
            },
        );
        let middle = corner.y + size.y / 2.0;
        let x = corner.x + 10.0;
        if here {
            let tip = x + 9.0 + nudge;
            ink.convex(
                &[
                    vec2(tip, middle),
                    vec2(tip - 11.0, middle - 8.0),
                    vec2(tip - 11.0, middle + 8.0),
                ],
                if known.is_some() { GOLD } else { RUBY },
            );
        } else {
            let dot = vec2(x + 3.0, middle);
            let square = [
                vec2(0.0, -3.4),
                vec2(3.4, 0.0),
                vec2(0.0, 3.4),
                vec2(-3.4, 0.0),
            ];
            ink.convex(
                &square.map(|off| dot + off),
                if known.is_some() {
                    fade(CREAM, 0.5)
                } else {
                    mix(CREAM, DARK, 0.5)
                },
            );
        }
        let tag = 70.0;
        let words = if known.is_some() { CREAM } else { NIGHT };
        let style = hand(wall.letters, words).lightest();
        let room = size.x - 36.0 - if known.is_some() { tag } else { 0.0 };
        fit(
            ink,
            letters,
            facts::questions()[question].text,
            vec2(x + 18.0, middle - wall.letters / 2.0),
            &style,
            room,
        );
        if let Some(&(_, yes)) = known {
            answer(
                ink,
                letters,
                vec2(corner.x + size.x - tag, corner.y),
                vec2(tag, size.y),
                yes,
            );
        }
    }
}

/// Yes with a tick or no with a cross, each in its own colour, shape and word.
fn answer(ink: &mut Ink, letters: &Lettering, corner: Vec2, size: Vec2, yes: bool) {
    let (word, colour) = if yes { ("YES", JADE) } else { ("NO", RUBY) };
    let lean = 8.0;
    ink.convex(
        &[
            corner + vec2(lean, 0.0),
            corner + vec2(size.x, 0.0),
            corner + size,
            corner + vec2(-lean, size.y),
        ],
        colour,
    );
    let middle = corner.y + size.y / 2.0;
    mark(
        ink,
        vec2(corner.x + 15.0, middle),
        size.y * 0.27,
        yes,
        CREAM,
    );
    let tall = (size.y - 8.0).min(17.0);
    let style = hand(tall, CREAM).weight(0.2).lightest();
    letters.write(
        ink,
        word,
        vec2(corner.x + 20.0 + size.y * 0.3, middle - tall / 2.0),
        &style,
    );
}

pub fn mark(ink: &mut Ink, at: Vec2, size: f32, yes: bool, colour: Color) {
    let place = |x: f32, y: f32| at + vec2(x, y) * size;
    if yes {
        ink.stroke(
            &[place(-1.0, 0.1), place(-0.25, 0.85), place(1.1, -0.9)],
            size * 0.5,
            colour,
            false,
        );
    } else {
        ink.line(place(-0.8, -0.8), place(0.8, 0.8), size * 0.5, colour);
        ink.line(place(-0.8, 0.8), place(0.8, -0.8), size * 0.5, colour);
    }
}

/// A button with a word on it. Whatever is chosen now has a gold edge, and stands higher.
pub fn button(
    ink: &mut Ink,
    letters: &Lettering,
    (corner, size): (Vec2, Vec2),
    text: &str,
    colour: Color,
    chosen: bool,
) {
    let shape = |grow: f32, down: f32| {
        let (a, b, cut) = (
            corner - grow + vec2(0.0, down),
            corner + size + grow + vec2(0.0, down),
            8.0,
        );
        [
            vec2(a.x + cut, a.y),
            vec2(b.x - cut, a.y),
            vec2(b.x, a.y + cut),
            vec2(b.x, b.y - cut),
            vec2(b.x - cut, b.y),
            vec2(a.x + cut, b.y),
            vec2(a.x, b.y - cut),
            vec2(a.x, a.y + cut),
        ]
    };
    if chosen {
        ink.convex(&shape(5.0, 1.0), GOLD);
        ink.convex(&shape(2.0, 1.0), DARK);
    }
    ink.convex(&shape(0.0, 3.0), mix(colour, DARK, 0.55));
    let face = shape(-1.0, if chosen { -2.0 } else { 0.0 });
    ink.convex(&face, colour);
    ink.crescent(&face, vec2(-0.4, -0.9), 1.0, 2.8, mix(colour, CREAM, 0.7));
    let tall = (size.y * 0.52).min(30.0);
    let style = Style::new(tall, CREAM)
        .weight(0.2)
        .spread(0.02)
        .light()
        .centred();
    let middle = corner + size / 2.0 - vec2(0.0, tall / 2.0 + if chosen { 2.0 } else { 0.0 });
    let wide = letters.width(text, &style);
    let style = style.narrow((size.x - 20.0).min(wide) / wide);
    raised(ink, letters, text, middle, &style, mix(colour, DARK, 0.6));
}

/// Along the top: the case, the score, the glasses and the questions left.
pub fn brass(ink: &mut Ink, letters: &Lettering, world: &World, guessing: bool, chosen: bool) {
    let swapped = world.is_swapped();
    let small = |colour| hand(13.0, colour).lightest().weight(0.19).spread(0.04);
    let large = |colour| hand(25.0, colour).light().weight(0.19);
    let pale = mix(CREAM, NIGHT, 0.25);
    let write = |ink: &mut Ink, label: &str, value: &str, x: f32| -> f32 {
        let wide = letters.write(ink, label, vec2(x, 16.0), &small(pale));
        x + wide + 9.0 + letters.write(ink, value, vec2(x + wide + 9.0, 9.0), &large(CREAM))
    };
    write(ink, "CASE", &format!("{} OF {CASES}", world.number), 16.0);
    let skill = NAMES[usize::from(world.skill.level - 1)];
    letters.write(ink, skill, vec2(166.0, 16.0), &small(GOLD));
    write(ink, "SCORE", &world.score.to_string(), 290.0);
    for k in 0..3 {
        glass(
            ink,
            vec2(482.0 + 34.0 * k as f32, 16.0),
            9.0,
            k < world.glasses,
        );
    }
    if swapped {
        let style = hand(22.0, GOLD).weight(0.19);
        letters.write(ink, "SWAP! YOU HAVE THE SECRET", vec2(620.0, 10.0), &style);
        return;
    }
    let few = world.questions_left < 3;
    let label = "QUESTIONS LEFT";
    let wide = letters.write(ink, label, vec2(660.0, 16.0), &small(pale));
    let number = world.questions_left.to_string();
    let at = vec2(660.0 + wide + 24.0, 21.0);
    ink.circle(at, 18.0, if few { RUBY } else { JADE });
    ink.ring(at, 18.0, 2.4, CREAM);
    letters.write(
        ink,
        &number,
        at - vec2(0.0, 11.0),
        &hand(22.0, CREAM).weight(0.2).centred(),
    );
    let word = if guessing { "WHICH ONE?" } else { "I KNOW!" };
    button(ink, letters, KNOW, word, RUBY, chosen || guessing);
    let cap = KNOW.0 + vec2(KNOW.1.x - 36.0, 7.0);
    ink.rect(cap.x, cap.y, 24.0, 24.0, CREAM);
    letters.write(
        ink,
        "G",
        cap + vec2(12.0, 5.0),
        &hand(14.0, NIGHT).weight(0.2).narrow(1.0).centred(),
    );
}

/// Words on a slip of paper with a torn end, at a slight slant.
pub fn note(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    middle: Vec2,
    size: f32,
    paper: Color,
    words: Color,
) {
    let style = Style {
        align: Align::Centre,
        ..hand(size, words).weight(0.19).lightest()
    };
    let wide = letters.width(text, &style) / 2.0 + size;
    let (top, foot) = (middle.y - size * 0.5 - 8.0, middle.y + size * 0.5 + 8.0);
    let slip = [
        vec2(middle.x - wide, top + 2.0),
        vec2(middle.x + wide, top - 2.0),
        vec2(middle.x + wide - 5.0, middle.y),
        vec2(middle.x + wide, foot - 1.0),
        vec2(middle.x - wide, foot + 2.0),
    ];
    let body = [slip[0], slip[1], slip[3], slip[4]];
    ink.convex(&body.map(|at| at + vec2(4.0, 5.0)), fade(DARK, 0.5));
    ink.convex(&body, paper);
    letters.write(ink, text, middle - vec2(0.0, size / 2.0), &style);
}

/// A burst of paper, for one enormous word.
pub fn burst(ink: &mut Ink, at: Vec2, size: Vec2, colour: Color, spin: f32) {
    let points = 18;
    for (grow, off, paint) in [
        (1.06, 10.0, fade(DARK, 0.5)),
        (1.06, 0.0, CREAM),
        (0.97, 0.0, colour),
    ] {
        let place =
            |turn: f32, far: f32| at + off + Vec2::from_angle(turn + spin) * size * far * grow;
        let step = std::f32::consts::TAU / points as f32;
        for k in 0..points {
            let turn = step * k as f32;
            let far = if k % 2 == 0 { 1.0 } else { 0.9 };
            ink.convex(
                &[
                    place(turn - step * 0.56, 0.72),
                    place(turn, far),
                    place(turn + step * 0.56, 0.72),
                ],
                paint,
            );
        }
        let disc: Vec<Vec2> = (0..points)
            .map(|k| place(step * (k as f32 + 0.5), 0.76))
            .collect();
        ink.convex(&disc, paint);
    }
}
