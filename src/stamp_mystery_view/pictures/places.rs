//! Places to see. Each is only its kind: a church, and not some particular famous church.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, leaf, sky, specks};
use crate::shared::ink::{hex, mix};

const SUN: Color = hex(0xffd860);
const STONE: Color = hex(0xe8b878);
const LIT: Color = hex(0xffc850);

/// A block with a lit front and a shaded side, from `x.0` to `x.1` and `y.0` to `y.1`.
pub fn block(a: &mut Art, x: (f32, f32), y: (f32, f32), colour: Color) {
    a.flat(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], colour);
    let side = x.0 + (x.1 - x.0) * 0.64;
    a.flat(
        &[(side, y.0), (x.1, y.0), (x.1, y.1), (side, y.1)],
        shaded(colour, 0.62),
    );
    let edge = ((x.1 - x.0) * 0.08).min(2.4);
    a.flat(
        &[(x.0, y.0), (x.0 + edge, y.0), (x.0 + edge, y.1), (x.0, y.1)],
        mix(colour, WHITE, 0.45),
    );
}

/// A pointed roof on a block, with its dark side.
fn roof(a: &mut Art, x: (f32, f32), foot: f32, top: f32, colour: Color) {
    let (middle, ridge) = ((x.0 + x.1) / 2.0, x.0 + (x.1 - x.0) * 0.64);
    a.flat(&[(x.0, foot), (x.1, foot), (middle, top)], colour);
    a.flat(
        &[(ridge, foot), (x.1, foot), (middle, top)],
        shaded(colour, 0.65),
    );
}

/// A window or a door with a round top.
pub fn arch(a: &mut Art, x: f32, foot: f32, wide: f32, tall: f32, colour: Color) {
    let half = wide / 2.0;
    a.mark(
        &[
            (x - half, foot),
            (x - half, foot),
            (x + half, foot),
            (x + half, foot),
            (x + half, foot + tall - half),
            (x, foot + tall),
            (x - half, foot + tall - half),
        ],
        colour,
    );
}

/// Battlements along the top of a wall.
fn teeth(a: &mut Art, x: (f32, f32), y: f32, count: usize, colour: Color) {
    let step = (x.1 - x.0) / (count * 2 - 1) as f32;
    for k in 0..count {
        let left = x.0 + step * 2.0 * k as f32;
        let colour = if left - x.0 > (x.1 - x.0) * 0.6 {
            shaded(colour, 0.62)
        } else {
            colour
        };
        a.flat(
            &[
                (left, y - 0.5),
                (left + step, y - 0.5),
                (left + step, y + 8.),
                (left, y + 8.),
            ],
            colour,
        );
    }
}

/// Water up to this height, with light on it.
pub fn water(a: &mut Art, top: f32, colour: Color) {
    a.flat(&[(-90., -5.), (90., -5.), (90., top), (-90., top)], colour);
    let light = mix(colour, WHITE, 0.4);
    for (x, share, wide) in [
        (-50., 0.8, 20.),
        (30., 0.66, 26.),
        (-14., 0.42, 30.),
        (58., 0.28, 18.),
        (-60., 0.16, 16.),
    ] {
        a.dot((x, top * share), (wide, 1.7), light);
    }
}

fn dome(a: &mut Art, at: (f32, f32), wide: f32, tall: f32, colour: Color) {
    let (x, y) = at;
    a.within((x, y), 0., Vec2::ONE, |a| {
        a.whole(
            &[
                (0., tall),
                (0., tall),
                (wide * 0.2, tall * 0.8),
                (wide * 0.55, tall * 0.42),
                (wide * 0.5, 0.),
                (wide * 0.5, 0.),
                (0., 0.),
            ],
            colour,
        );
    });
}

fn cloud(a: &mut Art, at: (f32, f32), size: f32) {
    a.within(at, 0., Vec2::splat(size), |a| {
        a.mark(
            &[
                (-30., 0.),
                (-30., 0.),
                (-22., 12.),
                (-6., 20.),
                (12., 14.),
                (30., 0.),
                (30., 0.),
            ],
            hex(0xfff0e8),
        );
    });
}

fn pine(a: &mut Art, x: f32, foot: f32, tall: f32, colour: Color) {
    for k in 0..3 {
        let share = k as f32 / 3.0;
        let (low, wide) = (
            foot + tall * share * 0.8,
            tall * 0.24 * (1.0 - share * 0.55),
        );
        roof(a, (x - wide, x + wide), low, low + tall * 0.46, colour);
    }
}

pub fn peak(a: &mut Art, x: (f32, f32), foot: f32, top: (f32, f32), colour: Color, snow: bool) {
    a.flat(&[(x.0, foot), (x.1, foot), top], colour);
    let knee = (top.0 + (x.1 - x.0) * 0.06, foot + (top.1 - foot) * 0.52);
    a.flat(
        &[top, knee, (top.0 - (x.1 - x.0) * 0.05, foot), (x.1, foot)],
        shaded(colour, 0.7),
    );
    if snow {
        let on = |side: f32, share: f32| {
            (
                top.0 + (side - top.0) * share,
                top.1 + (foot - top.1) * share,
            )
        };
        let (left, right) = (on(x.0, 0.3), on(x.1, 0.27));
        a.flat(
            &[
                top,
                left,
                (top.0 - (top.0 - left.0) * 0.4, left.1 + 7.),
                (top.0, left.1 - 6.),
                (top.0 + (right.0 - top.0) * 0.5, right.1 + 8.),
                right,
            ],
            WHITE,
        );
        a.flat(
            &[
                top,
                (top.0, left.1 - 6.),
                (top.0 + (right.0 - top.0) * 0.5, right.1 + 8.),
                right,
            ],
            hex(0xa8b4f0),
        );
    }
}

pub fn beach(a: &mut Art) {
    let blue = hex(0x18a8c8);
    sky(a, blue);
    disc(a, blue, (-34., 136.), 28., hex(0xfff0a0));
    water(a, 78., hex(0x1464b0));
    ground(a, &[20., 34., 52., 60., 74.], hex(0xffd888));
    ground(a, &[2., 10., 26., 34., 44.], hex(0xf0a860));
    a.line(
        &[(-86., 24.), (-44., 38.), (0., 56.), (46., 64.), (86., 78.)],
        5.,
        WHITE,
    );
    a.turned((34., 34.), -0.16, |a| {
        a.limb(&[(0., -8., 4.), (0., 88., 4.)], hex(0xfff0d8));
        for (k, side) in [-1.0_f32, -0.5, 0., 0.5].into_iter().enumerate() {
            let colour = [hex(0xe8283c), WHITE][k % 2];
            a.flat(
                &[
                    (0., 98.),
                    (side * 52., 62. + 8. * (1.0 - side.abs())),
                    ((side + 0.5) * 52., 62. + 8. * (1.0 - (side + 0.5).abs())),
                ],
                colour,
            );
        }
    });
    a.ball((-26., 18.), (13., 13.), hex(0xff6838));
    a.line(&[(-36., 22.), (-26., 16.), (-15., 24.)], 3., WHITE);
}

pub fn bridge(a: &mut Art) {
    let dusk = hex(0xf0603c);
    sky(a, dusk);
    disc(a, dusk, (24., 112.), 40., SUN);
    ground(a, &[66., 80., 74., 70., 84.], hex(0x7c2870));
    water(a, 48., hex(0x1c3c9c));
    let stone = hex(0xffcc8c);
    a.flat(
        &[
            (-90., 30.),
            (-90., 88.),
            (-40., 98.),
            (0., 101.),
            (40., 98.),
            (90., 88.),
            (90., 30.),
        ],
        stone,
    );
    a.flat(
        &[(0., 86.), (90., 76.), (90., 30.), (0., 30.)],
        shaded(stone, 0.55),
    );
    for (x, wide, tall) in [(-52., 40., 40.), (0., 50., 52.), (52., 40., 40.)] {
        arch(a, x, 26., wide, tall, hex(0x4c2068));
        arch(a, x - 3., 26., wide - 8., tall - 5., hex(0x2848a8));
    }
    a.flat(
        &[(-90., -5.), (90., -5.), (90., 30.), (-90., 30.)],
        hex(0x1c3c9c),
    );
    for (x, y, wide) in [
        (-46., 22., 24.),
        (20., 16., 30.),
        (-10., 7., 24.),
        (62., 8., 14.),
    ] {
        a.dot((x, y), (wide, 1.8), hex(0xffb878));
    }
    a.line(
        &[
            (-88., 90.),
            (-40., 100.),
            (0., 103.),
            (40., 100.),
            (88., 90.),
        ],
        5.,
        WHITE,
    );
}

