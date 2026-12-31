//! Places to see that the picture of their kind would tell wrongly: the Atomium is no man on a
//! pedestal, and Machu Picchu has no columns.

use std::f32::consts::{PI, TAU};

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, leaf, sky};
use super::places::{arch, block, peak, water};
use crate::shared::ink::{hex, mix};

/// A statue with its arms open wide, high over the sea.
pub fn open_arms(a: &mut Art) {
    let blue = hex(0x2c50c0);
    sky(a, blue);
    disc(a, blue, (0., 128.), 48., hex(0xffd070));
    water(a, 40., hex(0x1470a8));
    let stone = hex(0xf8ece0);
    a.cut(
        &[
            (-90., -5.),
            (90., -5.),
            (46., 44.),
            (16., 62.),
            (-18., 62.),
            (-52., 36.),
        ],
        hex(0x148868),
    );
    block(a, (-15., 15.), (56., 74.), hex(0xe0b890));
    a.limb(
        &[(0., 132., 14.), (-30., 134., 13.), (-62., 134., 9.)],
        stone,
    );
    a.limb(&[(0., 132., 14.), (30., 134., 13.), (62., 134., 9.)], stone);
    a.cut(
        &[
            (-13., 74.),
            (13., 74.),
            (15., 104.),
            (17., 138.),
            (8., 144.),
            (-8., 144.),
            (-17., 138.),
            (-15., 104.),
        ],
        stone,
    );
    for x in [-6., 2., 8.] {
        a.line(&[(x, 78.), (x * 0.6, 118.)], 1.8, hex(0xa890b8));
    }
    a.ball((0., 153.), (8., 10.), stone);
}

/// Nine balls joined by tubes, eight at the corners of a cube that stands on one of them.
pub fn atomium(a: &mut Art) {
    let violet = hex(0x4c2ca8);
    sky(a, violet);
    disc(a, violet, (0., 98.), 58., hex(0xffb060));
    ground(a, &[26., 32., 28., 34., 28.], hex(0x187868));
    let tube = hex(0x7890b8);
    let around = |k: usize| {
        let way = Vec2::from_angle(PI / 6. + TAU * k as f32 / 6.) * 60.;
        (way.x * 0.95, 98. + way.y)
    };
    for k in 0..6 {
        a.line(&[around(k), around((k + 1) % 6)], 5., tube);
        a.line(&[around(k), (0., 98.)], 5., tube);
    }
    a.line(&[(0., 38.), (0., 14.)], 14., tube);
    for k in 0..6 {
        a.ball(around(k), (15., 15.), hex(0xc8d8f0));
    }
    a.ball((0., 98.), (17., 17.), hex(0xe0ecff));
}

/// Great stone heads on a grassy slope.
pub fn stone_heads(a: &mut Art) {
    let orange = hex(0xf86c40);
    sky(a, orange);
    disc(a, orange, (22., 128.), 42., hex(0xffe080));
    water(a, 62., hex(0x1c60a8));
    ground(a, &[44., 52., 46., 40., 34.], hex(0x18886c));
    for (x, y, size, colour) in [
        (52., 38., 0.6, hex(0x8c7098)),
        (8., 28., 0.8, hex(0xa07c90)),
        (-42., 12., 1.12, hex(0xc09890)),
    ] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            a.cut(
                &[
                    (-22., 0.),
                    (24., 0.),
                    (22., 30.),
                    (26., 62.),
                    (24., 112.),
                    (14., 122.),
                    (-20., 122.),
                    (-26., 104.),
                    (-24., 40.),
                ],
                colour,
            );
            let dark = shaded(colour, 0.9);
            a.flat(&[(-24., 96.), (18., 96.), (16., 84.), (-20., 84.)], dark);
            a.cut(
                &[(-7., 96.), (5., 96.), (10., 58.), (-14., 58.)],
                mix(colour, WHITE, 0.2),
            );
            a.flat(&[(-15., 46.), (12., 46.), (10., 40.), (-13., 40.)], dark);
            a.flat(&[(20., 92.), (28., 90.), (27., 56.), (21., 58.)], dark);
        });
    }
}

