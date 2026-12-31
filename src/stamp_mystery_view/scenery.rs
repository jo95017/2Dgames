//! Where the animals live: a few flat planes behind each one, in a colour that it stands out from.
//!
//! The picture on a stamp goes from -85 to 85 across and from 0 to 184 up.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::kit::{Art, WHITE};
use crate::shared::ink::{hex, mix};

pub fn sky(a: &mut Art, colour: Color) {
    a.flat(
        &[(-90., -5.), (90., -5.), (90., 190.), (-90., 190.)],
        colour,
    );
}

/// A sun or a moon with rings of light round it, which fade into the sky.
pub fn disc(a: &mut Art, sky: Color, at: (f32, f32), radius: f32, colour: Color) {
    for (grow, share) in [(1.75, 0.2), (1.36, 0.42)] {
        let ring = radius * grow;
        a.dot(at, (ring, ring), mix(sky, colour, share));
    }
    a.dot(at, (radius, radius), colour);
}

/// Ground up to these heights, from the left edge to the right.
pub fn ground(a: &mut Art, heights: &[f32], colour: Color) {
    let last = (heights.len() - 1) as f32;
    let tops: Vec<(f32, f32)> = heights
        .iter()
        .enumerate()
        .map(|(k, &y)| (-94. + 188. * k as f32 / last, y))
        .collect();
    let mut points = vec![(94., -6.), (94., -6.), (-94., -6.), (-94., -6.), tops[0]];
    points.extend(&tops);
    points.push(tops[tops.len() - 1]);
    a.mark(&points, colour);
}

fn acacia(a: &mut Art, at: (f32, f32), size: f32, colour: Color) {
    a.within(at, 0.0, Vec2::splat(size), |a| {
        a.stripe(&[(0., -4., 5.), (1., 22., 3.), (-8., 40., 2.)], colour);
        a.stripe(&[(1., 18., 3.), (12., 38., 2.)], colour);
        a.mark(
            &[
                (-30., 38.),
                (-20., 47.),
                (4., 50.),
                (26., 46.),
                (32., 38.),
                (0., 40.),
            ],
            colour,
        );
    });
}

/// A leaf from its stalk to its tip.
pub fn leaf(a: &mut Art, from: (f32, f32), to: (f32, f32), wide: f32, colour: Color) {
    let (from, to) = (Vec2::from(from), Vec2::from(to));
    let side = (to - from).normalize_or(Vec2::Y).perp() * wide / 2.0;
    let middle = from.lerp(to, 0.45);
    let points = [from, from, middle + side, to, to, middle - side].map(|at| (at.x, at.y));
    a.mark(&points, colour);
}

/// Bubbles, or drops, or stars.
pub fn specks(a: &mut Art, at: &[(f32, f32, f32)], colour: Color) {
    for &(x, y, size) in at {
        a.dot((x, y), (size, size), colour);
    }
}

pub fn savannah(a: &mut Art) {
    let dusk = hex(0xf0502c);
    sky(a, dusk);
    disc(a, dusk, (0., 112.), 62., hex(0xffd84a));
    ground(a, &[40., 46., 42., 48., 44.], hex(0xa82848));
    acacia(a, (-62., 44.), 0.8, hex(0x701848));
    ground(a, &[24., 27., 26., 22., 25.], hex(0x58143c));
}

/// The same plain on a clear morning.
pub fn treetops(a: &mut Art) {
    let blue = hex(0x0c8c9c);
    sky(a, blue);
    disc(a, blue, (26., 92.), 50., hex(0xffe4a0));
    ground(a, &[30., 24., 28., 26., 34.], hex(0x145c70));
    acacia(a, (58., 26.), 0.9, hex(0x0c3c54));
    acacia(a, (-60., 24.), 0.7, hex(0x0c3c54));
}

pub fn waterhole(a: &mut Art) {
    let rose = hex(0xf0607c);
    sky(a, rose);
    disc(a, rose, (40., 120.), 50., hex(0xffd070));
    ground(a, &[44., 40., 46., 42., 48.], hex(0xb02c6c));
    ground(a, &[24., 26., 22., 26., 24.], hex(0x5c1c5c));
}

