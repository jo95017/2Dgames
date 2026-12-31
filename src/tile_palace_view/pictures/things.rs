//! What turns up in more than one picture.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use crate::shared::ink::mix;
use crate::shared::model::{Pen, curve, limb};
use crate::tile_palace_view::palette::{
    AMBER, DARK_WOOD, EMERALD, EYE, GILT, GOLD, LINEN, Nest, PAPER, PINK, SOOT, WHITE, WINE, WOOD,
};

/// Rings of colour round a sun, the first `first` across and the rest `step` more each.
pub fn rings(pen: &mut Pen, at: Vec2, first: f32, step: f32, colours: &[Color]) {
    for (k, &colour) in colours.iter().enumerate().rev() {
        let radius = first + step * k as f32;
        let shown = radius * pen.place.scale.y;
        let count = (shown.sqrt() * 3.2).clamp(20.0, 56.0) as usize;
        let turn = |i: usize| Vec2::from_angle(TAU * i as f32 / count as f32);
        let ring: Vec<Vec2> = (0..count).map(|i| at + turn(i) * radius).collect();
        pen.flat(&ring, colour);
    }
}

pub fn block(pen: &mut Pen, x: f32, y: f32, wide: f32, high: f32, colour: Color) {
    pen.plain(
        &[(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)],
        colour,
    );
}

pub fn cloud(pen: &mut Pen, at: Vec2, size: f32, colour: Color) {
    pen.within(at, 0.0, Vec2::splat(size), |pen| {
        let shade = mix(colour, pen.lamp.tones(colour).shade, 0.8);
        let puffs = [(-34.0, 9.0, 20.0), (0.0, 18.0, 28.0), (32.0, 8.0, 19.0)];
        for (drop, paint) in [(-7.0, shade), (0.0, colour)] {
            for (x, y, r) in puffs {
                pen.dot(vec2(x, y + drop), vec2(r, r * 0.86), paint);
            }
            pen.flat(&limb(vec2(-46.0, drop), vec2(46.0, drop), 9.0, 9.0), paint);
        }
    });
}

pub fn flower(pen: &mut Pen, at: Vec2, size: f32, petal: Color, lean: f32) {
    pen.within(at, lean, Vec2::splat(size), |pen| {
        pen.line(&[(0.0, 0.0), (1.5, 24.0)], 3.0, mix(EMERALD, SOOT, 0.3));
        pen.cut(&[(1.0, 6.0), (12.0, 15.0), (3.0, 13.0)], EMERALD);
        for k in 0..5 {
            let way = Vec2::from_angle(PI / 2.0 + TAU * k as f32 / 5.0);
            let paint = if k < 3 { petal } else { mix(petal, WINE, 0.3) };
            pen.dot(vec2(1.5, 30.0) + way * 7.5, vec2(6.4, 6.4), paint);
        }
        pen.dot(vec2(1.5, 30.0), vec2(4.4, 4.4), GOLD);
    });
}

pub fn star(pen: &mut Pen, at: Vec2, size: f32, colour: Color) {
    let (x, y, thin) = (at.x, at.y, size * 0.27);
    pen.plain(
        &[(x - size, y), (x, y + thin), (x + size, y), (x, y - thin)],
        colour,
    );
    pen.plain(
        &[(x, y + size), (x + thin, y), (x, y - size), (x - thin, y)],
        colour,
    );
    let dark = mix(colour, SOOT, 0.3);
    pen.plain(&[(x, y), (x + size, y), (x, y - thin)], dark);
    pen.plain(&[(x, y), (x + thin, y), (x, y - size)], dark);
}

/// `flicker` is a time.
pub fn candle(pen: &mut Pen, at: Vec2, high: f32, flicker: f32) {
    let sway = 2.4 * (flicker * 9.0 + at.x).sin() - 2.4 * at.x.sin();
    let top = at.y + high;
    pen.dot(
        vec2(at.x, top + 13.0),
        vec2(15.0, 18.0),
        mix(AMBER, GOLD, 0.2),
    );
    pen.dot(vec2(at.x, top + 12.0), vec2(10.0, 13.0), GOLD);
    pen.plain(
        &[
            (at.x - 4.5, top + 6.0),
            (at.x + sway, top + 25.0),
            (at.x + 4.5, top + 6.0),
            (at.x, top + 1.0),
        ],
        WHITE,
    );
    pen.cut(
        &[
            (at.x - 6.0, at.y),
            (at.x - 6.0, top),
            (at.x + 6.0, top),
            (at.x + 6.0, at.y),
        ],
        LINEN,
    );
}

