//! What everybody knows by its outline, drawn as itself: landmarks, and two birds.
//!
//! The first of them came from another drawing of the game, on a square that runs from -100 to
//! 100 both ways, which [`framed`] lays on a stamp. The others are in the space of all posters.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, sky, specks};
use super::places::{arch, block, dome, pine, water};
use crate::shared::ink::{hex, mix};
use crate::shared::random::hash;

const GRASS: Color = hex(0x28a464);
const PINE: Color = hex(0x0c5c54);
const SAND: Color = hex(0xf8c070);
const STONE: Color = hex(0xe8b890);
const MUD: Color = hex(0xe09850);
const SNOW: Color = WHITE;
const LIT: Color = hex(0xffd050);
const CREAM: Color = hex(0xfff0d8);
const DARK: Color = hex(0x1c1040);
const DUSK: Color = hex(0x0c4c50);
const SEA: Color = hex(0x1c74b8);

// Skies, and what shines in them.
const ROSE: Color = hex(0xf0607c);
const CORAL: Color = hex(0xf0603c);
const VIOLET: Color = hex(0x5c2ca8);
const NIGHT: Color = hex(0x2c2c98);
const TEAL: Color = hex(0x0c8494);
const AZURE: Color = hex(0x2490d0);
const AMBER: Color = hex(0xffac50);
const STRAW: Color = hex(0xffe490);

/// Something in a square from -100 to 100, before a sky with a sun.
fn framed(a: &mut Art, colour: Color, light: Color, draw: impl FnOnce(&mut Art)) {
    sky(a, colour);
    disc(a, colour, (30., 122.), 36., light);
    a.within((0., 92.), 0., Vec2::splat(0.92), draw);
}

fn oblong(a: &mut Art, x: f32, y: f32, wide: f32, tall: f32, colour: Color) {
    block(a, (x, x + wide), (y, y + tall), colour);
}

/// Land from here to the bottom, a little higher on one side.
fn land(a: &mut Art, y: f32, tilt: f32, colour: Color) {
    a.blob(
        &[
            (-116.0, y - tilt),
            (-50.0, y + 4.0 - tilt * 0.4),
            (40.0, y + tilt * 0.4),
            (116.0, y + tilt),
            (116.0, -116.0),
            (-116.0, -116.0),
        ],
        colour,
    );
}

fn gable(a: &mut Art, x: f32, y: f32, wide: f32, tall: f32, colour: Color) {
    a.cut(&[(x, y), (x + wide, y), (x + wide / 2.0, y + tall)], colour);
}

fn window(a: &mut Art, x: f32, y: f32, wide: f32, tall: f32) {
    a.flat(
        &[(x, y), (x + wide, y), (x + wide, y + tall), (x, y + tall)],
        LIT,
    );
}

fn sea(a: &mut Art, y: f32, colour: Color) {
    a.flat(
        &[(-104.0, y), (104.0, y), (104.0, -104.0), (-104.0, -104.0)],
        colour,
    );
    a.flat(
        &[
            (-104.0, y - 34.0),
            (104.0, y - 26.0),
            (104.0, -104.0),
            (-104.0, -104.0),
        ],
        mix(colour, DARK, 0.25),
    );
    for k in 0..9_i64 {
        let (x, down) = (hash(21, k) * 170.0 - 85.0, hash(22, k) * (y + 92.0));
        let long = 9.0 + 14.0 * hash(23, k);
        let at = y - 6.0 - down;
        a.flat(
            &[(x - long, at), (x, at + 1.8), (x + long, at), (x, at - 1.8)],
            mix(colour, CREAM, 0.6),
        );
    }
}

fn redeemer(a: &mut Art, y: f32) {
    a.within((0.0, y), 0.0, Vec2::splat(1.0), |a| {
        let stone = hex(0xe8e4f0);
        a.cut(
            &[(-17.0, 0.0), (17.0, 0.0), (13.0, 62.0), (-13.0, 62.0)],
            stone,
        );
        for x in [-7.0, 2.0, 10.0] {
            a.line(&[(x * 1.2, 4.0), (x * 0.7, 44.0)], 2.6, hex(0x9c98c0));
        }
        a.both(|a| {
            a.cut(
                &[
                    (8.0, 66.0),
                    (52.0, 62.0),
                    (52.0, 54.0),
                    (34.0, 44.0),
                    (8.0, 42.0),
                ],
                stone,
            );
            a.cut(
                &[(50.0, 62.0), (64.0, 60.0), (64.0, 55.0), (50.0, 54.0)],
                stone,
            );
        });
        a.ball((0.0, 76.0), (9.0, 12.0), stone);
    });
}

/// Beams of wood that stick out of a wall of mud.
fn beams(a: &mut Art, places: &[(f32, f32)]) {
    for &(x, y) in places {
        a.line(&[(x, y), (x + 8.0, y + 2.0)], 3.4, hex(0x5c3038));
    }
}

pub fn eiffel(a: &mut Art) {
    framed(a, ROSE, CREAM, |a| {
        land(a, -62.0, 2.0, PINE);
        let iron = hex(0xb86c3c);
        a.both(|a| {
            a.cut(
                &[(16.0, -28.0), (28.0, -28.0), (56.0, -78.0), (32.0, -78.0)],
                iron,
            );
            a.cut(
                &[(8.0, 14.0), (17.0, 14.0), (27.0, -24.0), (14.0, -24.0)],
                iron,
            );
            a.line(&[(34.0, -44.0), (44.0, -70.0)], 2.4, hex(0x7c3c34));
        });
        a.line(
            &[
                (-32.0, -76.0),
                (-20.0, -48.0),
                (0.0, -38.0),
                (20.0, -48.0),
                (32.0, -76.0),
            ],
            5.0,
            iron,
        );
        a.cut(
            &[(-12.0, 18.0), (12.0, 18.0), (3.0, 78.0), (-3.0, 78.0)],
            iron,
        );
        for y in [-6.0, 32.0, 46.0, 60.0] {
            a.line(&[(-9.0, y), (9.0, y + 3.0)], 2.2, hex(0x7c3c34));
        }
        for (y, wide) in [(-32.0, 32.0), (12.0, 20.0), (74.0, 7.0)] {
            oblong(a, -wide, y, wide * 2.0, 8.0, hex(0xd88c4c));
        }
        a.line(&[(0.0, 80.0), (0.0, 96.0)], 2.6, iron);
    });
}

pub fn pisa(a: &mut Art) {
    framed(a, AMBER, STRAW, |a| {
        land(a, -62.0, 0.0, GRASS);
        let marble = hex(0xf4e8d8);
        a.within((-12.0, -72.0), 0.16, Vec2::splat(1.0), |a| {
            for k in 0..7 {
                let y = 21.0 * k as f32;
                let half = if k == 6 { 17.0 } else { 25.0 };
                oblong(a, -half, y, half * 2.0, 17.0, marble);
                for x in [-0.62, -0.2, 0.22, 0.64] {
                    arch(a, x * half, y + 1.0, half * 0.27, 12.0, hex(0x7c5c84));
                }
                oblong(
                    a,
                    -half - 3.0,
                    y + 16.0,
                    half * 2.0 + 6.0,
                    5.0,
                    hex(0xe0c8b4),
                );
            }
        });
        for x in [66.0, 84.0] {
            pine(a, x, -70.0, 44.0, hex(0x147444));
        }
    });
}

