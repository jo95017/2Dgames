//! Dishes that are too well known to stand in for one another.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, WHITE, shaded};
use super::super::scenery::leaf;
use super::food::{CHINA, CRUST, LEAF, TOMATO, bowl, herbs, plate, shadow, steam, strewn, table};
use crate::shared::ink::{hex, mix};

const CREAM: Color = hex(0xfff0d0);
const MEAT: Color = hex(0x8c4030);
const TOAST: Color = hex(0xb86428);

/// Custard tarts, scorched on top.
pub fn custard_tarts(a: &mut Art) {
    table(a, hex(0x1c58b8), hex(0xffd880), hex(0xf0e8f8));
    plate(a, hex(0x3c80d8), CHINA);
    for (x, y) in [(2., 74.), (-37., 46.), (38., 44.)] {
        a.cut(
            &[
                (x - 35., y + 14.),
                (x + 35., y + 14.),
                (x + 25., y - 14.),
                (x - 25., y - 14.),
            ],
            CRUST,
        );
        for k in -2..=2 {
            let lean = k as f32;
            a.line(
                &[(x + lean * 10., y - 12.), (x + lean * 13., y + 8.)],
                2.4,
                hex(0xffd898),
            );
        }
        a.ball((x, y + 15.), (37., 13.), hex(0xf0b050));
        a.dot((x, y + 16.), (30., 9.5), hex(0xffd83c));
        for (dx, dy, size) in [
            (-14., 2., 7.),
            (4., 5., 6.),
            (15., -2., 6.5),
            (-3., -4., 5.),
        ] {
            a.dot((x + dx, y + 16. + dy), (size, size * 0.4), hex(0x8c4020));
        }
    }
    steam(a, &[(-18., 108.), (20., 108.)]);
}

/// A steak in a bun with everything on it, and chips.
pub fn steak_sandwich(a: &mut Art) {
    table(a, hex(0x186c98), hex(0xffd070), hex(0x7c2c40));
    plate(a, CHINA, hex(0x48a0d8));
    for (x, lean) in [(56., -0.5), (64., -0.2), (72., 0.1), (50., -0.9)] {
        a.turned((x, 42.), lean, |a| {
            a.limb(&[(0., -4., 8.), (0., 34., 8.)], hex(0xffc848));
        });
    }
    let x = -14.;
    a.blob(
        &[
            (x - 50., 44.),
            (x - 46., 58.),
            (x + 46., 58.),
            (x + 50., 44.),
            (x + 36., 34.),
            (x - 36., 34.),
        ],
        CRUST,
    );
    // The steak is wider than the bun.
    a.blob(
        &[
            (x - 58., 66.),
            (x - 40., 78.),
            (x, 74.),
            (x + 44., 78.),
            (x + 60., 66.),
            (x + 48., 54.),
            (x - 10., 58.),
            (x - 48., 54.),
        ],
        MEAT,
    );
    a.cut(
        &[
            (x - 48., 80.),
            (x + 48., 80.),
            (x + 34., 72.),
            (x + 20., 64.),
            (x + 6., 73.),
            (x - 30., 72.),
        ],
        hex(0xffc838),
    );
    for k in [-30., 0., 30.] {
        a.ball((x + k, 84.), (19., 6.), TOMATO);
    }
    a.blob(
        &[
            (x - 56., 88.),
            (x - 36., 98.),
            (x - 14., 92.),
            (x + 10., 99.),
            (x + 34., 93.),
            (x + 56., 90.),
            (x + 34., 84.),
            (x + 12., 89.),
            (x - 14., 83.),
            (x - 36., 88.),
        ],
        LEAF,
    );
    a.ball((x + 4., 99.), (42., 8.), WHITE);
    a.dot((x + 22., 100.), (14., 5.), hex(0xffb020));
    a.blob(
        &[
            (x - 50., 104.),
            (x - 42., 130.),
            (x - 14., 146.),
            (x + 16., 146.),
            (x + 42., 130.),
            (x + 50., 104.),
        ],
        CRUST,
    );
    for (dx, y) in [
        (-26., 126.),
        (-8., 135.),
        (10., 128.),
        (26., 122.),
        (-12., 118.),
    ] {
        a.spot((x + dx, y), (4., 2.2), 0.4, CREAM);
    }
}