pub fn canal(a: &mut Art) {
    let blue = hex(0x28a0b8);
    sky(a, blue);
    disc(a, blue, (40., 146.), 22., hex(0xfff0a0));
    ground(a, &[70., 92., 80., 88., 74.], hex(0x0c7058));
    a.flat(
        &[(-90., -5.), (90., -5.), (44., 72.), (-44., 72.)],
        hex(0x1c60b8),
    );
    a.flat(
        &[(-90., -5.), (-90., 72.), (-44., 72.), (-74., -5.)],
        hex(0xe8c088),
    );
    a.flat(
        &[(90., -5.), (90., 72.), (44., 72.), (74., -5.)],
        hex(0xa87098),
    );
    // The gates of a lock, and a ship with boxes of every colour.
    a.cut(
        &[(-38., 18.), (38., 18.), (48., 58.), (-48., 58.)],
        hex(0xc02840),
    );
    block(a, (-36., 36.), (56., 74.), hex(0x3c4c9c));
    for (k, colour) in [
        hex(0xffb030),
        hex(0x20a878),
        hex(0xf05030),
        hex(0x38a0e8),
        hex(0xffd860),
        hex(0xe04088),
        hex(0x30b0a0),
        hex(0xff8c30),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = (-34. + 17.2 * (k % 4) as f32, 74. + 13. * (k / 4) as f32);
        block(a, (x, x + 16.), (y, y + 12.), colour);
    }
    block(a, (-16., 16.), (100., 126.), WHITE);
    a.flat(
        &[(-12., 112.), (12., 112.), (12., 119.), (-12., 119.)],
        hex(0x28387c),
    );
    a.dot((0., 12.), (46., 2.), hex(0x8cc8f0));
}

pub fn castle(a: &mut Art) {
    let night = hex(0x442894);
    sky(a, night);
    disc(a, night, (26., 122.), 46., hex(0xffd888));
    ground(a, &[24., 40., 52., 44., 26.], hex(0x186c60));
    let stone = hex(0xf0c8a8);
    block(a, (-62., -34.), (30., 106.), stone);
    block(a, (34., 62.), (30., 100.), stone);
    block(a, (-14., 18.), (40., 132.), stone);
    block(a, (-46., 46.), (30., 78.), hex(0xd89c88));
    teeth(a, (-46., 46.), 78., 8, hex(0xd89c88));
    for (x, foot, top) in [
        ((-68., -28.), 106., 146.),
        ((28., 68.), 100., 138.),
        ((-20., 24.), 132., 176.),
    ] {
        roof(a, x, foot, top, hex(0xe03850));
    }
    a.flat(&[(2., 174.), (2., 184.), (18., 179.)], SUN);
    arch(a, 0., 30., 24., 32., hex(0x3c1c58));
    for (x, y) in [(-49., 84.), (47., 78.), (2., 108.), (-30., 56.), (30., 56.)] {
        arch(a, x, y, 7., 13., LIT);
    }
    ground(a, &[10., 22., 32., 24., 12.], hex(0x0c4450));
    pine(a, -74., 14., 40., hex(0x0c3048));
    pine(a, 74., 12., 46., hex(0x0c3048));
}

pub fn cave(a: &mut Art) {
    sky(a, hex(0x2c1c5c));
    let glow = hex(0xffa838);
    disc(a, hex(0x2c1c5c), (4., 76.), 54., glow);
    a.dot((4., 70.), (36., 40.), hex(0xffe490));
    let (rock, dark) = (hex(0x8c3c70), hex(0x54205c));
    a.flat(
        &[
            (-90., 190.),
            (90., 190.),
            (90., 128.),
            (66., 140.),
            (54., 104.),
            (42., 138.),
            (24., 130.),
            (12., 96.),
            (2., 134.),
            (-18., 126.),
            (-30., 88.),
            (-42., 130.),
            (-62., 116.),
            (-90., 126.),
        ],
        rock,
    );
    a.flat(
        &[
            (-90., 190.),
            (90., 190.),
            (90., 150.),
            (40., 160.),
            (-10., 150.),
            (-60., 158.),
            (-90., 146.),
        ],
        dark,
    );
    ground(a, &[34., 24., 26., 22., 36.], rock);
    for (x, top) in [(-60., 78.), (-40., 52.), (40., 62.), (62., 86.)] {
        roof(a, (x - 12., x + 12.), 18., top, hex(0xb84c78));
    }
    ground(a, &[14., 18., 12., 16., 14.], dark);
    a.dot((2., 24.), (28., 5.), hex(0x38b0d8));
}

pub fn church(a: &mut Art) {
    let blue = hex(0x1c68b8);
    sky(a, blue);
    disc(a, blue, (-38., 132.), 30., hex(0xffe890));
    ground(a, &[44., 56., 48., 60., 50.], hex(0x189068));
    let wall = hex(0xfff0dc);
    block(a, (-20., 64.), (24., 74.), wall);
    a.flat(
        &[(-20., 74.), (72., 74.), (58., 104.), (-20., 104.)],
        hex(0xd84838),
    );
    a.flat(
        &[(36., 74.), (72., 74.), (58., 104.), (40., 104.)],
        hex(0x942c4c),
    );
    block(a, (-52., -16.), (24., 116.), wall);
    roof(a, (-58., -10.), 116., 166., hex(0xd84838));
    a.line(&[(-34., 164.), (-34., 184.)], 3., SUN);
    a.line(&[(-41., 177.), (-27., 177.)], 3., SUN);
    arch(a, -34., 24., 17., 32., hex(0x7c3428));
    arch(a, -34., 84., 13., 22., hex(0x28387c));
    for x in [0., 24., 48.] {
        arch(a, x, 38., 11., 26., hex(0x2c50a8));
        arch(a, x, 40., 6., 20., LIT);
    }
    ground(a, &[16., 26., 20., 26., 18.], hex(0x0c5c58));
    pine(a, 78., 16., 52., hex(0x0c4450));
}

pub fn city(a: &mut Art) {
    let dusk = hex(0x5c2490);
    sky(a, dusk);
    disc(a, dusk, (-10., 92.), 58., hex(0xff8848));
    let far = hex(0x8c3090);
    for (x, wide, top) in [
        (-80., 22., 96.),
        (-50., 18., 122.),
        (-22., 20., 104.),
        (8., 16., 134.),
        (36., 22., 112.),
        (68., 20., 126.),
    ] {
        block(a, (x - wide / 2., x + wide / 2.), (20., top), far);
    }
    let near = [hex(0x20a0a8), hex(0xe83c50), hex(0xffa838), hex(0x3868d8)];
    for (k, (left, right, top)) in [
        (-88., -56., 72.),
        (-52., -24., 94.),
        (-20., 14., 64.),
        (18., 44., 100.),
        (48., 88., 78.),
    ]
    .into_iter()
    .enumerate()
    {
        block(a, (left, right), (14., top), near[k % 4]);
        let wide = right - left;
        for row in 0..((top - 34.) / 14.) as usize {
            for column in 0..3 {
                if (row * 3 + column + k) % 4 == 0 {
                    continue;
                }
                let (x, y) = (
                    left + wide * (0.16 + 0.26 * column as f32),
                    26. + 14. * row as f32,
                );
                a.flat(
                    &[(x, y), (x + 5., y), (x + 5., y + 8.), (x, y + 8.)],
                    hex(0xffe890),
                );
            }
        }
    }
    a.line(&[(31., 100.), (31., 122.)], 2.4, WHITE);
    ground(a, &[14., 16., 15., 17., 14.], hex(0x241058));
}

pub fn desert(a: &mut Art) {
    let hot = hex(0xff8030);
    sky(a, hot);
    disc(a, hot, (-22., 128.), 34., hex(0xfff0a0));
    for (points, colour) in [
        (
            [(-90., 62.), (-40., 90.), (30., 58.), (90., 82.)],
            hex(0xd84838),
        ),
        (
            [(-90., 30.), (-20., 46.), (40., 92.), (90., 46.)],
            hex(0xf8a840),
        ),
        (
            [(-90., 40.), (-46., 60.), (10., 22.), (90., 18.)],
            hex(0xffc860),
        ),
    ] {
        let mut dune = points.to_vec();
        dune.extend([(90., -5.), (-90., -5.)]);
        a.flat(&dune, colour);
    }
    // The steep sides are in shadow.
    a.flat(
        &[(40., 92.), (90., 46.), (90., 18.), (44., 20.), (56., 54.)],
        hex(0xa83050),
    );
    a.flat(
        &[
            (-46., 60.),
            (10., 22.),
            (40., 20.),
            (30., -5.),
            (-26., -5.),
            (-34., 30.),
        ],
        hex(0xc85038),
    );
    for (x, y) in [(-70., 22.), (-58., 14.), (56., 8.)] {
        a.line(
            &[(x - 10., y), (x, y + 3.), (x + 12., y)],
            2.4,
            hex(0xffe8a0),
        );
    }
}

pub fn fjord(a: &mut Art) {
    let blue = hex(0x4090d8);
    sky(a, blue);
    disc(a, blue, (4., 128.), 26., hex(0xfff0b0));
    peak(a, (-40., 60.), 60., (10., 116.), hex(0x7c78c8), true);
    water(a, 62., hex(0x0c5c90));
    a.flat(
        &[
            (-90., 40.),
            (-90., 176.),
            (-68., 164.),
            (-54., 120.),
            (-34., 96.),
            (-14., 48.),
        ],
        hex(0x188070),
    );
    a.flat(
        &[
            (-68., 164.),
            (-54., 120.),
            (-34., 96.),
            (-14., 48.),
            (-52., 44.),
        ],
        hex(0x145068),
    );
    a.flat(
        &[
            (90., 40.),
            (90., 170.),
            (70., 156.),
            (52., 108.),
            (36., 92.),
            (18., 46.),
        ],
        hex(0x20947c),
    );
    a.flat(
        &[(90., 40.), (90., 170.), (70., 156.), (64., 90.), (44., 44.)],
        hex(0x0c4c60),
    );
    a.flat(
        &[(-90., 176.), (-68., 164.), (-74., 142.), (-90., 150.)],
        WHITE,
    );
    a.flat(
        &[(90., 170.), (70., 156.), (76., 138.), (90., 142.)],
        hex(0xc8d8f8),
    );
    a.line(&[(60., 126.), (56., 90.), (52., 50.)], 3., hex(0xd8f4ff));
    boat(a, (-4., 26.), 0.7);
}

