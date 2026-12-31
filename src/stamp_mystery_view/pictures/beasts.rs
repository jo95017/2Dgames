//! Monkeys and antelopes that everybody who loves animals can tell apart.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, shaded};
use super::super::scenery::{disc, ground, leaf, sky};
use crate::shared::ink::hex;

const HORN: Color = hex(0x3c3040);

/// The long face of a drill or a mandrill.
pub struct Muzzle {
    pub fur: Color,
    pub skin: Color,
    /// The ridges down both sides of the nose.
    pub ridge: Color,
    pub nose: Color,
    pub beard: Color,
}

pub fn muzzle(a: &mut Art, backdrop: Color, paint: &Muzzle) {
    sky(a, backdrop);
    disc(a, backdrop, (0., 118.), 60., hex(0xffd880));
    for (from, to) in [((-94., 190.), (-44., 150.)), ((94., 190.), (44., 152.))] {
        leaf(a, from, to, 36., hex(0x0c4c50));
    }
    a.whole(
        &[(0., 80.), (52., 68.), (78., 30.), (82., -10.), (0., -10.)],
        paint.fur,
    );
    a.both(|a| {
        a.ball((50., 122.), (10., 14.), paint.skin);
    });
    a.whole(
        &[
            (0., 176.),
            (30., 168.),
            (52., 138.),
            (56., 100.),
            (44., 66.),
            (22., 40.),
            (0., 34.),
        ],
        paint.fur,
    );
    // Whiskers at both cheeks, and a beard.
    a.both(|a| {
        for (x, y) in [(60., 84.), (54., 66.), (44., 50.)] {
            leaf(a, (30., 92.), (x, y), 22., paint.beard);
        }
    });
    a.whole(&[(0., 62.), (24., 54.), (12., 26.), (0., 12.)], paint.beard);
    a.whole(
        &[
            (0., 142.),
            (18., 144.),
            (32., 130.),
            (30., 100.),
            (30., 70.),
            (18., 52.),
            (0., 48.),
        ],
        paint.skin,
    );
    a.both(|a| {
        a.mark(
            &[(9., 122.), (22., 116.), (27., 88.), (18., 74.), (10., 84.)],
            paint.ridge,
        );
        for x in [14., 20.] {
            a.line(
                &[(x - 1., 114.), (x + 2., 98.), (x - 1., 82.)],
                2.,
                shaded(paint.ridge, 0.9),
            );
        }
        a.eye((14., 130.), 6., hex(0xe09040), (-0.2, 0.));
        a.lid((14., 130.), 6., 0.72, 0., paint.skin);
    });
    a.stripe(
        &[(0., 130., 9.), (0., 100., 11.), (0., 80., 17.)],
        paint.nose,
    );
    a.dot((0., 76.), (14., 9.), paint.nose);
    a.both(|a| a.dot((5., 74.), (3.2, 2.6), INK));
    a.line(&[(-17., 61.), (0., 57.), (17., 61.)], 3., hex(0xe05868));
}

/// The tarsier: as small as a fist, and mostly eyes.
pub fn tarsier(a: &mut Art) {
    let night = hex(0x2c3ca8);
    sky(a, night);
    disc(a, night, (20., 126.), 48., hex(0xffe490));
    leaf(a, (-94., 190.), (-46., 146.), 40., hex(0x146c68));
    leaf(a, (94., -6.), (40., 38.), 40., hex(0x146c68));
    let (fur, pale) = (hex(0xb87c50), hex(0xf0c890));
    a.limb(&[(26., 48., 8.), (52., 14., 6.), (44., -6., 6.)], fur);
    // It clings to an upright twig.
    a.limb(
        &[(-8., -6., 15.), (-4., 80., 14.), (-10., 190., 12.)],
        hex(0x5c2c40),
    );
    a.whole(
        &[(0., 100.), (28., 84.), (34., 52.), (18., 30.), (0., 26.)],
        fur,
    );
    a.whole(&[(0., 80.), (15., 70.), (16., 46.), (0., 36.)], pale);
    a.both(|a| {
        a.limb(
            &[
                (28., 44., 20.),
                (46., 60., 15.),
                (26., 28., 10.),
                (8., 22., 8.),
            ],
            fur,
        );
        a.limb(&[(26., 84., 12.), (38., 64., 9.), (10., 60., 8.)], fur);
        for y in [54., 60., 66.] {
            a.limb(&[(12., y, 5.), (-4., y + 1., 6.)], pale);
        }
        for y in [16., 23.] {
            a.limb(&[(10., y, 5.), (-4., y, 6.)], pale);
        }
        a.blob(
            &[
                (28., 140.),
                (44., 172.),
                (62., 164.),
                (58., 136.),
                (40., 124.),
            ],
            fur,
        );
        a.mark(
            &[(36., 142.), (46., 164.), (55., 158.), (51., 138.)],
            hex(0xe89c88),
        );
    });
    a.whole(
        &[
            (0., 162.),
            (30., 156.),
            (48., 130.),
            (38., 104.),
            (16., 92.),
            (0., 90.),
        ],
        fur,
    );
    a.both(|a| a.eye((21., 128.), 17.5, hex(0xf0a030), (-0.1, 0.)));
    a.whole(&[(0., 116.), (7., 108.), (0., 102.)], hex(0x7c4038));
    a.line(&[(-10., 98.), (0., 95.), (10., 98.)], 2.4, INK);
}

/// An antelope that is known by its horns.
pub struct Horned {
    pub coat: Color,
    pub face: Color,
    /// The dark stripes on a pale face, or the pale ones on a dark.
    pub stripe: Color,
    /// From its brow to its tip, with the width at each point.
    pub horn: [(f32, f32, f32); 4],
    pub mane: Option<Color>,
}