/// Five fingers that come up out of the sand.
pub fn stone_fingers(a: &mut Art) {
    let rose = hex(0xf0587c);
    sky(a, rose);
    disc(a, rose, (-22., 120.), 46., hex(0xffe08c));
    water(a, 64., hex(0x1488b0));
    ground(a, &[48., 44., 50., 46., 52.], hex(0xf8b858));
    let stone = hex(0xe8d0c8);
    for (x, top, lean, wide) in [
        (-58., 88., -10., 19.),
        (-28., 132., -6., 20.),
        (0., 146., 0., 21.),
        (28., 134., 6., 20.),
        (58., 104., 12., 18.),
    ] {
        a.limb(
            &[
                (x, 30., wide * 1.2),
                (x + lean * 0.4, top * 0.6, wide),
                (x + lean, top, wide * 0.8),
            ],
            stone,
        );
        a.dot(
            (x + lean, top + 2.),
            (wide * 0.24, wide * 0.32),
            hex(0xfff4ec),
        );
        a.line(
            &[(x - 6., top * 0.62), (x + 6., top * 0.62)],
            2.,
            hex(0xa07890),
        );
    }
    ground(a, &[34., 26., 34., 26., 36.], hex(0xe08840));
}

/// Half lion and half fish, with water from its mouth.
pub fn lion_fish(a: &mut Art) {
    let night = hex(0x2c2090);
    sky(a, night);
    disc(a, night, (18., 116.), 50., hex(0xff9858));
    for (x, top) in [(-66., 84.), (44., 74.), (68., 96.)] {
        block(a, (x - 10., x + 10.), (30., top), hex(0x5c38a8));
    }
    water(a, 40., hex(0x1484b8));
    let stone = hex(0xf4f0f8);
    a.limb(
        &[
            (24., 30., 30.),
            (34., 58., 34.),
            (18., 92., 38.),
            (8., 120., 36.),
        ],
        stone,
    );
    a.cut(
        &[(20., 34.), (52., 24.), (70., 44.), (50., 44.), (40., 54.)],
        stone,
    );
    for (x, y) in [
        (22., 52.),
        (36., 58.),
        (18., 68.),
        (32., 74.),
        (12., 84.),
        (27., 90.),
    ] {
        a.line(
            &[(x - 7., y + 4.), (x, y - 3.), (x + 7., y + 4.)],
            2.,
            hex(0x8c88c8),
        );
    }
    for k in 0..9 {
        let way = Vec2::from_angle(0.6 + TAU * k as f32 / 9.) * 27.;
        a.ball((4. + way.x, 130. + way.y), (10., 10.), hex(0xd0c8ec));
    }
    a.ball((0., 129.), (23., 24.), stone);
    a.ball((-16., 121.), (13., 10.), stone);
    a.dot((-27., 125.), (4., 3.), INK);
    a.bead((-9., 136.), 3.6);
    a.line(
        &[(-24., 115.), (-48., 104.), (-60., 40.)],
        8.,
        hex(0x68d0f8),
    );
    a.line(&[(-25., 116.), (-47., 106.), (-58., 42.)], 3., WHITE);
    ground(a, &[16., 20., 14., 18., 14.], hex(0x180c4c));
}

/// Somebody with a fish's tail who sits on a rock by the water.
pub fn mermaid(a: &mut Art) {
    let sea = hex(0x209cb8);
    sky(a, sea);
    disc(a, sea, (-26., 124.), 42., hex(0xfff0a0));
    water(a, 58., hex(0x1858a0));
    a.cut(
        &[
            (-58., -5.),
            (62., -5.),
            (52., 34.),
            (24., 52.),
            (-24., 50.),
            (-50., 28.),
        ],
        hex(0x8c6c98),
    );
    let bronze = hex(0x2c9c80);
    a.limb(
        &[
            (8., 62., 26.),
            (-26., 60., 20.),
            (-44., 38., 12.),
            (-54., 20., 7.),
        ],
        bronze,
    );
    a.cut(
        &[
            (-52., 24.),
            (-72., 20.),
            (-64., 6.),
            (-50., 12.),
            (-40., 4.),
            (-42., 22.),
        ],
        bronze,
    );
    a.limb(&[(12., 58., 26.), (12., 86., 18.), (8., 106., 22.)], bronze);
    a.limb(&[(18., 108., 9.), (30., 84., 8.), (28., 56., 7.)], bronze);
    a.limb(&[(0., 106., 9.), (-10., 86., 8.), (-16., 68., 7.)], bronze);
    a.limb(&[(6., 112., 8.), (4., 124., 8.)], bronze);
    a.blob(
        &[
            (-6., 142.),
            (8., 150.),
            (20., 138.),
            (20., 112.),
            (10., 116.),
            (8., 132.),
        ],
        hex(0x146858),
    );
    a.ball((2., 133.), (10., 12.), bronze);
}