/// Three folded tortillas, full.
pub fn tacos(a: &mut Art) {
    table(a, hex(0x0c7c88), hex(0xffc850), hex(0xc82c60));
    plate(a, hex(0x2c58b8), hex(0xffc040));
    for (x, y) in [(30., 62.), (4., 52.), (-22., 42.)] {
        let corn = hex(0xffc458);
        a.within((x, y), 0., Vec2::ONE, |a| {
            // The far half stands a little higher.
            a.blob(
                &[
                    (-46., 0.),
                    (-40., 38.),
                    (-6., 62.),
                    (32., 48.),
                    (48., 4.),
                    (48., 4.),
                ],
                shaded(corn, 0.6),
            );
            for (x, y, size, colour) in [
                (-34., 34., 9., LEAF),
                (-22., 45., 11., MEAT),
                (-8., 52., 10., LEAF),
                (6., 51., 10., TOMATO),
                (19., 44., 11., MEAT),
                (31., 33., 10., LEAF),
                (-14., 38., 9., TOMATO),
            ] {
                a.ball((x, y), (size, size * 0.85), colour);
            }
            for (x, y) in [(-26., 50.), (0., 58.), (24., 50.)] {
                a.line(&[(x - 7., y - 3.), (x + 7., y + 3.)], 3.4, WHITE);
            }
            a.blob(
                &[
                    (-48., -6.),
                    (-42., 24.),
                    (-10., 46.),
                    (28., 34.),
                    (46., -6.),
                    (0., -10.),
                ],
                corn,
            );
            for (x, y) in [(-26., 12.), (-6., 26.), (16., 10.), (-8., 4.), (28., 18.)] {
                a.dot((x, y), (4., 2.6), TOAST);
            }
        });
    }
}

/// Two thin waffles with syrup between them, over a cup.
pub fn stroopwafels(a: &mut Art) {
    table(a, hex(0x2858b8), hex(0xffc060), hex(0xe86030));
    // A pile of them, seen from the side.
    shadow(a, (34., 18.), (44., 8.));
    for k in 0..4 {
        let y = 22. + 9. * k as f32;
        let x = 38. + if k % 2 == 0 { 2. } else { -2. };
        a.ball((x, y), (43., 9.), hex(0xe8a048));
        a.line(
            &[(x - 38., y - 1.), (x, y - 6.), (x + 38., y - 1.)],
            2.6,
            hex(0x7c3420),
        );
    }
    waffle(a, (-16., 88.), 58.);
}

fn waffle(a: &mut Art, at: (f32, f32), size: f32) {
    a.ball((at.0 + 6., at.1 - 5.), (size, size), hex(0x7c3420));
    a.ball(at, (size, size), hex(0xf0b058));
    // The grid that the iron leaves.
    for k in -3..=3 {
        let off = k as f32 * size * 0.26;
        let half = (size * size * 0.82 - off * off).max(0.).sqrt();
        for turn in [0.6_f32, 0.6 + std::f32::consts::FRAC_PI_2] {
            let (along, over) = (Vec2::from_angle(turn), Vec2::from_angle(turn).perp());
            let (p, q) = (over * off - along * half, over * off + along * half);
            a.line(
                &[(at.0 + p.x, at.1 + p.y), (at.0 + q.x, at.1 + q.y)],
                3.4,
                hex(0xb86830),
            );
        }
    }
}

/// A dark, shiny chocolate cake, with a line of apricot jam where it has been cut.
pub fn chocolate_cake(a: &mut Art) {
    table(a, hex(0x8c1c48), hex(0xffc878), hex(0x2c4c90));
    plate(a, CHINA, hex(0xffc040));
    let (icing, sponge) = (hex(0x4c2024), hex(0x844030));
    a.whole(
        &[
            (0., 92.),
            (62., 92.),
            (62., 92.),
            (60., 42.),
            (34., 34.),
            (0., 31.),
        ],
        icing,
    );
    a.ball((0., 92.), (62., 19.), mix(icing, WHITE, 0.1));
    a.mark(
        &[(-46., 96.), (-20., 105.), (8., 106.), (-18., 100.)],
        hex(0xb07868),
    );
    // A slice has gone.
    a.flat(&[(-4., 94.), (22., 72.), (22., 31.), (-4., 48.)], sponge);
    a.flat(
        &[(-4., 94.), (56., 86.), (56., 41.), (22., 31.), (22., 72.)],
        CHINA,
    );
    a.flat(
        &[(-4., 94.), (-4., 48.), (56., 41.), (56., 84.)],
        shaded(sponge, 0.35),
    );
    a.flat(&[(-4., 48.), (56., 41.), (22., 31.)], shaded(CHINA, 0.3));
    a.flat(
        &[(-4., 74.), (56., 65.), (56., 71.), (-4., 80.)],
        hex(0xffa028),
    );
    a.flat(&[(-4., 94.), (56., 85.), (56., 80.), (-4., 88.)], icing);
    // Whipped cream, which it is always served with.
    for (x, y, size) in [(-58., 40., 14.), (-46., 36., 12.), (-54., 51., 10.)] {
        a.ball((x, y), (size, size * 0.85), WHITE);
    }
    a.ball((-22., 97.), (13., 5.), hex(0xa85c38));
}

