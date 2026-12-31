//! The album on the postmaster's table: its paper, its mounts, and all that lies about on it.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{Art, INK, WHITE};
use super::words;
use crate::shared::ink::{Ink, Place, Print, Shape, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::options::RENDER_SCALE;

pub const PAPER: Color = hex(0xfff0d0);
pub const SHADE: Color = hex(0xe8c898);
pub const GOLD: Color = hex(0xffc030);
pub const RED: Color = hex(0xd8203c);
/// Words on paper.
pub const WORDS: Color = hex(0x1c1040);

/// The open book, and its two pages.
pub const BOOK: Rect = Rect::new(14.0, 54.0, 1252.0, 658.0);
pub const LEFT: Rect = Rect::new(24.0, 58.0, 612.0, 644.0);
pub const RIGHT: Rect = Rect::new(644.0, 58.0, 612.0, 644.0);

/// The colours of one letter: of the mounts, of what is chosen on them, and of the table.
#[derive(Debug, Clone, Copy)]
pub struct Colours {
    pub mount: Color,
    pub light: Color,
    pub table: Color,
}

const PAGES: [Colours; 8] = [
    Colours {
        mount: hex(0x20389c),
        light: hex(0x3c64e0),
        table: hex(0x7c1c44),
    },
    Colours {
        mount: hex(0x0c6458),
        light: hex(0x18a088),
        table: hex(0x3c1c70),
    },
    Colours {
        mount: hex(0xa81c58),
        light: hex(0xe84084),
        table: hex(0x103c70),
    },
    Colours {
        mount: hex(0x4c289c),
        light: hex(0x7c4cdc),
        table: hex(0x0c5058),
    },
    Colours {
        mount: hex(0x0c5480),
        light: hex(0x1c88bc),
        table: hex(0x74243c),
    },
    Colours {
        mount: hex(0xa8341c),
        light: hex(0xf06c30),
        table: hex(0x28206c),
    },
    Colours {
        mount: hex(0x6c1c68),
        light: hex(0xa83c9c),
        table: hex(0x0c4c5c),
    },
    Colours {
        mount: hex(0x1c2c74),
        light: hex(0x4460c0),
        table: hex(0x5c1450),
    },
];

pub fn colours(number: usize) -> Colours {
    PAGES[number.saturating_sub(1) % PAGES.len()]
}

pub fn middle(place: Rect) -> Vec2 {
    vec2(place.x + place.w / 2.0, place.y + place.h / 2.0)
}

pub fn grown(place: Rect, by: f32) -> Rect {
    Rect::new(
        place.x - by,
        place.y - by,
        place.w + by * 2.0,
        place.h + by * 2.0,
    )
}

fn corners(place: Rect) -> [Vec2; 4] {
    [
        vec2(place.x, place.y),
        vec2(place.right(), place.y),
        vec2(place.right(), place.bottom()),
        vec2(place.x, place.bottom()),
    ]
}

fn cut_corners(place: Rect, cut: f32) -> [Vec2; 8] {
    let (a, b) = (vec2(place.x, place.y), vec2(place.right(), place.bottom()));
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
}

/// The table with the album open on it. It keeps still, so it is drawn once for each letter.
/// Without a border, a sheet as wide as both pages covers the fold.
pub fn spread(colours: Colours, border: bool) -> Print {
    Print::new(RENDER_SCALE, |ink| {
        table(ink, colours);
        let Rect { x, y, w, h } = BOOK;
        ink.rect(x + 6.0, y + 6.0, w + 4.0, h + 6.0, fade(INK, 0.5));
        // The cover sticks out all round, and then the edges of all the other pages.
        let cover = mix(colours.mount, INK, 0.35);
        ink.convex(&cut_corners(grown(BOOK, 4.0), 7.0), cover);
        for k in 0..4 {
            let step = k as f32 * 2.4;
            let colour = if k % 2 == 0 { SHADE } else { PAPER };
            ink.rect(x + step, y + step * 0.4, w - step * 2.0, h - step, colour);
        }
        if border {
            page(ink, LEFT, 1.0);
            page(ink, RIGHT, -1.0);
            for place in [LEFT, RIGHT] {
                rule(ink, place, colours.mount);
            }
        } else {
            let sheet = Rect::new(LEFT.x, LEFT.y, RIGHT.right() - LEFT.x, LEFT.h);
            ink.rect(sheet.x, sheet.y, sheet.w, sheet.h, PAPER);
            let (top, foot) = (sheet.y, sheet.bottom());
            ink.convex(
                &[
                    vec2(sheet.x, top),
                    vec2(sheet.x + 640.0, top),
                    vec2(sheet.x + 330.0, foot),
                    vec2(sheet.x, foot),
                ],
                hex(0xfff8e6),
            );
        }
    })
}

fn table(ink: &mut Ink, colours: Colours) {
    let table = colours.table;
    ink.rect(-20.0, -20.0, 1_320.0, 760.0, table);
    // Lamplight falls over it from the upper left, in hard planes.
    let lit = mix(table, WHITE, 0.13);
    ink.convex(
        &[
            vec2(-20.0, -20.0),
            vec2(620.0, -20.0),
            vec2(300.0, 740.0),
            vec2(-20.0, 740.0),
        ],
        lit,
    );
    let dark = mix(table, INK, 0.4);
    ink.convex(
        &[
            vec2(1_010.0, -20.0),
            vec2(1_300.0, -20.0),
            vec2(1_300.0, 740.0),
            vec2(900.0, 740.0),
        ],
        dark,
    );
    for y in [17.0, 41.0] {
        ink.rect(-20.0, y, 1_320.0, 1.6, mix(table, INK, 0.5));
    }
}

/// One page. `way` is 1 for the left one: from there it goes down into the fold on the right.
fn page(ink: &mut Ink, place: Rect, way: f32) {
    ink.rect(place.x - 2.0, place.y, place.w + 4.0, place.h, PAPER);
    let fold = if way > 0.0 {
        place.right() + 8.0
    } else {
        place.x - 8.0
    };
    let band = |ink: &mut Ink, near: f32, far: f32, lean: f32, colour: Color| {
        ink.convex(
            &[
                vec2(fold - way * near, place.y),
                vec2(fold - way * far, place.y),
                vec2(fold - way * (far + lean), place.bottom()),
                vec2(fold - way * near, place.bottom()),
            ],
            colour,
        );
    };
    band(ink, 0.0, 46.0, 14.0, mix(PAPER, SHADE, 0.4));
    band(ink, 0.0, 22.0, 6.0, mix(PAPER, SHADE, 0.85));
    band(ink, 0.0, 7.0, 0.0, mix(SHADE, INK, 0.3));
    // The light on the page has an edge too.
    let (a, b) = (place.x, place.x + place.w * 0.5);
    if way > 0.0 {
        ink.convex(
            &[
                vec2(a - 2.0, place.y),
                vec2(b, place.y),
                vec2(a + 60.0, place.bottom()),
                vec2(a - 2.0, place.bottom()),
            ],
            hex(0xfff8e6),
        );
    }
}

/// A printed border, with a turn in each corner.
fn rule(ink: &mut Ink, place: Rect, colour: Color) {
    let colour = mix(PAPER, colour, 0.55);
    let inner = grown(place, -7.0);
    let line = cut_corners(inner, 14.0);
    ink.stroke(&line, 2.2, colour, true);
    ink.stroke(&cut_corners(grown(place, -12.0), 12.0), 0.9, colour, true);
    for at in corners(grown(place, -12.0)) {
        ink.ring(at, 4.2, 1.8, colour);
    }
}

/// A page on its way from the right to the left. `t` goes from 0 to 1.
pub fn turning(ink: &mut Ink, t: f32) {
    if !(0.0..1.0).contains(&t) {
        return;
    }
    let t = t * t * (3.0 - 2.0 * t);
    let fold = (LEFT.right() + RIGHT.x) / 2.0;
    let (sin, cos) = (t * PI).sin_cos();
    let edge = fold + RIGHT.w * cos;
    let lift = 34.0 * sin;
    let (top, bottom) = (RIGHT.y, RIGHT.bottom());
    // Its shadow goes before it.
    let reach = edge - 90.0 * sin;
    ink.convex(
        &[
            vec2(fold, top),
            vec2(reach, top),
            vec2(reach - 26.0 * sin, bottom),
            vec2(fold, bottom),
        ],
        fade(INK, 0.3 * sin),
    );
    let quad = |from: f32, to: f32| {
        let at = |share: f32| fold + (edge - fold) * share;
        let up = |share: f32| lift * share * share;
        [
            vec2(at(from), top - up(from)),
            vec2(at(to), top - up(to)),
            vec2(at(to), bottom - up(to)),
            vec2(at(from), bottom - up(from)),
        ]
    };
    let tones = if cos > 0.0 {
        [0.75, 0.35, 0.05]
    } else {
        [0.5, 0.15, 0.0]
    };
    for (k, share) in tones.into_iter().enumerate() {
        let (from, to) = (k as f32 / 3.0, (k + 1) as f32 / 3.0);
        ink.convex(&quad(from, to), mix(PAPER, SHADE, share));
    }
}

/// A black corner of card on each corner of something, as in a photograph album.
pub fn photo_corners(ink: &mut Ink, place: Rect, size: f32, colour: Color) {
    for (k, at) in corners(grown(place, 2.0)).into_iter().enumerate() {
        let (x, y) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k];
        ink.convex(
            &[at, at + vec2(x * size, 0.0), at + vec2(0.0, y * size)],
            colour,
        );
    }
}