/// A rider on a horse, on a round hall.
pub fn rider(a: &mut Art) {
    let blue = hex(0x1c80c8);
    sky(a, blue);
    disc(a, blue, (-30., 134.), 34., hex(0xfff0a0));
    ground(a, &[34., 42., 36., 44., 36.], hex(0x30a060));
    block(a, (-56., 56.), (14., 26.), hex(0xf0d8b0));
    block(a, (-46., 46.), (26., 50.), hex(0xf0d8b0));
    for k in 0..6 {
        arch(a, -36. + 14.4 * k as f32, 27., 7., 18., hex(0x7c4c70));
    }
    let steel = hex(0xc8d4e8);
    for x in [-24., -14., 20., 30.] {
        a.limb(&[(x, 84., 10.), (x - 2., 66., 6.), (x, 50., 6.)], steel);
    }
    a.limb(&[(34., 92., 8.), (46., 82., 8.), (46., 60., 3.)], steel);
    a.limb(&[(-20., 90., 24.), (4., 88., 22.), (28., 90., 24.)], steel);
    a.limb(
        &[(-20., 94., 18.), (-34., 116., 13.), (-38., 124., 12.)],
        steel,
    );
    a.limb(&[(-38., 124., 12.), (-54., 112., 8.)], steel);
    a.limb(
        &[(6., 96., 20.), (6., 120., 24.), (6., 130., 18.)],
        hex(0x98a8d0),
    );
    a.limb(
        &[(6., 98., 12.), (-4., 80., 9.), (-6., 68., 9.)],
        hex(0x98a8d0),
    );
    a.limb(&[(0., 126., 9.), (-16., 114., 8.), (-24., 110., 6.)], steel);
    a.ball((6., 144.), (9., 10.), steel);
    a.cut(
        &[
            (-6., 148.),
            (18., 148.),
            (12., 158.),
            (6., 166.),
            (0., 158.),
        ],
        hex(0x98a8d0),
    );
    ground(a, &[12., 16., 12., 16., 12.], hex(0x146858));
}

/// Stone children who hold hands on the floor of the sea.
pub fn sea_ring(a: &mut Art) {
    let sea = hex(0x1078b8);
    sky(a, sea);
    for x in [-50., 0., 50.] {
        a.flat(
            &[(x, 190.), (x + 26., 190.), (x - 6., 20.), (x - 46., 20.)],
            hex(0x2c98d0),
        );
    }
    ground(a, &[52., 58., 50., 58., 52.], hex(0x1c5ca0));
    ground(a, &[24., 18., 22., 16., 24.], hex(0xe0b888));
    let child = |a: &mut Art, x: f32, y: f32, size: f32, colour: Color| {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            a.both(|a| a.limb(&[(7., 44., 8.), (22., 34., 6.), (32., 38., 6.)], colour));
            a.cut(&[(-10., 0.), (10., 0.), (9., 48.), (-9., 48.)], colour);
            a.line(&[(0., 0.), (0., 18.)], 2., hex(0x3c4880));
            a.ball((0., 59.), (10., 11.), colour);
        });
    };
    for x in [-42., 0., 42.] {
        child(a, x, 54., 0.72, hex(0x7898c0));
    }
    for x in [-62., 0., 62.] {
        child(a, x, 14., 1.02, hex(0xd8d0d8));
    }
    a.ball((46., 138.), (13., 8.), hex(0xffb838));
    a.cut(&[(56., 138.), (68., 147.), (68., 129.)], hex(0xffb838));
    a.bead((39., 140.), 2.6);
}

/// Very tall and thin, with a pod near its top.
pub fn needle(a: &mut Art) {
    let teal = hex(0x107c98);
    sky(a, teal);
    disc(a, teal, (30., 122.), 40., hex(0xffc870));
    for (x, top) in [
        (-66., 66.),
        (-44., 84.),
        (-24., 58.),
        (30., 72.),
        (52., 92.),
        (72., 60.),
    ] {
        block(a, (x - 9., x + 9.), (12., top), hex(0x3c50b0));
    }
    let stone = hex(0xf0e4e0);
    a.cut(
        &[
            (-13., 10.),
            (13., 10.),
            (5., 60.),
            (4., 128.),
            (-4., 128.),
            (-5., 60.),
        ],
        stone,
    );
    a.cut(
        &[
            (-8., 118.),
            (8., 118.),
            (19., 126.),
            (19., 132.),
            (10., 138.),
            (-10., 138.),
            (-19., 132.),
            (-19., 126.),
        ],
        stone,
    );
    a.flat(
        &[(-19., 126.), (19., 126.), (19., 130.), (-19., 130.)],
        hex(0xe83c50),
    );
    a.line(&[(0., 138.), (0., 178.)], 4., stone);
    ground(a, &[14., 18., 14., 18., 14.], hex(0x142c70));
}

