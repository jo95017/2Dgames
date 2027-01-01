//! The sights beside each course. Each is drawn with its foot at the pen's place, in units
//! of the picture, and is no taller than [`TALL`].

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::crowd;
use super::palette::{
    COBALT, COCOA, CORAL, GOLD, LEAF, MINT, ORANGE, PAPER, PINK, RUBY, SKY, SOOT, STONE, TEAL, TIN,
    VIOLET, WHITE, WOOD,
};
use crate::shared::ink::{fade, hex, mix};
use crate::shared::model::{Pen, curve, limb};
use crate::shared::nest::Nest;

/// How many kinds each mountain has of its own.
pub const EACH: usize = 3;
/// The cocoa stall, which is on all of them.
pub const STALL: usize = EACH;
pub const TALL: f32 = 190.0;

/// How wide one is.
pub fn width(run: usize, prop: usize) -> f32 {
    match (run, prop) {
        (_, STALL) => 150.0,
        (1, 0) | (5, 1) => 120.0,
        (2, 0 | 1) => 236.0,
        (2, _) => 130.0,
        (5, _) | (8, 0) => 190.0,
        (7, 1) => 150.0,
        _ => 130.0,
    }
}

/// `run` is from 1, and `prop` from 0 to [`STALL`].
pub fn draw(pen: &mut Pen, run: usize, prop: usize, time: f32) {
    match (run, prop) {
        (_, STALL) => stall(pen, time),
        (1, 0) => mug(pen, time),
        (1, 1) => marshmallows(pen),
        (1, _) => signpost(pen),
        (2, 0) => long_johns(pen, time),
        (2, 1) => socks(pen, time),
        (2, _) => basket(pen),
        (3, _) => snowman(pen, prop, time),
        (4, 0) => lantern_tree(pen, time),
        (4, 1) => fish_lantern(pen, time),
        (4, _) => moon_lantern(pen, time),
        (5, 0) => cottage(pen, time),
        (5, 1) => steeple(pen, time),
        (5, _) => attic(pen, time),
        (6, 0) => tuba(pen, time),
        (6, 1) => drum(pen, time),
        (6, _) => trumpet(pen, time),
        (7, 0) => jelly(pen, time),
        (7, 1) => cake(pen, time),
        (7, _) => sundae(pen),
        (_, 0) => grandstand(pen, time),
        (_, 1) => swan(pen),
        _ => cup(pen, time),
    }
}

/// Points along part of an ellipse, in turns.
fn arc(at: Vec2, radii: Vec2, from: f32, to: f32, count: usize) -> Vec<Vec2> {
    (0..=count)
        .map(|k| {
            let turn = (from + (to - from) * k as f32 / count as f32) * TAU;
            at + Vec2::from_angle(turn) * radii
        })
        .collect()
}

/// Points round an ellipse, as few as will look smooth at this size.
fn ring(at: Vec2, radii: Vec2) -> Vec<Vec2> {
    let count = (radii.max_element().sqrt() * 2.6).clamp(10.0, 20.0) as usize;
    let mut points = arc(at, radii, 0.0, 1.0, count);
    points.pop();
    points
}

/// A large solid thing, in four tones.
fn big(pen: &mut Pen, points: &[Vec2], colour: Color) {
    let points = pen.all(points);
    let (way, tones) = (pen.lamp.way, pen.lamp.tones(colour));
    pen.ink.convex(&points, tones.base);
    pen.ink.facet(&points, -way, 0.46, f32::MAX, tones.shade);
    pen.ink.facet(&points, -way, 0.18, f32::MAX, tones.deep);
    pen.ink.facet(&points, way, 0.24, f32::MAX, tones.light);
}

/// Small markings that lie inside something with a soft edge of its own.
fn marks(pen: &mut Pen, draw: impl FnOnce(&mut Pen)) {
    let before = std::mem::replace(&mut pen.ink.hard, true);
    draw(pen);
    pen.ink.hard = before;
}

/// Snow that something stands in.
fn drift(pen: &mut Pen, wide: f32) {
    let shade = mix(pen.lamp.light.shade, WHITE, 0.72);
    for (x, size) in [(-0.62, 0.42), (0.6, 0.46), (0.0, 0.62)] {
        let mound = arc(vec2(x * wide, -8.0), vec2(size * wide, 15.0), 0.0, 0.5, 9);
        pen.flat(&mound, WHITE);
        pen.ink.hard = true;
        let low = arc(
            vec2(x * wide + 4.0, -8.0),
            vec2(size * wide * 0.9, 7.0),
            0.0,
            0.5,
            9,
        );
        pen.flat(&low, shade);
        pen.ink.hard = false;
    }
}

/// An upright thing with a rounded front, such as a tub or a cup.
fn tub(pen: &mut Pen, at: Vec2, top: f32, foot: f32, tall: f32, colour: Color) {
    let bow = 0.16;
    let mut points = arc(at, vec2(foot, foot * bow), 0.5, 1.0, 7);
    points.extend([at + vec2(top, tall), at + vec2(-top, tall)]);
    big(pen, &points, colour);
}

fn steam(pen: &mut Pen, at: Vec2, time: f32) {
    for k in 0..3 {
        let t = (time * 0.35 + k as f32 / 3.0).fract();
        let puff = at + vec2(9.0 * (t * 7.0 + k as f32).sin(), 42.0 * t);
        let size = 5.0 + 9.0 * t;
        pen.dot(puff, vec2(size, size * 0.85), fade(WHITE, 0.85 * (1.0 - t)));
    }
}

