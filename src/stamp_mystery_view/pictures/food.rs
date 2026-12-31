//! Things to eat and drink, each on a table with the light behind it.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, leaf, sky};
use crate::shared::ink::{hex, mix};
use crate::shared::random::hash;

const CHINA: Color = hex(0xf4f0ff);
const CRUST: Color = hex(0xe09030);
const LEAF: Color = hex(0x28a050);
const TOMATO: Color = hex(0xe8302c);

/// A wall with a pool of light on it, and a table.
fn table(a: &mut Art, wall: Color, light: Color, cloth: Color) {
    sky(a, wall);
    disc(a, wall, (0., 112.), 56., light);
    a.flat(&[(-90., -5.), (90., -5.), (90., 46.), (-90., 46.)], cloth);
    let edge = mix(cloth, WHITE, 0.3);
    a.flat(&[(-90., 43.), (90., 43.), (90., 46.), (-90., 46.)], edge);
    // The far side of the light falls on the cloth in one hard plane.
    let dark = shaded(cloth, 0.55);
    a.flat(&[(-10., -5.), (90., -5.), (90., 30.)], dark);
}

fn shadow(a: &mut Art, at: (f32, f32), radii: (f32, f32)) {
    a.dot(at, radii, Color { a: 0.45, ..INK });
}

/// A round bowl with something in it, seen a little from above. The rim is 68 up.
fn bowl(a: &mut Art, china: Color, band: Color, food: Color) {
    shadow(a, (6., 18.), (62., 11.));
    a.whole(
        &[
            (0., 68.),
            (74., 68.),
            (74., 68.),
            (62., 34.),
            (30., 17.),
            (30., 12.),
            (30., 12.),
            (0., 12.),
        ],
        china,
    );
    a.whole(
        &[
            (0., 44.),
            (69., 53.),
            (69., 53.),
            (66., 43.),
            (66., 43.),
            (0., 33.),
        ],
        band,
    );
    a.dot((0., 68.), (74., 19.), mix(china, WHITE, 0.5));
    a.dot((0., 67.), (67., 15.5), shaded(food, 0.6));
    a.dot((-3., 65.), (62., 13.), food);
}

/// A wide plate, with its middle at 40 up.
fn plate(a: &mut Art, china: Color, rim: Color) {
    shadow(a, (5., 30.), (80., 17.));
    a.ball((0., 38.), (80., 20.), rim);
    a.dot((0., 41.), (76., 18.), china);
    a.dot((0., 40.), (54., 11.5), shaded(china, 0.3));
}

fn steam(a: &mut Art, at: &[(f32, f32)]) {
    for &(x, y) in at {
        a.stripe(
            &[
                (x, y, 2.),
                (x - 9., y + 18., 7.),
                (x + 7., y + 38., 6.),
                (x - 3., y + 58., 1.),
            ],
            Color { a: 0.8, ..WHITE },
        );
    }
}

/// So many small things strewn in an oval, the same each time.
fn strewn(
    a: &mut Art,
    count: usize,
    at: (f32, f32),
    radii: (f32, f32),
    mut put: impl FnMut(&mut Art, usize, (f32, f32), f32),
) {
    for k in 0..count {
        // Evenly over the oval, as the seeds of a sunflower lie.
        let (far, turn) = (((k as f32 + 0.5) / count as f32).sqrt(), k as f32 * 2.39996);
        let place = (
            at.0 + turn.cos() * far * radii.0,
            at.1 + turn.sin() * far * radii.1,
        );
        put(a, k, place, hash(count as u64, k as i64));
    }
}

fn herbs(a: &mut Art, at: &[(f32, f32)], size: f32) {
    for (k, &(x, y)) in at.iter().enumerate() {
        let turn = k as f32 * 2.1;
        for side in [0.0, 1.9] {
            let way: f32 = turn + side;
            let tip = (x + way.cos() * size, y + way.sin() * size * 0.6);
            leaf(a, (x, y), tip, size * 0.55, LEAF);
        }
    }
}

/// The handle of a spoon that stands in a bowl.
fn spoon(a: &mut Art, at: (f32, f32), lean: f32) {
    a.turned(at, lean, |a| {
        a.limb(
            &[(0., -8., 5.), (0., 34., 5.), (0., 54., 11.)],
            hex(0xd8e0f0),
        );
    });
}

pub fn soup(a: &mut Art) {
    table(a, hex(0x1c3c9c), hex(0xffb050), hex(0x8c1c50));
    steam(a, &[(-28., 84.), (4., 92.), (34., 82.)]);
    bowl(a, hex(0x20a0a8), hex(0xffd060), hex(0xf06820));
    for (x, y) in [(-34., 66.), (4., 60.), (30., 70.)] {
        a.ball((x, y), (9., 5.), hex(0xffa838));
    }
    a.ball((-10., 71.), (8., 4.5), hex(0xc83c28));
    herbs(a, &[(14., 70.), (-22., 60.), (40., 63.)], 9.);
    spoon(a, (62., 74.), -0.5);
}