/// A small boat with a red hull and a white sail.
fn boat(a: &mut Art, at: (f32, f32), size: f32) {
    a.within(at, 0., Vec2::splat(size), |a| {
        a.cut(
            &[(-30., 14.), (32., 14.), (20., -4.), (-20., -4.)],
            hex(0xe02c40),
        );
        a.line(&[(0., 14.), (0., 74.)], 3.4, hex(0x5c2434));
        a.flat(&[(4., 18.), (4., 72.), (34., 20.)], WHITE);
        a.flat(&[(-4., 20.), (-4., 62.), (-24., 20.)], hex(0xc8c0e8));
    });
}

pub fn forest(a: &mut Art) {
    let green = hex(0x0c8068);
    sky(a, green);
    disc(a, green, (4., 118.), 44., hex(0xfff080));
    let (mid, dark) = (hex(0x0c6458), hex(0x0a3c4c));
    for (x, top) in [
        (-70., 128.),
        (-30., 146.),
        (14., 132.),
        (52., 150.),
        (80., 130.),
    ] {
        a.limb(&[(x, 0., 8.), (x, top - 20., 5.)], mid);
        a.ball((x, top), (26., 17.), hex(0x189860));
        a.ball((x + 9., top - 16.), (22., 13.), mid);
    }
    for (x, bend) in [(-54., -8.), (60., 8.)] {
        a.limb(
            &[
                (x, -4., 24.),
                (x + bend, 80., 13.),
                (x + bend * 2., 184., 17.),
            ],
            hex(0x6c3440),
        );
    }
    for (from, to) in [
        ((-90., 0.), (-16., 40.)),
        ((-40., -8.), (6., 52.)),
        ((90., 0.), (20., 44.)),
        ((46., -8.), (4., 34.)),
        ((-94., 184.), (-26., 156.)),
        ((94., 184.), (30., 150.)),
    ] {
        leaf(a, from, to, 32., dark);
    }
    leaf(a, (-90., 20.), (-40., 62.), 24., hex(0x28b068));
    leaf(a, (90., 20.), (44., 66.), 24., hex(0x28b068));
}

pub fn fort(a: &mut Art) {
    let teal = hex(0x0c7c90);
    sky(a, teal);
    disc(a, teal, (34., 134.), 30., hex(0xffe48c));
    ground(a, &[30., 50., 66., 56., 34.], hex(0x187060));
    let stone = hex(0xe89c60);
    block(a, (-46., 46.), (50., 106.), hex(0xc87850));
    teeth(a, (-46., 46.), 106., 7, hex(0xc87850));
    for x in [-60., 60.] {
        a.cut(
            &[
                (x - 24., 34.),
                (x + 24., 34.),
                (x + 18., 118.),
                (x - 18., 118.),
            ],
            stone,
        );
        teeth(a, (x - 19., x + 19.), 118., 4, stone);
        arch(a, x - 4., 82., 8., 16., hex(0x4c1c48));
    }
    arch(a, 0., 50., 30., 38., hex(0x3c1848));
    for x in [-9., -3., 3., 9.] {
        a.line(&[(x, 50.), (x, 82.)], 1.8, hex(0xb06838));
    }
    a.line(&[(0., 106.), (0., 158.)], 3., WHITE);
    a.flat(&[(1., 157.), (34., 148.), (1., 136.)], hex(0xe02c40));
    ground(a, &[14., 30., 40., 30., 16.], hex(0x0c4850));
    for (x, y) in [(-26., 26.), (24., 24.)] {
        a.limb(&[(x - 13., y, 11.), (x + 13., y + 8., 9.)], INK);
        a.ball((x - 10., y - 4.), (7., 7.), hex(0x9c4c30));
    }
}

pub fn geyser(a: &mut Art) {
    let blue = hex(0x2458b0);
    sky(a, blue);
    disc(a, blue, (46., 134.), 24., hex(0xffd890));
    peak(a, (-100., -10.), 40., (-58., 92.), hex(0x5c4ca8), true);
    peak(a, (10., 110.), 40., (66., 84.), hex(0x6c58b8), true);
    ground(a, &[40., 46., 42., 46., 40.], hex(0xc86848));
    a.blob(
        &[
            (-13., 26.),
            (-10., 80.),
            (-20., 100.),
            (-24., 122.),
            (-14., 138.),
            (-16., 156.),
            (-2., 178.),
            (8., 160.),
            (18., 148.),
            (15., 130.),
            (25., 114.),
            (18., 96.),
            (10., 80.),
            (13., 26.),
        ],
        hex(0xe8f8ff),
    );
    a.stripe(&[(-4., 30., 7.), (-3., 90., 9.), (-7., 150., 7.)], WHITE);
    ground(a, &[18., 22., 26., 22., 18.], hex(0x8c3c50));
    a.ball((0., 26.), (44., 9.), hex(0xf0a858));
    a.dot((0., 27.), (32., 5.5), hex(0x30b8d0));
    specks(
        a,
        &[
            (-50., 110., 3.),
            (48., 116., 3.4),
            (-46., 82., 2.4),
            (42., 88., 2.4),
        ],
        WHITE,
    );
}

pub fn glacier(a: &mut Art) {
    let dusk = hex(0x5c3cb0);
    sky(a, dusk);
    disc(a, dusk, (-32., 144.), 24., hex(0xffc8b0));
    peak(a, (-100., 0.), 90., (-52., 160.), hex(0x4c58b0), true);
    peak(a, (-10., 104.), 90., (50., 172.), hex(0x5468c0), true);
    water(a, 40., hex(0x0c5c98));
    let ice = hex(0x9ce0f8);
    a.flat(
        &[
            (-90., 28.),
            (90., 28.),
            (90., 92.),
            (56., 106.),
            (0., 112.),
            (-50., 104.),
            (-90., 96.),
        ],
        hex(0xe8f8ff),
    );
    for (k, left) in [-90., -62., -36., -4., 24., 54.].into_iter().enumerate() {
        let right = left + 32.;
        let top = 84. - 6. * (k % 3) as f32;
        a.flat(
            &[
                (left, 28.),
                (right, 28.),
                (right - 4., top),
                (left + 5., top + 5.),
            ],
            ice,
        );
        a.flat(
            &[
                (left + 20., 28.),
                (right, 28.),
                (right - 4., top),
                (left + 18., top + 2.),
            ],
            hex(0x3c9cd8),
        );
    }
    for (x, y, s) in [(-46., 16., 1.), (30., 12., 1.3)] {
        a.cut(
            &[
                (x - 13. * s, y),
                (x + 14. * s, y),
                (x + 5. * s, y + 15. * s),
                (x - 6. * s, y + 12. * s),
            ],
            WHITE,
        );
    }
}

pub fn harbour(a: &mut Art) {
    let gold = hex(0xffa038);
    sky(a, gold);
    disc(a, gold, (-26., 118.), 34., hex(0xfff0a8));
    ground(a, &[84., 96., 78., 90., 100.], hex(0x9c3468));
    for (k, x) in [-78., -46., -14., 54.].into_iter().enumerate() {
        let wall = [hex(0xfff0dc), hex(0xf07858), hex(0x38b0b0), hex(0xfff0dc)][k];
        block(a, (x - 15., x + 15.), (50., 80.), wall);
        roof(a, (x - 19., x + 19.), 80., 98., hex(0xc02c48));
        arch(a, x - 4., 58., 8., 13., hex(0x2c3c7c));
    }
    water(a, 54., hex(0x146ca8));
    a.cut(
        &[(-90., 40.), (-10., 40.), (-10., 50.), (-90., 50.)],
        hex(0x7c4030),
    );
    for x in [-74., -46., -18.] {
        a.limb(&[(x, 20., 6.), (x, 46., 6.)], hex(0x5c2434));
    }
    a.within((36., 24.), 0., Vec2::splat(1.35), |a| {
        a.cut(
            &[(-34., 14.), (36., 16.), (24., -6.), (-24., -6.)],
            hex(0x2c4cb8),
        );
        a.flat(&[(-33., 11.), (35., 13.), (34., 8.), (-31., 7.)], WHITE);
        a.line(&[(-2., 14.), (-2., 88.)], 3., hex(0x5c2434));
        a.flat(&[(2., 20.), (2., 84.), (32., 22.)], WHITE);
        a.flat(&[(-6., 22.), (-6., 70.), (-28., 22.)], hex(0xf8c8b0));
    });
}

pub fn hills(a: &mut Art) {
    let rose = hex(0xf0688c);
    sky(a, rose);
    disc(a, rose, (-36., 140.), 28., hex(0xfff0b0));
    for (x, y, wide, tall, colour) in [
        (-58., 50., 60., 64., hex(0x8c5cb0)),
        (8., 50., 58., 78., hex(0x7c4ca8)),
        (66., 50., 56., 60., hex(0x8c5cb0)),
        (-30., 26., 66., 66., hex(0x28a070)),
        (44., 26., 68., 72., hex(0x209068)),
        (-78., 2., 70., 62., hex(0x58c068)),
        (2., -6., 76., 60., hex(0x48b460)),
        (80., -4., 66., 64., hex(0x38a058)),
    ] {
        a.blob(
            &[
                (x - wide * 0.6, y - 6.),
                (x - wide * 0.4, y + tall * 0.55),
                (x, y + tall),
                (x + wide * 0.4, y + tall * 0.55),
                (x + wide * 0.6, y - 6.),
            ],
            colour,
        );
    }
}