pub fn belem(a: &mut Art) {
    framed(a, VIOLET, AMBER, |a| {
        sea(a, -46.0, SEA);
        let stone = hex(0xf0dcb8);
        oblong(a, -72.0, -62.0, 144.0, 38.0, stone);
        for x in [-56.0, -28.0, 0.0, 28.0] {
            arch(a, x + 12.0, -54.0, 12.0, 18.0, hex(0x6c4c6c));
        }
        oblong(a, -52.0, -26.0, 62.0, 82.0, stone);
        oblong(a, -42.0, 56.0, 42.0, 20.0, stone);
        a.line(&[(-52.0, 14.0), (10.0, 14.0)], 6.0, hex(0xc89c74));
        for x in [-40.0, -21.0, -2.0] {
            arch(a, x, 20.0, 11.0, 20.0, hex(0x6c4c6c));
            arch(a, x, -18.0, 11.0, 20.0, hex(0x6c4c6c));
        }
        for (x, y) in [
            (-54.0, 54.0),
            (12.0, 54.0),
            (-70.0, -26.0),
            (66.0, -26.0),
            (28.0, -26.0),
        ] {
            oblong(a, x - 6.0, y - 6.0, 12.0, 14.0, stone);
            dome(a, (x, y + 8.0), 13.0, 11.0, hex(0xd8b080));
        }
    });
}

pub fn liberty(a: &mut Art) {
    framed(a, CORAL, STRAW, |a| {
        sea(a, -52.0, SEA);
        oblong(a, -46.0, -76.0, 92.0, 16.0, STONE);
        oblong(a, -27.0, -60.0, 54.0, 32.0, STONE);
        let green = hex(0x6cc4a4);
        a.cut(
            &[(-25.0, -28.0), (25.0, -28.0), (15.0, 26.0), (-15.0, 26.0)],
            green,
        );
        for (from, to) in [(-15.0, -8.0), (-3.0, 2.0), (12.0, 9.0)] {
            a.line(&[(from, -24.0), (to, 18.0)], 3.0, hex(0x2c7c74));
        }
        a.limb(&[(13.0, 22.0, 16.0), (30.0, 44.0, 12.0)], green);
        a.limb(&[(30.0, 44.0, 12.0), (32.0, 72.0, 10.0)], green);
        a.cut(
            &[(24.0, 72.0), (40.0, 72.0), (36.0, 80.0), (28.0, 80.0)],
            LIT,
        );
        a.blob(
            &[
                (25.0, 80.0),
                (39.0, 80.0),
                (36.0, 92.0),
                (32.0, 100.0),
                (28.0, 90.0),
            ],
            hex(0xff9c2c),
        );
        a.limb(&[(-14.0, 20.0, 16.0), (-25.0, 2.0, 12.0)], green);
        a.cut(
            &[(-34.0, 0.0), (-14.0, 4.0), (-17.0, 24.0), (-37.0, 20.0)],
            hex(0x9ce0c0),
        );
        for k in 0..7 {
            let turn = 0.36 + k as f32 / 6.0 * 2.42;
            let (y, x) = turn.sin_cos();
            a.cut(
                &[
                    (x * 10.0 - y * 3.0, 47.0 + y * 10.0 + x * 3.0),
                    (x * 28.0, 47.0 + y * 28.0),
                    (x * 10.0 + y * 3.0, 47.0 + y * 10.0 - x * 3.0),
                ],
                hex(0x9ce0c0),
            );
        }
        a.ball((0.0, 39.0), (11.0, 15.0), green);
        a.line(&[(-10.0, 47.0), (10.0, 47.0)], 5.0, hex(0x9ce0c0));
        a.both(|a| a.dot((4.0, 40.0), (1.8, 1.8), hex(0x1c4c54)));
    });
}

pub fn christ_on_globe(a: &mut Art) {
    framed(a, VIOLET, AMBER, |a| {
        sea(a, -50.0, SEA);
        a.blob(
            &[
                (-70.0, -72.0),
                (-30.0, -48.0),
                (34.0, -48.0),
                (116.0, -64.0),
                (116.0, -116.0),
                (-70.0, -116.0),
            ],
            hex(0x147444),
        );
        a.ball((0.0, -34.0), (26.0, 24.0), hex(0x3c84d0));
        a.mark(
            &[(-14.0, -24.0), (2.0, -18.0), (8.0, -34.0), (-6.0, -46.0)],
            GRASS,
        );
        redeemer(a, -12.0);
    });
}

pub fn uluru(a: &mut Art) {
    framed(a, AZURE, STRAW, |a| {
        land(a, -34.0, 0.0, hex(0xd87838));
        a.blob(
            &[
                (-98.0, -40.0),
                (-88.0, -8.0),
                (-64.0, 14.0),
                (-20.0, 22.0),
                (34.0, 20.0),
                (72.0, 8.0),
                (90.0, -14.0),
                (98.0, -40.0),
            ],
            hex(0xd84c28),
        );
        for x in [-66.0, -44.0, -20.0, 6.0, 30.0, 54.0, 74.0] {
            a.line(
                &[
                    (x, 8.0 - x.abs() * 0.12),
                    (x + 5.0, -14.0),
                    (x + 2.0, -36.0),
                ],
                3.2,
                hex(0x8c2434),
            );
        }
        for (x, y, r) in [
            (-70.0, -62.0, 15.0),
            (-30.0, -78.0, 18.0),
            (36.0, -64.0, 14.0),
            (76.0, -78.0, 18.0),
        ] {
            a.ball((x, y), (r, r * 0.6), hex(0x7ca44c));
        }
    });
}

pub fn spires(a: &mut Art) {
    framed(a, NIGHT, AMBER, |a| {
        land(a, -72.0, 0.0, PINE);
        let stone = hex(0xe8bc8c);
        for (x, high, wide) in [
            (-58.0, 44.0, 17.0),
            (58.0, 40.0, 17.0),
            (-24.0, 72.0, 19.0),
            (24.0, 72.0, 19.0),
            (0.0, 92.0, 17.0),
        ] {
            a.cut(
                &[
                    (x - wide, -78.0),
                    (x + wide, -78.0),
                    (x + wide * 0.86, high * 0.2),
                    (x + 4.0, high),
                    (x - 4.0, high),
                    (x - wide * 0.86, high * 0.2),
                ],
                stone,
            );
            for k in 0..4 {
                let y = -34.0 + (high + 10.0) * 0.24 * k as f32;
                a.line(&[(x - 4.0, y), (x - 4.0, y + 9.0)], 3.2, hex(0x7c4c54));
                a.line(&[(x + 4.0, y), (x + 4.0, y + 9.0)], 3.2, hex(0x7c4c54));
            }
            a.ball((x, high), (5.0, 5.0), LIT);
        }
        gable(a, -44.0, -78.0, 88.0, 62.0, hex(0xd89c70));
        arch(a, 0.0, -78.0, 26.0, 40.0, hex(0x4c2444));
        a.dot((0.0, -28.0), (8.0, 8.0), hex(0x44b4e0));
    });
}