pub fn stew(a: &mut Art) {
    table(a, hex(0x501c70), hex(0xff8848), hex(0x0c5c68));
    steam(a, &[(-24., 98.), (12., 104.), (40., 94.)]);
    let pot = hex(0x384c88);
    shadow(a, (6., 16.), (70., 11.));
    for side in [-1., 1.] {
        a.limb(
            &[
                (side * 66., 62., 9.),
                (side * 86., 58., 8.),
                (side * 68., 42., 9.),
            ],
            hex(0x24305c),
        );
    }
    a.whole(
        &[
            (0., 80.),
            (72., 80.),
            (72., 80.),
            (68., 28.),
            (52., 12.),
            (0., 10.),
        ],
        pot,
    );
    a.dot((0., 80.), (74., 19.), mix(pot, WHITE, 0.45));
    a.dot((0., 79.), (66., 15.), hex(0x5c1820));
    a.dot((-2., 77.), (62., 12.5), hex(0xa83c20));
    for (x, y, r, colour) in [
        (-38., 80., 13., hex(0x7c3424)),
        (-10., 85., 14., hex(0x8c4028)),
        (22., 82., 13., hex(0x743020)),
        (44., 77., 10., hex(0xff9828)),
        (-22., 74., 10., hex(0xff9828)),
        (6., 73., 11., hex(0xf0c868)),
        (30., 72., 9., hex(0xf0c868)),
        (-46., 74., 8., hex(0xf0c868)),
    ] {
        a.ball((x, y), (r, r * 0.66), colour);
    }
    herbs(a, &[(-4., 78.), (36., 84.), (-34., 72.)], 8.);
}

pub fn porridge(a: &mut Art) {
    table(a, hex(0x146c9c), hex(0xffe08c), hex(0x6c2c18));
    steam(a, &[(-26., 98.), (18., 102.)]);
    bowl(a, hex(0xb04828), hex(0xffd8a0), hex(0xf8d070));
    a.blob(
        &[
            (-60., 68.),
            (-34., 88.),
            (0., 96.),
            (36., 87.),
            (60., 68.),
            (0., 56.),
        ],
        hex(0xffdc80),
    );
    a.line(
        &[(-34., 74.), (-6., 84.), (24., 78.), (40., 68.)],
        3.,
        hex(0xd89c38),
    );
    a.line(&[(-14., 66.), (8., 70.), (22., 64.)], 3., hex(0xd89c38));
    spoon(a, (48., 80.), -0.6);
}

pub fn beans(a: &mut Art) {
    table(a, hex(0x0c6454), hex(0xffc860), hex(0x3c2070));
    steam(a, &[(-20., 98.), (22., 100.)]);
    bowl(a, hex(0xd85030), hex(0xffe0a0), hex(0x6c2430));
    strewn(a, 22, (0., 70.), (52., 12.), |a, k, at, chance| {
        let colour = [hex(0x9c3440), hex(0x7c2438), hex(0xb84848)][k % 3];
        a.turned(at, chance * TAU, |a| {
            a.blob(
                &[
                    (-9., 0.),
                    (-5., 6.),
                    (2., 4.5),
                    (9., 5.),
                    (9., -3.),
                    (0., -6.),
                ],
                colour,
            );
        });
    });
    herbs(a, &[(-6., 78.), (24., 72.)], 9.);
}

pub fn rice(a: &mut Art) {
    table(a, hex(0x8c1c48), hex(0xffb838), hex(0x142c80));
    steam(a, &[(-26., 116.), (6., 126.), (34., 114.)]);
    bowl(a, hex(0x2858c8), CHINA, hex(0xf0e8d0));
    a.blob(
        &[
            (-64., 66.),
            (-52., 88.),
            (-26., 108.),
            (4., 114.),
            (32., 106.),
            (54., 88.),
            (64., 66.),
            (0., 54.),
        ],
        hex(0xfff8e4),
    );
    strewn(a, 34, (0., 82.), (48., 24.), |a, _, at, chance| {
        a.spot(at, (4.4, 1.6), chance * PI, hex(0xc8b8c8));
    });
    for (x, y, colour) in [
        (-26., 88., hex(0xff9020)),
        (12., 100., hex(0xff9020)),
        (34., 78., hex(0xff9020)),
        (-6., 76., LEAF),
        (22., 88., LEAF),
        (-40., 72., LEAF),
    ] {
        a.ball((x, y), (5.5, 4.5), colour);
    }
}

pub fn noodles(a: &mut Art) {
    table(a, hex(0x14707c), hex(0xffa040), hex(0x7c1444));
    steam(a, &[(-34., 88.), (30., 92.)]);
    bowl(a, hex(0x1c2c78), hex(0xff5438), hex(0xc86c28));
    let noodle = [hex(0xffd878), hex(0xf0b850)];
    for (k, drop) in [0., 7., 14.].into_iter().enumerate() {
        let wide = 52. - 6. * k as f32;
        a.line(
            &[
                (-wide, 68. - drop * 0.6),
                (-wide * 0.4, 80. - drop),
                (wide * 0.3, 78. - drop),
                (wide, 67. - drop * 0.6),
            ],
            5.,
            noodle[k % 2],
        );
    }
    // A mouthful on its way up.
    for (k, x) in [-12., -5., 2., 9.].into_iter().enumerate() {
        a.line(
            &[
                (x * 1.6 + 4., 74.),
                (x + 2., 100.),
                (x + 8., 132.),
                (x * 0.8 + 10., 144.),
            ],
            5.5,
            noodle[k % 2],
        );
    }
    for tip in [142., 152.] {
        a.limb(&[(-20., tip - 4., 4.), (82., tip + 24., 6.)], hex(0xb83c20));
    }
    herbs(a, &[(-34., 66.), (38., 64.)], 10.);
}

fn wheat(a: &mut Art, at: (f32, f32), lean: f32) {
    a.turned(at, lean, |a| {
        a.line(&[(0., -40.), (0., 50.)], 2.4, hex(0xffc040));
        for k in 0..5 {
            let y = 46. + 11. * k as f32;
            a.spot((-5., y), (3.6, 7.5), 0.5, hex(0xffc040));
            a.spot((5., y), (3.6, 7.5), -0.5, hex(0xe89828));
        }
        a.spot((0., 100.), (3.6, 8.), 0., hex(0xffc040));
    });
}