pub fn island(a: &mut Art) {
    let blue = hex(0x28b0d8);
    sky(a, blue);
    disc(a, blue, (-34., 138.), 28., hex(0xfff0a0));
    cloud(a, (52., 128.), 0.8);
    water(a, 78., hex(0x1468b8));
    a.dot((4., 40.), (76., 24.), hex(0x30c0c8));
    a.ball((4., 46.), (60., 17.), hex(0xffdc90));
    a.blob(
        &[
            (-38., 50.),
            (-22., 78.),
            (4., 88.),
            (34., 74.),
            (48., 50.),
            (4., 42.),
        ],
        hex(0x20945c),
    );
    for (foot, top, lean) in [((-10., 66.), 130., -10.), ((16., 64.), 118., 14.)] {
        let (x, y): (f32, f32) = foot;
        a.limb(&[(x, y, 6.), (x + lean, top, 4.)], hex(0x9c5030));
        for (dx, dy) in [
            (-34., -10.),
            (-24., 14.),
            (6., 24.),
            (30., 12.),
            (34., -12.),
        ] {
            leaf(
                a,
                (x + lean, top),
                (x + lean + dx, top + dy),
                11.,
                hex(0x107050),
            );
        }
    }
    a.line(
        &[(-56., 38.), (-20., 28.), (30., 28.), (64., 38.)],
        3.,
        WHITE,
    );
}

pub fn lake(a: &mut Art) {
    let warm = hex(0xff8c5c);
    sky(a, warm);
    disc(a, warm, (-10., 118.), 34., hex(0xffe898));
    peak(a, (-110., 20.), 76., (-52., 142.), hex(0x7c48a8), true);
    peak(a, (0., 116.), 76., (58., 152.), hex(0x6c3ca0), true);
    ground(a, &[84., 78., 74., 80., 88.], hex(0x146c68));
    a.dot((0., 42.), (86., 33.), hex(0x1c54b0));
    a.dot((-6., 47.), (74., 25.), hex(0x3888d8));
    // What is above, upside down.
    a.flat(&[(-60., 66.), (-34., 42.), (-12., 68.)], hex(0x6460c0));
    a.dot((4., 44.), (16., 5.), hex(0xffe0a0));
    a.dot((6., 34.), (24., 2.4), hex(0xffe0a0));
    ground(a, &[24., 12., 5., 9., 22.], hex(0x0c4c50));
    for (x, tall) in [(-76., 66.), (-58., 46.), (62., 52.), (80., 72.)] {
        pine(a, x, 12., tall, hex(0x0c4450));
    }
}

pub fn monument(a: &mut Art) {
    let blue = hex(0x2060c0);
    sky(a, blue);
    disc(a, blue, (0., 128.), 46., hex(0xffdc70));
    ground(a, &[42., 52., 46., 54., 44.], hex(0x7c3890));
    ground(a, &[20., 26., 24., 26., 20.], hex(0x188068));
    for (half, low, high) in [(50., 18., 28.), (38., 28., 38.)] {
        block(a, (-half, half), (low, high), STONE);
    }
    a.cut(&[(-25., 38.), (25., 38.), (17., 122.), (-17., 122.)], STONE);
    a.flat(
        &[(7., 38.), (25., 38.), (17., 122.), (5., 122.)],
        shaded(STONE, 0.62),
    );
    a.ball((0., 143.), (22., 22.), hex(0x28a0e0));
    a.mark(
        &[
            (-16., 150.),
            (-6., 160.),
            (3., 154.),
            (-2., 144.),
            (-5., 134.),
            (-12., 142.),
        ],
        hex(0x38c070),
    );
    a.mark(
        &[(8., 148.), (17., 146.), (13., 132.), (6., 128.)],
        hex(0x38c070),
    );
    arch(a, -2., 38., 13., 26., hex(0x5c2450));
}

pub fn mosque(a: &mut Art) {
    let night = hex(0x142c80);
    sky(a, night);
    disc(a, night, (0., 118.), 54., hex(0x38b0c0));
    specks(
        a,
        &[(-70., 160., 1.8), (64., 168., 2.), (-52., 176., 1.5)],
        WHITE,
    );
    let wall = hex(0xfff0d0);
    for x in [-68., 68.] {
        block(a, (x - 7., x + 7.), (20., 134.), wall);
        block(a, (x - 10., x + 10.), (108., 113.), hex(0xffc040));
        dome(a, (x, 134.), 15., 22., hex(0xffc040));
    }
    block(a, (-50., 50.), (20., 74.), wall);
    dome(a, (0., 74.), 66., 68., hex(0xffc040));
    a.line(&[(0., 138.), (0., 156.)], 2.6, hex(0xffc040));
    a.dot((0., 163.), (7., 7.), hex(0xffe080));
    a.dot((3., 165.), (5.6, 5.6), night);
    for x in [-34., 34.] {
        dome(a, (x, 74.), 24., 24., hex(0x28a8b0));
    }
    arch(a, 0., 20., 26., 42., hex(0x1c6c90));
    for x in [-34., 34.] {
        arch(a, x, 20., 15., 32., hex(0x2850a0));
    }
    ground(a, &[16., 20., 18., 20., 16.], hex(0x0c1c58));
}

pub fn mountain(a: &mut Art) {
    let dawn = hex(0xf07048);
    sky(a, dawn);
    disc(a, dawn, (-38., 126.), 28., hex(0xffe8a0));
    peak(a, (-120., 0.), 30., (-62., 116.), hex(0xa04888), true);
    peak(a, (10., 130.), 30., (70., 128.), hex(0x8c3c88), true);
    peak(a, (-72., 84.), 20., (6., 170.), hex(0x4c50b8), true);
    ground(a, &[24., 34., 26., 36., 28.], hex(0x146c68));
    ground(a, &[8., 16., 12., 18., 10.], hex(0x0c4454));
    for (x, tall) in [(-70., 44.), (-48., 32.), (56., 38.), (76., 50.)] {
        pine(a, x, 8., tall, hex(0x0c3850));
    }
}

pub fn palace(a: &mut Art) {
    let rose = hex(0xd83c70);
    sky(a, rose);
    disc(a, rose, (0., 118.), 50., hex(0xffd878));
    let wall = hex(0xffe8b8);
    block(a, (-80., 80.), (36., 86.), wall);
    for x in [-66., 66.] {
        block(a, (x - 16., x + 16.), (36., 100.), wall);
        dome(a, (x, 100.), 32., 26., hex(0x20909c));
    }
    block(a, (-24., 24.), (36., 106.), hex(0xfff4d8));
    a.flat(&[(-28., 106.), (28., 106.), (0., 128.)], hex(0x20909c));
    a.line(&[(0., 126.), (0., 154.)], 2.6, WHITE);
    a.flat(&[(1., 153.), (24., 146.), (1., 138.)], hex(0x3048b8));
    arch(a, 0., 36., 18., 34., hex(0x5c2468));
    arch(a, 0., 82., 11., 17., hex(0x28589c));
    for x in [-72., -60., -40., 40., 60., 72.] {
        arch(a, x, 42., 8., 17., hex(0x28589c));
        arch(a, x, 66., 8., 14., hex(0x28589c));
    }
    ground(a, &[36., 36., 36.], hex(0x189068));
    a.flat(
        &[(-9., 36.), (9., 36.), (28., -5.), (-28., -5.)],
        hex(0xffc878),
    );
    for x in [-62., -40., 40., 62.] {
        a.ball((x, 26.), (12., 13.), hex(0x0c6858));
    }
}

pub fn pyramid(a: &mut Art) {
    let hot = hex(0xf0502c);
    sky(a, hot);
    disc(a, hot, (40., 128.), 34., hex(0xffe080));
    ground(a, &[44., 48., 42., 46., 44.], hex(0xffa840));
    for (x, wide, top) in [(-52., 62., 86.), (4., 104., 142.)] {
        a.flat(
            &[(x - wide / 2., 38.), (x + wide / 2., 38.), (x, top)],
            hex(0xffd068),
        );
        a.flat(
            &[(x + wide * 0.12, 32.), (x + wide / 2., 38.), (x, top)],
            hex(0x9c3454),
        );
        for share in [0.3, 0.55, 0.78] {
            let y = 36. + (top - 36.) * share;
            let half = wide / 2. * (1.0 - share);
            a.line(
                &[
                    (x - half, y + 1.),
                    (x + wide * 0.12 * (1.0 - share), y - 2.),
                ],
                1.8,
                hex(0xd88c3c),
            );
        }
    }
    ground(a, &[22., 28., 20., 26., 24.], hex(0xd86c38));
    ground(a, &[6., 10., 14., 8., 4.], hex(0x8c2c4c));
}