pub fn pagoda(a: &mut Art) {
    framed(a, VIOLET, CORAL, |a| {
        land(a, -70.0, 0.0, PINE);
        let gold = hex(0xffbc34);
        a.both(|a| {
            for (x, size) in [(74.0, 0.5), (50.0, 0.62)] {
                a.within((x, -72.0), 0.0, Vec2::splat(size), |a| {
                    a.cut(
                        &[(-22.0, 0.0), (22.0, 0.0), (10.0, 34.0), (-10.0, 34.0)],
                        gold,
                    );
                    a.cut(&[(-10.0, 34.0), (10.0, 34.0), (0.0, 84.0)], gold);
                });
            }
        });
        for (half, low, high) in [
            (56.0, -74.0, -60.0),
            (47.0, -60.0, -46.0),
            (39.0, -46.0, -34.0),
        ] {
            oblong(a, -half, low, half * 2.0, high - low, hex(0xf0a028));
        }
        a.whole(
            &[
                (0.0, 46.0),
                (8.0, 40.0),
                (15.0, 14.0),
                (31.0, -4.0),
                (36.0, -34.0),
                (0.0, -36.0),
            ],
            gold,
        );
        for y in [-22.0, -8.0] {
            a.line(&[(-30.0, y), (30.0, y)], 3.6, hex(0xc86c1c));
        }
        a.cut(
            &[(-9.0, 40.0), (9.0, 40.0), (1.6, 92.0), (-1.6, 92.0)],
            gold,
        );
        a.line(&[(-7.0, 54.0), (7.0, 54.0)], 4.0, hex(0xe88c1c));
    });
}

pub fn angkor(a: &mut Art) {
    framed(a, TEAL, AMBER, |a| {
        land(a, -44.0, 0.0, PINE);
        let stone = hex(0xb89c8c);
        oblong(a, -94.0, -46.0, 188.0, 22.0, stone);
        oblong(a, -60.0, -26.0, 120.0, 18.0, stone);
        for k in 0..9 {
            oblong(a, -84.0 + 20.0 * k as f32, -44.0, 8.0, 14.0, hex(0x4c2c4c));
        }
        for (x, low, size) in [
            (-68.0, -28.0, 0.72),
            (68.0, -28.0, 0.72),
            (-34.0, -12.0, 0.86),
            (34.0, -12.0, 0.86),
            (0.0, -10.0, 1.2),
        ] {
            a.within((x, low), 0.0, Vec2::splat(size), |a| {
                a.whole(
                    &[
                        (0.0, 74.0),
                        (6.0, 62.0),
                        (14.0, 44.0),
                        (19.0, 22.0),
                        (18.0, 0.0),
                        (0.0, -1.0),
                    ],
                    stone,
                );
                for (y, half) in [(12.0, 18.0), (26.0, 17.0), (40.0, 14.0), (53.0, 9.0)] {
                    a.line(&[(-half, y), (half, y)], 3.0, hex(0x6c4c64));
                }
            });
        }
        // The moat, which shows it a second time.
        sea(a, -60.0, SEA);
        for x in [-68.0, -34.0, 0.0, 34.0, 68.0] {
            a.mark(
                &[(x - 9.0, -66.0), (x + 9.0, -66.0), (x, -96.0)],
                hex(0x4c7ca4),
            );
        }
    });
}

pub fn pitons(a: &mut Art) {
    framed(a, ROSE, STRAW, |a| {
        for (x, tall, half) in [(-34.0, 130.0, 46.0), (44.0, 112.0, 52.0)] {
            a.cut(
                &[
                    (x - half, -56.0),
                    (x - half * 0.44, -56.0 + tall * 0.6),
                    (x, -56.0 + tall),
                    (x + half * 0.36, -56.0 + tall * 0.7),
                    (x + half, -56.0),
                ],
                hex(0x2c8c5c),
            );
        }
        sea(a, -50.0, SEA);
        a.cut(
            &[(-20.0, -70.0), (26.0, -70.0), (18.0, -84.0), (-12.0, -84.0)],
            hex(0xe8485c),
        );
        a.cut(&[(2.0, -66.0), (2.0, -26.0), (26.0, -66.0)], CREAM);
    });
}

pub fn fuji(a: &mut Art) {
    framed(a, CORAL, STRAW, |a| {
        a.cut(
            &[
                (-112.0, -50.0),
                (-52.0, -8.0),
                (-15.0, 50.0),
                (15.0, 50.0),
                (52.0, -8.0),
                (112.0, -50.0),
            ],
            hex(0x4c64b4),
        );
        a.cut(
            &[
                (-15.0, 50.0),
                (15.0, 50.0),
                (40.0, 10.0),
                (26.0, 16.0),
                (16.0, 4.0),
                (4.0, 18.0),
                (-10.0, 2.0),
                (-22.0, 16.0),
                (-40.0, 10.0),
            ],
            SNOW,
        );
        land(a, -46.0, 0.0, PINE);
        sea(a, -58.0, SEA);
        // A branch of cherry blossom.
        a.line(
            &[(104.0, 34.0), (70.0, 60.0), (30.0, 74.0)],
            7.0,
            hex(0x5c3038),
        );
        for (x, y, r) in [
            (30.0, 76.0, 10.0),
            (50.0, 72.0, 11.0),
            (48.0, 86.0, 9.0),
            (72.0, 66.0, 12.0),
            (86.0, 82.0, 12.0),
            (92.0, 54.0, 11.0),
            (66.0, 46.0, 8.0),
        ] {
            a.ball((x, y), (r, r * 0.9), hex(0xffa4c4));
            a.dot((x, y), (2.6, 2.6), hex(0xe0486c));
        }
    });
}

pub fn table(a: &mut Art) {
    framed(a, AZURE, STRAW, |a| {
        a.cut(
            &[
                (-116.0, -42.0),
                (-84.0, -8.0),
                (-74.0, 36.0),
                (72.0, 38.0),
                (82.0, 0.0),
                (116.0, -34.0),
            ],
            hex(0x7c74b0),
        );
        for x in [-56.0, -30.0, -4.0, 24.0, 50.0] {
            a.line(
                &[(x, 32.0), (x + 4.0, 4.0), (x - 4.0, -26.0)],
                4.0,
                hex(0x4c4484),
            );
        }
        // The cloud that lies on it is called the tablecloth.
        a.blob(
            &[
                (-86.0, 28.0),
                (-80.0, 46.0),
                (-30.0, 52.0),
                (30.0, 50.0),
                (80.0, 48.0),
                (88.0, 26.0),
                (60.0, 34.0),
                (0.0, 38.0),
                (-54.0, 34.0),
            ],
            CREAM,
        );
        land(a, -40.0, 0.0, PINE);
        for (k, x) in [-84.0, -58.0, -30.0, -4.0, 24.0, 52.0, 78.0]
            .into_iter()
            .enumerate()
        {
            let colour = [CREAM, hex(0xf8a85c), hex(0xf07c74)][k % 3];
            oblong(a, x, -62.0, 20.0, 18.0 + 5.0 * (k % 2) as f32, colour);
            window(a, x + 7.0, -56.0, 6.0, 7.0);
        }
        sea(a, -66.0, SEA);
    });
}