pub fn bread(a: &mut Art) {
    table(a, hex(0x2c2c94), hex(0xffd070), hex(0x0c7060));
    wheat(a, (66., 46.), -0.3);
    wheat(a, (78., 40.), 0.);
    shadow(a, (6., 22.), (74., 12.));
    a.blob(
        &[
            (-74., 40.),
            (-66., 76.),
            (-36., 96.),
            (4., 102.),
            (44., 92.),
            (72., 68.),
            (74., 38.),
            (50., 22.),
            (-52., 22.),
        ],
        CRUST,
    );
    for (x, lean) in [(-42., -0.35), (-10., -0.3), (22., -0.3), (50., -0.4)] {
        a.turned((x, 74.), lean, |a| {
            a.mark(
                &[
                    (0., 26.),
                    (0., 26.),
                    (8., 2.),
                    (2., -26.),
                    (2., -26.),
                    (-8., 0.),
                ],
                hex(0xffe0a0),
            );
        });
    }
}

/// Long loaves in a basket.
pub fn baguettes(a: &mut Art) {
    table(a, hex(0x2c50b8), hex(0xffd070), hex(0xc82c50));
    shadow(a, (4., 20.), (62., 11.));
    for (x, lean, tall) in [
        (-28., 0.3, 146.),
        (26., -0.34, 142.),
        (0., 0.02, 158.),
        (-14., 0.16, 134.),
        (16., -0.16, 138.),
    ] {
        a.turned((x, 26.), lean, |a| {
            a.blob(
                &[
                    (-10., 0.),
                    (-12., tall * 0.5),
                    (-9., tall * 0.88),
                    (0., tall),
                    (9., tall * 0.88),
                    (12., tall * 0.5),
                    (10., 0.),
                ],
                CRUST,
            );
            for k in 0..4 {
                let y = tall * (0.42 + 0.14 * k as f32);
                a.mark(
                    &[(-8., y - 7.), (-2., y - 2.), (8., y + 9.), (1., y + 5.)],
                    hex(0xffe0a0),
                );
            }
        });
    }
    let straw = hex(0xb05c34);
    a.cut(&[(-46., 18.), (46., 18.), (54., 70.), (-54., 70.)], straw);
    for (k, y) in [30., 43., 56.].into_iter().enumerate() {
        for x in 0..6 {
            let x = -40. + 15. * x as f32 + 7. * (k % 2) as f32;
            a.line(&[(x - 5., y), (x + 5., y)], 5., hex(0xe89c58));
        }
    }
    a.limb(&[(-56., 70., 8.), (56., 70., 8.)], hex(0xe89c58));
}

/// Dark rye bread, piled high: one with prawns and egg, and one with salmon.
pub fn open_sandwiches(a: &mut Art) {
    table(a, hex(0x0c6c80), hex(0xffd070), hex(0xc83450));
    shadow(a, (0., 18.), (80., 12.));
    a.ball((0., 26.), (80., 14.), CHINA);
    for (x, y) in [(-37., 34.), (39., 32.)] {
        a.cut(
            &[
                (x - 36., y),
                (x + 34., y),
                (x + 36., y + 17.),
                (x - 34., y + 17.),
            ],
            hex(0x6c3028),
        );
        for k in 0..5 {
            a.dot(
                (x - 24. + 12. * k as f32, y + 7. + 3. * (k % 2) as f32),
                (2.2, 1.6),
                hex(0xd89858),
            );
        }
        a.blob(
            &[
                (x - 40., y + 18.),
                (x - 26., y + 30.),
                (x - 8., y + 25.),
                (x + 10., y + 31.),
                (x + 28., y + 26.),
                (x + 40., y + 17.),
                (x + 20., y + 14.),
                (x - 20., y + 14.),
            ],
            hex(0x48b850),
        );
    }
    // Slices of egg, with prawns curled up on them.
    for (x, y) in [(-58., 68.), (-36., 72.), (-16., 67.)] {
        a.ball((x, y), (15., 12.), WHITE);
        a.dot((x, y), (7.5, 6.), hex(0xffb828));
    }
    for (x, y, lean) in [(-52., 88., 0.2), (-28., 91., -0.3), (-41., 107., 0.)] {
        a.turned((x, y), lean, |a| {
            a.limb(
                &[
                    (-13., -5., 5.),
                    (-9., 6., 11.),
                    (3., 9., 12.),
                    (12., 0., 8.),
                    (8., -7., 5.),
                ],
                hex(0xff8468),
            );
            for k in [-6., 1., 7.] {
                a.line(&[(k, 3.), (k * 1.2, 13.)], 1.8, hex(0xffd0b0));
            }
        });
    }
    // Salmon in folds, and a slice of lemon.
    for (x, y, wide) in [
        (20., 64., 19.),
        (44., 66., 20.),
        (60., 62., 16.),
        (30., 78., 19.),
        (50., 80., 17.),
    ] {
        a.blob(
            &[
                (x - wide, y - 5.),
                (x - wide * 0.4, y + 10.),
                (x + wide * 0.4, y + 6.),
                (x + wide, y + 9.),
                (x + wide * 0.8, y - 7.),
                (x, y - 3.),
            ],
            hex(0xff7840),
        );
        a.line(
            &[(x - wide * 0.6, y), (x, y + 3.), (x + wide * 0.6, y)],
            2.,
            hex(0xffc098),
        );
    }
    a.ball((42., 100.), (17., 17.), hex(0xffd028));
    a.dot((42., 100.), (13., 13.), hex(0xfff098));
    for k in 0..3 {
        let way = Vec2::from_angle(0.4 + k as f32 * PI / 3.) * 12.;
        a.line(
            &[(42. - way.x, 100. - way.y), (42. + way.x, 100. + way.y)],
            1.8,
            hex(0xffc828),
        );
    }
    herbs(a, &[(-42., 122.), (22., 92.), (64., 84.)], 0.9);
}