/// With a stair up the middle.
pub fn stepped_pyramid(a: &mut Art) {
    let green = hex(0x18987c);
    sky(a, green);
    disc(a, green, (-36., 134.), 30., hex(0xfff098));
    ground(a, &[70., 84., 72., 80., 74.], hex(0x0c6858));
    let stone = hex(0xf0c088);
    for k in 0..5 {
        let (half, y) = (74. - 12. * k as f32, 26. + 19. * k as f32);
        a.flat(
            &[
                (-half, y),
                (half, y),
                (half - 5., y + 19.),
                (5. - half, y + 19.),
            ],
            stone,
        );
        a.flat(
            &[
                (half * 0.4, y),
                (half, y),
                (half - 5., y + 19.),
                (half * 0.4, y + 19.),
            ],
            shaded(stone, 0.6),
        );
        a.flat(
            &[
                (5. - half, y + 17.),
                (half - 5., y + 17.),
                (half - 5., y + 19.),
                (5. - half, y + 19.),
            ],
            hex(0xfff0c8),
        );
    }
    block(a, (-17., 17.), (121., 143.), stone);
    a.flat(
        &[(-21., 143.), (21., 143.), (15., 154.), (-15., 154.)],
        hex(0xd85c48),
    );
    arch(a, 0., 121., 10., 16., hex(0x4c1c48));
    a.flat(
        &[(-15., 26.), (15., 26.), (9., 121.), (-9., 121.)],
        hex(0xd89460),
    );
    for k in 0..12 {
        let y = 32. + 7.4 * k as f32;
        a.line(
            &[(-14. + 0.4 * k as f32, y), (14. - 0.4 * k as f32, y)],
            2.,
            hex(0x8c4850),
        );
    }
    ground(a, &[24., 28., 24., 28., 24.], hex(0x0c5454));
    leaf(a, (-90., 0.), (-46., 44.), 26., hex(0x28a868));
    leaf(a, (90., 0.), (48., 42.), 26., hex(0x28a868));
}

pub fn reef(a: &mut Art) {
    let sea = hex(0x1090c8);
    sky(a, sea);
    for (x, wide) in [(-60., 24.), (-6., 30.), (46., 20.)] {
        a.flat(
            &[
                (x, 190.),
                (x + wide, 190.),
                (x + wide * 0.4 - 26., 30.),
                (x - 52., 30.),
            ],
            hex(0x30b0dc),
        );
    }
    ground(a, &[46., 34., 40., 32., 50.], hex(0x1458a0));
    ground(a, &[20., 14., 20., 14., 24.], hex(0x142c70));
    for (x, tall, colour) in [
        (-64., 78., hex(0xf04878)),
        (-34., 50., hex(0xffa030)),
        (36., 60., hex(0xa04cd8)),
        (66., 90., hex(0xff6848)),
    ] {
        a.limb(
            &[(x, 4., 14.), (x, tall * 0.6, 9.), (x - 3., tall, 7.)],
            colour,
        );
        a.limb(
            &[
                (x, tall * 0.3, 8.),
                (x - 15., tall * 0.55, 7.),
                (x - 16., tall * 0.86, 6.),
            ],
            colour,
        );
        a.limb(
            &[
                (x, tall * 0.4, 8.),
                (x + 14., tall * 0.62, 7.),
                (x + 15., tall * 0.96, 6.),
            ],
            colour,
        );
    }
    a.ball((2., 18.), (22., 17.), hex(0xffd048));
    for (x, y, size, colour) in [
        (-26., 124., 1., hex(0xffc020)),
        (30., 146., 0.8, hex(0xff5838)),
        (20., 96., 0.9, hex(0xffc020)),
    ] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            a.flat(&[(14., 0.), (31., 14.), (31., -13.)], colour);
            a.ball((0., 0.), (20., 13.), colour);
            a.flat(&[(-3., 12.), (4., 12.), (4., -12.), (-3., -12.)], WHITE);
            a.bead((-11., 3.), 3.4);
        });
    }
    specks(
        a,
        &[(-60., 150., 3.), (-52., 164., 2.), (60., 116., 2.6)],
        WHITE,
    );
}

pub fn river(a: &mut Art) {
    let gold = hex(0xffb040);
    sky(a, gold);
    disc(a, gold, (10., 132.), 30., hex(0xfff4b8));
    ground(a, &[104., 116., 100., 112., 106.], hex(0xc84c68));
    ground(a, &[90., 86., 82., 88., 94.], hex(0x28945c));
    a.mark(
        &[
            (2., 88.),
            (2., 88.),
            (16., 88.),
            (16., 88.),
            (34., 74.),
            (0., 58.),
            (10., 40.),
            (70., 14.),
            (66., -10.),
            (66., -10.),
            (-70., -10.),
            (-70., -10.),
            (-44., 24.),
            (-28., 52.),
            (4., 72.),
        ],
        hex(0x1c68c0),
    );
    a.line(
        &[
            (12., 82.),
            (18., 74.),
            (-10., 58.),
            (-14., 40.),
            (6., 18.),
            (0., -4.),
        ],
        4.5,
        hex(0x58b0f0),
    );
    a.line(&[(-34., 14.), (-24., 28.), (-18., 38.)], 3., hex(0x58b0f0));
    for (x, y, r) in [
        (-66., 74., 13.),
        (-46., 66., 12.),
        (54., 72., 14.),
        (76., 64., 15.),
    ] {
        a.ball((x, y), (r, r), hex(0x107050));
    }
    for (x, tall) in [
        (-80., 60.),
        (-70., 74.),
        (-62., 54.),
        (78., 50.),
        (70., 64.),
    ] {
        a.stripe(&[(x, 0., 3.), (x + 3., tall, 2.)], hex(0x0c4c50));
    }
}

pub fn rocket(a: &mut Art) {
    let night = hex(0x1c2480);
    sky(a, night);
    disc(a, night, (-44., 146.), 20., hex(0xd8e8ff));
    specks(
        a,
        &[
            (50., 166., 2.),
            (70., 120., 1.6),
            (-70., 96., 1.8),
            (30., 178., 1.5),
            (-20., 176., 1.6),
            (62., 76., 1.7),
        ],
        WHITE,
    );
    for (x, y, r) in [
        (-56., 12., 30.),
        (-24., 6., 26.),
        (24., 6., 28.),
        (58., 12., 30.),
        (0., 14., 22.),
    ] {
        a.ball((x, y), (r, r * 0.72), hex(0xffd8b0));
    }
    a.mark(
        &[(-16., 48.), (0., -4.), (0., -4.), (16., 48.)],
        hex(0xff8828),
    );
    a.mark(
        &[(-9., 48.), (0., 16.), (0., 16.), (9., 48.)],
        hex(0xfff0a0),
    );
    for side in [-1., 1.] {
        a.cut(
            &[
                (side * 13., 84.),
                (side * 34., 50.),
                (side * 32., 42.),
                (side * 12., 52.),
            ],
            hex(0xe02c48),
        );
    }
    a.whole(
        &[
            (0., 170.),
            (0., 170.),
            (15., 138.),
            (19., 98.),
            (13., 48.),
            (13., 48.),
            (0., 46.),
        ],
        hex(0xf4f0ff),
    );
    a.whole(
        &[(0., 170.), (0., 170.), (12., 144.), (0., 142.)],
        hex(0xe02c48),
    );
    a.dot((0., 116.), (9., 9.), hex(0xffc040));
    a.dot((0., 116.), (6.4, 6.4), hex(0x38b0e8));
    a.flat(
        &[(-17., 80.), (17., 80.), (16., 73.), (-16., 73.)],
        hex(0xe02c48),
    );
}

pub fn rocks(a: &mut Art) {
    let blue = hex(0x18a0b0);
    sky(a, blue);
    disc(a, blue, (-36., 138.), 28., hex(0xfff0a8));
    ground(a, &[42., 46., 40., 44., 42.], hex(0xffb850));
    for (points, colour) in [
        (
            [
                (-84., 24.),
                (-26., 24.),
                (-32., 86.),
                (-44., 98.),
                (-66., 94.),
                (-78., 70.),
            ],
            hex(0xd85838),
        ),
        (
            [
                (-24., 22.),
                (40., 22.),
                (36., 120.),
                (20., 146.),
                (-2., 142.),
                (-14., 104.),
            ],
            hex(0xe86c3c),
        ),
        (
            [
                (40., 24.),
                (86., 24.),
                (82., 66.),
                (70., 84.),
                (52., 80.),
                (44., 56.),
            ],
            hex(0xc84838),
        ),
    ] {
        a.flat(&points, colour);
        let [low, foot, high, top, _, _] = points;
        let middle = (low.0 + foot.0) / 2.0;
        a.flat(
            &[
                (middle + 4., low.1),
                foot,
                high,
                top,
                (middle, (low.1 + top.1) * 0.6),
            ],
            shaded(colour, 0.7),
        );
        for share in [0.32, 0.56] {
            let y = low.1 + (top.1 - low.1) * share;
            a.line(
                &[(low.0 + 8., y), (middle - 2., y + 4.)],
                3.,
                mix(colour, hex(0xffe0a0), 0.45),
            );
        }
    }
    ground(a, &[22., 26., 22., 28., 24.], hex(0xf09040));
    ground(a, &[6., 10., 6., 12., 8.], hex(0x9c3050));
}