/// A boat of bread, full of melted cheese, with an egg on it.
pub fn cheese_boat(a: &mut Art) {
    table(a, hex(0x9c2438), hex(0xffc860), hex(0x186c78));
    shadow(a, (4., 34.), (82., 26.));
    a.turned((0., 70.), 0.14, |a| {
        a.blob(
            &[
                (-88., 4.),
                (-88., 4.),
                (-50., 34.),
                (0., 44.),
                (50., 34.),
                (88., 4.),
                (88., 4.),
                (50., -28.),
                (0., -38.),
                (-50., -28.),
            ],
            CRUST,
        );
        a.mark(
            &[
                (-60., 4.),
                (-60., 4.),
                (-34., 23.),
                (0., 29.),
                (34., 23.),
                (60., 4.),
                (60., 4.),
                (34., -14.),
                (0., -21.),
                (-34., -14.),
            ],
            hex(0xffe890),
        );
        a.ball((2., 4.), (20., 14.), hex(0xffa818));
        for (x, y) in [(-34., 6.), (-24., -8.), (32., 12.), (36., -3.), (-14., 18.)] {
            a.dot((x, y), (6., 3.), hex(0xe89838));
        }
        for (x, y) in [(-66., 14.), (-58., -14.), (60., 18.), (62., -10.)] {
            a.dot((x, y), (6., 3.), TOAST);
        }
    });
    steam(a, &[(-24., 116.), (20., 120.)]);
}

/// Little fried parcels. One is open, and is green inside.
pub fn green_fritters(a: &mut Art) {
    table(a, hex(0xc82840), hex(0xfff0c0), hex(0x2c3c90));
    plate(a, CHINA, hex(0xe8485c));
    for (x, y, lean) in [
        (-38., 54., 0.1),
        (36., 56., -0.12),
        (-16., 78., -0.1),
        (22., 84., 0.14),
    ] {
        a.turned((x, y), lean, |a| {
            // A crimped edge all round.
            for k in 0..9 {
                let turn = std::f32::consts::PI * k as f32 / 8.;
                a.dot(
                    (turn.cos() * 30., turn.sin() * 23. - 6.),
                    (5., 5.),
                    hex(0xffc878),
                );
            }
            a.blob(
                &[
                    (-31., -8.),
                    (-31., -8.),
                    (-24., 11.),
                    (0., 19.),
                    (24., 11.),
                    (31., -8.),
                    (31., -8.),
                ],
                CRUST,
            );
            a.dot((-6., 5.), (7., 3.), TOAST);
        });
    }
    a.ball((2., 44.), (29., 17.), CRUST);
    a.dot((2., 45.), (23., 12.5), LEAF);
    strewn(a, 9, (2., 45.), (18., 9.), |a, k, at, _| {
        a.dot(at, (4., 2.6), [WHITE, hex(0x146c40)][k % 2]);
    });
    leaf(a, (-74., 40.), (-54., 34.), 10., LEAF);
}

/// A smooth pale dome of pounded yam, or of barley dough, in a red sauce.
pub fn pounded_yam(a: &mut Art) {
    table(a, hex(0x0c7058), hex(0xffc850), hex(0xc84828));
    bowl(a, hex(0x7c3c30), hex(0xffb838), hex(0xd84020));
    for (x, y) in [(-52., 66.), (50., 68.), (-40., 57.), (42., 57.)] {
        a.ball((x, y), (10., 6.), MEAT);
    }
    a.blob(
        &[
            (-40., 62.),
            (-38., 90.),
            (-20., 110.),
            (4., 114.),
            (28., 104.),
            (40., 82.),
            (40., 62.),
            (0., 54.),
        ],
        CREAM,
    );
    herbs(a, &[(-56., 72.), (54., 74.)], 10.);
    steam(a, &[(-20., 120.), (18., 122.)]);
}

/// A clay pot with a tall pointed lid, for the stew of the same name.
pub fn tagine(a: &mut Art) {
    table(a, hex(0x186078), hex(0xffc850), hex(0x70205c));
    shadow(a, (6., 16.), (76., 11.));
    let (clay, band) = (hex(0xc85c30), hex(0x2878a8));
    a.whole(
        &[(0., 54.), (74., 54.), (66., 26.), (48., 14.), (0., 12.)],
        clay,
    );
    a.whole(
        &[
            (0., 140.),
            (10., 134.),
            (20., 104.),
            (42., 72.),
            (66., 54.),
            (0., 46.),
        ],
        mix(clay, WHITE, 0.12),
    );
    // A painted band runs round the lid, and a knob tops it.
    a.whole(&[(0., 82.), (35., 82.), (47., 69.), (0., 65.)], band);
    a.ball((0., 144.), (13., 11.), band);
    for x in [-30., -10., 10., 30.] {
        a.dot((x, 74.), (4., 4.), hex(0xffd868));
    }
    steam(a, &[(-54., 84.), (54., 84.)]);
}
