//! What every hall has: stands, cases, frames, plants, benches and sleeping bags.

use macroquad::prelude::Color;

use crate::museum_night_2_view::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{fade, hex, mix};

pub const RED: Color = hex(0xe0305c);
pub const TEAL: Color = hex(0x18b0a8);
pub const BLUE: Color = hex(0x3878f0);
pub const LEAF: Color = hex(0x2cb060);
pub const PLUM: Color = hex(0x9038b8);
pub const WOOD: Color = hex(0xa8583c);
pub const STONE: Color = hex(0x9c94b8);

/// A stand with a moulding round its top.
pub fn plinth(b: &mut Brush, wide: f32, high: f32, colour: Color) {
    let half = wide / 2.0;
    b.block(
        &[
            (-half + 3.0, 0.0),
            (-half + 3.0, high),
            (half - 3.0, high),
            (half - 3.0, 0.0),
        ],
        colour,
    );
    b.block(
        &[
            (-half, high - 6.0),
            (-half, high),
            (half, high),
            (half, high - 6.0),
        ],
        mix(colour, CREAM, 0.25),
    );
    b.block(
        &[(-half, 0.0), (-half, 5.0), (half, 5.0), (half, 0.0)],
        colour,
    );
}

/// The glass of a case that stands on a plinth, over what is in it.
pub fn glass(b: &mut Brush, wide: f32, low: f32, high: f32) {
    let half = wide / 2.0;
    b.mark(
        &[(-half, low), (-half, high), (half, high), (half, low)],
        fade(hex(0xa0e8ff), 0.17),
    );
    b.mark(
        &[
            (-half + 4.0, low + 6.0),
            (-half + 4.0, low + 20.0),
            (-half + 20.0, high - 4.0),
            (-half + 30.0, high - 4.0),
        ],
        fade(CREAM, 0.3),
    );
    b.line(
        &[(-half, low), (-half, high), (half, high), (half, low)],
        2.6,
        GOLD,
    );
}

/// A gilt frame round a picture, with its middle at the origin.
pub fn frame(b: &mut Brush, wide: f32, high: f32, back: Color, draw: impl FnOnce(&mut Brush)) {
    let (w, h) = (wide / 2.0, high / 2.0);
    b.mark(
        &[
            (-w - 3.0, -h - 11.0),
            (-w - 3.0, h),
            (w + 11.0, h),
            (w + 11.0, -h - 11.0),
        ],
        fade(DARK, 0.4),
    );
    b.block(
        &[
            (-w - 6.0, -h - 6.0),
            (-w - 6.0, h + 6.0),
            (w + 6.0, h + 6.0),
            (w + 6.0, -h - 6.0),
        ],
        GOLD,
    );
    b.mark(&[(-w, -h), (-w, h), (w, h), (w, -h)], back);
    draw(b);
}

pub fn palm(b: &mut Brush) {
    for (k, tip) in [
        (-40.0, 58.0),
        (40.0, 60.0),
        (-34.0, 86.0),
        (34.0, 88.0),
        (-10.0, 104.0),
        (14.0, 102.0),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y): P = tip;
        let paint = if k < 2 { mix(LEAF, DARK, 0.25) } else { LEAF };
        b.coat(
            &[
                (-2.0, 30.0),
                (x * 0.4 - 6.0, y * 0.86),
                (x, y),
                (x * 0.55 + 7.0, y * 0.74),
                (3.0, 30.0),
            ],
            paint,
        );
    }
    b.block(
        &[(-16.0, 0.0), (-21.0, 32.0), (21.0, 32.0), (16.0, 0.0)],
        hex(0xd8602c),
    );
    b.block(
        &[(-23.0, 26.0), (-23.0, 34.0), (23.0, 34.0), (23.0, 26.0)],
        hex(0xf08038),
    );
}