pub fn night(a: &mut Art) {
    let night = hex(0x402088);
    sky(a, night);
    disc(a, night, (0., 98.), 62., hex(0xffe090));
    ground(a, &[20., 30., 22., 28., 18.], hex(0x1c1050));
    specks(
        a,
        &[(-70., 168., 1.8), (66., 176., 1.6), (-76., 60., 1.5)],
        WHITE,
    );
}

pub fn open_sea(a: &mut Art) {
    let sky_colour = hex(0xff6858);
    sky(a, sky_colour);
    disc(a, sky_colour, (-10., 96.), 58., hex(0xffdc68));
    ground(a, &[44., 40., 45., 40., 44.], hex(0x2050b8));
    ground(a, &[24., 32., 22., 34., 26.], hex(0x142c84));
}

pub fn outback(a: &mut Art) {
    let blue = hex(0x20b0c0);
    sky(a, blue);
    disc(a, blue, (-36., 128.), 38., hex(0xfff0b8));
    a.mark(
        &[
            (94., 28.),
            (94., 28.),
            (-20., 28.),
            (-20., 28.),
            (4., 62.),
            (30., 70.),
            (94., 70.),
            (94., 70.),
        ],
        hex(0x8c3088),
    );
    ground(a, &[28., 32., 30., 34., 30.], hex(0xf0a030));
    ground(a, &[10., 14., 9., 12., 10.], hex(0xc86c28));
}

pub fn bamboo(a: &mut Art) {
    let jade = hex(0x109070);
    sky(a, jade);
    disc(a, jade, (0., 118.), 58., hex(0xf8e08c));
    for (x, wide) in [(-72., 11.), (-52., 6.), (64., 12.), (80., 7.)] {
        a.flat(
            &[
                (x - wide / 2., -5.),
                (x + wide / 2., -5.),
                (x + wide / 2., 190.),
                (x - wide / 2., 190.),
            ],
            hex(0x0c5c58),
        );
        for joint in [44., 92., 140.] {
            let y = joint + x * 0.2;
            a.flat(
                &[(x - 8., y), (x + 8., y), (x + 8., y + 3.), (x - 8., y + 3.)],
                hex(0x30b878),
            );
        }
    }
    ground(a, &[20., 24., 22., 25., 21.], hex(0x0c4054));
}

pub fn ice(a: &mut Art) {
    let pink = hex(0xf47898);
    sky(a, pink);
    disc(a, pink, (20., 116.), 54., hex(0xffe8a8));
    a.flat(
        &[
            (-90., 30.),
            (-90., 96.),
            (-66., 112.),
            (-46., 74.),
            (-34., 82.),
            (-12., 30.),
        ],
        hex(0x58b0e0),
    );
    a.flat(
        &[
            (-66., 112.),
            (-46., 74.),
            (-34., 82.),
            (-12., 30.),
            (-54., 30.),
        ],
        hex(0x3478c0),
    );
    a.flat(
        &[(40., 30.), (62., 80.), (90., 92.), (90., 30.)],
        hex(0x3478c0),
    );
    ground(a, &[30., 34., 28., 33., 30.], hex(0xd8f0ff));
    ground(a, &[8., 12., 10., 6., 9.], hex(0x98c8f0));
}

pub fn jungle(a: &mut Art) {
    let green = hex(0x0c7858);
    sky(a, green);
    disc(a, green, (-24., 116.), 52., hex(0xf4e468));
    let (dark, deep) = (hex(0x0c4c50), hex(0x0a3444));
    for (from, to) in [
        ((94., 190.), (10., 158.)),
        ((94., 176.), (34., 116.)),
        ((94., 10.), (40., 78.)),
        ((-94., -10.), (-40., 56.)),
    ] {
        leaf(a, from, to, 34., dark);
    }
    for (from, to) in [
        ((-94., 190.), (-44., 160.)),
        ((94., -10.), (22., 24.)),
        ((-94., 6.), (-66., 80.)),
    ] {
        leaf(a, from, to, 28., deep);
    }
}