fn stall(pen: &mut Pen, time: f32) {
    for x in [-62.0, 62.0] {
        pen.ribbon(
            &[vec2(x, 0.0), vec2(x, 104.0)],
            |_| 8.0,
            mix(WOOD, SOOT, 0.3),
        );
    }
    pen.plain(
        &[(-58.0, 40.0), (58.0, 40.0), (58.0, 100.0), (-58.0, 100.0)],
        hex(0x4a2048),
    );
    // The bear who pours.
    pen.within(vec2(6.0, 40.0), 0.0, Vec2::splat(1.15), |pen| {
        crowd::fan(pen, 1, 4, 0.25, time * 0.6);
    });
    tub(pen, vec2(-34.0, 46.0), 15.0, 15.0, 27.0, TIN);
    pen.ribbon(&[vec2(-48.0, 72.0), vec2(-20.0, 72.0)], |_| 4.0, WHITE);
    steam(pen, vec2(-34.0, 76.0), time);
    pen.cut(
        &[(-68.0, 0.0), (68.0, 0.0), (68.0, 46.0), (-68.0, 46.0)],
        WOOD,
    );
    pen.cut(
        &[(-74.0, 42.0), (74.0, 42.0), (74.0, 51.0), (-74.0, 51.0)],
        mix(WOOD, PAPER, 0.5),
    );
    // A cup, for those who cannot read the sign.
    pen.plain(
        &[(-15.0, 34.0), (15.0, 34.0), (11.0, 10.0), (-11.0, 10.0)],
        PAPER,
    );
    pen.ribbon(
        &arc(vec2(15.0, 22.0), vec2(8.0, 8.0), -0.25, 0.25, 6),
        |_| 4.0,
        PAPER,
    );
    pen.dot(vec2(0.0, 34.0), vec2(13.0, 3.6), COCOA);
    const STRIPES: usize = 5;
    for k in 0..STRIPES {
        let x = |share: f32, half: f32| (share / STRIPES as f32 - 0.5) * 2.0 * half;
        let (a, b) = (k as f32, k as f32 + 1.0);
        let colour = if k % 2 == 0 { RUBY } else { PAPER };
        let (c, d) = (vec2(x(a, 82.0), 96.0), vec2(x(b, 82.0), 96.0));
        pen.flat(
            &[vec2(x(a, 62.0), 134.0), vec2(x(b, 62.0), 134.0), d, c],
            colour,
        );
        pen.flat(
            &arc((c + d) / 2.0, vec2(16.4, 11.0), 0.5, 1.0, 6),
            mix(colour, SOOT, 0.16),
        );
    }
    let snow = [
        vec2(-66.0, 130.0),
        vec2(-40.0, 142.0),
        vec2(6.0, 139.0),
        vec2(40.0, 144.0),
        vec2(66.0, 131.0),
        vec2(20.0, 127.0),
        vec2(-30.0, 125.0),
    ];
    pen.flat(&snow, WHITE);
    drift(pen, 78.0);
}

fn mug(pen: &mut Pen, time: f32) {
    steam(pen, vec2(-4.0, 116.0), time);
    pen.ribbon(
        &arc(vec2(48.0, 60.0), vec2(27.0, 29.0), -0.25, 0.25, 9),
        |_| 17.0,
        mix(RUBY, SOOT, 0.3),
    );
    pen.ribbon(
        &arc(vec2(47.0, 62.0), vec2(26.0, 28.0), -0.25, 0.25, 9),
        |_| 9.0,
        CORAL,
    );
    tub(pen, vec2(0.0, 8.0), 52.0, 40.0, 96.0, RUBY);
    pen.dot(vec2(0.0, 104.0), vec2(52.0, 12.0), PAPER);
    pen.dot(vec2(0.0, 104.0), vec2(45.0, 9.4), COCOA);
    for (x, y) in [(-20.0, 108.0), (4.0, 104.0), (24.0, 109.0)] {
        pen.cut(
            &[
                (x - 9.0, y - 5.0),
                (x + 9.0, y - 5.0),
                (x + 9.0, y + 8.0),
                (x - 9.0, y + 8.0),
            ],
            if x == 4.0 { PINK } else { WHITE },
        );
    }
    // A snowflake on the front.
    for k in 0..3 {
        let arm = Vec2::from_angle(PI / 3.0 * k as f32 + PI / 6.0) * 24.0;
        let at = vec2(-4.0, 52.0);
        pen.ribbon(&[at - arm, at + arm], |_| 5.0, PAPER);
    }
    drift(pen, 62.0);
}

fn marshmallows(pen: &mut Pen) {
    let one = |pen: &mut Pen, x: f32, y: f32, angle: f32, colour: Color| {
        pen.within(vec2(x, y), angle, Vec2::ONE, |pen| {
            tub(pen, vec2(0.0, -16.0), 24.0, 24.0, 34.0, colour);
            pen.dot(vec2(0.0, 18.0), vec2(24.0, 6.0), mix(colour, WHITE, 0.6));
        });
    };
    one(pen, -32.0, 20.0, 0.1, PINK);
    one(pen, 32.0, 22.0, -0.12, WHITE);
    one(pen, 0.0, 30.0, 0.0, hex(0xffe8b0));
    one(pen, -12.0, 70.0, 0.16, WHITE);
    one(pen, 20.0, 74.0, -0.1, PINK);
    one(pen, 4.0, 112.0, 0.05, hex(0xffe8b0));
    drift(pen, 64.0);
}

fn signpost(pen: &mut Pen) {
    pen.rope(&[vec2(0.0, 0.0), vec2(0.0, 132.0)], |_| 11.0, WOOD);
    // One way to everything, and one to where you are.
    for (y, side, colour) in [(106.0, 1.0, RUBY), (74.0, -1.0, GOLD), (42.0, 1.0, TEAL)] {
        let board = [
            (-26.0, y),
            (38.0, y + 3.0),
            (54.0, y + 14.0),
            (38.0, y + 25.0),
            (-26.0, y + 22.0),
        ];
        pen.cut(&board.map(|(x, y)| (x * side, y)), colour);
        let arrow = [
            (-12.0, y + 9.5),
            (22.0, y + 11.0),
            (22.0, y + 15.0),
            (-12.0, y + 13.5),
        ];
        pen.plain(&arrow.map(|(x, y)| (x * side, y)), PAPER);
        let tip = [(20.0, y + 5.0), (36.0, y + 13.0), (20.0, y + 20.0)];
        pen.plain(&tip.map(|(x, y)| (x * side, y)), PAPER);
    }
    pen.flat(&arc(vec2(0.0, 130.0), vec2(17.0, 15.0), 0.0, 0.5, 8), WHITE);
    drift(pen, 50.0);
}

/// Two posts and a rope, and where on it a thing hangs.
fn washing_line(pen: &mut Pen) -> impl Fn(f32) -> Vec2 + use<> {
    for x in [-112.0, 112.0] {
        pen.rope(&[vec2(x, 0.0), vec2(x, 134.0)], |_| 10.0, WOOD);
        pen.flat(&arc(vec2(x, 132.0), vec2(12.0, 11.0), 0.0, 0.5, 7), WHITE);
    }
    let at = |x: f32| vec2(x, 110.0 + 14.0 * (x / 112.0).powi(2));
    let rope: Vec<Vec2> = (0..=8).map(|k| at(28.0 * k as f32 - 112.0)).collect();
    pen.ribbon(&rope, |_| 3.0, SOOT);
    at
}

fn pegs(pen: &mut Pen, at: Vec2, half: f32) {
    for side in [-1.0, 1.0] {
        let x = at.x + half * side;
        pen.cut(
            &[
                (x - 3.4, at.y - 10.0),
                (x + 3.4, at.y - 10.0),
                (x + 2.6, at.y + 9.0),
                (x - 2.6, at.y + 9.0),
            ],
            GOLD,
        );
    }
}