pub fn bench(b: &mut Brush) {
    for x in [-38.0, 38.0] {
        b.block(
            &[
                (x - 4.0, 0.0),
                (x - 4.0, 18.0),
                (x + 4.0, 18.0),
                (x + 4.0, 0.0),
            ],
            WOOD,
        );
    }
    b.block(
        &[(-46.0, 17.0), (-46.0, 27.0), (46.0, 27.0), (46.0, 17.0)],
        RED,
    );
}

/// Two posts with a rope between them.
pub fn rope(b: &mut Brush) {
    b.tube(&[(-30.0, 32.0), (0.0, 17.0), (30.0, 32.0)], 5.0, 5.0, RED);
    for x in [-30.0, 30.0] {
        b.block(
            &[
                (x - 8.0, 0.0),
                (x - 6.0, 4.0),
                (x + 6.0, 4.0),
                (x + 8.0, 0.0),
            ],
            GOLD,
        );
        b.block(
            &[
                (x - 2.0, 3.0),
                (x - 2.0, 33.0),
                (x + 2.0, 33.0),
                (x + 2.0, 3.0),
            ],
            GOLD,
        );
        b.ball((x, 36.0), 4.6, 4.6, GOLD);
    }
}

/// Somebody from the sleepover who is doing as they were told.
fn sleeper(b: &mut Brush, bag: Color, skin: Color, hair: Color) {
    b.coat(
        &[
            (-50.0, 0.0),
            (-46.0, 20.0),
            (-24.0, 28.0),
            (16.0, 24.0),
            (28.0, 12.0),
            (28.0, 0.0),
        ],
        bag,
    );
    for x in [-32.0, -12.0, 8.0] {
        b.line(&[(x, 1.0), (x + 4.0, 24.0)], 3.0, mix(bag, CREAM, 0.4));
    }
    b.coat(
        &[
            (22.0, 0.0),
            (20.0, 10.0),
            (38.0, 14.0),
            (60.0, 10.0),
            (58.0, 0.0),
        ],
        CREAM,
    );
    b.ball((38.0, 18.0), 12.0, 11.0, skin);
    b.coat(
        &[
            (26.0, 18.0),
            (28.0, 30.0),
            (42.0, 33.0),
            (51.0, 24.0),
            (48.0, 17.0),
            (40.0, 26.0),
        ],
        hair,
    );
    b.line(&[(38.0, 17.0), (42.0, 15.6), (46.0, 17.4)], 1.8, DARK);
}

pub fn red_bag(b: &mut Brush) {
    sleeper(b, RED, hex(0xe8a878), hex(0xd86020));
}

pub fn teal_bag(b: &mut Brush) {
    sleeper(b, TEAL, hex(0x8c5030), hex(0x301828));
}

/// The mouse of the museum, in a nightcap. It is somewhere in every hall.
pub fn mouse(b: &mut Brush) {
    let grey = hex(0xb898b0);
    b.tube(
        &[(-7.0, 3.0), (-15.0, 4.0), (-18.0, 11.0)],
        2.0,
        1.2,
        hex(0xf090a8),
    );
    b.coat(
        &[
            (-9.0, 0.0),
            (-9.0, 9.0),
            (-1.0, 14.0),
            (7.0, 9.0),
            (8.0, 0.0),
        ],
        grey,
    );
    b.ball((1.0, 18.0), 4.4, 4.4, hex(0xf090a8));
    b.coat(
        &[
            (-3.0, 9.0),
            (-1.0, 17.0),
            (8.0, 17.0),
            (15.0, 11.0),
            (8.0, 7.0),
        ],
        grey,
    );
    b.dot((7.6, 13.0), 1.6, 1.8, DARK);
    b.dot((15.0, 11.4), 1.6, 1.4, hex(0xf090a8));
    b.block(&[(0.0, 16.0), (-9.0, 25.0), (9.0, 19.0)], BLUE);
    b.dot((-9.0, 25.0), 2.4, 2.4, CREAM);
}
