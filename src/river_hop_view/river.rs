//! What floats: logs, lily pads and turtles, and the light on the water.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::land::{RIVER_FOOT, RIVER_TOP};
use super::palette::{BARK, GOLD, HEART, LEAF, LIME, PINK, Palette, RUBY, SOOT, WHITE};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::model::{Pen, limb};
use crate::shared::random::hash;
use crate::shared::stage::WIDTH;

/// A log `long` units long. `which` tells one from another.
pub fn log(pen: &mut Pen, long: f32, which: usize) {
    let half = long / 2.0 - 16.0;
    let trunk = limb(vec2(-half, 17.0), vec2(half, 17.0), 17.0, 17.0);
    let tones = pen.lamp.tones(BARK);
    pen.flat(&trunk, tones.base);
    pen.ink.hard = true;
    // Its length runs across the light, so it is lit in bands.
    let mut band = |low: f32, high: f32, colour: Color| {
        let reach = |y: f32| half + (17.0_f32.powi(2) - (y - 17.0).powi(2)).max(0.0).sqrt();
        let points = [
            vec2(-reach(low), low),
            vec2(reach(low), low),
            vec2(reach(high), high),
            vec2(-reach(high), high),
        ];
        pen.flat(&points, colour);
    };
    band(1.5, 6.0, tones.deep);
    band(6.0, 12.0, tones.shade);
    band(24.0, 32.0, tones.light);
    band(29.5, 32.5, tones.rim);
    let chance = |k: i64| hash(71, which as i64 * 8 + k);
    for k in 0..3 {
        let x = -half + 2.0 * half * (0.12 + 0.3 * k as f32 + 0.16 * chance(k));
        let y = 9.0 + 11.0 * chance(k + 4);
        pen.ribbon(
            &[vec2(x - 15.0, y), vec2(x, y + 1.6), vec2(x + 15.0, y)],
            |i| if i == 0.5 { 2.8 } else { 0.6 },
            tones.deep,
        );
    }
    pen.ink.hard = false;
    // Moss, and the sawn end.
    let x = -half * (0.2 + 0.5 * chance(3));
    let moss = [
        vec2(x - 24.0, 33.0),
        vec2(x + 24.0, 33.0),
        vec2(x + 13.0, 25.0),
        vec2(x - 5.0, 27.0),
        vec2(x - 15.0, 23.0),
    ];
    pen.flat(&moss, LEAF);
    pen.flat(
        &[moss[0], moss[1], vec2(x + 18.0, 30.0), vec2(x - 18.0, 30.0)],
        LIME,
    );
    let end = vec2(half + 5.0, 17.0);
    pen.small(&pen.oval(end, vec2(10.0, 16.0)), HEART);
    let ring = pen.oval(end, vec2(6.0, 10.0));
    pen.flat(&ring, mix(HEART, BARK, 0.45));
    pen.flat(&pen.oval(end, vec2(4.0, 7.0)), HEART);
}

/// One lily pad, 62 across.
pub fn pad(pen: &mut Pen, flower: bool) {
    let deep = mix(LEAF, SOOT, 0.45);
    pen.flat(&pen.oval(vec2(0.0, 6.0), vec2(30.5, 14.0)), deep);
    let leaf = pen.oval(vec2(0.0, 9.5), vec2(30.5, 14.0));
    pen.flat(&leaf, mix(LEAF, LIME, 0.35));
    let points = pen.all(&leaf);
    let way = pen.lamp.way;
    pen.ink.crescent(&points, way, 0.3, f32::MAX, LIME);
    for turn in [0.4_f32, 1.4, 2.5, 3.6, 5.6] {
        let tip = vec2(0.0, 9.5) + Vec2::from_angle(turn) * vec2(25.0, 11.0);
        pen.ribbon(&[vec2(0.0, 9.5), tip], |t| 2.2 - 1.6 * t, LEAF);
    }
    if !flower {
        return;
    }
    let heart = vec2(-17.0, 12.0);
    for (x, y) in [
        (-12.0, 6.0),
        (12.0, 6.0),
        (-7.0, 13.0),
        (7.0, 13.0),
        (0.0, 15.0),
    ] {
        petal(pen, heart, vec2(x, y), PINK);
    }
    petal(pen, heart, vec2(-5.0, 8.0), WHITE);
    petal(pen, heart, vec2(5.0, 8.0), WHITE);
    pen.flat(&pen.oval(heart + vec2(0.0, 3.0), vec2(4.0, 3.4)), GOLD);
}

fn petal(pen: &mut Pen, from: Vec2, to: Vec2, colour: Color) {
    let side = to.normalize_or_zero().perp() * 4.0;
    let half = from + to * 0.55;
    pen.small(&[from, half - side, from + to * 1.25, half + side], colour);
}

