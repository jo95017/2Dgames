//! Places whose clue says what stands there: ruins, palaces and two towns.

use std::f32::consts::PI;

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, leaf, sky};
use super::places::{arch, block, cloud, pine, roof};
use crate::shared::ink::{hex, mix};

const STONE: Color = hex(0xf0c890);
const MUD: Color = hex(0xd88850);
const SKIN: Color = hex(0x9c5c40);
const GOLD: Color = hex(0xffc030);
const RED: Color = hex(0xd83838);

/// Leaves in the bottom corners.
fn undergrowth(a: &mut Art, colour: Color) {
    for (from, to) in [
        ((-94., -6.), (-54., 40.)),
        ((-94., 20.), (-66., 66.)),
        ((94., -6.), (54., 38.)),
        ((94., 20.), (68., 62.)),
    ] {
        leaf(a, from, to, 28., colour);
    }
}

/// Tikal: steep, and higher than the trees.
pub fn jungle_pyramid(a: &mut Art) {
    let rose = hex(0xf06850);
    sky(a, rose);
    disc(a, rose, (-44., 128.), 34., hex(0xfff0a0));
    let stone = hex(0xd8d0c0);
    for k in 0..6 {
        let (half, y) = (45. - 5.6 * k as f32, 14. + 17. * k as f32);
        block(a, (6. - half, 6. + half), (y, y + 17.), stone);
        a.line(
            &[(6. - half, y + 16.), (6. + half, y + 16.)],
            2.,
            mix(stone, WHITE, 0.6),
        );
    }
    a.flat(
        &[(-7., 14.), (19., 14.), (15., 116.), (-3., 116.)],
        hex(0xa88c90),
    );
    for k in 0..13 {
        let y = 20. + 7.6 * k as f32;
        a.line(&[(-5., y), (17., y)], 2., hex(0x6c5468));
    }
    block(a, (-13., 25.), (116., 134.), stone);
    arch(a, 6., 116., 9., 14., INK);
    // The comb on its roof is as tall as the temple.
    block(a, (-6., 18.), (134., 164.), stone);
    a.flat(
        &[(-1., 140.), (13., 140.), (11., 156.), (1., 156.)],
        hex(0xa88c90),
    );
    // The rainforest comes up to its knees.
    let trees = [hex(0x0c6458), hex(0x18885c)];
    for (k, (x, y, size)) in [
        (-74., 60., 28.),
        (-46., 46., 24.),
        (76., 58., 28.),
        (54., 42., 24.),
        (-84., 28., 30.),
        (-30., 24., 24.),
        (84., 26., 28.),
        (34., 18., 22.),
        (-56., 16., 26.),
        (4., 4., 26.),
        (58., 6., 28.),
    ]
    .into_iter()
    .enumerate()
    {
        a.ball((x, y), (size, size * 0.8), trees[k % 2]);
    }
}

/// The altar at Copan: a square stone, with a row of kings who sit cross-legged round it.
pub fn altar_of_kings(a: &mut Art) {
    let green = hex(0x108468);
    sky(a, green);
    disc(a, green, (0., 134.), 40., hex(0xffe890));
    for (from, to) in [((-94., 194.), (-30., 160.)), ((94., 194.), (34., 158.))] {
        leaf(a, from, to, 40., hex(0x0c5454));
    }
    ground(a, &[44., 52., 46., 52., 44.], hex(0x0c6458));
    let stone = hex(0xd8c4a8);
    for x in [-58., 58.] {
        a.ball((x, 26.), (17., 14.), shaded(stone, 0.6));
    }
    a.flat(
        &[(-80., 110.), (80., 110.), (62., 128.), (-62., 128.)],
        mix(stone, WHITE, 0.45),
    );
    // The writing on the top.
    for (x, y) in [
        (-42., 119.),
        (-21., 119.),
        (0., 119.),
        (21., 119.),
        (42., 119.),
    ] {
        a.flat(
            &[
                (x - 6., y - 4.),
                (x + 6., y - 4.),
                (x + 5., y + 4.),
                (x - 5., y + 4.),
            ],
            hex(0xa8907c),
        );
    }
    a.cut(&[(-80., 36.), (80., 36.), (80., 110.), (-80., 110.)], stone);
    a.flat(
        &[(-74., 42.), (74., 42.), (74., 104.), (-74., 104.)],
        hex(0x64485c),
    );
    for (k, x) in [-55., -18., 19., 56.].into_iter().enumerate() {
        // The two in the middle face one another, and the rest look on.
        let side = if k < 2 { -1. } else { 1. };
        a.within((x, 42.), 0., Vec2::new(side, 1.), |a| king(a, stone));
    }
    undergrowth(a, hex(0x28a868));
}

