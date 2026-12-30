//! The printed parts of the poster: raised letters, framed panels and squares of paper.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::ink::{Ink, fade, hex, mix};
use super::lettering::{Lettering, Style};

pub const WHITE: Color = hex(0xfffaf0);
/// Words and the darkest lines.
pub const SOOT: Color = hex(0x180b2c);
pub const GOLD: Color = hex(0xffc848);
/// The paper of panels.
pub const NIGHT: Color = hex(0x241668);

/// Words with a hard shadow down and to the right, if they are large enough for one.
pub fn raised(
    ink: &mut Ink,
    letters: &Lettering,
    text: &str,
    at: Vec2,
    style: &Style,
    shadow: Color,
) {
    let under = Style {
        colour: shadow,
        ..*style
    };
    let off = (style.size * 0.055).max(1.4);
    // Small words are plainer without.
    if style.size > 27.0 {
        letters.write(ink, text, at + vec2(off, off), &under);
    }
    letters.write(ink, text, at, style);
}

/// A panel in a gold frame, with a hard shadow. Its corners are cut off.
pub fn panel(ink: &mut Ink, corner: Vec2, size: Vec2, paper: Color) {
    let cut = |inset: f32, notch: f32| {
        let (a, b) = (
            corner + Vec2::splat(inset),
            corner + size - Vec2::splat(inset),
        );
        [
            vec2(a.x + notch, a.y),
            vec2(b.x - notch, a.y),
            vec2(b.x, a.y + notch),
            vec2(b.x, b.y - notch),
            vec2(b.x - notch, b.y),
            vec2(a.x + notch, b.y),
            vec2(a.x, b.y - notch),
            vec2(a.x, a.y + notch),
        ]
    };
    let shadow = cut(0.0, 16.0).map(|at| at + vec2(7.0, 8.0));
    ink.convex(&shadow, fade(SOOT, 0.55));
    let frame = cut(0.0, 16.0);
    ink.convex(&frame, GOLD);
    ink.crescent(&frame, vec2(-0.6, -0.8), 1.0, 3.4, mix(GOLD, WHITE, 0.6));
    ink.crescent(&frame, vec2(0.6, 0.8), 1.0, 3.4, mix(GOLD, SOOT, 0.4));
    ink.convex(&cut(6.0, 13.0), SOOT);
    ink.convex(&cut(8.5, 12.0), paper);
    ink.stroke(&cut(14.0, 10.0), 1.8, mix(paper, GOLD, 0.35), true);
}

/// A button that stands up from the wall, or is pushed into it.
pub fn button(ink: &mut Ink, corner: Vec2, size: Vec2, colour: Color, down: bool) {
    let box_at = |at: Vec2, grow: f32| {
        let (a, b, cut) = (at - Vec2::splat(grow), at + size + Vec2::splat(grow), 7.0);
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
    ink.convex(
        &box_at(corner + vec2(0.0, 5.0), 0.0),
        mix(colour, SOOT, 0.55),
    );
    let face = box_at(corner + vec2(0.0, if down { 4.0 } else { 0.0 }), 0.0);
    ink.convex(
        &face,
        if down {
            mix(colour, SOOT, 0.15)
        } else {
            colour
        },
    );
    ink.crescent(&face, vec2(-0.5, -0.86), 1.0, 3.0, mix(colour, WHITE, 0.75));
}

/// A loose square of coloured paper, or a chip of stone, which tumbles as it moves.
pub fn chip(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let half = size * 0.47;
    let turn = Vec2::from_angle((at.x + at.y) * 0.03);
    let corners = [
        vec2(-half, -half),
        vec2(half, -half),
        vec2(half, half),
        vec2(-half, half),
    ]
    .map(|corner| at + turn.rotate(corner));
    ink.convex(&corners, colour);
    ink.convex(
        &[corners[0], corners[2], corners[3]],
        mix(colour, SOOT, 0.3),
    );
}

/// The colour of words in shadow on a panel.
pub fn pressed() -> Color {
    mix(NIGHT, SOOT, 0.75)
}