/// A piece of coloured card for one stamp. Chosen, it is lifted out of the page in gold.
pub fn mount(ink: &mut Ink, place: Rect, colour: Color, chosen: bool) {
    let c = 4.0;
    if chosen {
        let up = grown(place, 5.0);
        ink.rect(up.x + 6.0, up.y + 9.0, up.w, up.h, fade(INK, 0.5));
        ink.convex(&cut_corners(up, c), hex(0xb86818));
        ink.convex(
            &cut_corners(Rect::new(up.x, up.y, up.w, up.h - 4.0), c),
            GOLD,
        );
        ink.rect(up.x + c, up.y, up.w - c * 2.0, 2.6, hex(0xfff0b0));
        return;
    }
    ink.rect(
        place.x + 2.5,
        place.y + 3.5,
        place.w,
        place.h,
        fade(INK, 0.32),
    );
    ink.convex(&cut_corners(place, c), colour);
    // Light on it, up to a hard edge.
    ink.convex(
        &[
            vec2(place.x + c, place.y),
            vec2(place.x + place.w * 0.62, place.y),
            vec2(place.x + place.w * 0.2, place.bottom()),
            vec2(place.x + c, place.bottom()),
            vec2(place.x, place.bottom() - c),
            vec2(place.x, place.y + c),
        ],
        mix(colour, WHITE, 0.09),
    );
}