/// What has frozen on something hung out to dry.
fn icicles(pen: &mut Pen, from: Vec2, to: Vec2, count: usize) {
    for k in 0..count {
        let at = from.lerp(to, (k as f32 + 0.5) / count as f32);
        let long = 9.0 + 6.0 * (k % 2) as f32;
        pen.flat(
            &[
                at + vec2(-3.6, 1.0),
                at + vec2(3.6, 1.0),
                at - vec2(0.0, long),
            ],
            hex(0xc8f4ff),
        );
    }
}

fn long_johns(pen: &mut Pen, time: f32) {
    let line = washing_line(pen);
    // Frozen so stiff that they swing like a board.
    let swing = 0.05 * (time * 1.7).sin();
    pen.within(line(-44.0), swing, Vec2::ONE, |pen| {
        let body = [
            vec2(-27.0, 0.0),
            vec2(27.0, 0.0),
            vec2(30.0, -44.0),
            vec2(-30.0, -44.0),
        ];
        for side in [-1.0, 1.0] {
            let leg = [(2.0, -34.0), (30.0, -34.0), (37.0, -92.0), (16.0, -95.0)];
            pen.cut(&leg.map(|(x, y)| (x * side, y)), CORAL);
            pen.plain(
                &[(15.6, -87.0), (36.4, -84.0), (37.6, -95.0), (15.0, -98.0)]
                    .map(|(x, y)| (x * side, y)),
                PAPER,
            );
            icicles(pen, vec2(17.0 * side, -96.0), vec2(36.0 * side, -94.0), 2);
        }
        big(pen, &body, CORAL);
        for y in [-10.0, -24.0] {
            pen.dot(vec2(0.0, y), vec2(3.0, 3.0), PAPER);
        }
        pegs(pen, Vec2::ZERO, 20.0);
    });
    pen.within(line(52.0), -swing, Vec2::ONE, |pen| {
        let vest = [
            vec2(-32.0, -58.0),
            vec2(-26.0, -18.0),
            vec2(-19.0, 0.0),
            vec2(19.0, 0.0),
            vec2(26.0, -18.0),
            vec2(32.0, -58.0),
        ];
        big(pen, &vest, SKY);
        for k in 0..3 {
            let y = -16.0 - 14.0 * k as f32;
            pen.ribbon(&[vec2(-27.0, y), vec2(27.0, y)], |_| 5.0, WHITE);
        }
        icicles(pen, vec2(-30.0, -58.0), vec2(30.0, -58.0), 5);
        pegs(pen, Vec2::ZERO, 14.0);
    });
    drift(pen, 120.0);
}

fn socks(pen: &mut Pen, time: f32) {
    let line = washing_line(pen);
    let colours = [RUBY, GOLD, VIOLET, MINT];
    for (k, colour) in colours.into_iter().enumerate() {
        let swing = 0.07 * (time * 1.9 + k as f32).sin();
        pen.within(
            line(-76.0 + 50.0 * k as f32),
            swing,
            vec2(1.0, 1.0),
            |pen| {
                let leg = [
                    vec2(-11.0, 0.0),
                    vec2(11.0, 0.0),
                    vec2(11.0, -48.0),
                    vec2(-11.0, -44.0),
                ];
                let foot = [
                    vec2(-11.0, -40.0),
                    vec2(9.0, -38.0),
                    vec2(31.0, -50.0),
                    vec2(31.0, -61.0),
                    vec2(22.0, -66.0),
                    vec2(-4.0, -62.0),
                ];
                pen.form(&leg, colour);
                pen.form(&foot, colour);
                pen.flat(
                    &[
                        vec2(22.0, -45.0),
                        vec2(31.0, -50.0),
                        vec2(31.0, -61.0),
                        vec2(22.0, -66.0),
                    ],
                    PAPER,
                );
                pen.ribbon(&[vec2(-11.0, -12.0), vec2(11.0, -12.0)], |_| 6.0, PAPER);
                icicles(pen, vec2(-4.0, -62.0), vec2(26.0, -65.0), 3);
                pegs(pen, Vec2::ZERO, 4.0);
            },
        );
    }
    drift(pen, 120.0);
}

fn basket(pen: &mut Pen) {
    // Somebody has gone in to look for the other sock.
    for side in [-1.0, 1.0] {
        let leg = limb(vec2(13.0 * side, 60.0), vec2(17.0 * side, 108.0), 8.0, 7.0);
        pen.form(&leg, COBALT);
        pen.form(
            &limb(vec2(17.0 * side, 110.0), vec2(30.0 * side, 116.0), 8.0, 7.0),
            COCOA,
        );
    }
    for (x, colour) in [(-38.0, CORAL), (-15.0, PAPER), (14.0, GOLD), (38.0, SKY)] {
        pen.ball(vec2(x, 62.0), vec2(20.0, 17.0), colour);
    }
    tub(pen, vec2(0.0, 6.0), 62.0, 48.0, 54.0, hex(0xe0a050));
    for y in [20.0, 34.0, 48.0] {
        let wide = 48.0 + (y - 6.0) * 0.26;
        pen.ribbon(
            &arc(vec2(0.0, y), vec2(wide, 7.0), 0.5, 1.0, 8),
            |_| 3.4,
            mix(WOOD, COCOA, 0.5),
        );
    }
    pen.ribbon(
        &arc(vec2(0.0, 60.0), vec2(62.0, 9.0), 0.5, 1.0, 9),
        |_| 7.0,
        GOLD,
    );
    drift(pen, 66.0);
}

