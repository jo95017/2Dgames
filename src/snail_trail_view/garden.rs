//! The garden round the patio: a white wall where pictures are hung, a hedge, and the
//! vegetable bed.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{
    AMBER, CORAL, CREAM, EMERALD, GOLD, HEDGE, KERB, LIME, PINE, SLATE, SOIL, SOOT, SPROUT, TEAL,
    WHITE, pen,
};
use super::patio::{Line, miniature};
use super::tokens::plate;
use crate::shared::ink::{Ink, Print, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::nest::Nest;
use crate::shared::stage::{HEIGHT, WIDTH};
use crate::snail_trail::PICTURES;

/// A picture that is done, as it hangs in the gallery.
#[derive(Debug, Clone)]
pub struct Work {
    pub name: &'static str,
    pub lines: Vec<Line>,
}

/// The size of a frame on the wall.
pub const FRAME: Vec2 = vec2(68.0, 50.0);

/// The middle of the place on the wall for a picture, from 0.
pub fn hook(k: usize) -> Vec2 {
    vec2(50.0 + 77.3 * k as f32, 33.0)
}

/// The hedge behind everything. It keeps still, so it is drawn once.
pub fn backdrop() -> Print {
    Print::new(1.5, |ink| {
        ink.rect(0.0, 0.0, WIDTH, HEIGHT, HEDGE);
        // Broad leaves, lit from the upper left.
        for (k, &(x, y, long, angle)) in [
            (800.0, 720.0, 190.0, 0.5),
            (1_030.0, 730.0, 170.0, -0.2),
            (1_270.0, 190.0, 220.0, 2.2),
            (1_290.0, 560.0, 240.0, 1.9),
            (790.0, 250.0, 190.0, -0.7),
            (1_034.0, 20.0, 150.0, 2.9),
        ]
        .iter()
        .enumerate()
        {
            let paint = mix(HEDGE, if k % 2 == 0 { EMERALD } else { PINE }, 0.55);
            blade(ink, vec2(x, y), long, angle, paint);
        }
    })
}

/// The wall and the vegetable bed. They hide a snail who has gone off the paving.
pub fn borders() -> Print {
    Print::new(1.5, |ink| {
        wall(ink);
        bed(ink);
    })
}

fn blade(ink: &mut Ink, at: Vec2, long: f32, angle: f32, colour: Color) {
    let mut pen = pen(ink, at, 1.0);
    pen.within(Vec2::ZERO, angle, Vec2::ONE, |pen| {
        let wide = long * 0.3;
        let (tip, low) = ((0.0, long), (0.0, 0.0));
        pen.plain(
            &[low, (-wide, long * 0.36), (-wide * 0.8, long * 0.66), tip],
            mix(colour, LIME, 0.2),
        );
        pen.plain(
            &[low, (wide, long * 0.36), (wide * 0.8, long * 0.66), tip],
            colour,
        );
    });
}

fn wall(ink: &mut Ink) {
    ink.rect(0.0, 0.0, 800.0, 64.0, CREAM);
    ink.rect(0.0, 0.0, 800.0, 5.0, WHITE);
    ink.rect(0.0, 59.0, 800.0, 7.0, mix(CREAM, KERB, 0.42));
    ink.rect(800.0, 0.0, 9.0, 60.0, mix(CREAM, KERB, 0.55));
    // A few bricks where the plaster has gone.
    for (x, y) in [(5.0, 46.0), (770.0, 8.0), (782.0, 20.0)] {
        ink.rect(x, y, 14.0, 7.0, CORAL);
    }
}

/// The vegetable bed, from behind the kerb to the bottom of the picture.
fn bed(ink: &mut Ink) {
    ink.rect(0.0, 622.0, 800.0, 98.0, TEAL);
    ink.rect(0.0, 622.0, 800.0, 9.0, fade(SOOT, 0.35));
    for k in 0..9 {
        let x = 20.0 + 96.0 * k as f32;
        let paint = mix(TEAL, EMERALD, if k % 2 == 0 { 0.9 } else { 0.55 });
        blade(
            ink,
            vec2(x, 724.0),
            96.0,
            0.32 * if k % 2 == 0 { 1.0 } else { -1.0 },
            paint,
        );
    }
    ink.rect(0.0, 704.0, 800.0, 16.0, SOIL);
    ink.rect(0.0, 704.0, 800.0, 3.0, mix(SOIL, AMBER, 0.55));
    for k in 0..12 {
        let x = 12.0 + 67.0 * k as f32;
        ink.ellipse(vec2(x, 715.0), vec2(9.0, 3.4), mix(SOIL, SOOT, 0.35));
    }
}

/// A picture in a gold frame, silver on slate.
pub fn framed(ink: &mut Ink, lines: &[Line], middle: Vec2, size: Vec2) {
    let edge = (size.y * 0.09).max(3.6);
    let corner = middle - size / 2.0;
    ink.rect(corner.x, corner.y, size.x, size.y, GOLD);
    let box_of = |inset: f32| {
        let (a, b) = (
            corner + Vec2::splat(inset),
            corner + size - Vec2::splat(inset),
        );
        [a, vec2(b.x, a.y), b, vec2(a.x, b.y)]
    };
    let all = box_of(0.0);
    let inner = box_of(edge);
    // Each side of the frame has its own light.
    for (k, paint) in [
        mix(GOLD, WHITE, 0.55),
        mix(GOLD, AMBER, 0.75),
        mix(AMBER, SOOT, 0.2),
        GOLD,
    ]
    .into_iter()
    .enumerate()
    {
        let next = (k + 1) % 4;
        ink.convex(&[all[k], all[next], inner[next], inner[k]], paint);
    }
    ink.convex(&inner, hex(0x1c5470));
    let room = size - Vec2::splat(edge * 2.0 + size.y * 0.24);
    miniature(ink, lines, middle, room, (size.y * 0.055).max(2.6), false);
}

/// Where a frame keeps the sun off the wall.
fn frame_shadow(ink: &mut Ink, middle: Vec2, size: Vec2) {
    let corner = middle - size / 2.0 + Vec2::splat(4.0);
    ink.rect(corner.x, corner.y, size.x, size.y, fade(SOOT, 0.4));
}

/// The wall as it fills up. The newest picture is left out while it is on its way there.
pub fn gallery(
    ink: &mut Ink,
    letters: &Lettering,
    works: &[Work],
    hung: usize,
    number: usize,
    time: f32,
) {
    for k in 0..PICTURES {
        let at = hook(k);
        if let Some(work) = works.get(k).filter(|_| k < hung) {
            frame_shadow(ink, at, FRAME);
            framed(ink, &work.lines, at, FRAME);
            continue;
        }
        let now = k + 1 == number;
        let corner = at - FRAME / 2.0;
        let paint = if now {
            mix(AMBER, GOLD, 0.5 + 0.5 * (time * 3.0).sin())
        } else {
            fade(KERB, 0.35)
        };
        let outline = plate(corner + Vec2::splat(2.0), FRAME - Vec2::splat(4.0), 4.0);
        ink.stroke(&outline, if now { 4.0 } else { 2.0 }, paint, true);
        let style = Style::new(18.0, if now { KERB } else { fade(KERB, 0.5) })
            .weight(0.2)
            .centred()
            .light();
        letters.write(ink, &(k + 1).to_string(), at - vec2(0.0, 9.0), &style);
    }
}

/// The button for the sound, at the end of the plate over the pad.
pub const SPEAKER: Rect = Rect::new(1_226.0, 14.0, 38.0, 38.0);

/// The name of the picture and the score, on a plate over the pad.
pub fn nameplate(ink: &mut Ink, letters: &Lettering, name: &str, number: usize, score: u32) {
    let (corner, size) = (vec2(806.0, 7.0), vec2(466.0, 52.0));
    ink.convex(&plate(corner + vec2(4.0, 5.0), size, 6.0), fade(SOOT, 0.5));
    ink.convex(&plate(corner, size, 6.0), GOLD);
    let inside = size - Vec2::splat(6.0);
    ink.convex(&plate(corner + Vec2::splat(3.0), inside, 5.0), PINE);

    let small = Style::new(12.0, SPROUT).weight(0.2).spread(0.06).light();
    let large = Style::new(20.0, WHITE).weight(0.2).light();
    let (left, right) = (corner.x + 18.0, SPEAKER.x - 16.0);
    let above = corner.y + 9.0;
    let below = corner.y + 26.0;
    let count = format!("PICTURE {number} OF {PICTURES}");
    letters.write(ink, &count, vec2(left, above), &small);
    letters.write(ink, name, vec2(left, below), &large);
    letters.write(ink, "SCORE", vec2(right, above), &small.right());
    letters.write(ink, &score.to_string(), vec2(right, below), &large.right());
}

/// The picture to copy, on an easel in the vegetable bed.
pub fn easel(ink: &mut Ink, lines: &[Line], foot: Vec2, size: Vec2) {
    let top = foot.y - size.y - 10.0;
    for (from, to) in [(-0.16, -0.42), (0.16, 0.42)] {
        ink.line(
            vec2(foot.x + size.x * from, top - 6.0),
            vec2(foot.x + size.x * to, foot.y),
            5.0,
            mix(AMBER, SOOT, 0.35),
        );
    }
    let corner = vec2(foot.x - size.x / 2.0, top);
    ink.rect(
        corner.x + 4.0,
        corner.y + 4.0,
        size.x,
        size.y,
        fade(SOOT, 0.45),
    );
    ink.rect(corner.x, corner.y, size.x, size.y, mix(AMBER, CREAM, 0.35));
    ink.rect(
        corner.x + 3.0,
        corner.y + 3.0,
        size.x - 6.0,
        size.y - 6.0,
        SLATE,
    );
    miniature(
        ink,
        lines,
        corner + size / 2.0,
        size - Vec2::splat(20.0),
        3.2,
        true,
    );
    ink.rect(
        corner.x - 4.0,
        corner.y + size.y - 1.0,
        size.x + 8.0,
        5.0,
        mix(AMBER, SOOT, 0.2),
    );
}