pub fn ruins(a: &mut Art) {
    let plum = hex(0x7c2c90);
    sky(a, plum);
    disc(a, plum, (18., 118.), 44., hex(0xffb050));
    ground(a, &[44., 54., 46., 52., 46.], hex(0xb03c70));
    let stone = hex(0xffe0b0);
    block(a, (-80., 80.), (24., 34.), stone);
    for (x, top) in [
        (-64., 118.),
        (-34., 118.),
        (-4., 92.),
        (28., 60.),
        (62., 106.),
    ] {
        block(a, (x - 8., x + 8.), (34., top), stone);
        a.line(&[(x - 3., 36.), (x - 3., top - 2.)], 1.6, hex(0xc89070));
        block(a, (x - 11., x + 11.), (34., 39.), stone);
    }
    // Two still carry their beam. The others have lost their heads.
    block(a, (-76., -22.), (118., 130.), stone);
    for (x, top) in [(-4., 92.), (28., 60.), (62., 106.)] {
        a.flat(
            &[
                (x - 8., top - 1.),
                (x + 8., top - 1.),
                (x + 4., top + 8.),
                (x - 3., top + 3.),
            ],
            stone,
        );
    }
    ground(a, &[20., 26., 22., 26., 22.], hex(0x5c1c5c));
    a.turned((30., 18.), 0.16, |a| {
        block(a, (-24., 20.), (-7., 7.), stone)
    });
    a.cut(&[(-44., 6.), (-22., 4.), (-24., 18.), (-40., 20.)], stone);
}

pub fn ship(a: &mut Art) {
    let blue = hex(0x2878c8);
    sky(a, blue);
    disc(a, blue, (-34., 140.), 26., hex(0xfff0a8));
    cloud(a, (52., 140.), 0.8);
    ground(a, &[36., 42., 36., 42., 36.], hex(0x1450a0));
    let wood = hex(0xa85030);
    for (x, top) in [(-34., 128.), (4., 152.), (40., 124.)] {
        a.line(&[(x, 52.), (x, top)], 4., hex(0x5c2434));
        for (y, wide, tall) in [(68., 36., 32.), (104., 28., 24.)] {
            if y + tall > top + 4. {
                continue;
            }
            let half = wide / 2.;
            a.blob(
                &[
                    (x - half, y),
                    (x - half, y),
                    (x + half, y),
                    (x + half, y),
                    (x + half + 5., y + tall * 0.5),
                    (x + half - 3., y + tall),
                    (x + half - 3., y + tall),
                    (x - half + 3., y + tall),
                    (x - half + 3., y + tall),
                    (x - half + 5., y + tall * 0.5),
                ],
                hex(0xfff4dc),
            );
        }
        a.flat(
            &[(x, top + 1.), (x + 15., top - 5.), (x, top - 11.)],
            hex(0xe02c40),
        );
    }
    a.line(&[(56., 58.), (84., 80.)], 4., hex(0x5c2434));
    a.cut(
        &[
            (-70., 82.),
            (-52., 82.),
            (-46., 58.),
            (60., 56.),
            (70., 62.),
            (50., 24.),
            (-52., 24.),
        ],
        wood,
    );
    a.flat(
        &[(-60., 52.), (60., 48.), (57., 42.), (-58., 46.)],
        hex(0xffc040),
    );
    for x in [-40., -20., 0., 20., 40.] {
        a.flat(
            &[(x - 4., 32.), (x + 4., 32.), (x + 4., 40.), (x - 4., 40.)],
            hex(0x3c1c40),
        );
    }
    ground(a, &[22., 30., 22., 32., 24.], hex(0x1c68b8));
    ground(a, &[10., 6., 14., 6., 12.], hex(0x143c88));
}

/// The sign at a crossroads, for the countries next door.
pub fn signpost(a: &mut Art) {
    let blue = hex(0x2070c8);
    sky(a, blue);
    disc(a, blue, (30., 130.), 38., hex(0xffe490));
    ground(a, &[52., 64., 54., 66., 56.], hex(0x189070));
    a.flat(
        &[(-4., 56.), (6., 56.), (50., -5.), (-40., -5.)],
        hex(0xffc878),
    );
    ground(a, &[14., 10., 6., 10., 14.], hex(0x0c6058));
    a.limb(&[(0., 6., 11.), (0., 168., 10.)], hex(0xfff0d8));
    a.ball((0., 172.), (8., 8.), hex(0xe02c40));
    for (y, way, colour) in [
        (138., 1., hex(0xe83848)),
        (106., -1., hex(0xffb030)),
        (74., 1., hex(0x8c40c8)),
    ] {
        let points = [
            (-20., -11.),
            (56., -11.),
            (74., 2.),
            (56., 15.),
            (-20., 15.),
        ];
        a.cut(&points.map(|(x, dy)| (x * way, y + dy)), colour);
        // Nobody can read what it says from here.
        for (from, to, dy) in [(-8., 50., 6.), (-8., 34., -3.)] {
            a.line(
                &[(from * way, y + dy), (to * way, y + dy)],
                3.4,
                mix(colour, WHITE, 0.75),
            );
        }
    }
}

pub fn statue(a: &mut Art) {
    let teal = hex(0x0c8494);
    sky(a, teal);
    disc(a, teal, (0., 122.), 50., hex(0xffc860));
    ground(a, &[40., 48., 42., 50., 42.], hex(0x5c3090));
    let (stone, bronze) = (hex(0xf0c0a0), hex(0x38b890));
    block(a, (-42., 42.), (12., 24.), stone);
    block(a, (-28., 28.), (24., 62.), stone);
    block(a, (-34., 34.), (60., 68.), stone);
    a.flat(
        &[(-15., 34.), (9., 34.), (9., 50.), (-15., 50.)],
        hex(0xb07880),
    );
    // Somebody in a long cloak, who looks into the distance.
    a.blob(
        &[
            (-24., 68.),
            (-24., 68.),
            (-19., 104.),
            (-15., 126.),
            (0., 134.),
            (15., 126.),
            (20., 100.),
            (26., 68.),
            (26., 68.),
        ],
        bronze,
    );
    a.line(&[(-4., 122.), (-9., 96.), (-10., 70.)], 3., hex(0x146c78));
    a.line(&[(7., 118.), (9., 94.), (13., 70.)], 3., hex(0x146c78));
    a.limb(
        &[(13., 122., 12.), (28., 108., 10.), (12., 98., 9.)],
        bronze,
    );
    a.limb(
        &[(-13., 122., 12.), (-28., 136., 10.), (-38., 158., 8.)],
        bronze,
    );
    a.ball((0., 145.), (11., 13.), bronze);
    a.blob(
        &[
            (-13., 146.),
            (-8., 159.),
            (6., 160.),
            (14., 148.),
            (4., 152.),
        ],
        hex(0x20887c),
    );
    a.turned((13., 97.), 0.5, |a| {
        a.limb(&[(-10., 0., 8.), (12., 0., 8.)], hex(0xffe0a0))
    });
}

pub fn stones(a: &mut Art) {
    let violet = hex(0x5c30a8);
    sky(a, violet);
    disc(a, violet, (0., 96.), 46., hex(0xffc060));
    ground(a, &[52., 58., 54., 60., 54.], hex(0x286c88));
    ground(a, &[40., 46., 44., 46., 40.], hex(0x189068));
    for (x, wide, tall, foot) in [
        (-28., 13., 46., 44.),
        (4., 14., 50., 46.),
        (34., 13., 44., 44.),
        (-68., 22., 78., 26.),
        (68., 23., 84., 26.),
        (-36., 24., 62., 14.),
        (32., 26., 66., 12.),
    ] {
        let colour = if foot > 40. {
            hex(0xa878b0)
        } else {
            hex(0xd8b8c8)
        };
        let half = wide / 2.;
        a.cut(
            &[
                (x - half, foot),
                (x + half, foot),
                (x + half - 1., foot + tall * 0.8),
                (x + half * 0.4, foot + tall),
                (x - half + 1., foot + tall * 0.92),
            ],
            colour,
        );
        a.flat(
            &[
                (x + half * 0.2, foot),
                (x + half, foot),
                (x + half - 1., foot + tall * 0.8),
                (x + half * 0.4, foot + tall),
            ],
            shaded(colour, 0.7),
        );
    }
    ground(a, &[14., 18., 16., 18., 14.], hex(0x0c6458));
    ground(a, &[2., 6., 2., 7., 3.], hex(0x0c4454));
}

pub fn temple(a: &mut Art) {
    let jade = hex(0x109480);
    sky(a, jade);
    disc(a, jade, (0., 112.), 54., hex(0xffe080));
    ground(a, &[60., 72., 56., 74., 62.], hex(0x0c6460));
    let (red, gold) = (hex(0xd83840), hex(0xffc040));
    for (half, low, high) in [(66., 14., 24.), (54., 24., 34.)] {
        block(a, (-half, half), (low, high), hex(0xf0d0b0));
    }
    for (half, low) in [(42., 34.), (31., 76.), (20., 112.)] {
        block(a, (-half, half), (low, low + 24.), red);
        // A roof whose corners turn up.
        a.whole(
            &[
                (0., low + 42.),
                (half * 0.6, low + 38.),
                (half + 18., low + 30.),
                (half + 18., low + 30.),
                (half + 8., low + 22.),
                (half + 8., low + 22.),
                (0., low + 21.),
            ],
            gold,
        );
    }
    a.whole(
        &[(0., 182.), (0., 182.), (4., 164.), (9., 154.), (0., 152.)],
        gold,
    );
    arch(a, 0., 34., 18., 22., hex(0x3c1448));
    for x in [-29., 29.] {
        arch(a, x, 34., 10., 17., hex(0x3c1448));
    }
    for x in [-15., 0., 15.] {
        arch(a, x, 78., 7., 13., hex(0x5c1848));
    }
    for (x, tall) in [(-78., 56.), (78., 50.)] {
        pine(a, x, 10., tall, hex(0x0c4450));
    }
}