/// He looks left.
fn king(a: &mut Art, stone: Color) {
    a.limb(&[(13., 7., 11.), (-6., 9., 11.), (-13., 5., 8.)], stone);
    a.limb(&[(4., 10., 16.), (4., 30., 17.)], stone);
    a.limb(&[(2., 28., 6.), (-8., 20., 6.), (-13., 25., 5.)], stone);
    a.ball((1., 41.), (8., 8.), stone);
    a.cut(&[(-6., 44.), (-11., 39.), (-5., 36.)], stone);
    a.blob(
        &[
            (-7., 46.),
            (-9., 53.),
            (4., 60.),
            (16., 57.),
            (17., 46.),
            (9., 40.),
            (8., 46.),
        ],
        stone,
    );
    a.dot((-2., 42.), (1.6, 1.6), INK);
    a.line(&[(-3., 53.), (13., 52.)], 2., hex(0x8c6c70));
}

/// Persepolis: thin columns with bulls at the top, and the gate with its winged guards.
pub fn persepolis(a: &mut Art) {
    let blue = hex(0x2470c8);
    sky(a, blue);
    disc(a, blue, (24., 134.), 32., hex(0xfff0a0));
    a.flat(
        &[
            (-94., 40.),
            (-40., 74.),
            (10., 56.),
            (60., 80.),
            (94., 60.),
            (94., 0.),
            (-94., 0.),
        ],
        hex(0xb85c70),
    );
    for (x, top) in [(26., 128.), (48., 148.), (70., 138.)] {
        block(a, (x - 4., x + 4.), (34., top), STONE);
        block(a, (x - 7., x + 7.), (34., 42.), STONE);
        // Two bulls, back to back, that held a beam.
        a.blob(
            &[
                (x - 13., top + 4.),
                (x - 12., top + 14.),
                (x - 5., top + 9.),
                (x + 5., top + 9.),
                (x + 12., top + 14.),
                (x + 13., top + 4.),
                (x + 6., top - 1.),
                (x - 6., top - 1.),
            ],
            STONE,
        );
    }
    // The gate: two walls, and on each a bull with a man's head and a wing.
    for (x, side) in [(-58., -1.), (-12., 1.)] {
        block(a, (x - 18., x + 18.), (30., 120.), STONE);
        block(a, (x - 21., x + 21.), (120., 128.), STONE);
        let mark = hex(0xb07858);
        a.within((x, 34.), 0., Vec2::new(side, 1.), |a| {
            for (x, y) in [(18., 74.), (18., 64.), (16., 55.)] {
                leaf(a, (-4., 40.), (x, y), 10., mark);
            }
            a.limb(&[(12., 30., 18.), (-4., 34., 20.), (-8., 48., 13.)], mark);
            for x in [-8., 0., 10.] {
                a.limb(&[(x, 28., 7.), (x, 1., 6.)], mark);
            }
            a.ball((-8., 58.), (7., 8.), mark);
            block(a, (-14., -2.), (64., 74.), mark);
            a.cut(&[(-14., 56.), (-3., 54.), (-10., 42.)], mark);
        });
    }
    ground(a, &[30., 34., 32., 34., 30.], hex(0xd89058));
    ground(a, &[14., 18., 14., 18., 14.], hex(0x9c4c54));
}

/// Baalbek: columns so big that people are dots at their feet.
pub fn giant_columns(a: &mut Art) {
    let blue = hex(0x1c8cb8);
    sky(a, blue);
    disc(a, blue, (54., 142.), 28., hex(0xfff0a0));
    a.flat(
        &[
            (-94., 46.),
            (-30., 66.),
            (30., 52.),
            (94., 74.),
            (94., 0.),
            (-94., 0.),
        ],
        hex(0x6c4c9c),
    );
    let stone = hex(0xf0b478);
    a.flat(
        &[(-90., 20.), (90., 20.), (90., 44.), (-90., 44.)],
        shaded(stone, 0.4),
    );
    for x in [-60., -30., 0., 30., 60.] {
        a.line(&[(x, 20.), (x, 44.)], 2., hex(0x8c4c50));
    }
    for k in 0..6 {
        let x = -70. + 28. * k as f32;
        block(a, (x - 9.5, x + 9.5), (44., 138.), stone);
        block(a, (x - 12., x + 12.), (44., 50.), stone);
        for y in [78., 108.] {
            a.line(&[(x - 9., y), (x + 9., y)], 1.6, hex(0xa86850));
        }
        a.flat(
            &[
                (x - 9., 136.),
                (x + 9., 136.),
                (x + 13., 148.),
                (x - 13., 148.),
            ],
            stone,
        );
    }
    block(a, (-85., 85.), (148., 168.), stone);
    for k in 0..12 {
        let x = -77. + 14. * k as f32;
        a.dot((x, 161.), (3.4, 3.4), hex(0x9c5850));
    }
    ground(a, &[20., 23., 20., 22., 20.], hex(0x188c68));
    for (x, colour) in [(-16., RED), (-4., WHITE), (46., GOLD)] {
        a.limb(&[(x, 18., 6.), (x, 28., 5.)], colour);
        a.dot((x, 33.), (3., 3.), SKIN);
    }
}