/// A hill with a lit side, from one edge of the picture to the other.
pub fn hill(pen: &mut Pen, from: f32, to: f32, high: f32, colour: Color) {
    let points: Vec<Vec2> = (0..=16)
        .map(|k| {
            let t = k as f32 / 16.0;
            vec2(from + (to - from) * t, high * (t * PI).sin())
        })
        .collect();
    pen.form(&points, colour);
}

/// A flag on a pole that stands at `at`.
pub fn flag(pen: &mut Pen, at: Vec2, size: f32, colour: Color, time: f32) {
    pen.within(at, 0.0, Vec2::splat(size), |pen| {
        pen.line(&[(0.0, 0.0), (0.0, 50.0)], 3.0, DARK_WOOD);
        let cloth: Vec<Vec2> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                vec2(34.0 * t, 40.0 + 4.0 * t * (time * 7.0 + 4.0 * t).sin())
            })
            .collect();
        pen.ribbon(&cloth, |t| 19.0 * (1.0 - t) + 1.0, colour);
        pen.dot(vec2(0.0, 52.0), vec2(3.4, 3.4), GILT);
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sits {
    Up,
    /// With its feet tucked in.
    Low,
    /// By its front paws.
    Hangs,
}

#[derive(Debug, Clone, Copy)]
pub struct Cat {
    pub sits: Sits,
    pub coat: Color,
    /// Stripes, or a mask for a cat from Siam.
    pub marks: Option<Color>,
    pub eyes: Color,
    pub awake: bool,
}

/// Its feet are at the origin, or its paws if it hangs. It is about 80 tall, sitting up.
pub fn cat(pen: &mut Pen, cat: &Cat, time: f32) {
    let tones = pen.lamp.tones(cat.coat);
    let tip = cat.marks.unwrap_or(cat.coat);
    // Each has a rhythm of its own, and keeps still at first.
    let beat = 2.0 + (pen.place.at.x * 0.7).sin();
    let sway = (time * beat * 2.0).sin();
    let head = match cat.sits {
        Sits::Up => vec2(4.0, 58.0),
        Sits::Low => vec2(20.0, 30.0),
        Sits::Hangs => vec2(2.0, -34.0),
    };
    match cat.sits {
        Sits::Up => {
            let tail = curve(
                vec2(-16.0, 8.0),
                vec2(-46.0, 4.0 + 8.0 * sway),
                vec2(-40.0 + 6.0 * sway, 38.0),
                6,
            );
            pen.rope(&tail, |t| 10.0 - 3.0 * t, tip);
            pen.form(
                &[
                    vec2(-12.0, 48.0),
                    vec2(14.0, 48.0),
                    vec2(19.0, 26.0),
                    vec2(20.0, 2.0),
                    vec2(-22.0, 1.0),
                    vec2(-26.0, 14.0),
                    vec2(-22.0, 30.0),
                ],
                cat.coat,
            );
            for x in [2.0, 14.0] {
                pen.form(&limb(vec2(x, 28.0), vec2(x + 1.0, 5.0), 6.0, 5.5), cat.coat);
            }
            if let Some(marks) = cat.marks {
                for y in [14.0, 23.0, 32.0] {
                    pen.line(&[(-22.0, y), (-15.0, y + 1.5), (-9.0, y - 1.0)], 3.2, marks);
                }
            }
        }
        Sits::Low => {
            let tail = curve(
                vec2(-26.0, 8.0),
                vec2(-46.0, 2.0),
                vec2(-46.0 + 4.0 * sway, 22.0 + 5.0 * sway),
                6,
            );
            pen.rope(&tail, |t| 9.0 - 3.0 * t, tip);
            let breath = 1.5 * (time * 2.0).sin();
            pen.form(
                &pen.oval(vec2(-4.0, 16.0), vec2(31.0, 17.0 + breath)),
                cat.coat,
            );
            block(pen, -30.0, -1.5, 58.0, 3.0, tones.shade);
            if let Some(marks) = cat.marks {
                for x in [-18.0, -7.0, 4.0] {
                    pen.line(&[(x, 31.0), (x - 2.0, 24.0), (x + 1.0, 18.0)], 3.4, marks);
                }
            }
        }
        Sits::Hangs => {
            let tail = curve(
                vec2(0.0, -100.0),
                vec2(14.0 * sway, -120.0),
                vec2(20.0 + 14.0 * sway, -134.0),
                6,
            );
            pen.rope(&tail, |t| 9.0 - 3.0 * t, tip);
            for (x, way) in [(-9.0, -1.0), (9.0, 1.0)] {
                let kick = 5.0 * (time * 8.0 + way).sin() - 5.0 * way.sin();
                let foot = vec2(x + way * 9.0, -112.0 + kick);
                pen.form(&limb(vec2(x, -92.0), foot, 8.0, 5.5), cat.coat);
            }
            pen.form(
                &limb(vec2(0.0, -50.0), vec2(0.0, -90.0), 13.0, 16.0),
                cat.coat,
            );
            pen.dot(vec2(1.0, -78.0), vec2(8.0, 16.0), mix(cat.coat, WHITE, 0.5));
            for x in [-9.0, 10.0] {
                pen.form(
                    &limb(vec2(x, -52.0), vec2(x * 1.3, -2.0), 6.0, 6.0),
                    cat.coat,
                );
            }
        }
    }
    pen.within(head, 0.05 * sway, Vec2::ONE, |pen| {
        face(pen, cat, time);
    });
}

fn face(pen: &mut Pen, cat: &Cat, time: f32) {
    let masked = cat.marks.filter(|_| cat.sits == Sits::Hangs);
    for (x, way) in [(-12.0, -1.0), (12.0, 1.0)] {
        pen.cut(
            &[(x - 8.0, 10.0), (x + way * 5.0, 29.0), (x + 8.0, 11.0)],
            cat.marks.unwrap_or(cat.coat),
        );
        pen.plain(
            &[(x - 3.5, 12.0), (x + way * 3.5, 22.0), (x + 4.0, 12.0)],
            PINK,
        );
    }
    pen.form(&pen.oval(Vec2::ZERO, vec2(21.0, 18.0)), cat.coat);
    if let Some(marks) = masked {
        pen.dot(vec2(1.0, -3.0), vec2(14.0, 12.0), marks);
    } else if let Some(marks) = cat.marks {
        for x in [-6.0, 0.0, 6.0] {
            pen.line(&[(x, 17.0), (x * 0.7, 9.0)], 3.0, marks);
        }
    }
    let mews = (time * 1.4 + pen.place.at.x * 0.013).fract() < 0.3 && time > 0.4;
    for x in [-8.0, 9.0] {
        if cat.awake {
            pen.dot(vec2(x, 2.0), vec2(5.6, 5.8), cat.eyes);
            pen.dot(vec2(x + 1.0, 2.0), vec2(2.2, 4.8), EYE);
            pen.dot(vec2(x - 0.6, 4.2), vec2(1.3, 1.3), WHITE);
        } else {
            let shut = curve(vec2(x - 5.0, 3.0), vec2(x, -3.0), vec2(x + 5.0, 3.0), 4);
            pen.ribbon(&shut, |_| 2.0, EYE);
        }
    }
    let muzzle = mix(cat.coat, WHITE, 0.72);
    pen.dot(vec2(0.5, -7.0), vec2(9.5, 5.0), muzzle);
    if mews && cat.awake {
        pen.dot(vec2(0.5, -12.0), vec2(4.6, 5.6), EYE);
        pen.dot(vec2(0.5, -14.0), vec2(3.0, 2.8), PINK);
    }
    pen.plain(
        &[(-2.6, -2.5), (3.6, -2.5), (0.5, -6.5)],
        mix(PINK, SOOT, 0.2),
    );
    for way in [-1.0, 1.0] {
        let whiskers = [(way * 26.0, -2.0), (way * 8.0, -7.0), (way * 25.0, -11.0)];
        pen.line(&whiskers, 1.1, mix(PAPER, cat.coat, 0.2));
    }
}

/// Floorboards or flags that run away from us, between two heights.
pub fn chequers(pen: &mut Pen, top: f32, colours: [Color; 2]) {
    block(pen, -10.0, -10.0, 620.0, top + 10.0, colours[0]);
    let rows = [1.0, 0.72, 0.4, -0.05];
    for (row, pair) in rows.windows(2).enumerate() {
        for column in -7..7 {
            if (row as i32 + column) % 2 == 0 {
                continue;
            }
            let edge = |column: i32, share: f32| {
                let spread = 62.0 + 58.0 * (1.0 - share);
                (300.0 + spread * column as f32, top * share)
            };
            pen.plain(
                &[
                    edge(column, pair[0]),
                    edge(column + 1, pair[0]),
                    edge(column + 1, pair[1]),
                    edge(column, pair[1]),
                ],
                colours[1],
            );
        }
    }
}

/// Clipped into a ball, or a stack of them.
pub fn topiary(pen: &mut Pen, at: Vec2, balls: &[f32], leaf: Color) {
    pen.cut(
        &[
            (at.x - 15.0, at.y + 22.0),
            (at.x + 15.0, at.y + 22.0),
            (at.x + 10.0, at.y),
            (at.x - 10.0, at.y),
        ],
        AMBER,
    );
    let mut y = at.y + 22.0;
    pen.line(&[(at.x, y), (at.x, y + 22.0)], 5.0, WOOD);
    y += 14.0;
    for &size in balls {
        pen.bold(&pen.oval(vec2(at.x, y + size), Vec2::splat(size)), leaf);
        y += size * 1.72;
    }
}