pub fn flatbread(a: &mut Art) {
    table(a, hex(0x9c2040), hex(0xffb848), hex(0x1c4080));
    plate(a, CHINA, hex(0x28a0a8));
    // A pile of rounds, each a little out of line, with their scorched spots.
    for (k, x) in [4., -5., 3., -2.].into_iter().enumerate() {
        let y = 46. + 11. * k as f32;
        let colour = [hex(0xe8a848), hex(0xf0b858)][k % 2];
        a.ball((x, y), (62., 19.), colour);
    }
    a.dot((-2., 82.), (56., 15.), hex(0xffd888));
    strewn(a, 11, (-2., 82.), (44., 10.), |a, _, at, chance| {
        a.dot(at, (4. + 5. * chance, 2. + 1.6 * chance), hex(0xb86428));
    });
    steam(a, &[(-22., 104.), (20., 106.)]);
}

pub fn pizza(a: &mut Art) {
    table(a, hex(0x0c6c48), hex(0xffe080), hex(0x9c1c30));
    a.within((0., 78.), 0., vec2(1.0, 0.86), |a| {
        shadow(a, (6., -8.), (80., 78.));
        a.ball((0., 0.), (78., 78.), CRUST);
        a.dot((0., 0.), (66., 66.), hex(0xd83420));
        strewn(a, 9, (0., 0.), (54., 54.), |a, _, at, chance| {
            a.ball(at, (13. + 6. * chance, 11. + 4. * chance), hex(0xfff0c8));
        });
        strewn(a, 6, (13., -6.), (46., 46.), |a, _, at, _| {
            a.ball(at, (8., 8.), TOMATO);
        });
        for k in 0..4 {
            let turn = 0.7 + k as f32 * TAU / 4.0;
            let at = (turn.cos() * 32., turn.sin() * 32.);
            leaf(a, at, (at.0 + 16., at.1 + 11.), 11., LEAF);
        }
        for k in 0..4 {
            let way = Vec2::from_angle(k as f32 * PI / 4.0) * 77.0;
            a.line(&[(-way.x, -way.y), (way.x, way.y)], 1.8, hex(0x8c1c1c));
        }
    });
}

pub fn cheese(a: &mut Art) {
    table(a, hex(0x3c2090), hex(0xff9c58), hex(0x146c60));
    shadow(a, (8., 20.), (78., 11.));
    let (front, top) = (hex(0xffc030), hex(0xffe488));
    a.cut(&[(-76., 24.), (56., 14.), (56., 72.), (-76., 82.)], front);
    a.cut(
        &[(56., 14.), (78., 34.), (78., 94.), (56., 72.)],
        hex(0xd88c20),
    );
    a.cut(&[(-76., 82.), (56., 72.), (78., 94.), (30., 118.)], top);
    for (x, y, r) in [
        (-46., 60., 9.),
        (-14., 40., 12.),
        (22., 56., 9.),
        (-52., 36., 6.),
        (36., 32., 7.),
    ] {
        a.dot((x, y), (r, r), hex(0xc87c18));
        a.dot(
            (x + r * 0.22, y - r * 0.2),
            (r * 0.74, r * 0.74),
            hex(0xf0a828),
        );
    }
    for (x, y, r) in [(10., 92., 9.), (40., 88., 7.), (28., 104., 6.)] {
        a.dot((x, y), (r, r * 0.45), hex(0xe0a430));
    }
}

pub fn dumpling(a: &mut Art) {
    table(a, hex(0x14609c), hex(0xffd0a0), hex(0x8c2440));
    steam(a, &[(-30., 104.), (4., 116.), (36., 102.)]);
    plate(a, hex(0x28307c), hex(0xffc040));
    for (x, y, size) in [
        (-22., 58., 0.9),
        (26., 58., 0.9),
        (-46., 40., 0.95),
        (48., 40., 0.95),
        (0., 36., 1.05),
    ] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            a.blob(
                &[
                    (-32., 2.),
                    (-28., 22.),
                    (-10., 36.),
                    (0., 42.),
                    (10., 36.),
                    (28., 22.),
                    (32., 2.),
                    (0., -8.),
                ],
                hex(0xfff0d0),
            );
            for x in [-15., -5., 5., 15.] {
                a.line(
                    &[(x * 0.3, 37.), (x, 25.), (x * 1.4, 12.)],
                    2.2,
                    hex(0xc8a088),
                );
            }
        });
    }
}

pub fn meat(a: &mut Art) {
    table(a, hex(0x4c1c60), hex(0xff7838), hex(0x1c1c48));
    // Over the coals.
    for (k, x) in [-62., -34., -4., 28., 58.].into_iter().enumerate() {
        a.ball((x, 26.), (17., 12.), hex(0x3c2440));
        let glow = [hex(0xff6820), hex(0xffb030)][k % 2];
        a.mark(&[(x - 9., 28.), (x, 34.), (x + 9., 27.), (x, 24.)], glow);
    }
    for (x, tall) in [(-48., 34.), (-16., 24.), (14., 36.), (46., 26.)] {
        a.mark(
            &[
                (x - 9., 32.),
                (x - 6., 46.),
                (x, 32. + tall),
                (x, 32. + tall),
                (x + 7., 44.),
                (x + 8., 32.),
            ],
            hex(0xff9c28),
        );
    }
    a.limb(&[(38., 104., 13.), (74., 136., 12.)], WHITE);
    a.ball((72., 143.), (8., 8.), WHITE);
    a.ball((80., 133.), (8., 8.), WHITE);
    a.blob(
        &[
            (-74., 84.),
            (-58., 116.),
            (-22., 130.),
            (16., 126.),
            (44., 106.),
            (40., 92.),
            (14., 76.),
            (-26., 62.),
            (-62., 64.),
        ],
        hex(0xb0442c),
    );
    for (x, y) in [(-46., 76.), (-24., 80.), (-2., 86.), (18., 94.)] {
        a.line(&[(x - 9., y - 4.), (x + 9., y + 30.)], 4., hex(0x5c1c28));
    }
}