/// Leptis Magna: a Roman theatre and its columns, with the sea behind.
pub fn seaside_city(a: &mut Art) {
    let gold = hex(0xf8a838);
    sky(a, gold);
    disc(a, gold, (-30., 126.), 38., hex(0xfff4b8));
    a.flat(
        &[(-90., 0.), (90., 0.), (90., 92.), (-90., 92.)],
        hex(0x1880b8),
    );
    for (x, y, wide) in [(-58., 84., 22.), (4., 78., 28.), (62., 86., 18.)] {
        a.dot((x, y), (wide, 1.8), hex(0x98d8e8));
    }
    a.cut(&[(-6., 104.), (14., 104.), (4., 134.)], WHITE);
    a.flat(
        &[(-10., 94.), (16., 94.), (12., 101.), (-7., 101.)],
        hex(0x9c3848),
    );
    // The stage has two rows of columns.
    for x in [-74., -54., -34., 34., 54., 74.] {
        block(a, (x - 4., x + 4.), (58., 98.), STONE);
        block(a, (x - 6., x + 6.), (56., 62.), STONE);
    }
    block(a, (-82., -26.), (98., 106.), STONE);
    block(a, (26., 82.), (98., 106.), STONE);
    for x in [-74., -54.] {
        block(a, (x - 3.4, x + 3.4), (106., 130.), STONE);
    }
    block(a, (-80., -48.), (130., 137.), STONE);
    block(a, (70., 77.), (106., 124.), STONE);
    // And the seats go up in half circles from the floor.
    for k in 0..6 {
        let size = 1. - 0.13 * k as f32;
        let colour = if k % 2 == 0 { STONE } else { hex(0xb87c5c) };
        let ring: Vec<(f32, f32)> = (0..=16)
            .map(|k| {
                let way = Vec2::from_angle(-PI * k as f32 / 16.) * size;
                (way.x * 98., 56. + way.y * 66.)
            })
            .collect();
        a.flat(&ring, colour);
    }
    a.flat(
        &[(-90., 54.), (90., 54.), (90., 58.), (-90., 58.)],
        hex(0xfff0c8),
    );
}

/// The Batammariba's houses: round towers of mud, some with pointed hats of straw.
pub fn tower_houses(a: &mut Art) {
    let blue = hex(0x1c94c0);
    sky(a, blue);
    disc(a, blue, (-4., 142.), 32., hex(0xfff0a0));
    ground(a, &[52., 60., 50., 62., 54.], hex(0x188860));
    let straw = hex(0xe8b850);
    block(a, (-52., 56.), (22., 76.), shaded(MUD, 0.25));
    for (x, wide, top, hat) in [
        (-28., 26., 92., false),
        (34., 26., 90., false),
        (-60., 34., 90., true),
        (64., 34., 96., true),
        (3., 38., 82., false),
    ] {
        a.blob(
            &[
                (x - wide * 0.44, top),
                (x - wide * 0.44, top),
                (x + wide * 0.44, top),
                (x + wide * 0.44, top),
                (x + wide * 0.56, 20.),
                (x + wide * 0.56, 20.),
                (x - wide * 0.56, 20.),
                (x - wide * 0.56, 20.),
            ],
            MUD,
        );
        for y in [34., 46., 58.] {
            a.line(
                &[(x - wide * 0.4, y), (x, y - 3.), (x + wide * 0.4, y)],
                1.8,
                hex(0xa85838),
            );
        }
        if hat {
            roof(
                a,
                (x - wide * 0.78, x + wide * 0.78),
                top - 6.,
                top + 44.,
                straw,
            );
            for lean in [-0.4, 0., 0.4] {
                a.line(
                    &[
                        (x + lean * wide, top - 4.),
                        (x + lean * wide * 0.25, top + 28.),
                    ],
                    1.8,
                    hex(0xa87030),
                );
            }
        } else {
            a.dot((x, top), (wide * 0.45, 4.), hex(0x8c4430));
        }
    }
    arch(a, 3., 20., 17., 34., INK);
    // Two horns over the door.
    a.both(|a| a.line(&[(3., 60.), (11., 62.), (13., 72.)], 3., WHITE));
    ground(a, &[20., 25., 20., 25., 20.], hex(0xb84c40));
    a.limb(&[(-30., 12., 9.), (-30., 27., 8.)], hex(0xf0c030));
    a.dot((-30., 36.), (4.6, 4.6), hex(0x6c3c34));
}