/// Its head and neck, facing left.
pub fn horned(a: &mut Art, backdrop: Color, land: Color, paint: &Horned) {
    sky(a, backdrop);
    disc(a, backdrop, (30., 104.), 52., hex(0xffe490));
    ground(a, &[30., 42., 34., 44., 36.], land);
    // The far horn shows a little behind the near one.
    for (shift, colour) in [(9., shaded(HORN, 0.7)), (0., HORN)] {
        a.limb(
            &paint
                .horn
                .map(|(x, y, wide)| (x + shift, y + shift * 0.3, wide)),
            colour,
        );
        for k in 1..6 {
            let share = k as f32 / 9.;
            let [(x0, y0, wide), (x1, y1, _), ..] = paint.horn;
            let at = (x0 + (x1 - x0) * share * 1.5, y0 + (y1 - y0) * share * 1.5);
            a.line(
                &[
                    (at.0 + shift - wide * 0.4, at.1),
                    (at.0 + shift + wide * 0.4, at.1 + 2.),
                ],
                1.8,
                hex(0x9c8c94),
            );
        }
    }
    if let Some(mane) = paint.mane {
        a.blob(
            &[
                (0., 104.),
                (26., 100.),
                (52., 66.),
                (72., 20.),
                (72., -10.),
                (30., -10.),
                (6., 60.),
            ],
            mane,
        );
    }
    a.blob(
        &[
            (-14., 98.),
            (14., 98.),
            (40., 62.),
            (76., 30.),
            (94., -10.),
            (-34., -10.),
            (-24., 24.),
            (-20., 56.),
        ],
        paint.coat,
    );
    a.blob(
        &[(8., 98.), (30., 112.), (46., 106.), (32., 92.)],
        paint.coat,
    );
    a.mark(
        &[(16., 98.), (30., 106.), (40., 104.), (30., 96.)],
        hex(0xe0a098),
    );
    a.blob(
        &[
            (6., 108.),
            (-14., 112.),
            (-36., 88.),
            (-60., 62.),
            (-62., 48.),
            (-50., 42.),
            (-26., 54.),
            (2., 72.),
        ],
        paint.face,
    );
    // Down the nose, and from the eye to the mouth.
    a.stripe(
        &[(-12., 106., 9.), (-34., 84., 12.), (-50., 66., 8.)],
        paint.stripe,
    );
    a.stripe(
        &[(-6., 92., 8.), (-22., 70., 9.), (-40., 52., 6.)],
        paint.stripe,
    );
    a.blob(
        &[
            (-54., 66.),
            (-66., 58.),
            (-64., 46.),
            (-52., 42.),
            (-46., 52.),
        ],
        INK,
    );
    a.eye((-9., 92.), 4.6, hex(0x7c4020), (-0.3, 0.));
}

/// The wildebeest, from the front: a long dark face, a beard, and horns like a cow's.
pub fn wildebeest(a: &mut Art) {
    let dusk = hex(0xf0582c);
    sky(a, dusk);
    disc(a, dusk, (0., 116.), 58., hex(0xffd860));
    ground(a, &[42., 50., 44., 52., 44.], hex(0x8c2c48));
    // The herd goes by.
    for (x, size) in [(-68., 0.8), (68., 0.9)] {
        a.within((x, 48.), 0., Vec2::splat(size), |a| {
            let far = hex(0x5c2048);
            a.limb(&[(-18., 4., 18.), (0., 6., 15.), (16., 0., 10.)], far);
            for x in [-20., -13., 12., 18.] {
                a.line(&[(x, 0.), (x - 1., -20.)], 3.4, far);
            }
            a.limb(&[(-20., 6., 12.), (-32., -4., 7.)], far);
        });
    }
    let (coat, dark) = (hex(0x7c6c80), hex(0x3c2c40));
    a.whole(
        &[(0., 108.), (34., 98.), (58., 62.), (64., -10.), (0., -10.)],
        coat,
    );
    a.both(|a| {
        for x in [38., 48.] {
            a.stripe(&[(x - 6., 76., 3.), (x, 20., 5.)], dark);
        }
        a.blob(
            &[
                (20., 116.),
                (50., 112.),
                (62., 100.),
                (44., 96.),
                (22., 102.),
            ],
            coat,
        );
        a.limb(
            &[
                (8., 134., 17.),
                (44., 128., 15.),
                (62., 144., 10.),
                (50., 170., 3.),
            ],
            HORN,
        );
    });
    // Its beard hangs behind its chin.
    for (x, y) in [(-24., 14.), (24., 14.), (-12., 2.), (12., 2.), (0., -4.)] {
        leaf(a, (x * 0.6, 62.), (x, y), 18., hex(0xf0dcc0));
    }
    a.whole(
        &[
            (0., 142.),
            (18., 136.),
            (25., 112.),
            (19., 76.),
            (26., 48.),
            (16., 34.),
            (0., 32.),
        ],
        dark,
    );
    a.whole(
        &[(0., 60.), (18., 56.), (22., 44.), (12., 35.), (0., 34.)],
        hex(0x5c4c60),
    );
    a.both(|a| {
        a.eye((18., 112.), 4.6, hex(0xd08838), (0., 0.));
        a.dot((9., 50.), (4., 5.), INK);
    });
    for x in [-10., 0., 10.] {
        leaf(a, (x * 0.7, 134.), (x * 1.3, 152.), 9., dark);
    }
    a.line(&[(-10., 40.), (0., 38.), (10., 40.)], 2., INK);
}