pub fn chicken(a: &mut Art) {
    table(a, hex(0x0c6c80), hex(0xffd870), hex(0x7c1c54));
    steam(a, &[(-34., 118.), (4., 128.), (40., 116.)]);
    plate(a, CHINA, hex(0xffc040));
    for (x, y) in [(-62., 42.), (-46., 36.), (54., 36.), (66., 44.)] {
        a.ball((x, y), (12., 9.), hex(0xffd068));
    }
    a.blob(
        &[
            (-58., 52.),
            (-52., 88.),
            (-20., 112.),
            (18., 110.),
            (48., 88.),
            (56., 56.),
            (30., 38.),
            (-32., 38.),
        ],
        hex(0xd87828),
    );
    for side in [-1., 1.] {
        a.limb(&[(side * 56., 84., 7.), (side * 74., 102., 7.)], WHITE);
        a.ball((side * 76., 106.), (7., 6.), WHITE);
        a.limb(
            &[
                (side * 22., 60., 34.),
                (side * 40., 68., 32.),
                (side * 58., 86., 13.),
            ],
            hex(0xe88c34),
        );
    }
    a.line(&[(0., 104.), (2., 84.), (0., 64.)], 2.4, hex(0x9c4818));
    herbs(a, &[(-40., 38.), (34., 36.), (0., 34.)], 14.);
}

pub fn sausage(a: &mut Art) {
    table(a, hex(0x1c4c9c), hex(0xffc060), hex(0x5c1c4c));
    steam(a, &[(-30., 104.), (24., 108.)]);
    plate(a, CHINA, hex(0xd82c40));
    for (y, x) in [(76., 4.), (58., -6.), (40., 4.)] {
        a.limb(
            &[
                (-58. + x, y + 9., 22.),
                (-20. + x, y, 25.),
                (22. + x, y, 25.),
                (58. + x, y + 11., 22.),
            ],
            hex(0xb84c28),
        );
        for k in 0..4 {
            let at = -36. + 24. * k as f32 + x;
            a.line(&[(at - 5., y - 6.), (at + 5., y + 8.)], 3., hex(0x5c1c20));
        }
    }
    a.ball((62., 40.), (15., 8.), hex(0xffc828));
}

pub fn chips(a: &mut Art) {
    table(a, hex(0x14548c), hex(0xffa850), hex(0x0c5c4c));
    shadow(a, (8., 14.), (56., 9.));
    let potato = [hex(0xffd050), hex(0xf8b838), hex(0xffdc78)];
    for k in 0..13_usize {
        let x = -48. + 8. * k as f32;
        let tall = 58. + 34. * hash(4, k as i64) - (x * 0.05).powi(2) * 3.;
        a.turned((x * 0.8, 60.), -x * 0.006, |a| {
            a.cut(
                &[(-5.5, 0.), (5.5, 0.), (5.5, tall), (-5.5, tall + 2.)],
                potato[k % 3],
            );
        });
    }
    a.cut(
        &[
            (-54., 88.),
            (-28., 78.),
            (0., 74.),
            (28., 78.),
            (54., 88.),
            (40., 12.),
            (-40., 12.),
        ],
        TOMATO,
    );
    for x in [-26., 0., 26.] {
        let top = 75. + f32::abs(x) * 0.22;
        a.flat(
            &[
                (x * 1.3 - 6., top),
                (x * 1.3 + 6., top),
                (x + 5., 12.),
                (x - 5., 12.),
            ],
            WHITE,
        );
    }
}

pub fn salad(a: &mut Art) {
    table(a, hex(0x7c2068), hex(0xffd060), hex(0x145c8c));
    let green = [hex(0x48c050), hex(0x2c9c48), hex(0x7cd850)];
    let tips = [
        (-52., 104.),
        (-26., 122.),
        (6., 128.),
        (34., 120.),
        (56., 100.),
    ];
    for (k, (x, y)) in tips.into_iter().enumerate() {
        leaf(a, (x * 0.6, 58.), (x, y), 34., green[k % 3]);
    }
    bowl(a, hex(0xd89048), hex(0xb06428), hex(0x207c3c));
    strewn(a, 7, (0., 74.), (46., 10.), |a, k, at, _| {
        leaf(
            a,
            (at.0 - 12., at.1 - 6.),
            (at.0 + 13., at.1 + 9.),
            15.,
            green[k % 3],
        );
    });
    for (x, y) in [(-34., 82.), (4., 92.), (38., 80.)] {
        a.ball((x, y), (13., 12.), TOMATO);
        a.dot((x - 4., y + 4.), (3.4, 2.6), hex(0xffa890));
    }
    for (x, y) in [(-14., 78.), (22., 74.)] {
        a.ball((x, y), (12., 8.), hex(0xa8e078));
        a.dot((x, y), (8., 5.), hex(0xe0f8b8));
    }
    for (x, y) in [(-46., 70.), (48., 68.), (6., 68.)] {
        a.cut(
            &[
                (x - 7., y - 5.),
                (x + 7., y - 5.),
                (x + 7., y + 6.),
                (x - 7., y + 6.),
            ],
            WHITE,
        );
    }
}