/// The kind with columns all round.
pub fn column_temple(a: &mut Art) {
    let blue = hex(0x2068c8);
    sky(a, blue);
    disc(a, blue, (-36., 144.), 26., hex(0xfff0a0));
    ground(a, &[44., 40., 46., 40., 48.], hex(0x9c4c70));
    let marble = hex(0xfff0d8);
    for (half, low) in [(80., 32.), (75., 39.), (70., 46.)] {
        block(a, (-half, half), (low, low + 7.), marble);
    }
    a.flat(
        &[(-62., 53.), (62., 53.), (62., 106.), (-62., 106.)],
        hex(0x5c3078),
    );
    for k in 0..6 {
        let x = -60. + 24. * k as f32;
        block(a, (x - 6.5, x + 6.5), (53., 104.), marble);
        block(a, (x - 9., x + 9.), (101., 106.), marble);
    }
    block(a, (-72., 72.), (106., 118.), marble);
    a.flat(&[(-76., 118.), (76., 118.), (0., 146.)], marble);
    a.flat(&[(-52., 122.), (52., 122.), (0., 141.)], hex(0xd89878));
    ground(a, &[26., 32., 28., 32., 26.], hex(0x5c2c64));
    for x in [-74., 70.] {
        a.ball((x, 24.), (17., 14.), hex(0x189068));
    }
}

/// A white tomb with a dome, and four towers.
pub fn tomb(a: &mut Art) {
    let dawn = hex(0xf0708c);
    sky(a, dawn);
    disc(a, dawn, (0., 116.), 56., hex(0xffdc90));
    let marble = hex(0xfff4f0);
    for (x, top) in [(-74., 126.), (74., 126.), (-56., 108.), (56., 108.)] {
        block(a, (x - 4.5, x + 4.5), (44., top), marble);
        dome(a, (x, top), 13., 13., marble);
    }
    block(a, (-80., 80.), (36., 46.), marble);
    block(a, (-42., 42.), (46., 90.), marble);
    a.within((0., 90.), 0., vec2(1., 1.), |a| {
        a.whole(
            &[
                (0., 66.),
                (0., 66.),
                (6., 54.),
                (24., 38.),
                (28., 20.),
                (21., 0.),
                (21., 0.),
                (0., 0.),
            ],
            marble,
        );
    });
    a.line(&[(0., 154.), (0., 168.)], 2.6, hex(0xffb830));
    for x in [-31., 31.] {
        dome(a, (x, 90.), 16., 20., marble);
    }
    arch(a, 0., 46., 27., 40., hex(0xb088b8));
    arch(a, 0., 46., 15., 28., hex(0x5c3470));
    for x in [-31., 31.] {
        arch(a, x, 48., 11., 16., hex(0xa078b0));
        arch(a, x, 68., 11., 16., hex(0xa078b0));
    }
    ground(a, &[36., 36., 36.], hex(0x189070));
    a.flat(
        &[(-10., 36.), (10., 36.), (24., -5.), (-24., -5.)],
        hex(0x38a8d8),
    );
    a.flat(
        &[(-4., 36.), (4., 36.), (9., -5.), (-9., -5.)],
        hex(0xc8e8f8),
    );
    for x in [-60., -36., 36., 60.] {
        a.ball((x, 22.), (6., 15.), hex(0x0c5c58));
    }
}

/// An old one, of stone.
pub fn tower(a: &mut Art) {
    let blue = hex(0x3458c0);
    sky(a, blue);
    disc(a, blue, (34., 128.), 34., hex(0xffd880));
    ground(a, &[44., 58., 48., 60., 50.], hex(0x187868));
    let stone = hex(0xffe8c8);
    block(a, (-32., 32.), (22., 36.), stone);
    for k in 0..4 {
        let y = 36. + 26. * k as f32;
        block(a, (-23., 23.), (y, y + 23.), stone);
        block(a, (-27., 27.), (y + 22., y + 26.), stone);
        for x in [-14., 0., 14.] {
            arch(a, x, y + 2., 9., 17., hex(0x7c4470));
        }
    }
    block(a, (-17., 17.), (140., 158.), stone);
    teeth(a, (-17., 17.), 158., 4, stone);
    arch(a, 0., 142., 9., 13., hex(0x7c4470));
    ground(a, &[14., 24., 20., 24., 14.], hex(0x0c4c50));
    pine(a, -70., 14., 54., hex(0x0c4450));
    pine(a, 72., 14., 46., hex(0x0c4450));
}

/// A new one, of glass.
pub fn skyscraper(a: &mut Art) {
    let dusk = hex(0x3c2ca0);
    sky(a, dusk);
    disc(a, dusk, (-28., 116.), 44., hex(0xff9c58));
    for (x, wide, top) in [
        (-74., 24., 72.),
        (-46., 20., 90.),
        (42., 22., 84.),
        (72., 26., 66.),
    ] {
        block(a, (x - wide / 2., x + wide / 2.), (12., top), hex(0x7c40a8));
    }
    let glass = hex(0x48c0e0);
    for (half, low, high) in [(19., 12., 86.), (14., 86., 124.), (8.5, 124., 150.)] {
        block(a, (-half, half), (low, high), glass);
        let floors = ((high - low) / 9.) as usize;
        for k in 1..floors {
            let y = low + 9. * k as f32;
            a.line(&[(-half, y), (half, y)], 1.5, hex(0x1c509c));
        }
    }
    a.line(&[(0., 150.), (0., 180.)], 3., WHITE);
    a.dot((0., 180.), (3.4, 3.4), hex(0xff4858));
    ground(a, &[12., 15., 13., 15., 12.], hex(0x180c4c));
}

/// One of iron beams.
pub fn iron_tower(a: &mut Art) {
    let rose = hex(0xf0607c);
    sky(a, rose);
    disc(a, rose, (0., 108.), 54., hex(0xffdc88));
    ground(a, &[36., 44., 38., 46., 38.], hex(0x7c2c78));
    let iron = hex(0x5c2c4c);
    for side in [-1., 1.] {
        a.mark(
            &[
                (side * 44., 18.),
                (side * 44., 18.),
                (side * 26., 18.),
                (side * 26., 18.),
                (side * 13., 62.),
                (side * 5., 110.),
                (side * 1., 168.),
                (side * 1., 168.),
                (side * 4., 168.),
                (side * 4., 168.),
                (side * 10., 112.),
                (side * 21., 66.),
            ],
            if side < 0. { hex(0xa84c50) } else { iron },
        );
    }
    for (y, half) in [(52., 27.), (56., 25.), (92., 15.), (96., 14.), (152., 6.)] {
        a.flat(
            &[(-half, y), (half, y), (half, y + 4.), (-half, y + 4.)],
            iron,
        );
    }
    for k in 0..6 {
        let y = 62. + 14. * k as f32;
        let (low, high) = (17. - 2.2 * k as f32, 15. - 2.2 * k as f32);
        a.line(&[(-low, y), (high, y + 13.)], 2., iron);
        a.line(&[(low, y), (-high, y + 13.)], 2., iron);
    }
    a.line(
        &[(-27., 20.), (-16., 40.), (0., 48.), (16., 40.), (27., 20.)],
        3.4,
        iron,
    );
    a.line(&[(0., 166.), (0., 182.)], 3., iron);
    ground(a, &[16., 20., 18., 20., 16.], hex(0x186c60));
}

pub fn town(a: &mut Art) {
    let gold = hex(0xffb850);
    sky(a, gold);
    disc(a, gold, (36., 142.), 26., hex(0xfff4c0));
    ground(a, &[96., 116., 104., 98., 110.], hex(0x8c3c88));
    let walls = [
        hex(0xfff0dc),
        hex(0xf06850),
        hex(0x40b0b0),
        hex(0xffd070),
        hex(0xe88098),
    ];
    let mut k = 0;
    for (foot, tall, wide, xs) in [
        (56., 32., 26., &[-70., -42., -14., 16., 46., 74.][..]),
        (30., 36., 30., &[-80., -48., -14., 22., 56.]),
        (4., 38., 34., &[-64., -26., 14., 52., 88.]),
    ] {
        for &x in xs {
            let half = wide / 2.;
            block(a, (x - half, x + half), (foot, foot + tall), walls[k % 5]);
            roof(
                a,
                (x - half - 3., x + half + 3.),
                foot + tall,
                foot + tall + wide * 0.62,
                hex(0xc83848),
            );
            for dx in [-0.22, 0.18] {
                let (left, y) = (x + wide * dx - 3., foot + tall * 0.5);
                a.flat(
                    &[
                        (left, y),
                        (left + 6.5, y),
                        (left + 6.5, y + 9.),
                        (left, y + 9.),
                    ],
                    hex(0x3c3078),
                );
            }
            k += 1;
        }
    }
    block(a, (-6., 12.), (86., 130.), hex(0xfff0dc));
    roof(a, (-10., 16.), 130., 158., hex(0xc83848));
    arch(a, 3., 108., 8., 14., hex(0x3c3078));
}