pub fn mud_mosque(a: &mut Art) {
    framed(a, AZURE, STRAW, |a| {
        land(a, -62.0, 0.0, SAND);
        oblong(a, -84.0, -74.0, 168.0, 66.0, MUD);
        for x in [-74.0, -50.0, -26.0, 22.0, 46.0, 70.0] {
            a.cut(
                &[(x - 6.0, -10.0), (x + 6.0, -10.0), (x, 10.0)],
                hex(0xe8b070),
            );
            arch(a, x, -70.0, 11.0, 34.0, hex(0x7c4438));
        }
        for (x, high) in [(-48.0, 44.0), (0.0, 66.0), (48.0, 44.0)] {
            a.blob(
                &[
                    (x - 18.0, -74.0),
                    (x + 18.0, -74.0),
                    (x + 13.0, high - 16.0),
                    (x + 5.0, high),
                    (x - 5.0, high),
                    (x - 13.0, high - 16.0),
                ],
                MUD,
            );
            a.ball((x, high + 4.0), (4.0, 6.0), CREAM);
            for y in [-26.0, -4.0, 18.0] {
                beams(a, &[(x - 14.0, y), (x - 3.0, y), (x + 8.0, y)]);
            }
        }
        arch(a, 0.0, -74.0, 17.0, 34.0, hex(0x5c2c34));
    });
}

pub fn mud_tower(a: &mut Art) {
    framed(a, NIGHT, AMBER, |a| {
        land(a, -62.0, 0.0, SAND);
        for (x, wide, tall) in [(-92.0, 52.0, 34.0), (34.0, 58.0, 28.0)] {
            oblong(a, x, -72.0, wide, tall, hex(0xc48450));
            arch(a, x + wide / 2.0, -72.0, 13.0, 20.0, hex(0x5c2c34));
        }
        a.blob(
            &[(-34.0, -76.0), (34.0, -76.0), (13.0, 82.0), (-13.0, 82.0)],
            MUD,
        );
        for k in 0..8 {
            let y = -52.0 + 16.0 * k as f32;
            let half = 27.0 - 2.0 * k as f32;
            beams(a, &[(-half, y), (-4.0, y), (half - 8.0, y)]);
        }
        arch(a, 0.0, -76.0, 16.0, 24.0, hex(0x5c2c34));
    });
}

pub fn jars(a: &mut Art) {
    framed(a, CORAL, STRAW, |a| {
        land(a, -20.0, 0.0, GRASS);
        let stone = hex(0xa8a4b4);
        for (x, y, size, lean) in [
            (-62.0, -28.0, 0.62, 0.0),
            (4.0, -30.0, 0.7, 0.08),
            (68.0, -36.0, 0.72, -0.2),
            (-40.0, -84.0, 1.1, -0.06),
            (44.0, -88.0, 1.0, 0.12),
        ] {
            a.dot((x + 6.0, y), (32.0 * size, 7.0 * size), DUSK);
            a.within((x, y), lean, Vec2::splat(size), |a| {
                a.blob(
                    &[
                        (-22.0, 0.0),
                        (22.0, 0.0),
                        (31.0, 24.0),
                        (27.0, 52.0),
                        (18.0, 62.0),
                        (-18.0, 62.0),
                        (-27.0, 52.0),
                        (-31.0, 24.0),
                    ],
                    stone,
                );
                a.dot((0.0, 62.0), (20.0, 7.0), hex(0xc8c4d0));
                a.dot((0.0, 62.0), (14.0, 4.6), hex(0x2c2440));
            });
        }
    });
}

pub fn cliffs(a: &mut Art) {
    framed(a, AZURE, STRAW, |a| {
        sea(a, -46.0, SEA);
        for (x, y) in [(66.0, 0.2), (20.0, 0.62), (-34.0, 1.0)] {
            let top = 8.0 + 44.0 * y;
            a.cut(
                &[
                    (x + 10.0, -40.0 - 30.0 * y),
                    (x + 2.0, top - 6.0),
                    (-116.0, top),
                    (-116.0, -46.0 - 30.0 * y),
                ],
                hex(0x6c6484),
            );
            for k in 0..4 {
                let y = top - 18.0 - 17.0 * k as f32;
                a.line(&[(x - 26.0, y), (x + 3.0, y - 2.0)], 2.8, hex(0x443c64));
            }
            a.blob(
                &[
                    (x + 5.0, top - 8.0),
                    (x - 6.0, top + 5.0),
                    (-116.0, top + 13.0),
                    (-116.0, top - 3.0),
                ],
                GRASS,
            );
        }
        for (x, y) in [(44.0, 62.0), (70.0, 48.0), (20.0, 82.0)] {
            a.line(
                &[(x - 9.0, y + 4.0), (x, y), (x + 9.0, y + 4.0)],
                2.6,
                CREAM,
            );
        }
    });
}

pub fn sea_rock(a: &mut Art) {
    framed(a, ROSE, STRAW, |a| {
        sea(a, -28.0, SEA);
        let stone = hex(0xe8c8a0);
        a.cut(
            &[
                (-58.0, -48.0),
                (-46.0, 0.0),
                (-20.0, 48.0),
                (6.0, 56.0),
                (30.0, 26.0),
                (46.0, -50.0),
            ],
            stone,
        );
        a.cut(
            &[(40.0, -50.0), (48.0, -20.0), (66.0, -12.0), (82.0, -50.0)],
            stone,
        );
        for x in [-46.0, -8.0, 34.0, 70.0] {
            a.dot((x, -50.0), (20.0, 5.0), SNOW);
        }
        land(a, -78.0, 4.0, SAND);
    });
}

pub fn needle(a: &mut Art) {
    framed(a, CORAL, STRAW, |a| {
        land(a, -40.0, 0.0, PINE);
        a.blob(
            &[
                (-30.0, -50.0),
                (-22.0, 10.0),
                (-17.0, 66.0),
                (-4.0, 92.0),
                (12.0, 80.0),
                (18.0, 20.0),
                (30.0, -50.0),
            ],
            hex(0x8c7ca4),
        );
        for (x, y) in [(-10.0, 50.0), (4.0, 20.0), (-12.0, -10.0)] {
            a.line(&[(x, y), (x + 5.0, y - 26.0)], 3.2, hex(0x4c3c6c));
        }
        for (k, x) in [-94.0, -66.0, -38.0, -8.0, 24.0, 54.0, 86.0]
            .into_iter()
            .enumerate()
        {
            let y = -52.0 - 8.0 * (k % 2) as f32;
            a.ball((x, y), (22.0, 17.0), [GRASS, hex(0x1c8450)][k % 2]);
        }
    });
}

pub fn pinnacles(a: &mut Art) {
    framed(a, VIOLET, AMBER, |a| {
        land(a, -58.0, 0.0, GRASS);
        for (x, tall, half) in [
            (-78.0, 62.0, 16.0),
            (72.0, 74.0, 18.0),
            (-26.0, 104.0, 19.0),
            (30.0, 118.0, 20.0),
            (-52.0, 46.0, 17.0),
            (4.0, 60.0, 19.0),
            (54.0, 42.0, 17.0),
        ] {
            a.cut(
                &[
                    (x - half, -76.0),
                    (x - half * 0.7, -76.0 + tall * 0.6),
                    (x - 2.0, -76.0 + tall),
                    (x + half * 0.5, -76.0 + tall * 0.72),
                    (x + half, -76.0),
                ],
                hex(0xa8acbc),
            );
        }
    });
}