pub fn vegetables(a: &mut Art) {
    table(a, hex(0x284098), hex(0xffc870), hex(0x7c2c1c));
    shadow(a, (4., 18.), (80., 12.));
    // A cabbage, with its leaves standing away from it.
    for (tip, colour) in [
        ((-66., 82.), hex(0x189050)),
        ((62., 92.), hex(0x14804c)),
        ((-34., 122.), hex(0x28a858)),
        ((30., 124.), hex(0x20984c)),
    ] {
        leaf(a, (0., 26.), tip, 60., colour);
    }
    a.ball((-2., 66.), (45., 43.), hex(0x7cd060));
    for points in [
        [(-2., 24.), (-6., 62.), (-4., 104.)],
        [(-4., 44.), (-24., 64.), (-32., 88.)],
        [(-4., 50.), (18., 68.), (26., 90.)],
    ] {
        a.line(&points, 3., hex(0xd8f4a0));
    }
    a.turned((56., 34.), 1.05, |a| {
        a.limb(
            &[(0., -22., 4.), (0., 8., 17.), (0., 30., 24.)],
            hex(0xff8020),
        );
        for x in [-9., 0., 9.] {
            leaf(a, (0., 38.), (x * 2., 62.), 8., LEAF);
        }
    });
    a.ball((-60., 32.), (18., 17.), TOMATO);
    herbs(a, &[(-60., 48.)], 9.);
}

pub fn fruit(a: &mut Art) {
    table(a, hex(0x1c6cb8), hex(0xffe890), hex(0x6c1c60));
    bowl(a, CHINA, hex(0x2c60d0), hex(0x503078));
    for (x, y, colour) in [
        (-32., 84., hex(0xe82c38)),
        (32., 84., hex(0x98d038)),
        (0., 100., hex(0xffb020)),
        (-6., 78., hex(0xf04838)),
    ] {
        a.within((x, y), 0., Vec2::ONE, |a| {
            a.whole(
                &[
                    (0., 24.),
                    (16., 30.),
                    (31., 18.),
                    (30., -8.),
                    (14., -28.),
                    (0., -24.),
                ],
                colour,
            );
            a.limb(&[(0., 22., 4.), (4., 40., 4.)], hex(0x6c3420));
            leaf(a, (3., 34.), (26., 46.), 13., LEAF);
            a.dot((-14., 11.), (5., 7.), mix(colour, WHITE, 0.6));
        });
    }
    // The front of the bowl again, over the fruit.
    a.whole(
        &[
            (0., 50.),
            (50., 57.),
            (74., 69.),
            (74., 69.),
            (62., 34.),
            (30., 17.),
            (30., 12.),
            (30., 12.),
            (0., 12.),
        ],
        CHINA,
    );
    a.whole(
        &[
            (0., 40.),
            (66., 53.),
            (66., 53.),
            (62., 42.),
            (62., 42.),
            (0., 29.),
        ],
        hex(0x2c60d0),
    );
}

pub fn cake(a: &mut Art) {
    table(a, hex(0x0c7080), hex(0xffb8c0), hex(0x501c78));
    plate(a, CHINA, hex(0xffc040));
    let (sponge, icing) = (hex(0xd88c40), hex(0x7c3424));
    a.cut(&[(-58., 40.), (34., 32.), (34., 90.), (-58., 98.)], sponge);
    a.cut(
        &[(34., 32.), (62., 48.), (62., 104.), (34., 90.)],
        hex(0xa85c30),
    );
    a.flat(
        &[(-58., 64.), (34., 56.), (34., 65.), (-58., 73.)],
        hex(0xffe8c0),
    );
    a.flat(
        &[(34., 56.), (62., 70.), (62., 79.), (34., 65.)],
        hex(0xe0b8a0),
    );
    a.cut(&[(-58., 98.), (34., 90.), (62., 104.), (14., 124.)], icing);
    a.mark(
        &[
            (-58., 100.),
            (-58., 100.),
            (34., 92.),
            (34., 92.),
            (34., 78.),
            (24., 80.),
            (12., 90.),
            (0., 78.),
            (-14., 92.),
            (-30., 82.),
            (-44., 94.),
            (-58., 88.),
        ],
        icing,
    );
    a.ball((14., 116.), (13., 11.), WHITE);
    a.ball((14., 129.), (10., 10.), hex(0xe81c48));
    a.line(&[(15., 137.), (20., 150.), (30., 156.)], 2.6, hex(0x3c7c30));
}

pub fn chocolate(a: &mut Art) {
    table(a, hex(0x10705c), hex(0xffc458), hex(0x5c1840));
    // The pod that it grows in, cut open, and a bar.
    a.turned((-30., 88.), 0.5, |a| {
        a.blob(
            &[
                (0., 66.),
                (0., 66.),
                (28., 34.),
                (30., -10.),
                (12., -52.),
                (0., -60.),
                (-12., -52.),
                (-30., -10.),
                (-28., 34.),
            ],
            hex(0xe87820),
        );
        a.mark(
            &[
                (0., 48.),
                (17., 24.),
                (18., -12.),
                (0., -44.),
                (-18., -12.),
                (-17., 24.),
            ],
            hex(0xfff0d8),
        );
        for (x, y) in [
            (-6., 30.),
            (6., 18.),
            (-7., 5.),
            (7., -7.),
            (-5., -20.),
            (4., -31.),
        ] {
            a.ball((x, y), (6.5, 7.5), hex(0x7c3850));
        }
    });
    a.turned((34., 52.), -0.22, |a| {
        shadow(a, (4., -34.), (42., 7.));
        a.cut(
            &[(-36., -32.), (36., -32.), (36., 36.), (-36., 36.)],
            hex(0x6c3020),
        );
        for k in 0..9 {
            let (x, y) = (-32. + 22.6 * (k % 3) as f32, -28. + 21.4 * (k / 3) as f32);
            a.cut(
                &[(x, y), (x + 19., y), (x + 19., y + 18.), (x, y + 18.)],
                hex(0x8c4428),
            );
        }
    });
}