/// A chunky button that says what its key is.
pub fn button(
    ink: &mut Ink,
    letters: &Lettering,
    place: Rect,
    (text, key): (&str, &str),
    colour: Color,
    chosen: bool,
) {
    if chosen {
        let gold = grown(place, 5.0);
        ink.convex(&cut_corners(gold, 8.0), GOLD);
    } else {
        let under = Rect::new(place.x + 3.0, place.y + 5.0, place.w, place.h);
        ink.convex(&cut_corners(under, 7.0), fade(INK, 0.45));
    }
    ink.convex(&cut_corners(place, 7.0), mix(colour, INK, 0.5));
    let face = Rect::new(place.x, place.y, place.w, place.h - 5.0);
    ink.convex(&cut_corners(face, 7.0), colour);
    ink.rect(
        face.x + 7.0,
        face.y,
        face.w - 14.0,
        2.6,
        mix(colour, WHITE, 0.55),
    );
    let cap = Style::new(place.h * 0.3, WORDS).weight(0.2).centred();
    let wide = letters.width(key, &cap) + 14.0;
    let room = place.w - wide - 40.0;
    let style = Style::new(place.h * 0.4, WHITE)
        .weight(0.2)
        .spread(0.03)
        .centred();
    let block = words::fit(letters, text, &style, vec2(room, style.size + 1.0));
    block.write_middle(
        ink,
        letters,
        vec2(place.x + 12.0 + room / 2.0, face.y + face.h / 2.0),
    );
    let tall = place.h * 0.56;
    let at = vec2(place.right() - wide - 12.0, face.y + (face.h - tall) / 2.0);
    ink.rect(at.x, at.y, wide, tall, PAPER);
    let at = at + vec2(wide / 2.0, (tall - cap.size) / 2.0);
    letters.write(ink, key, at, &cap);
}