pub fn tree(a: &mut Art) {
    let warm = hex(0xf86838);
    sky(a, warm);
    disc(a, warm, (4., 100.), 56., hex(0xffe078));
    ground(a, &[36., 40., 36., 42., 38.], hex(0xa83460));
    let wood = hex(0x6c2c40);
    a.limb(&[(0., 16., 40.), (-2., 48., 24.), (2., 92., 20.)], wood);
    for (bend, tip) in [
        ((-22., 104.), (-54., 122.)),
        ((22., 102.), (56., 118.)),
        ((-6., 118.), (-18., 146.)),
        ((12., 116.), (26., 146.)),
    ] {
        a.limb(
            &[(0., 84., 13.), (bend.0, bend.1, 9.), (tip.0, tip.1, 4.)],
            wood,
        );
    }
    for (x, y, wide, tall, colour) in [
        (-52., 122., 32., 19., hex(0x188458)),
        (54., 120., 32., 19., hex(0x14744c)),
        (28., 146., 32., 20., hex(0x209c5c)),
        (-22., 150., 36., 22., hex(0x28ac60)),
    ] {
        a.ball((x, y), (wide, tall), colour);
    }
    for side in [-1., 1.] {
        a.limb(&[(side * 10., 24., 14.), (side * 34., 14., 6.)], wood);
    }
    ground(a, &[14., 18., 14., 18., 14.], hex(0x5c184c));
}

pub fn volcano(a: &mut Art) {
    let night = hex(0x4c1c80);
    sky(a, night);
    disc(a, night, (0., 130.), 48., hex(0xff7030));
    for (x, y, r) in [
        (-28., 164., 18.),
        (0., 172., 22.),
        (30., 162., 19.),
        (54., 172., 15.),
    ] {
        a.ball((x, y), (r, r * 0.76), hex(0x8c4c98));
    }
    a.mark(
        &[
            (-13., 120.),
            (-20., 150.),
            (-20., 150.),
            (0., 140.),
            (4., 166.),
            (4., 166.),
            (12., 142.),
            (24., 150.),
            (24., 150.),
            (13., 120.),
        ],
        SUN,
    );
    let rock = hex(0x7c3074);
    a.flat(
        &[
            (-88., 18.),
            (88., 18.),
            (20., 124.),
            (8., 118.),
            (-6., 122.),
            (-20., 124.),
        ],
        rock,
    );
    a.flat(
        &[(20., 124.), (8., 118.), (14., 80.), (30., 18.), (88., 18.)],
        hex(0x3c1458),
    );
    let lava = hex(0xff6420);
    a.flat(
        &[
            (-16., 123.),
            (8., 118.),
            (4., 98.),
            (10., 70.),
            (-2., 44.),
            (4., 18.),
            (-18., 18.),
            (-14., 50.),
            (-6., 74.),
            (-10., 100.),
        ],
        lava,
    );
    a.flat(
        &[
            (-8., 121.),
            (2., 119.),
            (-1., 98.),
            (4., 72.),
            (-8., 46.),
            (-4., 18.),
            (-11., 18.),
            (-10., 48.),
            (-1., 72.),
            (-5., 98.),
        ],
        hex(0xffd040),
    );
    ground(a, &[22., 26., 22., 28., 22.], hex(0x146468));
    ground(a, &[6., 12., 8., 12., 6.], hex(0x0c3850));
    specks(
        a,
        &[
            (-38., 138., 3.4),
            (40., 134., 3.),
            (-30., 112., 2.4),
            (34., 148., 2.4),
        ],
        SUN,
    );
}

pub fn wall(a: &mut Art) {
    let blue = hex(0x2c90c8);
    sky(a, blue);
    disc(a, blue, (-40., 142.), 26., hex(0xfff0a0));
    ground(a, &[92., 116., 92., 110., 130.], hex(0x4878b0));
    ground(a, &[60., 78., 90., 72., 96.], hex(0x189070));
    let stone = hex(0xf0c890);
    // It goes over one hill after another, and grows as it comes nearer.
    for (points, wide) in [
        ([(86., 100.), (56., 82.), (28., 80.)], 9.),
        ([(28., 80.), (4., 90.), (-24., 76.)], 14.),
    ] {
        a.line(&points, wide + 5., hex(0x9c5c68));
        a.line(&points.map(|(x, y)| (x, y + 3.)), wide, stone);
    }
    ground(a, &[52., 60., 34., 26., 40.], hex(0x0c7060));
    a.flat(
        &[
            (-90., 20.),
            (-90., 58.),
            (-30., 78.),
            (-14., 74.),
            (-30., 40.),
            (-54., 10.),
        ],
        stone,
    );
    a.flat(
        &[
            (-30., 78.),
            (-14., 74.),
            (-30., 40.),
            (-54., 10.),
            (-68., 6.),
            (-40., 42.),
        ],
        shaded(stone, 0.6),
    );
    for (x, y, s) in [(28., 82., 0.6), (-26., 72., 1.)] {
        let half = 17. * s;
        block(a, (x - half, x + half), (y - 12. * s, y + 34. * s), stone);
        teeth(a, (x - half - 2., x + half + 2.), y + 34. * s, 4, stone);
        arch(a, x - 3. * s, y + 6. * s, 9. * s, 17. * s, hex(0x5c2c60));
    }
    ground(a, &[22., 14., 12., 16., 24.], hex(0x0c4c50));
}

pub fn waterfall(a: &mut Art) {
    let blue = hex(0x3088d0);
    sky(a, blue);
    disc(a, blue, (42., 148.), 24., hex(0xfff0a8));
    a.flat(
        &[
            (-90., 10.),
            (-90., 142.),
            (-56., 150.),
            (-24., 138.),
            (26., 138.),
            (56., 128.),
            (90., 132.),
            (90., 10.),
        ],
        hex(0x187c68),
    );
    a.flat(
        &[
            (-90., 10.),
            (-90., 126.),
            (-60., 132.),
            (-30., 122.),
            (-26., 10.),
        ],
        hex(0x7c4c78),
    );
    a.flat(
        &[
            (90., 10.),
            (90., 116.),
            (60., 112.),
            (30., 122.),
            (26., 10.),
        ],
        hex(0x4c2c60),
    );
    for points in [
        [(-78., 110.), (-66., 80.), (-72., 40.)],
        [(-46., 116.), (-50., 78.), (-40., 36.)],
        [(50., 104.), (58., 70.), (50., 34.)],
    ] {
        a.line(&points, 4., hex(0xb87c98));
    }
    a.flat(
        &[(-28., 140.), (28., 140.), (32., 10.), (-34., 10.)],
        hex(0x58c0e8),
    );
    for (x, wide) in [(-20., 8.), (-4., 11.), (13., 7.), (22., 4.)] {
        a.stripe(
            &[
                (x, 138., wide * 0.7),
                (x - 1., 80., wide),
                (x * 1.15, 18., wide * 1.4),
            ],
            WHITE,
        );
    }
    water(a, 26., hex(0x1c60b0));
    for (x, y, r) in [
        (-34., 26., 15.),
        (-12., 30., 18.),
        (14., 30., 18.),
        (36., 26., 14.),
    ] {
        a.ball((x, y), (r, r * 0.7), WHITE);
    }
    for x in [-76., 74.] {
        a.ball((x, 26.), (17., 18.), hex(0x0c5c58));
    }
}

pub fn windmill(a: &mut Art) {
    let warm = hex(0xff9850);
    sky(a, warm);
    disc(a, warm, (40., 130.), 32., hex(0xfff0a8));
    ground(a, &[44., 44., 44.], hex(0x289060));
    let brick = hex(0xb84038);
    a.cut(&[(-34., 26.), (26., 26.), (13., 108.), (-21., 108.)], brick);
    a.flat(
        &[(6., 26.), (26., 26.), (13., 108.), (2., 108.)],
        shaded(brick, 0.7),
    );
    a.blob(
        &[
            (-25., 106.),
            (-18., 126.),
            (-4., 132.),
            (12., 126.),
            (18., 106.),
        ],
        hex(0x4c2c60),
    );
    arch(a, -8., 26., 14., 25., WHITE);
    arch(a, -8., 26., 10., 21., hex(0x18685c));
    arch(a, -6., 72., 9., 13., LIT);
    for k in 0..4 {
        a.turned(
            (-4., 116.),
            0.42 + k as f32 * std::f32::consts::FRAC_PI_2,
            |a| {
                a.limb(&[(0., 0., 5.), (0., 66., 4.)], hex(0x5c2434));
                a.flat(&[(2., 14.), (17., 14.), (17., 66.), (2., 66.)], WHITE);
                for y in [27., 40., 53.] {
                    a.line(&[(2., y), (17., y)], 1.7, hex(0xa06070));
                }
            },
        );
    }
    a.ball((-4., 116.), (6., 6.), SUN);
    a.flat(
        &[(-90., -5.), (90., -5.), (90., 24.), (-90., 24.)],
        hex(0x2070c0),
    );
    for (x, y) in [(-50., 15.), (20., 10.), (60., 17.)] {
        a.dot((x, y), (18., 1.7), hex(0x8cc8f0));
    }
    // Tulips along the water.
    for (k, x) in [-78., -64., -50., 38., 52., 66., 80.]
        .into_iter()
        .enumerate()
    {
        a.line(&[(x, 22.), (x, 36.)], 2.4, hex(0x0c6048));
        let colour = [hex(0xf02c50), hex(0xffd030), hex(0xf078b0)][k % 3];
        a.mark(
            &[
                (x - 5., 46.),
                (x - 5., 46.),
                (x - 4., 35.),
                (x + 4., 35.),
                (x + 5., 46.),
                (x + 5., 46.),
                (x, 41.),
            ],
            colour,
        );
    }
}