pub fn coconut(a: &mut Art) {
    table(a, hex(0x1890b0), hex(0xfff0a0), hex(0xd89038));
    for tip in [(-84., 150.), (-40., 176.), (60., 170.), (86., 128.)] {
        leaf(a, (0., 84.), tip, 29., hex(0x107858));
    }
    shadow(a, (4., 24.), (78., 11.));
    a.ball((-30., 68.), (42., 42.), hex(0x7c4428));
    for (x, y) in [(-46., 90.), (-56., 62.), (-26., 98.), (-60., 78.)] {
        a.line(&[(x, y), (x + 10., y - 12.)], 2., hex(0xc88850));
    }
    for (x, y) in [(-36., 78.), (-22., 80.), (-29., 66.)] {
        a.dot((x, y), (4., 5.), INK);
    }
    a.ball((36., 50.), (42., 32.), hex(0x6c3820));
    a.dot((36., 60.), (42., 21.), hex(0x9c5c30));
    a.dot((36., 60.), (37., 17.5), WHITE);
    a.dot((36., 57.), (26., 11.), hex(0xb8c8e8));
    a.dot((33., 58.), (22., 8.), hex(0xe8f4ff));
}

pub fn coffee(a: &mut Art) {
    table(a, hex(0x7c2020), hex(0xffb050), hex(0x103c68));
    steam(a, &[(-22., 102.), (6., 112.), (32., 100.)]);
    shadow(a, (6., 20.), (76., 11.));
    a.ball((0., 24.), (74., 13.), CHINA);
    a.limb(
        &[(46., 82., 11.), (78., 72., 11.), (46., 46., 11.)],
        hex(0x18a0a0),
    );
    a.whole(
        &[
            (0., 92.),
            (54., 92.),
            (54., 92.),
            (46., 42.),
            (24., 24.),
            (0., 22.),
        ],
        hex(0x20b0a8),
    );
    a.dot((0., 92.), (54., 14.), hex(0xb8f0e0));
    a.dot((0., 91.), (48., 11.), hex(0x4c1c18));
    a.dot((-4., 89.), (36., 7.), hex(0x9c5428));
    for (x, y, lean) in [(-64., 24., 0.5), (62., 22., -0.6), (-40., 12., 1.2)] {
        a.turned((x, y), lean, |a| {
            a.ball((0., 0.), (12., 8.), hex(0x6c3020));
            a.line(&[(-9., 0.), (0., 2.), (9., 0.)], 2., hex(0x2c0c14));
        });
    }
}

pub fn tea(a: &mut Art) {
    table(a, hex(0x24308c), hex(0xffd060), hex(0x8c2c40));
    let silver = hex(0xc8d4ec);
    shadow(a, (4., 22.), (80., 11.));
    a.limb(
        &[(-10., 74., 13.), (10., 88., 11.), (22., 122., 7.)],
        silver,
    );
    a.limb(
        &[(-62., 104., 8.), (-88., 88., 8.), (-66., 56., 8.)],
        hex(0x5c3048),
    );
    a.blob(
        &[
            (-40., 122.),
            (-20., 112.),
            (-4., 72.),
            (-14., 30.),
            (-66., 30.),
            (-76., 72.),
            (-60., 112.),
        ],
        silver,
    );
    a.blob(
        &[(-60., 114.), (-40., 136.), (-20., 114.), (-40., 108.)],
        hex(0xa8b8dc),
    );
    a.ball((-40., 140.), (6., 6.), hex(0xd86c30));
    for x in [26., 60.] {
        a.cut(
            &[
                (x - 15., 64.),
                (x + 15., 64.),
                (x + 11., 20.),
                (x - 11., 20.),
            ],
            hex(0xe89828),
        );
        a.flat(
            &[
                (x - 15., 74.),
                (x + 15., 74.),
                (x + 15., 62.),
                (x - 15., 62.),
            ],
            hex(0xd8e8f8),
        );
        a.flat(
            &[
                (x - 14., 38.),
                (x + 14., 38.),
                (x + 13., 31.),
                (x - 13., 31.),
            ],
            hex(0xffe070),
        );
        leaf(a, (x - 3., 66.), (x + 9., 90.), 14., LEAF);
        leaf(a, (x - 2., 66.), (x - 13., 84.), 12., hex(0x50c468));
    }
}