/// The great square in Marrakesh: its tower, its stalls, and a man who charms a snake.
pub fn great_square(a: &mut Art) {
    let dusk = hex(0xd84870);
    sky(a, dusk);
    disc(a, dusk, (30., 118.), 42., hex(0xffc868));
    let clay = hex(0xe88850);
    block(a, (-66., -34.), (50., 144.), clay);
    block(a, (-58., -42.), (144., 162.), clay);
    a.ball((-50., 167.), (7., 7.), GOLD);
    a.line(&[(-50., 172.), (-50., 183.)], 2.6, GOLD);
    for y in [76., 104.] {
        arch(a, -52., y, 11., 18., hex(0x6c2048));
    }
    a.flat(
        &[(-66., 132.), (-34., 132.), (-34., 138.), (-66., 138.)],
        hex(0x28a0a0),
    );
    block(a, (-90., 90.), (44., 70.), hex(0xb84c58));
    for (x, colour) in [(8., hex(0x1c94a0)), (40., GOLD), (72., hex(0x3c58c0))] {
        block(a, (x - 13., x + 13.), (44., 70.), hex(0xffd888));
        a.within((x, 66.), 0., Vec2::ONE, |a| {
            a.whole(
                &[(0., 24.), (10., 17.), (19., 0.), (19., 0.), (0., -3.)],
                colour,
            );
        });
        a.line(&[(x, 44.), (x, 66.)], 2.4, hex(0x6c2048));
    }
    ground(a, &[46., 48., 46., 48., 46.], hex(0xf0a060));
    a.dot((0., 14.), (78., 15.), hex(0xc84c50));
    a.dot((0., 15.), (68., 11.), hex(0x3c3c98));
    // He sits and plays. The snake sways.
    a.limb(
        &[(-52., 20., 17.), (-30., 18., 17.), (-16., 16., 11.)],
        hex(0x2c9c90),
    );
    a.limb(&[(-38., 24., 28.), (-38., 52., 24.)], hex(0x2c9c90));
    a.ball((-36., 70.), (12., 13.), SKIN);
    a.ball((-37., 81.), (14., 8.), WHITE);
    a.limb(
        &[(-32., 50., 9.), (-14., 48., 8.), (-13., 57., 7.)],
        hex(0x2c9c90),
    );
    a.line(&[(-25., 66.), (-2., 50.)], 4., GOLD);
    a.ball((-2., 49.), (5., 5.), GOLD);
    a.ball((36., 19.), (24., 9.), hex(0x9c5c30));
    a.limb(
        &[
            (36., 20., 10.),
            (46., 40., 10.),
            (32., 58., 10.),
            (30., 72., 13.),
            (22., 84., 11.),
        ],
        hex(0x38a848),
    );
    a.mark(
        &[(20., 80.), (30., 86.), (40., 74.), (34., 60.), (24., 62.)],
        hex(0x38a848),
    );
    a.bead((22., 84.), 2.6);
    a.line(&[(17., 82.), (9., 79.)], 1.8, RED);
}