pub fn niches(a: &mut Art) {
    framed(a, NIGHT, AMBER, |a| {
        a.cut(
            &[
                (-116.0, -60.0),
                (-116.0, 58.0),
                (-60.0, 78.0),
                (0.0, 66.0),
                (52.0, 80.0),
                (116.0, 60.0),
                (116.0, -60.0),
            ],
            hex(0xd89868),
        );
        // The statues are gone, and their places are empty.
        for (x, tall, wide) in [(-46.0, 104.0, 38.0), (48.0, 78.0, 30.0)] {
            arch(a, x, -56.0, wide + 9.0, tall + 8.0, hex(0xf0bc88));
            arch(a, x, -56.0, wide, tall, hex(0x6c3444));
        }
        for (x, y) in [(-92.0, 14.0), (-2.0, 24.0), (0.0, -14.0), (88.0, 22.0)] {
            arch(a, x, y, 9.0, 13.0, hex(0x6c3444));
        }
        land(a, -58.0, 0.0, GRASS);
    });
}

pub fn burning_hill(a: &mut Art) {
    framed(a, NIGHT, STRAW, |a| {
        a.blob(
            &[
                (-116.0, -30.0),
                (-60.0, 6.0),
                (0.0, 24.0),
                (62.0, 8.0),
                (116.0, -28.0),
                (116.0, -116.0),
                (-116.0, -116.0),
            ],
            hex(0x7c4c54),
        );
        a.dot((0.0, -52.0), (88.0, 22.0), hex(0xc8583c));
        for (x, tall) in [
            (-66.0, 40.0),
            (-42.0, 62.0),
            (-16.0, 78.0),
            (12.0, 68.0),
            (38.0, 80.0),
            (64.0, 46.0),
        ] {
            for (size, colour) in [(1.0, hex(0xff6c24)), (0.62, LIT)] {
                a.blob(
                    &[
                        (x - 15.0 * size, -54.0),
                        (x - 13.0 * size, -54.0 + tall * 0.4 * size),
                        (x + 3.0, -54.0 + tall * size),
                        (x + 14.0 * size, -54.0 + tall * 0.36 * size),
                        (x + 12.0 * size, -54.0),
                    ],
                    colour,
                );
            }
        }
    });
}

pub fn seven_colours(a: &mut Art) {
    framed(a, AZURE, STRAW, |a| {
        for x in [-90.0, -56.0, -20.0, 18.0, 56.0, 92.0] {
            a.ball((x, 2.0), (26.0, 20.0), PINE);
        }
        for (k, colour) in [
            hex(0xc83c34),
            hex(0xe87c38),
            hex(0xf4bc58),
            hex(0xa85c3c),
            hex(0x8c4c8c),
            hex(0x5c5cac),
            hex(0xd85c6c),
        ]
        .into_iter()
        .enumerate()
        {
            let y = -4.0 - 15.0 * k as f32;
            a.blob(
                &[
                    (-116.0, y - 8.0),
                    (-62.0, y + 6.0),
                    (-14.0, y - 7.0),
                    (40.0, y + 7.0),
                    (116.0, y - 5.0),
                    (116.0, -116.0),
                    (-116.0, -116.0),
                ],
                colour,
            );
        }
    });
}

/// As it is seen from space.
pub fn eye_of_rock(a: &mut Art) {
    framed(a, AMBER, STRAW, |a| {
        a.flat(
            &[
                (-116.0, -116.0),
                (116.0, -116.0),
                (116.0, 116.0),
                (-116.0, 116.0),
            ],
            hex(0xe8a860),
        );
        for y in [-86.0, -70.0, 74.0, 87.0] {
            a.line(
                &[
                    (-90.0, y),
                    (-40.0, y + 9.0),
                    (30.0, y - 5.0),
                    (90.0, y + 6.0),
                ],
                4.0,
                hex(0xf8c884),
            );
        }
        for (wide, colour) in [
            (88.0, hex(0xa85c44)),
            (74.0, hex(0xf0c484)),
            (62.0, hex(0x5c7ca4)),
            (50.0, hex(0xf0c484)),
            (38.0, hex(0xa85c44)),
            (26.0, hex(0xe8b070)),
            (12.0, hex(0x5c7ca4)),
        ] {
            a.dot((0.0, 0.0), (wide, wide * 0.8), colour);
        }
    });
}

pub fn dome_rock(a: &mut Art) {
    framed(a, ROSE, STRAW, |a| {
        land(a, -40.0, 0.0, GRASS);
        a.blob(
            &[
                (-82.0, -50.0),
                (-74.0, 6.0),
                (-44.0, 46.0),
                (6.0, 58.0),
                (52.0, 40.0),
                (76.0, 0.0),
                (82.0, -50.0),
            ],
            hex(0x94849c),
        );
        for x in [-44.0, -16.0, 14.0, 42.0] {
            a.line(
                &[(x * 0.8, 40.0), (x, 4.0), (x * 1.1, -36.0)],
                3.4,
                hex(0x54486c),
            );
        }
        for (x, r) in [(-92.0, 18.0), (-60.0, 14.0), (70.0, 15.0), (96.0, 18.0)] {
            a.ball((x, -52.0), (r, r * 0.8), PINE);
        }
    });
}

pub fn kilimanjaro(a: &mut Art) {
    framed(a, AMBER, STRAW, |a| {
        a.cut(
            &[
                (-116.0, -36.0),
                (-66.0, 6.0),
                (-34.0, 40.0),
                (34.0, 42.0),
                (62.0, 8.0),
                (116.0, -34.0),
            ],
            hex(0x5c58a4),
        );
        a.cut(
            &[
                (-34.0, 40.0),
                (34.0, 42.0),
                (50.0, 22.0),
                (30.0, 28.0),
                (16.0, 14.0),
                (0.0, 27.0),
                (-16.0, 12.0),
                (-32.0, 26.0),
                (-50.0, 22.0),
            ],
            SNOW,
        );
        a.dot((-60.0, 4.0), (44.0, 7.0), CREAM);
        a.dot((62.0, -4.0), (48.0, 7.0), CREAM);
        land(a, -40.0, 0.0, hex(0xe0a848));
        // Trees with flat tops, as they grow on the plains there.
        for (x, size) in [(-58.0, 1.0), (70.0, 0.7)] {
            a.within((x, -80.0), 0.0, Vec2::splat(size), |a| {
                a.line(
                    &[(0.0, 0.0), (2.0, 26.0), (-18.0, 48.0)],
                    5.0,
                    hex(0x5c3038),
                );
                a.line(&[(2.0, 24.0), (20.0, 48.0)], 4.0, hex(0x5c3038));
                a.blob(
                    &[
                        (-44.0, 46.0),
                        (-24.0, 58.0),
                        (20.0, 60.0),
                        (44.0, 48.0),
                        (18.0, 42.0),
                        (-20.0, 41.0),
                    ],
                    hex(0x2c8c50),
                );
            });
        }
    });
}