fn snowman(pen: &mut Pen, kind: usize, time: f32) {
    let snow = hex(0xfbfaff);
    let ball = |pen: &mut Pen, y: f32, size: f32| {
        let ring = pen.oval(vec2(0.0, y), vec2(size, size * 0.92));
        big(pen, &ring, snow);
    };
    let eyes = |pen: &mut Pen, y: f32, way: f32| {
        for side in [-1.0, 1.0] {
            pen.dot(vec2(9.0 * side, y + 5.0 * way), vec2(3.8, 4.6), SOOT);
        }
        let nose = [
            vec2(-3.4, y - 1.0),
            vec2(-3.4, y - 8.0 * way),
            vec2(23.0, y - 7.0 * way),
        ];
        pen.form(&nose, ORANGE);
        let smile = curve(
            vec2(-11.0, y - 9.0 * way),
            vec2(0.0, y - 22.0 * way),
            vec2(12.0, y - 10.0 * way),
            6,
        );
        for at in &smile {
            pen.dot(*at, vec2(2.2, 2.2), SOOT);
        }
    };
    let twig = |pen: &mut Pen, from: Vec2, to: Vec2| {
        pen.rope(&[from, to], |_| 5.0, COCOA);
        let way = (to - from).normalize() * 13.0;
        for turn in [-0.6, 0.6] {
            pen.ribbon(
                &[to, to + Vec2::from_angle(turn).rotate(way)],
                |_| 3.4,
                COCOA,
            );
        }
    };
    let prize = match kind {
        0 => {
            let wave = 9.0 * (time * 3.0).sin();
            twig(pen, vec2(-28.0, 72.0), vec2(-58.0, 92.0 + wave));
            twig(pen, vec2(28.0, 72.0), vec2(56.0, 58.0));
            ball(pen, 30.0, 46.0);
            ball(pen, 78.0, 33.0);
            for y in [84.0, 70.0] {
                pen.dot(vec2(0.0, y), vec2(3.4, 3.4), SOOT);
            }
            ball(pen, 120.0, 25.0);
            pen.form(
                &arc(vec2(0.0, 99.0), vec2(25.0, 7.0), 0.0, 1.0, 12)[..12],
                RUBY,
            );
            eyes(pen, 122.0, 1.0);
            pen.cut(
                &[(-17.0, 140.0), (17.0, 140.0), (15.0, 168.0), (-15.0, 168.0)],
                hex(0x3a2f9c),
            );
            pen.cut(
                &[(-29.0, 136.0), (29.0, 136.0), (29.0, 142.0), (-29.0, 142.0)],
                hex(0x3a2f9c),
            );
            pen.plain(
                &[(-16.8, 143.0), (16.8, 143.0), (16.4, 150.0), (-16.4, 150.0)],
                GOLD,
            );
            GOLD
        }
        // Put up the wrong way round.
        1 => {
            pen.cut(
                &[(-15.0, 0.0), (15.0, 0.0), (17.0, 22.0), (-17.0, 22.0)],
                RUBY,
            );
            ball(pen, 38.0, 26.0);
            eyes(pen, 38.0, -1.0);
            pen.ribbon(
                &arc(vec2(0.0, 60.0), vec2(25.0, 6.0), 0.5, 1.0, 8),
                |_| 9.0,
                MINT,
            );
            twig(pen, vec2(-26.0, 84.0), vec2(-54.0, 56.0));
            twig(pen, vec2(26.0, 84.0), vec2(54.0, 54.0));
            ball(pen, 86.0, 33.0);
            ball(pen, 136.0, 44.0);
            RUBY
        }
        // A snow cat, which no dog had anything to do with.
        _ => {
            let tail = curve(
                vec2(34.0, 18.0),
                vec2(74.0, 18.0),
                vec2(58.0, 66.0 + 4.0 * (time * 2.0).sin()),
                9,
            );
            pen.rope(&tail, |_| 17.0, snow);
            ball(pen, 42.0, 46.0);
            for side in [-1.0, 1.0] {
                let ear = [(-36.0, 112.0), (-31.0, 158.0), (-4.0, 136.0)];
                pen.form(&ear.map(|(x, y)| vec2(x * side, y)), snow);
                let inner = [(-29.0, 126.0), (-27.0, 147.0), (-14.0, 136.0)];
                pen.flat(&inner.map(|(x, y)| vec2(x * side, y)), PINK);
            }
            big(pen, &ring(vec2(0.0, 106.0), vec2(42.0, 33.0)), snow);
            for side in [-1.0, 1.0] {
                pen.dot(vec2(16.0 * side, 110.0), vec2(5.0, 7.0), SOOT);
                for y in [-3.0, 5.0] {
                    pen.ribbon(
                        &[
                            vec2(22.0 * side, 96.0 + y * 0.4),
                            vec2(56.0 * side, 96.0 + y),
                        ],
                        |_| 2.6,
                        COCOA,
                    );
                }
            }
            pen.form(
                &[vec2(-7.0, 101.0), vec2(7.0, 101.0), vec2(0.0, 91.0)],
                ORANGE,
            );
            COBALT
        }
    };
    // Everybody gets a rosette.
    let at = if kind == 1 {
        vec2(18.0, 92.0)
    } else {
        vec2(20.0, 58.0)
    };
    for x in [-6.0, 6.0] {
        pen.flat(
            &[at, at + vec2(x - 4.0, -27.0), at + vec2(x + 5.0, -25.0)],
            mix(prize, SOOT, 0.25),
        );
    }
    pen.ball(at, vec2(13.0, 13.0), prize);
    pen.dot(at, vec2(7.4, 7.4), PAPER);
    drift(pen, 58.0);
}

/// A paper lantern hung at `at`, lit from inside.
fn lantern(pen: &mut Pen, at: Vec2, size: f32, colour: Color, time: f32) {
    let glow = 1.0 + 0.05 * (time * 2.0 + at.x).sin();
    pen.dot(at, vec2(size, size) * 1.9 * glow, fade(colour, 0.16));
    pen.dot(at, vec2(size, size) * 1.45 * glow, fade(colour, 0.24));
    pen.ball(at, vec2(size, size * 0.94), colour);
    pen.dot(at, vec2(size * 0.6, size * 0.84), mix(colour, GOLD, 0.6));
    pen.dot(at, vec2(size * 0.3, size * 0.66), hex(0xfff6c0));
    for y in [-0.96, 0.96] {
        let bar = [
            at + vec2(-size * 0.4, y * size),
            at + vec2(size * 0.4, y * size),
        ];
        pen.ribbon(&bar, |_| size * 0.2, SOOT);
    }
}

fn lantern_tree(pen: &mut Pen, time: f32) {
    let bark = hex(0x6a3c78);
    pen.rope(
        &curve(vec2(0.0, 0.0), vec2(-7.0, 50.0), vec2(0.0, 112.0), 6),
        |t| 19.0 - 11.0 * t,
        bark,
    );
    for (from, by, to) in [
        (vec2(-3.0, 62.0), vec2(-30.0, 84.0), vec2(-56.0, 88.0)),
        (vec2(0.0, 70.0), vec2(26.0, 96.0), vec2(56.0, 98.0)),
        (vec2(0.0, 104.0), vec2(-16.0, 130.0), vec2(-32.0, 140.0)),
        (vec2(0.0, 104.0), vec2(14.0, 134.0), vec2(28.0, 146.0)),
    ] {
        pen.rope(&curve(from, by, to, 6), |t| 9.0 - 5.0 * t, bark);
    }
    for (x, y, size, colour) in [
        (-54.0, 66.0, 15.0, ORANGE),
        (54.0, 76.0, 16.0, CORAL),
        (-32.0, 118.0, 13.0, GOLD),
        (28.0, 126.0, 13.0, ORANGE),
        (-20.0, 76.0, 11.0, CORAL),
    ] {
        pen.ribbon(&[vec2(x, y + size), vec2(x, y + size + 9.0)], |_| 2.0, SOOT);
        lantern(pen, vec2(x, y), size, colour, time);
    }
    drift(pen, 52.0);
}