/// A seal of gold with a number on it.
pub fn seal(ink: &mut Ink, letters: &Lettering, at: Vec2, radius: f32, number: u32, pulse: f32) {
    let radius = radius * (1.0 + pulse * 0.12);
    let points: Vec<Vec2> = (0..36)
        .map(|k| {
            let far = if k % 2 == 0 { 1.0 } else { 0.9 };
            at + Vec2::from_angle(k as f32 / 36.0 * TAU) * radius * far
        })
        .collect();
    ink.circle(at + vec2(3.0, 4.0), radius * 0.94, fade(INK, 0.4));
    let shape: Vec<(f32, f32)> = points.iter().map(|p| (p.x, -p.y)).collect();
    ink.shape(&Shape::new(&shape), &Place::new(Vec2::ZERO), RED);
    ink.ring(at, radius * 0.76, radius * 0.05, hex(0xff9c80));
    let style = Style::new(radius * 0.62, WHITE).weight(0.2).centred();
    let block = words::fit(
        letters,
        &number.to_string(),
        &style,
        vec2(radius * 1.36, radius),
    );
    block.write_middle(ink, letters, at - vec2(0.0, radius * 0.12));
    let small = Style::new(radius * 0.24, WHITE)
        .weight(0.15)
        .spread(0.06)
        .centred();
    letters.write(ink, "POINTS", at + vec2(0.0, radius * 0.3), &small);
}

/// The ring of a postmark with wavy lines beside it, on a little paper of its own, so that it can
/// be read on a dark picture.
pub fn postmark(
    ink: &mut Ink,
    letters: &Lettering,
    at: Vec2,
    radius: f32,
    text: &str,
    colour: Color,
) {
    ink.circle(at, radius * 0.96, fade(PAPER, 0.8));
    ink.ring(at, radius, radius * 0.09, colour);
    ink.ring(at, radius * 0.78, radius * 0.045, colour);
    for k in 0..4 {
        let y = at.y + (k as f32 - 1.5) * radius * 0.36;
        let wave: Vec<Vec2> = (0..9)
            .map(|i| {
                let x = radius * (1.12 + 0.17 * i as f32);
                vec2(at.x + x, y + (i as f32 * 1.6).sin() * radius * 0.08)
            })
            .collect();
        ink.stroke(&wave, radius * 0.13, fade(PAPER, 0.8), false);
        ink.stroke(&wave, radius * 0.075, colour, false);
    }
    let style = Style::new(radius * 0.4, colour).weight(0.2).centred();
    let block = words::fit(letters, text, &style, vec2(radius * 1.24, radius));
    block.write_middle(ink, letters, at);
}

/// A tin with an inked cushion in it, or with nothing left.
pub fn ink_pad(ink: &mut Ink, at: Vec2, size: f32, full: bool) {
    let slab = |x: f32, y: f32, w: f32, h: f32| {
        Rect::new(at.x + x * size, at.y + y * size, w * size, h * size)
    };
    let tin = if full { hex(0xc8d4f0) } else { hex(0x7c6c94) };
    let under = slab(-21.0, -12.0, 46.0, 31.0);
    ink.convex(&cut_corners(under, 4.0 * size), fade(INK, 0.5));
    ink.convex(
        &cut_corners(slab(-23.0, -15.0, 46.0, 31.0), 4.0 * size),
        mix(tin, INK, 0.45),
    );
    ink.convex(
        &cut_corners(slab(-23.0, -15.0, 46.0, 27.0), 4.0 * size),
        tin,
    );
    let pad = if full { hex(0xe02c48) } else { hex(0x3c2c54) };
    ink.convex(
        &cut_corners(slab(-18.0, -11.0, 36.0, 19.0), 3.0 * size),
        pad,
    );
    if full {
        let p = |x: f32, y: f32| at + vec2(x, y) * size;
        ink.convex(
            &[
                p(-15.0, -11.0),
                p(6.0, -11.0),
                p(-6.0, 8.0),
                p(-18.0, 8.0),
                p(-18.0, -8.0),
            ],
            hex(0xff5c68),
        );
    } else {
        let p = |x: f32, y: f32| at + vec2(x, y) * size;
        for (a, b) in [(p(-9.0, -8.0), p(9.0, 5.0)), (p(9.0, -8.0), p(-9.0, 5.0))] {
            ink.line(a, b, 3.0 * size, hex(0xa890c0));
        }
    }
}