pub fn sushi(a: &mut Art) {
    table(a, hex(0x0c6078), hex(0xff7060), hex(0x2c1c5c));
    a.cut(
        &[(-82., 20.), (82., 20.), (76., 48.), (-76., 48.)],
        hex(0xc87838),
    );
    a.cut(
        &[(-82., 12.), (82., 12.), (82., 20.), (-82., 20.)],
        hex(0x7c3c28),
    );
    let roll = |a: &mut Art, at: (f32, f32), heart: Color| {
        a.within(at, 0., Vec2::ONE, |a| {
            a.blob(
                &[
                    (-25., 30.),
                    (-25., 6.),
                    (0., -4.),
                    (25., 6.),
                    (25., 30.),
                    (0., 18.),
                ],
                hex(0x1c3440),
            );
            a.ball((0., 32.), (25., 13.), hex(0x1c3440));
            a.dot((0., 33.), (21., 10.), WHITE);
            a.dot((0., 33.), (10., 5.), heart);
        });
    };
    roll(a, (54., 38.), hex(0xffc030));
    a.within((-22., 78.), 0., Vec2::ONE, |a| {
        a.blob(
            &[(-34., 0.), (-30., 20.), (30., 20.), (34., 0.), (0., -8.)],
            WHITE,
        );
        a.blob(
            &[
                (-42., 14.),
                (-30., 32.),
                (6., 38.),
                (36., 28.),
                (42., 10.),
                (6., 20.),
            ],
            hex(0xff7850),
        );
        for x in [-20., -2., 16.] {
            a.line(&[(x - 4., 20.), (x + 6., 35.)], 2.6, hex(0xffc8a8));
        }
    });
    roll(a, (-50., 34.), hex(0xff7048));
    roll(a, (4., 34.), hex(0x58c050));
    for lift in [0., 11.] {
        a.limb(
            &[(20., 118. + lift, 4.), (84., 148. + lift, 6.)],
            hex(0xd82c40),
        );
    }
}

pub fn sweet(a: &mut Art) {
    table(a, hex(0x5c2090), hex(0xffc0a0), hex(0x0c6c68));
    plate(a, hex(0xffd870), hex(0xc87828));
    for (x, y, colour) in [
        (-34., 52., hex(0xf04878)),
        (26., 54., hex(0x58c878)),
        (-4., 82., hex(0xffa030)),
        (-46., 34., hex(0xffb030)),
        (42., 32., hex(0xe83c70)),
        (-2., 30., hex(0x9c60e0)),
    ] {
        a.cut(
            &[
                (x - 24., y),
                (x + 8., y - 7.),
                (x + 8., y + 24.),
                (x - 24., y + 31.),
            ],
            colour,
        );
        a.cut(
            &[
                (x + 8., y - 7.),
                (x + 26., y + 4.),
                (x + 26., y + 35.),
                (x + 8., y + 24.),
            ],
            shaded(colour, 0.6),
        );
        // Dusted with sugar.
        a.cut(
            &[
                (x - 24., y + 31.),
                (x + 8., y + 24.),
                (x + 26., y + 35.),
                (x - 5., y + 43.),
            ],
            mix(colour, WHITE, 0.82),
        );
        for (dx, dy) in [(-15., 20.), (-6., 9.), (-1., 19.), (-16., 7.)] {
            a.dot((x + dx, y + dy), (2., 2.), mix(colour, WHITE, 0.75));
        }
    }
}

pub fn spice(a: &mut Art) {
    table(a, hex(0x0c6858), hex(0xffa850), hex(0x4c1c5c));
    for (x, y, colour, sack) in [
        (-44., 82., hex(0xe83820), hex(0xd8a868)),
        (44., 82., hex(0xffc020), hex(0xc89458)),
        (0., 52., hex(0x9c4c20), hex(0xe8bc80)),
    ] {
        shadow(a, (x + 4., y - 24.), (34., 6.));
        a.blob(
            &[
                (x - 28., y + 8.),
                (x - 10., y + 34.),
                (x, y + 42.),
                (x + 10., y + 34.),
                (x + 28., y + 8.),
            ],
            colour,
        );
        a.blob(
            &[
                (x - 34., y + 14.),
                (x - 34., y + 14.),
                (x, y + 4.),
                (x + 34., y + 14.),
                (x + 34., y + 14.),
                (x + 30., y - 20.),
                (x, y - 28.),
                (x - 30., y - 20.),
            ],
            sack,
        );
    }
    // Nutmegs, whole and cut.
    a.ball((-58., 26.), (15., 12.), hex(0x8c4c2c));
    a.ball((58., 26.), (15., 12.), hex(0x7c4028));
    a.dot((58., 27.), (11., 8.5), hex(0xe8c090));
    a.line(
        &[(50., 25.), (57., 30.), (62., 24.), (67., 28.)],
        2.,
        hex(0x7c4028),
    );
    a.limb(&[(-24., 12., 7.), (26., 16., 7.)], hex(0xb05c28));
}

pub fn palm(a: &mut Art) {
    let warm = hex(0xe8502c);
    sky(a, warm);
    disc(a, warm, (16., 96.), 46., hex(0xffdc60));
    ground(a, &[34., 40., 36., 42., 36.], hex(0x9c2454));
    ground(a, &[14., 20., 26., 18., 14.], hex(0x481450));
    a.limb(
        &[(-8., 14., 18.), (-2., 60., 13.), (8., 118., 10.)],
        hex(0xb06038),
    );
    for k in 0..7 {
        let (x, y) = (-6. + 1.9 * k as f32, 30. + 13. * k as f32);
        a.line(
            &[(x - 7., y + 2.), (x, y - 2.), (x + 6., y + 2.)],
            2.2,
            hex(0x5c2434),
        );
    }
    for (tip, bend, colour) in [
        ((-74., 92.), (-48., 142.), hex(0x0c6c58)),
        ((80., 88.), (58., 140.), hex(0x0c6450)),
        ((-62., 150.), (-24., 164.), hex(0x18945c)),
        ((74., 146.), (40., 164.), hex(0x148454)),
        ((-26., 80.), (-30., 126.), hex(0x18945c)),
        ((40., 78.), (44., 122.), hex(0x18945c)),
        ((10., 182.), (4., 150.), hex(0x20a864)),
    ] {
        a.limb(
            &[(8., 120., 7.), (bend.0, bend.1, 17.), (tip.0, tip.1, 2.)],
            colour,
        );
    }
    for (x, y) in [(0., 112.), (15., 112.), (8., 105.)] {
        a.ball((x, y), (7., 7.), hex(0xffa028));
    }
}