fn fish_lantern(pen: &mut Pen, time: f32) {
    pen.rope(&[vec2(0.0, 0.0), vec2(0.0, 92.0)], |_| 8.0, hex(0x6a3c78));
    let sway = 0.08 * (time * 1.3).sin();
    pen.within(vec2(0.0, 118.0), sway, Vec2::ONE, |pen| {
        pen.dot(Vec2::ZERO, vec2(76.0, 50.0), fade(ORANGE, 0.2));
        let wag = 7.0 * (time * 2.6).sin();
        pen.form(
            &[
                vec2(34.0, 0.0),
                vec2(66.0, 27.0 + wag),
                vec2(56.0, wag),
                vec2(66.0, -27.0 + wag),
            ],
            CORAL,
        );
        pen.form(
            &[vec2(-10.0, 24.0), vec2(20.0, 42.0), vec2(22.0, 16.0)],
            CORAL,
        );
        big(pen, &ring(Vec2::ZERO, vec2(48.0, 30.0)), ORANGE);
        for x in [-6.0, 12.0, 28.0] {
            pen.ribbon(
                &curve(
                    vec2(x - 4.0, 23.0),
                    vec2(x + 12.0, 0.0),
                    vec2(x - 4.0, -23.0),
                    6,
                ),
                |_| 5.0,
                GOLD,
            );
        }
        pen.dot(vec2(-27.0, 6.0), vec2(9.0, 9.0), WHITE);
        pen.dot(vec2(-29.0, 6.0), vec2(4.4, 4.8), SOOT);
        pen.dot(vec2(-46.0, -6.0), vec2(5.0, 4.4), RUBY);
    });
    drift(pen, 44.0);
}

fn moon_lantern(pen: &mut Pen, time: f32) {
    pen.rope(
        &curve(vec2(-30.0, 0.0), vec2(-38.0, 130.0), vec2(14.0, 166.0), 9),
        |_| 8.0,
        hex(0x6a3c78),
    );
    pen.ribbon(&[vec2(14.0, 166.0), vec2(14.0, 142.0)], |_| 2.6, SOOT);
    let at = vec2(14.0, 98.0);
    let breath = 1.0 + 0.03 * (time * 1.6).sin();
    for (size, strength) in [(78.0, 0.12), (62.0, 0.2)] {
        pen.dot(at, Vec2::splat(size * breath), fade(GOLD, strength));
    }
    big(pen, &ring(at, vec2(44.0, 44.0)), hex(0xffe48a));
    for side in [-1.0, 1.0] {
        let lid = curve(
            at + vec2(16.0 * side - 9.0, 8.0),
            at + vec2(16.0 * side, -3.0),
            at + vec2(16.0 * side + 9.0, 8.0),
            6,
        );
        pen.ribbon(&lid, |_| 3.6, COCOA);
        pen.dot(at + vec2(25.0 * side, -8.0), vec2(7.0, 5.0), CORAL);
    }
    pen.ribbon(
        &curve(
            at + vec2(-12.0, -12.0),
            at + vec2(0.0, -24.0),
            at + vec2(12.0, -12.0),
            6,
        ),
        |_| 3.6,
        COCOA,
    );
    drift(pen, 50.0);
}

/// A roof that the snow has not quite covered: tiles below, and a thick white cap.
fn roof(pen: &mut Pen, half: f32, tall: f32, colour: Color) {
    let face = [
        vec2(-half, 0.0),
        vec2(half, 0.0),
        vec2(half * 0.72, tall),
        vec2(-half * 0.72, tall),
    ];
    big(pen, &face, colour);
    for row in 0..3 {
        let y = tall * (0.14 + 0.18 * row as f32);
        let wide = half * (1.0 - 0.28 * y / tall) - 4.0;
        for k in 0..6 {
            let x = wide * (k as f32 / 3.0 - 1.0 + 0.16 * (1 + row % 2) as f32);
            pen.flat(
                &arc(vec2(x, y + 4.0), vec2(half * 0.13, 8.0), 0.5, 1.0, 5),
                mix(colour, SOOT, 0.3),
            );
        }
    }
    let t = half * 0.74;
    let cap = [
        vec2(-t - 6.0, tall * 0.84),
        vec2(-t, tall + 9.0),
        vec2(t, tall + 9.0),
        vec2(t + 6.0, tall * 0.84),
        vec2(t * 0.6, tall * 0.68),
        vec2(0.0, tall * 0.8),
        vec2(-t * 0.5, tall * 0.66),
    ];
    pen.flat(&cap, WHITE);
}

fn smoke(pen: &mut Pen, at: Vec2, time: f32) {
    for k in 0..4 {
        let t = (time * 0.24 + k as f32 / 4.0).fract();
        let puff = at + vec2(26.0 * t * t + 4.0 * (t * 8.0).sin(), 46.0 * t);
        pen.dot(
            puff,
            Vec2::splat(5.0 + 10.0 * t),
            fade(PAPER, 0.9 * (1.0 - t)),
        );
    }
}

fn chimney(pen: &mut Pen, x: f32, foot: f32, tall: f32) {
    pen.cut(
        &[
            (x - 14.0, foot),
            (x + 14.0, foot),
            (x + 14.0, foot + tall),
            (x - 14.0, foot + tall),
        ],
        hex(0xc4504c),
    );
    for k in 0..2 {
        let y = foot + tall * (0.35 + 0.3 * k as f32);
        pen.ribbon(
            &[vec2(x - 13.0, y), vec2(x + 13.0, y)],
            |_| 2.4,
            hex(0x8c2c48),
        );
    }
    pen.cut(
        &[
            (x - 18.0, foot + tall),
            (x + 18.0, foot + tall),
            (x + 16.0, foot + tall + 9.0),
            (x - 16.0, foot + tall + 9.0),
        ],
        WHITE,
    );
}