pub fn ziggurat(a: &mut Art) {
    framed(a, VIOLET, AMBER, |a| {
        land(a, -62.0, 0.0, SAND);
        let brick = hex(0xc88454);
        for (half, low, high) in [(90.0, -74.0, -30.0), (64.0, -30.0, 8.0), (38.0, 8.0, 40.0)] {
            a.cut(
                &[
                    (-half, low),
                    (half, low),
                    (half - 9.0, high),
                    (9.0 - half, high),
                ],
                brick,
            );
            a.line(
                &[(8.0 - half, high - 2.0), (half - 8.0, high - 2.0)],
                5.0,
                hex(0xf0b880),
            );
        }
        a.cut(
            &[(-22.0, -80.0), (22.0, -80.0), (9.0, 10.0), (-9.0, 10.0)],
            hex(0xf0bc84),
        );
        for k in 0..8 {
            let t = k as f32 / 8.0;
            let half = 20.0 - 12.0 * t;
            a.line(
                &[(-half, -74.0 + 84.0 * t), (half, -74.0 + 84.0 * t)],
                3.0,
                hex(0x8c4c44),
            );
        }
    });
}

pub fn dodo(a: &mut Art) {
    framed(a, TEAL, AMBER, |a| {
        let grey = hex(0x8c94b0);
        a.dot((4.0, -88.0), (62.0, 62.0 * 0.22), DUSK);
        for x in [-14.0, 16.0] {
            a.limb(&[(x, -50.0, 16.0), (x, -84.0, 12.0)], hex(0xf0b040));
            a.line(&[(x + 2.0, -86.0), (x - 18.0, -90.0)], 5.0, hex(0xf0b040));
        }
        for (x, y) in [(76.0, 14.0), (84.0, -2.0), (70.0, 28.0)] {
            a.ball((x, y), (14.0, 13.0), CREAM);
        }
        a.blob(
            &[
                (-44.0, -20.0),
                (-30.0, 10.0),
                (10.0, 22.0),
                (54.0, 18.0),
                (72.0, -8.0),
                (52.0, -44.0),
                (10.0, -62.0),
                (-28.0, -50.0),
            ],
            grey,
        );
        a.blob(
            &[
                (8.0, 4.0),
                (44.0, 2.0),
                (54.0, -14.0),
                (34.0, -26.0),
                (12.0, -18.0),
            ],
            hex(0x6c749c),
        );
        a.limb(&[(-24.0, -8.0, 44.0), (-26.0, 46.0, 32.0)], grey);
        a.ball((-28.0, 54.0), (25.0, 23.0), grey);
        a.blob(
            &[
                (-40.0, 66.0),
                (-66.0, 58.0),
                (-88.0, 44.0),
                (-90.0, 26.0),
                (-78.0, 22.0),
                (-72.0, 36.0),
                (-44.0, 40.0),
            ],
            hex(0xf4d080),
        );
        a.cut(
            &[(-88.0, 45.0), (-91.0, 24.0), (-78.0, 22.0), (-74.0, 36.0)],
            hex(0x5c4c5c),
        );
        a.eye((-32.0, 58.0), 7.0, hex(0xf0b040), (-0.3, 0.0));
    });
}

pub fn eagle(a: &mut Art) {
    framed(a, NIGHT, AMBER, |a| {
        let brown = hex(0x6c4030);
        a.blob(
            &[
                (-74.0, -110.0),
                (-66.0, -46.0),
                (-34.0, -6.0),
                (34.0, -6.0),
                (74.0, -44.0),
                (84.0, -110.0),
            ],
            brown,
        );
        for (x, y) in [
            (-44.0, -62.0),
            (-14.0, -52.0),
            (18.0, -56.0),
            (50.0, -66.0),
            (2.0, -84.0),
        ] {
            a.line(
                &[(x - 11.0, y + 8.0), (x, y - 6.0), (x + 11.0, y + 8.0)],
                4.0,
                hex(0x3c2028),
            );
        }
        a.blob(
            &[
                (-50.0, -34.0),
                (-36.0, -16.0),
                (-44.0, 24.0),
                (-28.0, 62.0),
                (12.0, 76.0),
                (46.0, 56.0),
                (54.0, 14.0),
                (44.0, -14.0),
                (56.0, -36.0),
                (28.0, -26.0),
                (8.0, -44.0),
                (-18.0, -26.0),
            ],
            hex(0xfcf8f4),
        );
        a.blob(
            &[
                (-24.0, 44.0),
                (-56.0, 42.0),
                (-82.0, 24.0),
                (-84.0, -4.0),
                (-70.0, 8.0),
                (-28.0, 12.0),
            ],
            hex(0xffb428),
        );
        a.line(&[(-70.0, 12.0), (-28.0, 20.0)], 3.4, hex(0xb86c1c));
        a.eye((-10.0, 40.0), 8.5, LIT, (-0.4, 0.0));
        a.line(&[(-30.0, 48.0), (10.0, 58.0)], 5.0, hex(0xb8b0c4));
    });
}

pub fn stonehenge(a: &mut Art) {
    framed(a, VIOLET, AMBER, |a| {
        land(a, -44.0, 4.0, GRASS);
        let stone = hex(0xa8a4c4);
        for (x, y, wide, tall) in [
            (-86.0, -46.0, 17.0, 44.0),
            (-30.0, -42.0, 15.0, 40.0),
            (16.0, -42.0, 15.0, 38.0),
            (74.0, -46.0, 17.0, 46.0),
        ] {
            a.cut(
                &[
                    (x, y),
                    (x + wide, y),
                    (x + wide - 3.0, y + tall),
                    (x + 2.0, y + tall - 3.0),
                ],
                mix(stone, DARK, 0.25),
            );
        }
        a.dot((-62.0, -70.0), (26.0, 26.0 * 0.22), DUSK);
        a.dot((44.0, -72.0), (50.0, 50.0 * 0.22), DUSK);
        a.cut(
            &[(-78.0, -70.0), (-50.0, -72.0), (-52.0, 14.0), (-72.0, 18.0)],
            stone,
        );
        a.cut(
            &[(2.0, -70.0), (28.0, -72.0), (26.0, 16.0), (6.0, 16.0)],
            stone,
        );
        a.cut(
            &[(58.0, -72.0), (86.0, -72.0), (82.0, 16.0), (60.0, 16.0)],
            stone,
        );
        a.cut(
            &[(-6.0, 16.0), (94.0, 14.0), (90.0, 36.0), (0.0, 38.0)],
            hex(0xc4c0dc),
        );
        a.cut(
            &[(-38.0, -92.0), (-32.0, -78.0), (-4.0, -80.0), (0.0, -94.0)],
            stone,
        );
    });
}