/// Three towers like needles by the sea, two of them with balls on.
pub fn ball_towers(a: &mut Art) {
    let coral = hex(0xf86048);
    sky(a, coral);
    disc(a, coral, (-34., 98.), 38., hex(0xffe08c));
    water(a, 46., hex(0x1868b0));
    let (white, blue) = (hex(0xfcf0e8), hex(0x20a8c0));
    for (x, wide, top) in [(52., 9., 134.), (20., 13., 152.), (-24., 15., 176.)] {
        a.cut(
            &[
                (x - wide / 2., 18.),
                (x + wide / 2., 18.),
                (x + 0.8, top),
                (x - 0.8, top),
            ],
            white,
        );
    }
    a.ball((20., 88.), (19., 19.), blue);
    a.ball((-24., 84.), (24., 24.), blue);
    a.ball((-24., 130.), (13., 13.), blue);
    for (x, y, r) in [(20., 88., 19.), (-24., 84., 24.), (-24., 130., 13.)] {
        for k in [-0.4, 0., 0.4] {
            let half = r * (1.0f32 - k * k).sqrt() * 0.9;
            a.line(
                &[(x - half, y + r * k), (x + half, y + r * k)],
                1.8,
                hex(0x9ce8f0),
            );
        }
    }
    ground(a, &[22., 26., 22., 26., 24.], hex(0x7c2c68));
}

/// Two alike, with a bridge between them.
pub fn twin_towers(a: &mut Art) {
    let night = hex(0x40208c);
    sky(a, night);
    disc(a, night, (0., 122.), 48., hex(0xffa050));
    for (x, top) in [(-72., 62.), (72., 74.)] {
        block(a, (x - 13., x + 13.), (12., top), hex(0x7c40a8));
    }
    a.line(&[(-20., 82.), (20., 82.)], 6., hex(0xd8e4f8));
    a.line(&[(-14., 60.), (0., 80.), (14., 60.)], 2.4, hex(0xd8e4f8));
    let steel = hex(0x68b8e0);
    for x in [-32., 32.] {
        for (half, low, high) in [(17., 12., 104.), (13., 104., 128.), (8.5, 128., 146.)] {
            block(a, (x - half, x + half), (low, high), steel);
            for k in 1..((high - low) / 9.) as usize {
                let y = low + 9. * k as f32;
                a.line(&[(x - half, y), (x + half, y)], 1.5, hex(0x1c509c));
            }
        }
        a.cut(&[(x - 6., 146.), (x + 6., 146.), (x, 176.)], hex(0xd8e4f8));
    }
    ground(a, &[14., 18., 14., 18., 14.], hex(0x180c4c));
}

/// A temple of stone towers shaped like buds or bells, on steps.
pub fn bell_towers(a: &mut Art) {
    let (sky_colour, stone) = (hex(0x2c88b8), hex(0xb0a0b8));
    sky(a, sky_colour);
    disc(a, sky_colour, (0., 124.), 50., hex(0xffe490));
    ground(a, &[50., 62., 54., 62., 50.], hex(0x147060));
    let bell = |a: &mut Art, x: f32, foot: f32, size: f32| {
        a.within((x, foot), 0., Vec2::splat(size), |a| {
            a.blob(
                &[
                    (-16., 0.),
                    (-16., 0.),
                    (-17., 20.),
                    (-11., 38.),
                    (-4., 52.),
                    (0., 66.),
                    (4., 52.),
                    (11., 38.),
                    (17., 20.),
                    (16., 0.),
                    (16., 0.),
                ],
                stone,
            );
            for (y, half) in [(12., 16.), (24., 14.), (36., 10.)] {
                a.line(&[(-half, y), (half, y)], 2.2, shaded(stone, 0.8));
            }
        });
    };
    for (x, size) in [(-56., 0.72), (56., 0.72), (-31., 0.92), (31., 0.92)] {
        bell(a, x, 56., size);
    }
    block(a, (-20., 20.), (56., 82.), stone);
    bell(a, 0., 80., 1.24);
    for (half, low) in [(70., 44.), (76., 32.), (82., 20.)] {
        block(a, (-half, half), (low, low + 13.), stone);
    }
    a.flat(
        &[(-13., 20.), (13., 20.), (9., 58.), (-9., 58.)],
        mix(stone, WHITE, 0.4),
    );
    for k in 0..6 {
        let y = 24. + 6. * k as f32;
        a.line(&[(-11., y), (11., y)], 1.6, shaded(stone, 0.7));
    }
    arch(a, 0., 58., 12., 19., hex(0x3c1c50));
    ground(a, &[20., 16., 20., 16., 20.], hex(0x0c4c54));
}