fn cottage(pen: &mut Pen, time: f32) {
    smoke(pen, vec2(44.0, 134.0), time);
    chimney(pen, 44.0, 60.0, 62.0);
    roof(pen, 92.0, 84.0, TEAL);
    // Somebody keeps watch from a second chimney.
    chimney(pen, -40.0, 72.0, 24.0);
    pen.within(vec2(-40.0, 98.0), 0.0, Vec2::ONE, |pen| {
        let peep = 6.0 * (time * 0.8).sin();
        pen.dot(vec2(0.0, 6.0 + peep), vec2(13.0, 13.0), SOOT);
        for side in [-1.0, 1.0] {
            pen.flat(
                &[
                    vec2(12.0 * side, 8.0 + peep),
                    vec2(11.0 * side, 27.0 + peep),
                    vec2(2.0 * side, 16.0 + peep),
                ],
                SOOT,
            );
            pen.dot(vec2(5.0 * side, 9.0 + peep), vec2(3.6, 4.2), GOLD);
            pen.dot(vec2(5.0 * side, 9.0 + peep), vec2(1.3, 3.4), SOOT);
        }
        pen.flat(
            &[
                vec2(-18.0, -12.0),
                vec2(18.0, -12.0),
                vec2(16.0, 6.0),
                vec2(0.0, 2.0),
                vec2(-16.0, 7.0),
            ],
            WHITE,
        );
    });
    drift(pen, 96.0);
}

fn steeple(pen: &mut Pen, time: f32) {
    pen.cut(
        &[(-34.0, 0.0), (34.0, 0.0), (34.0, 66.0), (-34.0, 66.0)],
        hex(0xffdca0),
    );
    // It is always nearly time.
    pen.ball(vec2(0.0, 38.0), vec2(21.0, 21.0), PAPER);
    for (angle, long) in [(PI / 2.0 + 0.5, 15.0), (PI / 2.0, 17.0)] {
        pen.ribbon(
            &[
                vec2(0.0, 38.0),
                vec2(0.0, 38.0) + Vec2::from_angle(angle) * long,
            ],
            |_| 3.4,
            SOOT,
        );
    }
    big(
        pen,
        &[vec2(-44.0, 62.0), vec2(44.0, 62.0), vec2(0.0, 152.0)],
        COBALT,
    );
    pen.flat(
        &[
            vec2(-13.0, 124.0),
            vec2(-2.0, 110.0),
            vec2(6.0, 120.0),
            vec2(14.0, 124.0),
            vec2(0.0, 152.0),
        ],
        WHITE,
    );
    pen.ribbon(&[vec2(0.0, 150.0), vec2(0.0, 168.0)], |_| 3.0, SOOT);
    let turn = (time * 0.9).sin();
    pen.within(
        vec2(0.0, 168.0),
        0.0,
        vec2(0.35 + 0.65 * turn.abs(), 1.0) * vec2(turn.signum(), 1.0),
        |pen| {
            let cock = [
                (-20.0, 15.0),
                (-12.0, 3.0),
                (6.0, 0.0),
                (14.0, 9.0),
                (13.0, 17.0),
                (20.0, 14.0),
                (12.0, 20.0),
                (4.0, 10.0),
                (-8.0, 12.0),
            ];
            pen.plain(&[cock[0], cock[1], cock[2], cock[7], cock[8]], GOLD);
            pen.plain(&[cock[2], cock[3], cock[4], cock[6], cock[7]], GOLD);
            pen.plain(&[cock[4], cock[5], cock[6]], RUBY);
        },
    );
    drift(pen, 54.0);
}

fn attic(pen: &mut Pen, time: f32) {
    roof(pen, 90.0, 78.0, VIOLET);
    pen.cut(
        &[(-28.0, 10.0), (28.0, 10.0), (28.0, 62.0), (-28.0, 62.0)],
        PAPER,
    );
    pen.plain(
        &[(-21.0, 15.0), (21.0, 15.0), (21.0, 58.0), (-21.0, 58.0)],
        hex(0xffc848),
    );
    pen.within(vec2(0.0, 12.0), 0.0, Vec2::splat(0.95), |pen| {
        crowd::fan(pen, 4, 5, 0.5, time)
    });
    big(
        pen,
        &[vec2(-38.0, 58.0), vec2(38.0, 58.0), vec2(0.0, 92.0)],
        mix(VIOLET, RUBY, 0.3),
    );
    pen.flat(
        &[
            vec2(-40.0, 58.0),
            vec2(0.0, 84.0),
            vec2(40.0, 58.0),
            vec2(40.0, 68.0),
            vec2(0.0, 98.0),
            vec2(-40.0, 68.0),
        ],
        WHITE,
    );
    drift(pen, 94.0);
}

/// How far into a beat the band is, from 1 at its start to 0.
fn beat(time: f32, off: f32) -> f32 {
    (1.0 - (time * 2.2 + off).fract()).powi(2)
}

fn tuba(pen: &mut Pen, time: f32) {
    let puff = beat(time, 0.0);
    pen.within(vec2(-14.0, 6.0), 0.0, Vec2::splat(2.1), |pen| {
        crowd::fan(pen, 1, 2, 0.0, time)
    });
    let brass = hex(0xffc23c);
    pen.rope(
        &arc(vec2(12.0, 44.0), vec2(38.0, 34.0), 0.25, 1.1, 14),
        |_| 15.0,
        brass,
    );
    pen.rope(
        &curve(vec2(44.0, 64.0), vec2(56.0, 92.0), vec2(40.0, 116.0), 6),
        |t| 15.0 + 12.0 * t,
        brass,
    );
    let size = 1.0 + 0.12 * puff;
    pen.ball(vec2(38.0, 128.0), vec2(42.0, 33.0) * size, brass);
    pen.dot(
        vec2(37.0, 129.0),
        vec2(33.0, 25.0) * size,
        mix(brass, COCOA, 0.45),
    );
    pen.dot(vec2(36.0, 126.0), vec2(16.0, 11.0) * size, SOOT);
    note(pen, vec2(38.0, 150.0), (time * 1.1).fract());
    drift(pen, 62.0);
}

/// A note of music on its way up.
fn note(pen: &mut Pen, from: Vec2, t: f32) {
    let at = from + vec2(12.0 * (t * 9.0).sin(), 32.0 * t);
    let colour = fade(SOOT, (1.0 - t).min(0.9));
    pen.dot(at, vec2(6.0, 4.6), colour);
    pen.ribbon(
        &[
            at + vec2(5.0, 0.0),
            at + vec2(5.0, 20.0),
            at + vec2(14.0, 14.0),
        ],
        |_| 2.8,
        colour,
    );
}