/// A tiny envelope: posted, being read, or still to come.
pub fn little_envelope(ink: &mut Ink, at: Vec2, size: f32, paper: Color, line: Color) {
    let place = Rect::new(at.x - size, at.y - size * 0.68, size * 2.0, size * 1.36);
    ink.rect(place.x, place.y, place.w, place.h, paper);
    let [a, b, ..] = corners(place);
    ink.stroke(
        &[a, at + vec2(0.0, size * 0.16), b],
        size * 0.17,
        line,
        false,
    );
}

/// The letter. The rain has been at the last line of its address.
pub fn envelope(ink: &mut Ink, letters: &Lettering, place: Rect, colour: Color) {
    let at = |x: f32, y: f32| {
        let off = vec2((x - 0.5) * place.w, (y - 0.5) * place.h);
        middle(place) + Vec2::from_angle(-0.035).rotate(off)
    };
    let quad =
        |x: f32, y: f32, w: f32, h: f32| [at(x, y), at(x + w, y), at(x + w, y + h), at(x, y + h)];
    let shadow = quad(0.0, 0.0, 1.0, 1.0).map(|p| p + vec2(6.0, 9.0));
    ink.convex(&shadow, fade(INK, 0.4));
    // Stripes along the edge, as on a letter that flies.
    ink.convex(&quad(0.0, 0.0, 1.0, 1.0), WHITE);
    let count = 18;
    for k in 0..count {
        let share = 1.0 / count as f32;
        let x = k as f32 * share;
        let tint = [RED, WHITE, hex(0x2850c0), WHITE][k % 4];
        for y in [0.0, 0.952] {
            ink.convex(&quad(x, y, share, 0.048), tint);
        }
    }
    ink.convex(&quad(0.018, 0.048, 0.964, 0.904), hex(0xf0e0ff));
    ink.convex(
        &[
            at(0.018, 0.048),
            at(0.56, 0.048),
            at(0.3, 0.952),
            at(0.018, 0.952),
        ],
        hex(0xfcf4ff),
    );
    // Whoever wrote it had a big round hand.
    let pen = hex(0x2c3c9c);
    for (y, long, tall) in [(0.2, 0.44, 0.05), (0.36, 0.34, 0.05)] {
        let count = (long * 220.0) as usize;
        let line: Vec<Vec2> = (0..=count)
            .map(|k| {
                let t = k as f32 / count as f32;
                let (sin, cos) = (t * long * 150.0).sin_cos();
                let grow = 0.6 + 0.4 * (t * long * 47.0).sin();
                at(0.08 + t * long + 0.011 * cos, y + sin * tall * grow)
            })
            .collect();
        ink.stroke(&line, 3.0, pen, false);
    }
    // The country: a blot, and what ran down from it.
    let mut art = Art::moving(ink, at(0.0, 0.0), 1.0);
    let paper = hex(0xf0e0ff);
    let spot = |x: f32, y: f32| {
        let off = at(x, y) - at(0.0, 0.0);
        (off.x, -off.y)
    };
    let blots = [
        (mix(paper, colour, 0.34), 1.0),
        (mix(paper, colour, 0.55), 0.8),
    ];
    for (tint, share) in blots {
        let points = [
            (0.03, 0.6),
            (0.08, 0.5),
            (0.2, 0.51),
            (0.32, 0.47),
            (0.45, 0.51),
            (0.58, 0.5),
            (0.62, 0.59),
            (0.55, 0.67),
            (0.5, 0.72),
            (0.485, 0.87),
            (0.465, 0.72),
            (0.38, 0.68),
            (0.33, 0.78),
            (0.3, 0.69),
            (0.2, 0.7),
            (0.17, 0.92),
            (0.145, 0.7),
            (0.07, 0.68),
        ]
        .map(|(x, y): (f32, f32)| spot(0.32 + (x - 0.32) * share, 0.59 + (y - 0.59) * share));
        art.mark(&points, tint);
    }
    for (x, y, r) in [
        (0.68, 0.62, 5.0),
        (0.72, 0.78, 3.4),
        (0.6, 0.86, 4.0),
        (0.76, 0.52, 2.6),
    ] {
        art.dot(spot(x, y), (r, r), blots[0].0);
    }
    let style = Style::new(place.h * 0.17, mix(paper, colour, 0.9))
        .weight(0.2)
        .spread(0.32)
        .centred();
    letters.write(ink, "???", at(0.32, 0.5), &style);
}