/// Old walls with an empty doorway, and grass over them.
pub fn old_walls(a: &mut Art) {
    let plum = hex(0x8c3090);
    sky(a, plum);
    disc(a, plum, (24., 122.), 44., hex(0xffb860));
    ground(a, &[52., 64., 54., 62., 54.], hex(0x286898));
    let stone = hex(0xe8b890);
    a.cut(
        &[
            (-74., 28.),
            (-30., 28.),
            (-30., 92.),
            (-42., 104.),
            (-52., 96.),
            (-62., 116.),
            (-74., 108.),
        ],
        stone,
    );
    a.cut(
        &[
            (-32., 28.),
            (30., 28.),
            (30., 88.),
            (14., 106.),
            (-6., 100.),
            (-20., 108.),
            (-32., 90.),
        ],
        mix(stone, WHITE, 0.2),
    );
    arch(a, -1., 28., 28., 50., hex(0x4c1c60));
    a.cut(
        &[
            (32., 28.),
            (74., 28.),
            (74., 50.),
            (62., 62.),
            (50., 54.),
            (40., 74.),
            (32., 72.),
        ],
        stone,
    );
    for (x, y) in [
        (-64., 48.),
        (-44., 62.),
        (-58., 80.),
        (-24., 86.),
        (20., 44.),
        (18., 78.),
        (50., 40.),
        (-40., 38.),
    ] {
        a.line(&[(x - 6., y), (x + 6., y)], 2.4, hex(0xb07880));
    }
    ground(a, &[30., 24., 28., 22., 30.], hex(0x188868));
    leaf(a, (-90., -4.), (-52., 38.), 24., hex(0x30b070));
    leaf(a, (90., -4.), (54., 36.), 24., hex(0x30b070));
    block(a, (8., 30.), (8., 20.), stone);
}

/// A town of stone on terraces, on a ridge under a steep peak.
pub fn terraces(a: &mut Art) {
    let blue = hex(0x2c90c8);
    sky(a, blue);
    disc(a, blue, (-40., 142.), 28., hex(0xfff0a0));
    peak(a, (-80., 10.), 40., (-46., 110.), hex(0x5c70b8), false);
    peak(a, (-14., 78.), 40., (34., 170.), hex(0x188068), false);
    let grass = hex(0x34b068);
    for k in 0..6 {
        let y = 76. - 15. * k as f32;
        let (left, right) = (-34. - 9. * k as f32, 30. + 11. * k as f32);
        a.flat(
            &[
                (left, y - 16.),
                (right, y - 16.),
                (right - 5., y),
                (left + 5., y),
            ],
            if k % 2 == 0 { grass } else { hex(0x289858) },
        );
        a.line(
            &[(left + 5., y - 1.), (right - 5., y - 1.)],
            3.4,
            hex(0xf0d0a8),
        );
    }
    for (x, y) in [
        (-22., 76.),
        (4., 76.),
        (-34., 46.),
        (28., 61.),
        (-4., 46.),
        (46., 31.),
    ] {
        let stone = hex(0xe8c0a0);
        block(a, (x - 9., x + 9.), (y, y + 13.), stone);
        a.cut(&[(x - 9., y + 13.), (x + 9., y + 13.), (x, y + 24.)], stone);
        a.flat(
            &[(x - 5., y), (x, y), (x - 0.5, y + 8.), (x - 4.5, y + 8.)],
            hex(0x5c3860),
        );
    }
}