/// White cubes on top of one another beside a bay, and two slits like eyes.
pub fn cube_museum(a: &mut Art) {
    sky(a, CORAL);
    disc(a, CORAL, (-34., 128.), 38., STRAW);
    for (x, top) in [(-70., 84.), (68., 78.)] {
        block(a, (x - 8., x + 8.), (40., top), hex(0xb83c60));
    }
    let white = hex(0xfff0d8);
    for (half, low, high) in [
        (62., 48., 76.),
        (45., 76., 102.),
        (30., 102., 126.),
        (17., 126., 148.),
    ] {
        block(a, (-half, half), (low, high), white);
        // The corner of each cube is turned towards us.
        a.flat(
            &[(-half * 0.3, low), (half * 0.28, low), (0., high)],
            hex(0xf0c8a0),
        );
    }
    for x in [-9., 5.] {
        a.flat(
            &[(x, 130.), (x + 5., 130.), (x + 5., 138.), (x, 138.)],
            hex(0x3c2060),
        );
    }
    arch(a, 0., 48., 18., 30., hex(0x3c2060));
    for x in [-48., -34., 34., 48.] {
        arch(a, x, 52., 7., 15., hex(0x7c4880));
    }
    water(a, 48., hex(0x1470a8));
    // An old sailing boat of the pearl divers.
    a.cut(
        &[(22., 26.), (74., 30.), (66., 14.), (30., 14.)],
        hex(0x7c3830),
    );
    a.cut(&[(44., 28.), (44., 72.), (78., 34.)], CREAM);
}

/// A filling station built like an aeroplane, with a wing on each side.
pub fn plane_house(a: &mut Art) {
    sky(a, TEAL);
    disc(a, TEAL, (30., 134.), 34., STRAW);
    ground(a, &[52., 58., 54., 60., 54.], hex(0x0c5c78));
    let wall = hex(0xffe8c0);
    for x in [-48., 48.] {
        a.cut(
            &[(x - 5., 30.), (x + 5., 30.), (x + 3., 74.), (x - 3., 74.)],
            hex(0xe0a878),
        );
    }
    a.cut(
        &[
            (-84., 76.),
            (84., 76.),
            (84., 84.),
            (20., 94.),
            (-20., 94.),
            (-84., 84.),
        ],
        wall,
    );
    a.flat(
        &[(-84., 76.), (84., 76.), (84., 79.), (-84., 79.)],
        hex(0xe83c48),
    );
    // The cockpit, and the nose of the building under it.
    a.cut(
        &[
            (-22., 28.),
            (22., 28.),
            (25., 80.),
            (22., 116.),
            (12., 128.),
            (-12., 128.),
            (-22., 116.),
            (-25., 80.),
        ],
        wall,
    );
    a.flat(
        &[(-20., 100.), (20., 100.), (18., 114.), (-18., 114.)],
        hex(0x2c4c98),
    );
    for x in [-8., 6.] {
        a.line(&[(x, 100.), (x, 114.)], 2.4, wall);
    }
    a.flat(
        &[(-22., 60.), (22., 60.), (22., 68.), (-22., 68.)],
        hex(0xe83c48),
    );
    a.flat(
        &[(-13., 28.), (13., 28.), (13., 54.), (-13., 54.)],
        hex(0x3c2060),
    );
    a.line(&[(0., 128.), (0., 146.)], 3., wall);
    ground(a, &[30., 26., 28., 26., 30.], hex(0xe08858));
    a.cut(
        &[
            (48., 12.),
            (52., 26.),
            (62., 28.),
            (68., 38.),
            (78., 38.),
            (84., 26.),
            (86., 12.),
        ],
        hex(0xe83c48),
    );
    for x in [58., 78.] {
        a.ball((x, 12.), (6., 6.), INK);
    }
}

/// A church in the shape of a cross, cut down into the rock, so that its roof is level with the
/// ground.
pub fn sunken_church(a: &mut Art) {
    sky(a, AZURE);
    disc(a, AZURE, (-40., 152.), 22., STRAW);
    ground(a, &[132., 126., 130., 124., 134.], hex(0x189068));
    a.flat(
        &[(-90., 118.), (90., 118.), (90., -5.), (-90., -5.)],
        hex(0xf08850),
    );
    let pit = hex(0x7c2848);
    a.flat(&[(-66., 104.), (66., 104.), (78., 6.), (-78., 6.)], pit);
    a.flat(
        &[(-66., 104.), (-58., 104.), (-64., 6.), (-78., 6.)],
        hex(0xc85448),
    );
    let rock = hex(0xe8705c);
    // The walls under each arm of the cross.
    block(a, (-56., 56.), (30., 66.), rock);
    block(a, (-22., 22.), (12., 50.), rock);
    let top = hex(0xffb888);
    a.flat(
        &[
            (-17., 98.),
            (17., 98.),
            (18., 84.),
            (50., 84.),
            (56., 62.),
            (21., 62.),
            (22., 46.),
            (-22., 46.),
            (-21., 62.),
            (-56., 62.),
            (-50., 84.),
            (-18., 84.),
        ],
        top,
    );
    // One cross within another is carved on the roof.
    for (width, colour) in [(9., hex(0xd86850)), (4., top)] {
        a.line(&[(0., 92.), (0., 52.)], width, colour);
        a.line(&[(-42., 73.), (42., 73.)], width, colour);
    }
    arch(a, 0., 12., 13., 24., hex(0x3c1440));
    for x in [-40., 40.] {
        arch(a, x, 38., 9., 15., hex(0x3c1440));
    }
    // People in white on their way to it.
    for (x, y) in [(-78., 122.), (70., 116.), (80., 118.)] {
        a.limb(&[(x, y, 8.), (x, y + 13., 6.)], WHITE);
        a.ball((x, y + 19.), (3.4, 3.8), hex(0x5c2c34));
    }
}

/// A tunnel in a salt mine, with benches, and a great cross with light behind it.
pub fn salt_church(a: &mut Art) {
    sky(a, hex(0x141048));
    for (k, colour) in [hex(0x2c1c78), hex(0x3c2ca0), hex(0x4848cc), hex(0x4c88f0)]
        .into_iter()
        .enumerate()
    {
        let k = k as f32;
        let (wide, top) = (78. - 13. * k, 172. - 11. * k);
        a.blob(
            &[
                (-wide, 0.),
                (-wide, 0.),
                (-wide * 1.02, 90.),
                (-wide * 0.6, top - 14.),
                (0., top),
                (wide * 0.6, top - 14.),
                (wide * 1.02, 90.),
                (wide, 0.),
                (wide, 0.),
            ],
            colour,
        );
    }
    a.dot((0., 96.), (32., 38.), hex(0x90c8ff));
    a.cut(
        &[
            (-6., 48.),
            (6., 48.),
            (6., 96.),
            (25., 96.),
            (25., 107.),
            (6., 107.),
            (6., 130.),
            (-6., 130.),
            (-6., 107.),
            (-25., 107.),
            (-25., 96.),
            (-6., 96.),
        ],
        WHITE,
    );
    a.flat(
        &[(-24., 48.), (24., 48.), (70., -5.), (-70., -5.)],
        hex(0x6c5cd0),
    );
    a.flat(
        &[(-7., 48.), (7., 48.), (22., -5.), (-22., -5.)],
        hex(0xb0b8ff),
    );
    for (y, near, far) in [(38., 11., 29.), (25., 15., 42.), (9., 20., 58.)] {
        a.both(|a| block(a, (near, far), (y, y + (far - near) * 0.26), hex(0x7c3c58)));
    }
    specks(
        a,
        &[
            (-62., 120., 2.2),
            (60., 132., 2.),
            (-44., 146., 1.8),
            (68., 84., 2.2),
            (-70., 70., 2.),
        ],
        WHITE,
    );
}