fn drum(pen: &mut Pen, time: f32) {
    pen.within(vec2(0.0, 34.0), 0.0, Vec2::splat(1.9), |pen| {
        crowd::fan(pen, 2, 1, 0.0, time)
    });
    let thump = beat(time, 0.0);
    let at = vec2(0.0, 46.0);
    let size = 44.0 + 2.6 * thump;
    big(pen, &ring(at, Vec2::splat(size + 7.0)), RUBY);
    pen.dot(at, Vec2::splat(size + 1.0), GOLD);
    pen.ball(at, Vec2::splat(size - 3.0), PAPER);
    // A goose, naturally.
    pen.dot(at + vec2(-4.0, -7.0), vec2(20.0, 12.0), COBALT);
    pen.ribbon(
        &[at + vec2(8.0, -4.0), at + vec2(12.0, 18.0)],
        |_| 8.0,
        COBALT,
    );
    pen.dot(at + vec2(13.0, 20.0), vec2(7.0, 6.0), COBALT);
    pen.flat(
        &[
            at + vec2(18.0, 23.0),
            at + vec2(30.0, 19.0),
            at + vec2(18.0, 16.0),
        ],
        ORANGE,
    );
    for (side, off) in [(-1.0, 0.0), (1.0, 0.5)] {
        let lift = 30.0 * (1.0 - beat(time, off));
        let hand = vec2(56.0 * side, 68.0 + lift * 0.6);
        let knob = vec2(34.0 * side, 62.0 + lift);
        pen.rope(&[hand, knob], |_| 5.0, WOOD);
        pen.ball(knob, vec2(9.0, 9.0), PAPER);
        pen.ball(hand, vec2(8.0, 8.0), hex(0xf07830));
    }
    drift(pen, 58.0);
}

fn trumpet(pen: &mut Pen, time: f32) {
    let brass = hex(0xffc23c);
    let sway = 0.09 * (time * 3.4).sin();
    pen.within(vec2(-26.0, 6.0), 0.0, Vec2::splat(2.1), |pen| {
        crowd::fan(pen, 3, 4, 0.0, time)
    });
    pen.within(vec2(-26.0, 58.0), 0.22 + sway, Vec2::ONE, |pen| {
        pen.rope(&[vec2(2.0, 0.0), vec2(70.0, 0.0)], |_| 8.0, brass);
        pen.ribbon(
            &arc(vec2(34.0, -8.0), vec2(20.0, 11.0), 0.0, 1.0, 12),
            |_| 5.0,
            brass,
        );
        for x in [26.0, 35.0, 44.0] {
            let press = 4.0 * beat(time, x);
            pen.cut(
                &[
                    (x - 3.0, 0.0),
                    (x + 3.0, 0.0),
                    (x + 3.0, 15.0 - press),
                    (x - 3.0, 15.0 - press),
                ],
                PAPER,
            );
        }
        big(
            pen,
            &[
                vec2(66.0, 5.0),
                vec2(66.0, -5.0),
                vec2(98.0, -26.0),
                vec2(98.0, 26.0),
            ],
            brass,
        );
        pen.dot(vec2(98.0, 0.0), vec2(8.0, 26.0), mix(brass, COCOA, 0.5));
    });
    note(pen, vec2(62.0, 100.0), (time * 0.9).fract());
    drift(pen, 62.0);
}

fn plate(pen: &mut Pen, half: f32) {
    pen.ball(vec2(0.0, 5.0), vec2(half, half * 0.22), SKY);
    pen.dot(vec2(0.0, 7.0), vec2(half * 0.9, half * 0.17), WHITE);
}

fn jelly(pen: &mut Pen, time: f32) {
    plate(pen, 62.0);
    let wobble = 7.0 * (time * 4.4).sin();
    let red = hex(0xf02858);
    for (foot, tall, top, colour) in [
        (50.0, 52.0, 42.0, red),
        (38.0, 94.0, 28.0, mix(red, ORANGE, 0.45)),
    ] {
        let base = if tall > 60.0 { 50.0 } else { 8.0 };
        let lean = |y: f32| wobble * (y / 94.0).powi(2);
        let body: Vec<Vec2> = arc(vec2(lean(base), base), vec2(foot, foot * 0.16), 0.5, 1.0, 8)
            .into_iter()
            .chain(arc(
                vec2(lean(tall), tall),
                vec2(top, top * 0.3),
                0.0,
                0.5,
                8,
            ))
            .collect();
        big(pen, &body, colour);
        for k in -2..=2 {
            let x = k as f32 * 0.36;
            pen.ribbon(
                &[
                    vec2(x * foot + lean(base), base + 2.0),
                    vec2(x * top + lean(tall), tall),
                ],
                |_| 4.0,
                mix(colour, PINK, 0.5),
            );
        }
    }
    let top = vec2(wobble * 1.1, 104.0);
    pen.ball(top, vec2(21.0, 9.0), WHITE);
    pen.ball(top + vec2(0.0, 12.0), vec2(10.0, 10.0), RUBY);
    pen.ribbon(
        &curve(
            top + vec2(0.0, 20.0),
            top + vec2(2.0, 31.0),
            top + vec2(11.0, 35.0),
            5,
        ),
        |_| 2.6,
        LEAF,
    );
    drift(pen, 60.0);
}

fn cake(pen: &mut Pen, time: f32) {
    plate(pen, 74.0);
    for (half, foot, tall, colour) in [
        (60.0, 9.0, 40.0, COCOA),
        (42.0, 52.0, 34.0, hex(0xffe4b4)),
        (25.0, 88.0, 28.0, TEAL),
    ] {
        tub(pen, vec2(0.0, foot), half, half, tall, colour);
        let top = foot + tall;
        pen.dot(vec2(0.0, top), vec2(half + 2.0, half * 0.17), PINK);
        for k in 0..5 {
            let x = half * (k as f32 * 0.4 - 0.8);
            let long = 9.0 + 7.0 * (k % 2) as f32;
            pen.ribbon(&[vec2(x, top), vec2(x, top - long)], |_| half * 0.28, PINK);
            pen.dot(vec2(x, top - long), vec2(half * 0.14, half * 0.14), PINK);
        }
    }
    for x in [-14.0, 0.0, 14.0] {
        pen.ribbon(&[vec2(x, 116.0), vec2(x, 138.0)], |_| 5.0, GOLD);
        let lick = 2.0 * (time * 7.0 + x).sin();
        pen.flat(
            &[
                vec2(x - 4.0, 141.0),
                vec2(x, 137.0),
                vec2(x + 4.0, 141.0),
                vec2(x + lick, 154.0),
            ],
            ORANGE,
        );
    }
    drift(pen, 74.0);
}