/// A front with columns, cut into a pink cliff.
pub fn carved_cliff(a: &mut Art) {
    let blue = hex(0x2878c0);
    sky(a, blue);
    disc(a, blue, (0., 160.), 28., hex(0xfff0a0));
    let cliff = hex(0xe85c60);
    a.flat(
        &[
            (-90., -5.),
            (90., -5.),
            (90., 176.),
            (56., 168.),
            (40., 146.),
            (-36., 150.),
            (-58., 172.),
            (-90., 164.),
        ],
        cliff,
    );
    a.flat(
        &[
            (44., -5.),
            (90., -5.),
            (90., 176.),
            (60., 168.),
            (50., 110.),
        ],
        shaded(cliff, 0.7),
    );
    a.flat(
        &[(-90., -5.), (-52., -5.), (-60., 90.), (-90., 130.)],
        shaded(cliff, 0.45),
    );
    let rose = hex(0xffb890);
    a.flat(
        &[(-46., 14.), (46., 14.), (46., 142.), (-46., 142.)],
        hex(0xa83460),
    );
    for x in [-40., -24., -8., 8., 24., 40.] {
        block(a, (x - 4., x + 4.), (18., 70.), rose);
    }
    a.flat(
        &[(-9., 18.), (9., 18.), (9., 54.), (-9., 54.)],
        hex(0x4c1440),
    );
    block(a, (-46., 46.), (70., 78.), rose);
    a.cut(&[(-34., 78.), (34., 78.), (0., 92.)], rose);
    for x in [-38., -24., 24., 38.] {
        block(a, (x - 4., x + 4.), (92., 122.), rose);
    }
    block(a, (-13., 13.), (92., 118.), rose);
    arch(a, 0., 94., 9., 18., hex(0x7c2450));
    a.cut(&[(-15., 118.), (15., 118.), (0., 134.)], rose);
    a.both(|a| a.cut(&[(18., 122.), (44., 122.), (44., 134.)], rose));
    block(a, (-50., 50.), (10., 18.), rose);
    ground(a, &[14., 10., 12., 10., 16.], hex(0xf8a858));
}

/// A round arena with rows of arches, broken off on one side.
pub fn arena(a: &mut Art) {
    let blue = hex(0x1c70c8);
    sky(a, blue);
    disc(a, blue, (40., 136.), 34., hex(0xffe890));
    ground(a, &[42., 50., 44., 50., 42.], hex(0xc85c48));
    let stone = hex(0xf0b870);
    a.dot((0., 96.), (66., 16.), hex(0x9c4c50));
    a.cut(
        &[
            (-72., 30.),
            (-40., 20.),
            (0., 16.),
            (40., 20.),
            (72., 30.),
            (72., 78.),
            (52., 74.),
            (40., 96.),
            (20., 92.),
            (-12., 122.),
            (-44., 126.),
            (-72., 128.),
        ],
        stone,
    );
    for (row, (foot, tall)) in [(26., 20.), (58., 20.), (92., 18.)].into_iter().enumerate() {
        for k in 0..9 {
            let x = -62. + 15.5 * k as f32;
            let sag = 10. * (x / 72.) * (x / 72.);
            if row == 2 && x > -14. || row == 1 && x > 36. {
                continue;
            }
            arch(a, x, foot + sag, 9., tall, hex(0x702c58));
        }
        let end: f32 = [72., 46., -8.][row];
        let y = foot + tall + 6.;
        a.line(
            &[
                (-72., y + 9.),
                (-36., y + 2.),
                (end.min(0.), y),
                (end, y + 9. * end * end / 5200.),
            ],
            2.6,
            hex(0xffe0a8),
        );
    }
    ground(a, &[24., 14., 18., 14., 24.], hex(0x8c2c50));
}

/// Tall houses of mud with flat roofs and little windows.
pub fn mud_town(a: &mut Art) {
    let blue = hex(0x1890b8);
    sky(a, blue);
    disc(a, blue, (-32., 140.), 32., hex(0xfff0a0));
    let mud = [hex(0xe09858), hex(0xf0b070), hex(0xc87848)];
    for (k, (x, wide, top)) in [
        (-60., 30., 104.),
        (-28., 28., 124.),
        (6., 30., 112.),
        (38., 28., 132.),
        (68., 28., 100.),
        (-46., 34., 74.),
        (-8., 32., 86.),
        (28., 32., 70.),
        (62., 30., 80.),
    ]
    .into_iter()
    .enumerate()
    {
        let colour = mud[k % 3];
        block(a, (x - wide / 2., x + wide / 2.), (14., top), colour);
        a.line(
            &[(x - wide / 2., top - 2.), (x + wide / 2., top - 2.)],
            4.,
            hex(0xfff0d8),
        );
        let mut y = top - 18.;
        while y > 24. {
            for side in [-7., 5.] {
                a.flat(
                    &[
                        (x + side - 2.6, y),
                        (x + side + 2.6, y),
                        (x + side + 2.6, y + 8.),
                        (x + side - 2.6, y + 8.),
                    ],
                    hex(0x5c2840),
                );
            }
            y -= 17.;
        }
    }
    ground(a, &[18., 22., 18., 22., 18.], hex(0xa84048));
}