pub fn lagoon(a: &mut Art) {
    let teal = hex(0x086c84);
    sky(a, teal);
    disc(a, teal, (8., 118.), 54., hex(0xffd860));
    ground(a, &[42., 42., 42.], hex(0x2c3c90));
    let light = hex(0x5c84d8);
    for (x, y, wide) in [
        (-50., 32., 22.),
        (40., 26., 26.),
        (-20., 16., 30.),
        (58., 10., 16.),
    ] {
        a.dot((x, y), (wide, 1.8), light);
    }
}

pub fn river(a: &mut Art) {
    let dusk = hex(0xf89c30);
    sky(a, dusk);
    disc(a, dusk, (-30., 130.), 40., hex(0xfff0a8));
    a.flat(&[(10., 44.), (50., 104.), (90., 44.)], hex(0xc84c48));
    a.flat(&[(50., 104.), (90., 44.), (62., 44.)], hex(0x942c54));
    ground(a, &[46., 48., 46.], hex(0x6c2468));
    ground(a, &[22., 24., 21., 24., 22.], hex(0x30205c));
}

pub fn beach(a: &mut Art) {
    let warm = hex(0xff7848);
    sky(a, warm);
    disc(a, warm, (34., 134.), 36., hex(0xffe880));
    ground(a, &[56., 56., 56.], hex(0x18a0a8));
    ground(a, &[30., 34., 28., 31., 34.], hex(0xffd488));
    ground(a, &[8., 12., 8., 13., 10.], hex(0xe8a060));
}

pub fn pond(a: &mut Art) {
    let plum = hex(0x7c2c98);
    sky(a, plum);
    disc(a, plum, (-28., 130.), 40., hex(0xffb8c0));
    ground(a, &[58., 58., 58.], hex(0x1c3c94));
    for (x, tall) in [(66., 146.), (77., 120.), (-74., 112.)] {
        a.stripe(&[(x, 20., 3.), (x + 2., tall, 2.)], hex(0x0c5c60));
        a.stripe(
            &[(x + 1., tall - 26., 8.), (x + 2., tall - 6., 8.)],
            hex(0x5c1c50),
        );
    }
    a.dot((0., 20.), (80., 17.), hex(0x18a878));
    a.dot((0., 23.), (74., 14.), hex(0x50d088));
}

/// Light falling into water.
pub fn deep(a: &mut Art, top: Color, bottom: Color) {
    sky(a, top);
    let beam = mix(top, WHITE, 0.2);
    for (x, wide) in [(-66., 22.), (-14., 30.), (44., 18.)] {
        a.flat(
            &[
                (x, 190.),
                (x + wide, 190.),
                (x + wide * 0.4 - 30., 20.),
                (x - 60., 20.),
            ],
            beam,
        );
    }
    ground(a, &[54., 38., 46., 36., 52.], mix(top, bottom, 0.6));
    ground(a, &[26., 18., 24., 16., 26.], bottom);
}

pub fn blue_water(a: &mut Art) {
    deep(a, hex(0x189cd8), hex(0x14307c));
}

pub fn dark_water(a: &mut Art) {
    deep(a, hex(0x2c2c9c), hex(0x141048));
    specks(
        a,
        &[
            (-68., 140., 3.),
            (70., 160., 2.4),
            (62., 52., 3.4),
            (-60., 44., 2.),
        ],
        hex(0x7c8cf0),
    );
}

/// Under trees at night, for whoever is awake then.
pub fn moonlight(a: &mut Art) {
    let night = hex(0x24309c);
    sky(a, night);
    disc(a, night, (18., 116.), 50., hex(0xffd890));
    ground(a, &[56., 66., 54., 64., 58.], hex(0x2c1c74));
    ground(a, &[26., 30., 24., 32., 26.], hex(0x146060));
    for (from, to) in [((94., 190.), (30., 164.)), ((-94., 190.), (-40., 156.))] {
        leaf(a, from, to, 32., hex(0x141454));
    }
}