/// One turtle, 58 long, facing right. `under` is how far it has dived, and `water` what it
/// dives into.
pub fn turtle(pen: &mut Pen, under: f32, water: Color, time: f32) {
    if under >= 1.0 {
        let shape = pen.oval(vec2(0.0, 7.0), vec2(20.0, 8.0));
        pen.flat(&shape, fade(SOOT, 0.35));
        bubbles(pen, time);
        return;
    }
    let wet = |colour: Color| mix(colour, water, 0.72 * under);
    let place = pen.place;
    pen.place.scale *= 1.0 - 0.22 * under;
    let low = -5.0 * under;
    let up = |x: f32, y: f32| vec2(x, y + low);
    let stroke = 5.0 * (time * 3.4).sin();
    for (x, way) in [(14.0, 1.0), (-17.0, -1.0)] {
        let tip = up(x + 8.0 * way - stroke, 0.0);
        let flipper = [
            up(x - 6.0, 10.0),
            up(x + 6.0, 10.0),
            tip + vec2(5.0, 1.0),
            tip + vec2(0.0, -3.5),
            tip + vec2(-6.0, 0.0),
        ];
        pen.flat(&flipper, wet(LIME));
    }
    pen.small(&limb(up(16.0, 12.0), up(24.0, 18.0), 6.0, 7.6), wet(LIME));
    pen.flat(&pen.oval(up(26.5, 20.5), vec2(1.9, 2.5)), SOOT);
    pen.flat(&pen.oval(up(-2.0, 10.0), vec2(24.0, 8.5)), wet(GOLD));
    let shell = [
        up(-24.0, 11.0),
        up(-21.0, 21.0),
        up(-13.0, 29.0),
        up(-2.0, 32.0),
        up(9.0, 29.0),
        up(17.0, 21.0),
        up(20.0, 11.0),
        up(-2.0, 8.0),
    ];
    pen.solid(&shell, wet(LEAF));
    let plate = [
        up(-9.0, 25.0),
        up(4.0, 25.0),
        up(8.0, 18.0),
        up(3.0, 12.0),
        up(-8.0, 12.0),
        up(-13.0, 18.0),
    ];
    pen.flat(&plate, wet(mix(LEAF, LIME, 0.7)));
    pen.place = place;
    if under > 0.0 {
        bubbles(pen, time);
    }
}

fn bubbles(pen: &mut Pen, time: f32) {
    for k in 0..4 {
        let t = (time * 1.3 + k as f32 * 0.25).fract();
        let at = vec2(-15.0 + 10.0 * k as f32, 6.0 + 24.0 * t);
        let size = 2.0 + 3.4 * t;
        pen.flat(&pen.oval(at, Vec2::splat(size)), fade(WHITE, 1.0 - t));
    }
}

/// A thin pointed dash.
pub fn dash(ink: &mut Ink, at: Vec2, half: f32, thick: f32, colour: Color) {
    let points = [
        at - vec2(half, 0.0),
        at - vec2(half * 0.3, thick),
        at + vec2(half * 0.4, -thick),
        at + vec2(half, 0.0),
        at + vec2(half * 0.2, thick * 0.8),
    ];
    ink.convex(&points, colour);
}

/// The sun or the moon in the river, and dashes of its light that drift.
pub fn water(ink: &mut Ink, colours: &Palette, time: f32) {
    const RADII: [f32; 6] = [54.0, 116.0, 220.0, 350.0, 510.0, 1_300.0];
    let mut rings = [(0.0, WHITE); 6];
    for (ring, (radius, colour)) in rings.iter_mut().zip(RADII.into_iter().zip(colours.water)) {
        *ring = (radius, colour);
    }
    ink.target(colours.heart, &rings);
    for k in 0..46_i64 {
        let chance = |i: i64| hash(72, k * 4 + i);
        let y = RIVER_TOP + 12.0 + (RIVER_FOOT - RIVER_TOP - 18.0) * chance(0);
        let x = WIDTH * chance(1) + 16.0 * (time * 0.5 + 6.0 * chance(2)).sin();
        let twinkle = (time * (0.8 + chance(3)) + k as f32).sin();
        let near = 1.0 - ((x - colours.heart.x).abs() / 620.0).min(0.8);
        let half = (13.0 + 24.0 * chance(2)) * (0.75 + 0.25 * twinkle);
        dash(ink, vec2(x, y), half, 1.9, fade(colours.glint, near * 0.75));
    }
}

/// A basket for one kitten, 88 across, with its cushion. `front` is the side nearest to us,
/// which goes over whoever sleeps in it.
pub fn basket(pen: &mut Pen, front: bool) {
    let wicker = super::palette::WICKER;
    if !front {
        // The front of it covers most of this.
        pen.ink.hard = true;
        pen.flat(
            &pen.oval(vec2(0.0, 19.0), vec2(43.0, 17.0)),
            mix(wicker, SOOT, 0.6),
        );
        pen.small(&pen.oval(vec2(0.0, 15.0), vec2(38.0, 13.0)), RUBY);
        pen.ink.hard = false;
        return;
    }
    let rim = [
        vec2(-44.0, 17.0),
        vec2(-28.0, 9.0),
        vec2(0.0, 6.0),
        vec2(28.0, 9.0),
        vec2(44.0, 17.0),
        vec2(37.0, 0.0),
        vec2(24.0, -6.0),
        vec2(-24.0, -6.0),
        vec2(-37.0, 0.0),
    ];
    // Hollow along the top, so it is laid in four pieces.
    let tones = pen.lamp.tones(wicker);
    for k in 0..4 {
        let below = [8, 7, 6, 5];
        let last = if k == 3 { below[3] } else { below[k + 1] };
        let piece = [rim[k], rim[k + 1], rim[last], rim[below[k]]];
        let colour = [tones.light, tones.base, tones.base, tones.shade][k];
        pen.flat(&piece, colour);
    }
    for (low, thick) in [(6.0, 1.8), (12.0, 1.8)] {
        let weave = [
            vec2(-40.0, 17.0 - low),
            vec2(-26.0, 9.0 - low),
            vec2(0.0, 6.0 - low),
            vec2(26.0, 9.0 - low),
            vec2(40.0, 17.0 - low),
        ];
        pen.ribbon(&weave, |_| thick, tones.shade);
    }
    pen.ribbon(&rim[..5], |_| 5.0, tones.rim);
}