/// Houses on stilts in a lake.
pub fn stilt_town(a: &mut Art) {
    let orange = hex(0xf87c3c);
    sky(a, orange);
    disc(a, orange, (10., 124.), 46., hex(0xffe48c));
    water(a, 70., hex(0x1878a8));
    for (x, y, size) in [
        (40., 64., 0.72),
        (-10., 58., 0.8),
        (-44., 24., 1.16),
        (36., 20., 1.2),
    ] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            for leg in [-20., -7., 7., 20.] {
                a.line(&[(leg, -10.), (leg, 18.)], 3.4, hex(0x4c2038));
            }
            block(a, (-26., 26.), (16., 21.), hex(0x9c5838));
            block(a, (-21., 21.), (21., 44.), hex(0xe89c58));
            arch(a, -7., 21., 10., 17., hex(0x4c2038));
            a.cut(
                &[(-29., 42.), (29., 42.), (15., 66.), (-15., 66.)],
                hex(0xb87838),
            );
        });
    }
}

/// Round doors in green hills.
pub fn hill_holes(a: &mut Art) {
    let blue = hex(0x38a8d8);
    sky(a, blue);
    disc(a, blue, (-36., 144.), 28., hex(0xfff4a8));
    a.blob(
        &[
            (-20., 40.),
            (0., 96.),
            (44., 122.),
            (90., 104.),
            (96., 40.),
            (40., 20.),
        ],
        hex(0x189060),
    );
    a.blob(
        &[
            (-96., 0.),
            (-90., 80.),
            (-50., 104.),
            (-4., 92.),
            (30., 50.),
            (40., -4.),
        ],
        hex(0x38b868),
    );
    block(a, (-66., -56.), (94., 114.), hex(0xd87850));
    for (x, y, r, colour) in [
        (-32., 42., 25., hex(0xf8b830)),
        (52., 58., 19., hex(0xe03c50)),
    ] {
        a.dot((x, y), (r * 1.28, r * 1.28), hex(0x7c4038));
        a.ball((x, y), (r, r), colour);
        for k in [-0.4, 0., 0.4] {
            let half = r * (1.0f32 - k * k).sqrt() * 0.94;
            a.line(
                &[(x + r * k, y - half), (x + r * k, y + half)],
                1.4,
                shaded(colour, 0.7),
            );
        }
        a.dot((x, y), (3.4, 3.4), hex(0xfff0a0));
    }
    a.flat(
        &[(-46., 12.), (-18., 12.), (6., -5.), (-60., -5.)],
        hex(0xf0d090),
    );
    for (x, colour) in [
        (-74., hex(0xf04878)),
        (4., hex(0xffffff)),
        (18., hex(0xf04878)),
        (70., hex(0xffd040)),
    ] {
        a.line(&[(x, 0.), (x, 16.)], 2.4, hex(0x0c6048));
        a.dot((x, 18.), (5., 5.), colour);
    }
}

/// Many domes like onions, each in its own colours.
pub fn onion_domes(a: &mut Art) {
    let pink = hex(0xf0709c);
    sky(a, pink);
    disc(a, pink, (0., 116.), 56., hex(0xffe098));
    let brick = hex(0xe05848);
    for (x, wide, top, size, colour) in [
        (0., 24., 112., 1.1, hex(0xffc030)),
        (-32., 20., 84., 0.95, hex(0x2090d0)),
        (32., 20., 88., 0.95, hex(0x30b070)),
        (-60., 20., 58., 0.95, hex(0x30a888)),
        (60., 20., 62., 0.95, hex(0x8c48d0)),
        (-12., 20., 58., 0.9, hex(0xf07030)),
        (18., 20., 54., 0.85, hex(0x3c60d8)),
    ] {
        block(a, (x - wide / 2., x + wide / 2.), (14., top), brick);
        arch(a, x, top - 26., 7., 17., hex(0x5c1c48));
        a.line(
            &[(x - wide / 2., top - 2.), (x + wide / 2., top - 2.)],
            4.,
            WHITE,
        );
        a.within((x, top), 0., Vec2::splat(size), |a| {
            a.blob(
                &[
                    (-9., 0.),
                    (-9., 0.),
                    (-15., 13.),
                    (-9., 25.),
                    (0., 40.),
                    (9., 25.),
                    (15., 13.),
                    (9., 0.),
                    (9., 0.),
                ],
                colour,
            );
            a.line(&[(-11., 5.), (0., 12.), (13., 20.)], 3.4, WHITE);
            a.line(&[(-13., 16.), (-3., 22.), (6., 29.)], 3., WHITE);
            a.line(&[(0., 38.), (0., 50.)], 2.4, hex(0xffe070));
            a.line(&[(-4., 46.), (4., 46.)], 2.4, hex(0xffe070));
        });
    }
    ground(a, &[18., 22., 18., 22., 18.], hex(0x7c2060));
}