/// The green Buddha in his golden robe.
pub fn green_buddha(a: &mut Art) {
    let plum = hex(0x8c1c50);
    sky(a, plum);
    disc(a, plum, (0., 116.), 50., hex(0xffb840));
    a.both(|a| {
        block(a, (68., 88.), (-6., 190.), hex(0xc83040));
        for y in [40., 92., 144.] {
            a.flat(&[(68., y), (88., y), (88., y + 7.), (68., y + 7.)], GOLD);
        }
        // Flames of gold round the throne.
        leaf(a, (46., 36.), (64., 74.), 18., GOLD);
    });
    let (gold, deep) = (GOLD, hex(0xe08828));
    for (half, low, colour) in [
        (58., -6., deep),
        (50., 10., gold),
        (56., 24., deep),
        (46., 34., gold),
    ] {
        block(a, (-half, half), (low, low + 14.), colour);
    }
    let green = hex(0x10a468);
    a.whole(
        &[(0., 116.), (22., 114.), (27., 96.), (20., 60.), (0., 56.)],
        green,
    );
    // The robe goes over one shoulder.
    a.mark(
        &[
            (4., 117.),
            (24., 114.),
            (27., 94.),
            (20., 62.),
            (-16., 62.),
            (-6., 86.),
        ],
        gold,
    );
    a.both(|a| {
        a.limb(&[(26., 108., 13.), (34., 84., 12.), (12., 66., 9.)], green);
        a.limb(&[(8., 60., 17.), (42., 56., 18.), (10., 51., 13.)], green);
    });
    a.stripe(&[(27., 110., 12.), (34., 84., 12.)], gold);
    a.ball((0., 65.), (13., 5.), mix(green, WHITE, 0.25));
    a.limb(&[(0., 112., 14.), (0., 122., 13.)], green);
    a.both(|a| a.limb(&[(17., 142., 6.), (18., 126., 6.)], green));
    a.whole(
        &[(0., 158.), (15., 152.), (17., 138.), (9., 122.), (0., 118.)],
        green,
    );
    // A crown like a spire.
    a.whole(
        &[
            (0., 184.),
            (0., 184.),
            (4., 168.),
            (16., 152.),
            (15., 147.),
            (0., 149.),
        ],
        gold,
    );
    a.both(|a| {
        a.line(&[(4., 138.), (8., 136.5), (12., 138.)], 2., INK);
    });
    a.line(&[(0., 138.), (0., 131.)], 2., hex(0x0c6c4c));
    a.line(&[(-5., 127.), (0., 125.5), (5., 127.)], 2.2, INK);
}

/// The gate of a palace in Seoul: three arches in a stone wall, and two broad roofs.
pub fn palace_gate(a: &mut Art) {
    let blue = hex(0x2c88c8);
    sky(a, blue);
    disc(a, blue, (-46., 144.), 26., hex(0xfff0a0));
    a.flat(
        &[
            (-94., 60.),
            (-50., 104.),
            (-8., 78.),
            (40., 118.),
            (94., 70.),
            (94., 20.),
            (-94., 20.),
        ],
        hex(0x2c5c8c),
    );
    cloud(a, (62., 144.), 0.7);
    let stone = hex(0xe8dcc8);
    block(a, (-76., 76.), (18., 72.), stone);
    for y in [36., 54.] {
        a.line(&[(-76., y), (76., y)], 1.8, hex(0xb8a498));
    }
    for (x, wide, tall) in [(-46., 22., 34.), (0., 28., 42.), (46., 22., 34.)] {
        arch(a, x, 18., wide, tall, INK);
    }
    let (green, tile) = (hex(0x189478), hex(0x44486c));
    for (half, low, tall) in [(62., 72., 22.), (48., 118., 18.)] {
        block(a, (-half, half), (low, low + tall), hex(0xf0d0a0));
        let mut x = -half;
        while x <= half {
            block(a, (x - 3., x + 3.), (low, low + tall), RED);
            x += half / 3.;
        }
        a.flat(
            &[
                (-half - 6., low + tall - 5.),
                (half + 6., low + tall - 5.),
                (half + 6., low + tall + 1.),
                (-half - 6., low + tall + 1.),
            ],
            green,
        );
        // The corners of the roof turn up only a little.
        let eaves = low + tall;
        a.whole(
            &[
                (0., eaves + 26.),
                (half * 0.72, eaves + 26.),
                (half * 0.72, eaves + 26.),
                (half * 0.84, eaves + 13.),
                (half + 20., eaves + 7.),
                (half + 20., eaves + 7.),
                (half + 13., eaves),
                (half + 13., eaves),
                (0., eaves - 2.),
            ],
            tile,
        );
        a.line(
            &[(-half * 0.74, eaves + 26.), (half * 0.74, eaves + 26.)],
            4.,
            stone,
        );
    }
    ground(a, &[18., 20., 18., 20., 18.], hex(0xd8a878));
    for (x, tall) in [(-86., 46.), (86., 52.)] {
        pine(a, x, 14., tall, hex(0x0c5c54));
    }
    // The guard changes.
    for x in [-26., 24.] {
        a.limb(&[(x, 6., 9.), (x, 24., 8.)], RED);
        a.dot((x, 32.), (4., 4.), hex(0xf0c098));
        a.line(&[(x - 8., 35.), (x + 8., 35.)], 2.6, INK);
        a.line(&[(x + 8., 4.), (x + 8., 46.)], 2.2, GOLD);
    }
}