/// A lake as pink as lemonade, with heaps of white salt and boats.
pub fn pink_lake(a: &mut Art) {
    sky(a, AZURE);
    disc(a, AZURE, (-30., 140.), 28., STRAW);
    ground(a, &[104., 112., 106., 114., 108.], SAND);
    a.flat(
        &[(-90., 102.), (90., 104.), (90., 20.), (-90., 20.)],
        hex(0xf0609c),
    );
    a.flat(
        &[(-90., 78.), (90., 70.), (90., 20.), (-90., 20.)],
        hex(0xe0488c),
    );
    for (x, y, long) in [
        (-50., 92., 16.),
        (24., 88., 20.),
        (-10., 66., 18.),
        (56., 58., 14.),
        (-56., 50., 14.),
    ] {
        a.line(&[(x - long, y), (x + long, y)], 2.4, hex(0xffa8c8));
    }
    for (x, y, size) in [(40., 72., 0.7), (-22., 46., 1.)] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            a.cut(
                &[(-34., 10.), (34., 10.), (24., -4.), (-24., -4.)],
                hex(0x2c4cb0),
            );
            a.cut(&[(-22., 10.), (20., 10.), (4., 21.), (-10., 20.)], WHITE);
            a.limb(&[(24., 10., 7.), (24., 28., 8.)], hex(0xffc030));
            a.ball((24., 36.), (4.6, 5.), hex(0x5c2c34));
            a.line(&[(30., 42.), (18., -10.)], 2.4, hex(0x7c3c34));
        });
    }
    ground(a, &[24., 18., 22., 16., 22.], hex(0xf0a850));
    for (x, wide, tall) in [(48., 25., 34.), (74., 20., 25.), (-68., 22., 27.)] {
        a.cut(
            &[
                (x - wide, 9.),
                (x + wide, 9.),
                (x + 3., 9. + tall),
                (x - 3., 9. + tall),
            ],
            WHITE,
        );
    }
}

/// Red stone under three white domes, with a tower at each corner.
pub fn red_mosque(a: &mut Art) {
    sky(a, AZURE);
    disc(a, AZURE, (0., 124.), 50., STRAW);
    let red = hex(0xd84c3c);
    for x in [-72., 72.] {
        a.cut(
            &[(x - 8., 20.), (x + 8., 20.), (x + 5., 132.), (x - 5., 132.)],
            red,
        );
        for y in [58., 96., 130.] {
            block(a, (x - 9., x + 9.), (y, y + 4.), CREAM);
        }
        dome(a, (x, 134.), 15., 16., WHITE);
    }
    for (x, wide, tall) in [(-36., 34., 36.), (36., 34., 36.), (0., 44., 50.)] {
        dome(a, (x, 80.), wide, tall, WHITE);
        a.line(&[(x, 80. + tall - 4.), (x, 90. + tall)], 2.4, LIT);
    }
    block(a, (-60., 60.), (20., 76.), red);
    a.line(&[(-60., 74.), (60., 74.)], 4., CREAM);
    block(a, (-21., 21.), (20., 88.), red);
    a.line(&[(-21., 86.), (21., 86.)], 4., CREAM);
    arch(a, 0., 20., 30., 56., CREAM);
    arch(a, 0., 20., 23., 49., hex(0x6c1c40));
    for x in [-50., -33., 33., 50.] {
        arch(a, x, 20., 14., 36., CREAM);
        arch(a, x, 20., 9., 31., hex(0x6c1c40));
    }
    ground(a, &[22., 20., 22., 20., 22.], hex(0x147860));
    a.flat(
        &[(-12., 21.), (12., 21.), (30., -5.), (-30., -5.)],
        hex(0xf8c890),
    );
}

/// A headland of bare rock that ends high above the sea.
pub fn cape(a: &mut Art) {
    sky(a, CORAL);
    disc(a, CORAL, (44., 122.), 34., STRAW);
    water(a, 66., hex(0x1470b0));
    let rock = hex(0xb86050);
    a.cut(
        &[
            (-90., 20.),
            (-90., 128.),
            (-52., 134.),
            (-20., 122.),
            (6., 124.),
            (18., 96.),
            (30., 62.),
            (40., 30.),
            (24., 18.),
        ],
        rock,
    );
    a.flat(
        &[
            (-90., 128.),
            (-52., 134.),
            (-20., 122.),
            (6., 124.),
            (0., 116.),
            (-26., 112.),
            (-54., 122.),
            (-90., 116.),
        ],
        hex(0xf8b878),
    );
    for (x, y) in [(-72., 100.), (-46., 104.), (-20., 98.)] {
        a.line(
            &[(x, y), (x + 6., y - 30.), (x + 2., y - 62.)],
            3.4,
            shaded(rock, 0.8),
        );
    }
    for (x, wide) in [(-66., 18.), (-30., 20.), (6., 22.), (38., 18.)] {
        a.dot((x, 21.), (wide, 5.), WHITE);
    }
    for (x, y) in [(38., 104.), (62., 84.), (68., 146.)] {
        a.line(&[(x - 8., y + 4.), (x, y), (x + 8., y + 4.)], 2.4, WHITE);
    }
}

/// White walls under many domes of green and gold.
pub fn many_domes(a: &mut Art) {
    sky(a, NIGHT);
    disc(a, NIGHT, (0., 116.), 54., AMBER);
    let wall = hex(0xf4f0ff);
    let (green, gold) = (hex(0x209870), hex(0xffc030));
    for (x, wide, top, size, colour) in [
        (0., 26., 106., 1.3, gold),
        (-32., 20., 84., 0.95, green),
        (32., 20., 84., 0.95, green),
        (-60., 20., 62., 0.95, green),
        (60., 20., 62., 0.95, green),
        (-17., 17., 68., 0.75, gold),
        (17., 17., 68., 0.75, gold),
    ] {
        block(a, (x - wide / 2., x + wide / 2.), (14., top), wall);
        arch(a, x, top - 22., 6., 15., hex(0x3c3c90));
        a.within((x, top), 0., Vec2::splat(size), |a| {
            a.blob(
                &[
                    (-10., 0.),
                    (-10., 0.),
                    (-14., 11.),
                    (-7., 23.),
                    (0., 32.),
                    (7., 23.),
                    (14., 11.),
                    (10., 0.),
                    (10., 0.),
                ],
                colour,
            );
            a.line(&[(0., 30.), (0., 44.)], 2.4, gold);
            a.line(&[(-4., 39.), (4., 39.)], 2.4, gold);
        });
    }
    block(a, (-70., 70.), (14., 42.), wall);
    for x in [-54., -28., 28., 54.] {
        arch(a, x, 18., 10., 19., hex(0x3c3c90));
    }
    arch(a, 0., 14., 16., 24., hex(0x7c3c30));
    ground(a, &[16., 20., 16., 20., 16.], PINE);
}