/// Fat trunks with small crowns, beside a road.
pub fn baobabs(a: &mut Art) {
    let dusk = hex(0xf0583c);
    sky(a, dusk);
    disc(a, dusk, (0., 84.), 42., hex(0xffe080));
    ground(a, &[40., 44., 42., 44., 40.], hex(0xb03c50));
    a.flat(
        &[(-6., 43.), (6., 43.), (40., -5.), (-40., -5.)],
        hex(0xf8a860),
    );
    for (x, y, size) in [
        (24., 40., 0.5),
        (-22., 38., 0.56),
        (54., 20., 0.94),
        (-54., 14., 1.06),
    ] {
        a.within((x, y), 0., Vec2::splat(size), |a| {
            let bark = hex(0xa85850);
            for (tip, high) in [(-30., 146.), (-12., 156.), (10., 156.), (30., 146.)] {
                a.limb(
                    &[
                        (tip * 0.3, 104., 10.),
                        (tip * 0.6, 128., 7.),
                        (tip, high, 4.),
                    ],
                    bark,
                );
                a.ball((tip, high + 2.), (15., 7.), hex(0x1c9068));
            }
            a.cut(
                &[
                    (-19., 0.),
                    (19., 0.),
                    (16., 60.),
                    (13., 112.),
                    (-13., 112.),
                    (-16., 60.),
                ],
                bark,
            );
        });
    }
}

/// A round pit in the desert, full of fire.
pub fn fire_pit(a: &mut Art) {
    let night = hex(0x201868);
    sky(a, night);
    disc(a, night, (44., 144.), 20., hex(0xfff0c0));
    ground(a, &[98., 104., 100., 106., 100.], hex(0x7c2c78));
    ground(a, &[84., 88., 84., 88., 84.], hex(0xb04458));
    a.dot((0., 54.), (74., 34.), hex(0x4c1448));
    a.dot((0., 50.), (66., 27.), hex(0xf04828));
    a.dot((0., 46.), (52., 19.), hex(0xff9c30));
    for (x, y, tall) in [
        (-46., 46., 34.),
        (-24., 56., 44.),
        (4., 58., 52.),
        (30., 54., 42.),
        (50., 46., 30.),
        (-34., 34., 40.),
        (-8., 34., 50.),
        (20., 32., 44.),
        (40., 36., 34.),
    ] {
        for (share, colour) in [(1., hex(0xff7828)), (0.6, hex(0xffe070))] {
            let (half, top) = (10. * share, tall * share);
            a.blob(
                &[
                    (x - half, y),
                    (x - half * 0.8, y + top * 0.4),
                    (x + 2., y + top),
                    (x + half * 0.8, y + top * 0.4),
                    (x + half, y),
                    (x, y - 5.),
                ],
                colour,
            );
        }
    }
    a.flat(
        &[
            (-90., -5.),
            (90., -5.),
            (90., 40.),
            (62., 24.),
            (0., 14.),
            (-62., 24.),
            (-90., 40.),
        ],
        hex(0xd86448),
    );
}

/// A lone rock with a flat top, in the middle of a forest.
pub fn great_rock(a: &mut Art) {
    let teal = hex(0x149090);
    sky(a, teal);
    disc(a, teal, (-32., 138.), 34., hex(0xffe48c));
    ground(a, &[56., 66., 58., 66., 58.], hex(0x187868));
    let rock = hex(0xe08050);
    a.cut(
        &[
            (-52., 30.),
            (54., 30.),
            (46., 70.),
            (50., 118.),
            (40., 138.),
            (-34., 140.),
            (-46., 112.),
            (-40., 70.),
        ],
        rock,
    );
    a.line(&[(-14., 132.), (-10., 96.), (-16., 50.)], 3., hex(0x9c4448));
    a.line(&[(12., 130.), (8., 104.), (14., 78.)], 3., hex(0x9c4448));
    // What is left of the palace.
    for (x, wide, top) in [(-18., 14., 150.), (2., 18., 156.), (24., 14., 148.)] {
        block(
            a,
            (x - wide / 2., x + wide / 2.),
            (137., top),
            hex(0xf8d8a8),
        );
    }
    for (x, r) in [(-72., 24.), (-40., 20.), (-8., 23.), (26., 21.), (60., 25.)] {
        a.ball((x, 26.), (r, r * 0.8), hex(0x28a068));
    }
    ground(a, &[18., 14., 18., 14., 18.], hex(0x0c5454));
}