fn sundae(pen: &mut Pen) {
    pen.ribbon(&[vec2(34.0, 92.0), vec2(56.0, 158.0)], |_| 7.0, TIN);
    pen.ribbon(
        &[vec2(-30.0, 90.0), vec2(-42.0, 150.0)],
        |_| 12.0,
        hex(0xe0a050),
    );
    for (x, y, colour) in [(-20.0, 98.0, PINK), (21.0, 98.0, MINT), (0.0, 122.0, PAPER)] {
        big(pen, &ring(vec2(x, y), vec2(27.0, 25.0)), colour);
    }
    for (x, y) in [
        (-10.0, 128.0),
        (8.0, 132.0),
        (2.0, 116.0),
        (-28.0, 104.0),
        (30.0, 103.0),
    ] {
        pen.ribbon(&[vec2(x, y), vec2(x + 6.0, y + 4.0)], |_| 3.4, RUBY);
    }
    pen.ball(vec2(0.0, 150.0), vec2(9.0, 9.0), RUBY);
    let glass = [
        vec2(-48.0, 92.0),
        vec2(48.0, 92.0),
        vec2(36.0, 50.0),
        vec2(9.0, 28.0),
        vec2(-9.0, 28.0),
        vec2(-36.0, 50.0),
    ];
    big(pen, &glass, hex(0xa8ecf4));
    pen.flat(
        &[
            vec2(-44.0, 80.0),
            vec2(44.0, 80.0),
            vec2(39.0, 62.0),
            vec2(-39.0, 62.0),
        ],
        CORAL,
    );
    pen.cut(
        &[(-6.0, 6.0), (6.0, 6.0), (6.0, 32.0), (-6.0, 32.0)],
        hex(0xa8ecf4),
    );
    pen.ball(vec2(0.0, 6.0), vec2(30.0, 7.0), hex(0xa8ecf4));
    drift(pen, 48.0);
}

fn grandstand(pen: &mut Pen, time: f32) {
    for (row, colour) in [(2, RUBY), (1, VIOLET), (0, COBALT)] {
        let y = 34.0 * row as f32;
        for k in 0..4 {
            let x = -66.0 + 44.0 * k as f32 + if row == 1 { 10.0 } else { 0.0 };
            marks(pen, |pen| {
                pen.within(vec2(x, y + 26.0), 0.0, Vec2::splat(0.95), |pen| {
                    crowd::fan(pen, (k * 2 + row) % crowd::KINDS, k * 3 + row, 0.8, time);
                });
            });
        }
        pen.cut(
            &[(-92.0, y), (92.0, y), (92.0, y + 30.0), (-92.0, y + 30.0)],
            colour,
        );
        pen.plain(
            &[
                (-92.0, y + 24.0),
                (92.0, y + 24.0),
                (92.0, y + 30.0),
                (-92.0, y + 30.0),
            ],
            GOLD,
        );
    }
    drift(pen, 96.0);
}

const FROST: Color = hex(0x9ce4f8);

fn swan(pen: &mut Pen) {
    pen.cut(
        &[(-48.0, 0.0), (48.0, 0.0), (42.0, 26.0), (-42.0, 26.0)],
        STONE,
    );
    pen.rope(
        &curve(
            vec2(-26.0, 46.0),
            vec2(-70.0, 104.0),
            vec2(-24.0, 126.0),
            10,
        ),
        |t| 19.0 - 5.0 * t,
        FROST,
    );
    big(
        pen,
        &[
            vec2(-46.0, 48.0),
            vec2(-24.0, 24.0),
            vec2(36.0, 24.0),
            vec2(62.0, 62.0),
            vec2(20.0, 66.0),
        ],
        FROST,
    );
    for (tip, root) in [
        (vec2(58.0, 104.0), 22.0),
        (vec2(40.0, 118.0), 6.0),
        (vec2(18.0, 124.0), -10.0),
    ] {
        big(
            pen,
            &[vec2(root - 14.0, 40.0), vec2(root + 20.0, 36.0), tip],
            mix(FROST, WHITE, 0.35),
        );
    }
    big(
        pen,
        &[
            vec2(-32.0, 136.0),
            vec2(-10.0, 134.0),
            vec2(-4.0, 124.0),
            vec2(-16.0, 114.0),
            vec2(-34.0, 118.0),
        ],
        FROST,
    );
    pen.form(
        &[vec2(-7.0, 130.0), vec2(17.0, 119.0), vec2(-8.0, 117.0)],
        WHITE,
    );
    pen.dot(vec2(-16.0, 128.0), vec2(2.6, 3.0), SOOT);
    drift(pen, 58.0);
}

fn cup(pen: &mut Pen, time: f32) {
    pen.cut(
        &[(-40.0, 0.0), (40.0, 0.0), (34.0, 30.0), (-34.0, 30.0)],
        RUBY,
    );
    for side in [-1.0, 1.0] {
        let handle = curve(
            vec2(38.0 * side, 120.0),
            vec2(74.0 * side, 104.0),
            vec2(20.0 * side, 74.0),
            8,
        );
        pen.rope(&handle, |_| 9.0, GOLD);
    }
    big(
        pen,
        &[
            vec2(-8.0, 42.0),
            vec2(8.0, 42.0),
            vec2(34.0, 84.0),
            vec2(42.0, 132.0),
            vec2(-42.0, 132.0),
            vec2(-34.0, 84.0),
        ],
        GOLD,
    );
    pen.cut(
        &[(-7.0, 34.0), (7.0, 34.0), (7.0, 60.0), (-7.0, 60.0)],
        GOLD,
    );
    pen.cut(
        &[(-24.0, 28.0), (24.0, 28.0), (20.0, 38.0), (-20.0, 38.0)],
        GOLD,
    );
    pen.dot(vec2(0.0, 132.0), vec2(42.0, 9.0), mix(GOLD, COCOA, 0.45));
    // A cat's face on the front, and it gleams now and then.
    let at = vec2(0.0, 98.0);
    pen.dot(at, vec2(17.0, 14.0), COCOA);
    for side in [-1.0, 1.0] {
        pen.flat(
            &[
                at + vec2(15.0 * side, 2.0),
                at + vec2(15.0 * side, 21.0),
                at + vec2(3.0 * side, 12.0),
            ],
            COCOA,
        );
        pen.dot(at + vec2(6.0 * side, 2.0), vec2(2.6, 3.4), GOLD);
    }
    let gleam = (time * 0.4).fract() * 5.0;
    if gleam < 1.0 {
        let size = 15.0 * (gleam * PI).sin();
        for k in 0..2 {
            let arm = Vec2::from_angle(PI / 2.0 * k as f32) * size;
            pen.ribbon(
                &[vec2(-25.0, 118.0) - arm, vec2(-25.0, 118.0) + arm],
                |_| 3.4,
                WHITE,
            );
        }
    }
    drift(pen, 54.0);
}