/// The prints of a robin's feet, one after another. They dry and fade.
pub fn footprint(ink: &mut Ink, at: Vec2, way: Vec2, size: f32, strength: f32) {
    let colour = fade(hex(0x3048b8), 0.75 * strength);
    let way = way.normalize_or(Vec2::X);
    for turn in [-0.62_f32, 0.0, 0.62] {
        let toe = Vec2::from_angle(turn).rotate(way) * 11.0 * size;
        ink.line(at, at + toe, 2.8 * size, colour);
    }
    ink.line(at, at - way * 6.0 * size, 2.8 * size, colour);
}

/// A magnifying glass that lies on the table or the page.
pub fn magnifier(ink: &mut Ink, at: Vec2, radius: f32, lean: f32) {
    let way = Vec2::from_angle(lean);
    let handle = |a: f32, b: f32, wide: f32, off: Vec2, colour: Color, ink: &mut Ink| {
        ink.line(
            at + way * radius * a + off,
            at + way * radius * b + off,
            wide,
            colour,
        );
    };
    let off = vec2(6.0, 9.0);
    handle(1.0, 2.5, radius * 0.3, off, fade(INK, 0.4), ink);
    ink.ring(at + off, radius, radius * 0.2, fade(INK, 0.4));
    ink.circle(at, radius, fade(hex(0xb8e8ff), 0.32));
    let side = way.perp() * radius * 0.05;
    handle(1.0, 1.3, radius * 0.2, Vec2::ZERO, hex(0xffe080), ink);
    handle(1.25, 2.5, radius * 0.3, Vec2::ZERO, hex(0x6c1c44), ink);
    handle(1.3, 2.45, radius * 0.08, -side, hex(0xc84878), ink);
    ink.ring(at, radius, radius * 0.2, hex(0xb87018));
    ink.ring(at, radius * 1.02, radius * 0.11, GOLD);
    let glint: Vec<Vec2> = (0..=5)
        .map(|k| at + Vec2::from_angle(3.5 + 0.2 * k as f32) * radius * 0.68)
        .collect();
    ink.stroke(&glint, radius * 0.09, WHITE, false);
}

/// Steel tweezers, by the tips of their two arms.
pub fn tweezers(ink: &mut Ink, tip: Vec2, lean: f32, long: f32) {
    let way = Vec2::from_angle(lean);
    let side = way.perp();
    let at = |along: f32, across: f32| tip + way * along * long + side * across * long;
    let arm = |s: f32, off: Vec2| {
        [
            at(0.0, 0.012 * s),
            at(0.5, 0.075 * s),
            at(1.0, 0.03 * s),
            at(1.0, 0.0),
            at(0.5, 0.028 * s),
        ]
        .map(|p| p + off)
    };
    for s in [-1.0, 1.0] {
        let shape = |points: [Vec2; 5]| Shape::new(&points.map(|p| (p.x, -p.y)));
        let place = Place::new(Vec2::ZERO);
        ink.shape(&shape(arm(s, vec2(5.0, 8.0))), &place, fade(INK, 0.35));
        let steel = if s < 0.0 {
            hex(0xe0ecff)
        } else {
            hex(0x8090c0)
        };
        ink.shape(&shape(arm(s, Vec2::ZERO)), &place, steel);
    }
}

/// Rays from a place out to the edges of the picture.
pub fn rays(ink: &mut Ink, from: Vec2, count: usize, turn: f32, colour: Color) {
    for k in 0..count {
        let way = |share: f32| Vec2::from_angle((k as f32 + share) / count as f32 * TAU + turn);
        ink.convex(
            &[from, from + way(0.0) * 1_700.0, from + way(0.5) * 1_700.0],
            colour,
        );
    }
}
