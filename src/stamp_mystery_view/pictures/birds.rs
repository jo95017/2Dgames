//! The birds of the clues, each as its own kind.

use macroquad::math::Vec2;
use macroquad::prelude::Color;

use super::super::kit::{Art, INK, WHITE, shaded};
use super::super::scenery::{disc, ground, leaf, sky, specks};
use super::places::{peak, water};
use crate::shared::ink::{hex, mix};

const GOLD: Color = hex(0xffc030);
const HORN: Color = hex(0x4c4458);
const BARK: Color = hex(0x7c3c38);
const BLACK: Color = hex(0x2c2440);

/// Big leaves that come in from the corners.
fn leaves(a: &mut Art, colour: Color) {
    for (from, to) in [
        ((94., 190.), (30., 158.)),
        ((94., -6.), (50., 44.)),
        ((-94., 190.), (-46., 156.)),
    ] {
        leaf(a, from, to, 34., colour);
    }
}

fn branch(a: &mut Art, y: f32) {
    a.limb(
        &[(-92., y - 7., 11.), (0., y, 12.), (92., y - 9., 9.)],
        BARK,
    );
}

/// Toes that hold a branch at this height.
fn toes(a: &mut Art, at: [f32; 2], y: f32, colour: Color) {
    for x in at {
        a.limb(&[(x, y + 9., 6.), (x - 1., y - 3., 7.)], colour);
    }
}

/// A golden falcon with its wings open, as on a coat of arms.
pub fn golden_falcon(a: &mut Art) {
    let blue = hex(0x1c48b0);
    sky(a, blue);
    disc(a, blue, (0., 104.), 58., hex(0x40b8e0));
    let dark = hex(0xd87820);
    for side in [-1., 1.] {
        for (k, (x, y)) in [(84., 138.), (82., 114.), (72., 92.), (56., 74.)]
            .into_iter()
            .enumerate()
        {
            let colour = if k % 2 == 0 { GOLD } else { dark };
            leaf(a, (side * 14., 100.), (side * x, y), 26., colour);
        }
        a.limb(
            &[
                (side * 10., 98., 26.),
                (side * 44., 132., 20.),
                (side * 78., 152., 6.),
            ],
            GOLD,
        );
    }
    for x in [-18., -6., 6., 18.] {
        leaf(a, (0., 62.), (x * 1.5, 14.), 15., dark);
    }
    for x in [-14., 14.] {
        a.limb(&[(x * 0.7, 62., 16.), (x, 34., 6.)], GOLD);
        for toe in [-6., 0., 6.] {
            a.line(&[(x, 34.), (x + toe, 23.)], 3.4, HORN);
        }
    }
    a.whole(
        &[(0., 122.), (17., 112.), (22., 84.), (13., 54.), (0., 44.)],
        GOLD,
    );
    for (x, y) in [
        (-8., 92.),
        (0., 96.),
        (8., 92.),
        (-4., 80.),
        (4., 80.),
        (0., 68.),
    ] {
        a.line(&[(x - 4., y + 3.), (x, y), (x + 4., y + 3.)], 2., dark);
    }
    a.ball((-2., 136.), (17., 16.), GOLD);
    hooked(a, (-14., 138.), 15., HORN);
    a.eye((-8., 141.), 4.8, WHITE, (-0.4, 0.));
    a.line(&[(-16., 147.), (0., 146.)], 3., dark);
}

/// The beak of a hunter. It points left.
fn hooked(a: &mut Art, at: (f32, f32), long: f32, colour: Color) {
    let (x, y) = at;
    a.blob(
        &[
            (x, y + long * 0.45),
            (x - long * 0.7, y + long * 0.3),
            (x - long, y - long * 0.35),
            (x - long * 0.9, y - long * 0.75),
            (x - long * 0.9, y - long * 0.75),
            (x - long * 0.6, y - long * 0.35),
            (x, y - long * 0.4),
        ],
        colour,
    );
}

/// How a hunter that sits upright is painted.
pub struct Plumage {
    pub head: Color,
    pub breast: Color,
    pub back: Color,
    /// Streaks on the breast, and a stripe below the eye.
    pub marks: Option<Color>,
    /// Below the breast.
    pub belly: Color,
}

/// A falcon or an eagle on a branch, half turned to the left.
pub fn hunter(a: &mut Art, backdrop: Color, light: Color, paint: &Plumage) {
    sky(a, backdrop);
    disc(a, backdrop, (-14., 118.), 52., light);
    ground(a, &[26., 34., 24., 30., 22.], shaded(backdrop, 0.75));
    for x in [22., 12.] {
        a.limb(&[(x, 70., 20.), (x + 14., 12., 13.)], paint.back);
    }
    a.blob(
        &[
            (-22., 132.),
            (-34., 104.),
            (-28., 70.),
            (-10., 48.),
            (12., 50.),
            (32., 80.),
            (30., 118.),
            (14., 138.),
        ],
        paint.breast,
    );
    a.mark(
        &[
            (-31., 80.),
            (-10., 74.),
            (14., 78.),
            (16., 56.),
            (-6., 47.),
            (-22., 58.),
        ],
        paint.belly,
    );
    if let Some(marks) = paint.marks {
        for (x, y) in [
            (-22., 108.),
            (-10., 104.),
            (-24., 92.),
            (-12., 88.),
            (-20., 76.),
            (-8., 72.),
            (-14., 61.),
        ] {
            a.mark(
                &[(x - 3., y + 2.), (x, y + 6.), (x + 3., y + 2.), (x, y - 6.)],
                marks,
            );
        }
    }
    a.blob(
        &[
            (4., 130.),
            (-4., 104.),
            (2., 74.),
            (22., 40.),
            (34., 30.),
            (42., 66.),
            (40., 104.),
            (28., 132.),
        ],
        paint.back,
    );
    for (x, y) in [(6., 96.), (16., 78.), (24., 60.)] {
        a.line(
            &[(x, y), (x + 9., y - 10.), (x + 20., y - 4.)],
            3.,
            shaded(paint.back, 0.8),
        );
    }
    a.blob(
        &[
            (-32., 148.),
            (-22., 168.),
            (2., 172.),
            (20., 158.),
            (22., 132.),
            (4., 122.),
            (-22., 126.),
        ],
        paint.head,
    );
    hooked(a, (-28., 148.), 19., HORN);
    a.ball((-28., 152.), (5., 6.), GOLD);
    if let Some(marks) = paint.marks {
        a.mark(
            &[(-22., 144.), (-15., 144.), (-15., 124.), (-20., 118.)],
            marks,
        );
        a.line(&[(-10., 152.), (4., 154.), (16., 146.)], 4., marks);
    }
    a.eye((-15., 150.), 6., hex(0x7c3c18), (-0.3, 0.));
    a.line(&[(-26., 158.), (-6., 159.)], 3.6, shaded(paint.head, 0.8));
    branch(a, 40.);
    toes(a, [-14., 4.], 40., GOLD);
}

/// The quetzal: green, with a red belly, and a tail much longer than itself.
pub fn quetzal(a: &mut Art) {
    let violet = hex(0x5c2ca0);
    sky(a, violet);
    disc(a, violet, (-10., 128.), 48., hex(0xffc060));
    leaves(a, hex(0x146c68));
    let (green, bright) = (hex(0x109c68), hex(0x38d088));
    for (points, colour) in [
        (
            [
                (14., 110., 12.),
                (32., 52., 11.),
                (50., 8., 9.),
                (70., -20., 7.),
            ],
            green,
        ),
        (
            [
                (8., 108., 12.),
                (16., 46., 11.),
                (22., 4., 9.),
                (34., -24., 7.),
            ],
            bright,
        ),
    ] {
        a.limb(&points, colour);
    }
    a.limb(&[(8., 100., 16.), (6., 62., 11.)], WHITE);
    a.blob(
        &[
            (-20., 142.),
            (-28., 118.),
            (-18., 94.),
            (0., 86.),
            (18., 98.),
            (22., 124.),
            (8., 144.),
        ],
        green,
    );
    a.mark(
        &[
            (-26., 114.),
            (-12., 118.),
            (2., 112.),
            (6., 92.),
            (-4., 87.),
            (-18., 94.),
        ],
        hex(0xe82c3c),
    );
    a.blob(
        &[
            (6., 136.),
            (0., 116.),
            (12., 92.),
            (26., 84.),
            (28., 112.),
            (20., 134.),
        ],
        bright,
    );
    a.ball((-10., 150.), (20., 19.), green);
    // Its crest is a brush of short feathers.
    for (x, y) in [(-24., 170.), (-14., 176.), (-2., 176.), (8., 170.)] {
        leaf(a, (-8., 152.), (x, y), 12., bright);
    }
    a.cut(&[(-26., 155.), (-40., 146.), (-25., 142.)], GOLD);
    a.bead((-16., 152.), 5.4);
    branch(a, 84.);
    toes(a, [-12., 0.], 84., HORN);
}

/// The frigatebird, sitting, with his pouch blown up.
pub fn puffed_frigatebird(a: &mut Art) {
    let sea = hex(0x20a0c0);
    sky(a, sea);
    disc(a, sea, (24., 128.), 42., hex(0xfff0a0));
    water(a, 48., hex(0x146898));

    a.limb(&[(38., 62., 24.), (60., 26., 12.), (76., 8., 4.)], BLACK);
    a.blob(
        &[
            (-8., 126.),
            (-20., 80.),
            (-10., 40.),
            (24., 32.),
            (46., 58.),
            (40., 100.),
            (18., 128.),
        ],
        BLACK,
    );
    a.blob(
        &[
            (14., 118.),
            (4., 84.),
            (22., 52.),
            (66., 24.),
            (66., 24.),
            (54., 74.),
            (38., 112.),
        ],
        mix(BLACK, hex(0x3c80a0), 0.3),
    );
    a.limb(&[(8., 108., 28.), (-2., 146., 24.)], BLACK);
    a.ball((-8., 154.), (18., 16.), BLACK);
    a.blob(
        &[
            (-16., 146.),
            (-44., 128.),
            (-58., 92.),
            (-44., 56.),
            (-18., 46.),
            (6., 64.),
            (10., 104.),
            (0., 136.),
        ],
        hex(0xf02838),
    );
    a.mark(
        &[(-42., 112.), (-34., 122.), (-32., 100.), (-42., 90.)],
        hex(0xff8c80),
    );
    a.limb(
        &[
            (-20., 154., 9.),
            (-54., 152., 6.),
            (-72., 150., 6.),
            (-76., 140., 4.),
        ],
        hex(0xc8c4d0),
    );
    // He sits on a bush.
    for (x, y, size) in [
        (-62., 8., 34.),
        (66., 6., 32.),
        (-20., 12., 32.),
        (26., 10., 32.),
    ] {
        a.ball((x, y), (size, size * 0.8), hex(0x0c7058));
    }
    a.eye((-13., 158.), 4.8, WHITE, (-0.3, 0.));
}

/// The frigatebird in flight: long bent wings and a forked tail. On a flag it is all gold.
pub fn flying_frigatebird(a: &mut Art, flag: bool) {
    let bird = if flag { GOLD } else { BLACK };
    let bill = if flag { hex(0xffe490) } else { hex(0xc8c4d0) };
    if flag {
        let red = hex(0xd82838);
        sky(a, red);
        disc(a, red, (0., 58.), 34., hex(0xffc838));
        water(a, 52., hex(0x1c48b0));
        for y in [40., 24., 8.] {
            let waves: Vec<(f32, f32)> = (0..13)
                .map(|k| (-84. + 14. * k as f32, y + if k % 2 == 0 { 4. } else { -4. }))
                .collect();
            a.line(&waves, 5., WHITE);
        }
    } else {
        let dusk = hex(0xf87048);
        sky(a, dusk);
        disc(a, dusk, (24., 104.), 48., hex(0xffe080));
        water(a, 40., hex(0x1c5c98));
        // What the people hope for.
        a.blob(
            &[
                (-52., 26.),
                (-34., 36.),
                (-14., 28.),
                (-4., 36.),
                (-4., 18.),
                (-14., 24.),
                (-34., 16.),
            ],
            hex(0xb8e0e8),
        );
        a.bead((-42., 28.), 2.6);
    }
    for x in [54., 74.] {
        a.limb(&[(14., 110., 14.), (40., 90., 9.), (x, 150. - x, 3.)], bird);
    }
    for (elbow, tip) in [((-22., 158.), (-82., 168.)), ((36., 158.), (84., 150.))] {
        let side: f32 = if tip.0 < 0. { -1. } else { 1. };
        a.blob(
            &[
                (side * 8. - 4., 124.),
                (elbow.0 - side * 4., elbow.1 + 12.),
                (elbow.0 + side * 8., elbow.1 + 14.),
                tip,
                tip,
                (elbow.0 + side * 14., elbow.1 - 8.),
                (elbow.0 - side * 2., elbow.1 - 22.),
                (side * 10. - 2., 102.),
            ],
            bird,
        );
    }
    a.limb(
        &[(22., 104., 12.), (0., 114., 24.), (-26., 118., 16.)],
        bird,
    );
    if !flag {
        a.ball((-22., 108.), (9., 8.), hex(0xf02838));
    }
    a.ball((-34., 121.), (12., 10.), bird);
    a.limb(
        &[(-42., 121., 6.), (-64., 118., 5.), (-68., 110., 3.)],
        bill,
    );
    a.bead((-37., 123.), 2.8);
}

/// The condor's bald head and its white collar.
pub fn condor(a: &mut Art) {
    let blue = hex(0x2880d0);
    sky(a, blue);
    disc(a, blue, (-30., 132.), 34., hex(0xffe890));
    peak(a, (-120., 10.), 20., (-58., 104.), hex(0x5c3c9c), true);
    peak(a, (10., 130.), 20., (66., 122.), hex(0x5c3c9c), true);
    a.whole(
        &[(0., 84.), (46., 74.), (74., 40.), (82., -10.), (0., -10.)],
        BLACK,
    );
    a.both(|a| {
        for (x, y) in [(58., 34.), (44., 28.), (66., 12.)] {
            a.stripe(
                &[(x - 8., y + 16., 4.), (x + 2., y - 18., 8.)],
                hex(0xd8dce8),
            );
        }
    });
    a.limb(&[(8., 74., 38.), (-2., 122., 30.)], hex(0xc87c78));
    // A ruff of down.
    for (x, y, size) in [
        (-34., 68., 13.),
        (-18., 60., 15.),
        (2., 57., 16.),
        (22., 62., 15.),
        (37., 72., 12.),
    ] {
        a.ball((x, y), (size, size * 0.9), WHITE);
    }
    let skin = hex(0xb86468);
    a.ball((-4., 134.), (27., 23.), skin);
    a.blob(
        &[
            (-34., 148.),
            (-26., 168.),
            (-6., 170.),
            (8., 154.),
            (-14., 150.),
        ],
        hex(0x8c3c54),
    );
    for y in [92., 104.] {
        a.line(&[(-14., y), (4., y - 5.), (20., y)], 2.6, hex(0x8c3c54));
    }
    hooked(a, (-24., 134.), 32., hex(0xf0e0c0));
    a.eye((-10., 140.), 5.6, hex(0xd87838), (-0.4, 0.));
}

/// The bee hummingbird at a flower, and a bee that is nearly as big.
pub fn bee_hummingbird(a: &mut Art) {
    let green = hex(0x0c8068);
    sky(a, green);
    disc(a, green, (14., 116.), 52., hex(0xffe890));
    leaf(a, (-94., -8.), (-50., 60.), 40., hex(0x0c5454));
    leaf(a, (94., -8.), (34., 40.), 40., hex(0x0c5454));
    a.limb(
        &[(-62., -6., 6.), (-56., 50., 5.), (-58., 92., 5.)],
        hex(0x38b050),
    );
    for (x, y) in [
        (-82., 118.),
        (-74., 78.),
        (-36., 72.),
        (-30., 100.),
        (-54., 126.),
    ] {
        leaf(a, (-57., 96.), (x, y), 24., hex(0xf04888));
    }
    a.ball((-57., 97.), (8., 8.), GOLD);
    let (blue, pale) = (hex(0x2070d8), hex(0xd8e0e8));
    for (tip, colour) in [((66., 178.), hex(0x7cb0d8)), ((30., 184.), hex(0xb0d8f0))] {
        leaf(a, (24., 108.), tip, 26., colour);
    }
    a.limb(
        &[(34., 82., 12.), (54., 60., 12.), (58., 48., 9.)],
        hex(0x1c4c98),
    );
    a.limb(&[(14., 118., 22.), (24., 100., 28.), (38., 78., 14.)], pale);
    a.limb(&[(20., 122., 14.), (34., 102., 18.), (43., 78., 10.)], blue);
    a.ball((6., 126.), (15., 14.), hex(0xe02c60));
    a.mark(
        &[
            (-6., 132.),
            (4., 141.),
            (18., 136.),
            (20., 124.),
            (8., 128.),
        ],
        blue,
    );
    a.line(&[(-7., 126.), (-30., 110.), (-46., 101.)], 3., INK);
    a.bead((3., 130.), 3.4);
    a.turned((18., 32.), 0.2, |a| {
        leaf(a, (2., 6.), (14., 24.), 13., hex(0xb0d8f0));
        a.ball((0., 0.), (16., 10.), GOLD);
        for x in [-4., 4.] {
            a.line(&[(x, -8.), (x, 8.)], 4., INK);
        }
        a.bead((-12., 1.), 2.);
    });
}

/// A small singing bird on its perch, facing left.
pub struct Songster {
    pub crown: Color,
    pub cheek: Color,
    pub back: Color,
    pub breast: Color,
    /// How far down the tail reaches, and which way.
    pub tail: (f32, f32),
    pub bill: Color,
}

fn songster(a: &mut Art, paint: &Songster) {
    let (x, y) = paint.tail;
    a.limb(&[(24., 88., 16.), (x, y, 9.)], paint.crown);
    a.blob(
        &[
            (-22., 138.),
            (-38., 110.),
            (-28., 82.),
            (0., 68.),
            (28., 78.),
            (34., 104.),
            (16., 134.),
        ],
        paint.breast,
    );
    a.blob(
        &[
            (8., 134.),
            (0., 110.),
            (14., 84.),
            (46., 72.),
            (46., 72.),
            (38., 108.),
            (24., 134.),
        ],
        paint.back,
    );
    for y in [98., 88.] {
        a.line(
            &[(12., y), (26., y - 10.), (38., y - 8.)],
            3.,
            mix(paint.back, WHITE, 0.6),
        );
    }
    a.ball((-14., 144.), (26., 24.), paint.crown);
    a.mark(
        &[
            (-40., 144.),
            (-28., 156.),
            (-10., 154.),
            (-2., 142.),
            (-14., 130.),
            (-32., 130.),
        ],
        paint.cheek,
    );
    a.cut(&[(-36., 149.), (-58., 142.), (-36., 138.)], paint.bill);
    a.bead((-22., 146.), 5.);
}

pub fn wagtail(a: &mut Art) {
    let gold = hex(0xf0a030);
    sky(a, gold);
    disc(a, gold, (-16., 124.), 50., hex(0xfff0b0));
    water(a, 40., hex(0x1c7cb0));
    a.ball((-6., 26.), (54., 24.), hex(0x7c7c98));
    a.limb(&[(26., 94., 10.), (78., 128., 9.)], WHITE);
    for x in [-10., 6.] {
        a.line(&[(x, 74.), (x + 4., 62.), (x - 2., 48.)], 4., INK);
        a.line(&[(x - 10., 47.), (x + 5., 48.)], 4., INK);
    }
    songster(
        a,
        &Songster {
            crown: BLACK,
            cheek: WHITE,
            back: hex(0x8c94b0),
            breast: WHITE,
            tail: (80., 122.),
            bill: INK,
        },
    );
    // A black bib.
    a.mark(
        &[
            (-34., 130.),
            (-12., 131.),
            (-8., 118.),
            (-20., 104.),
            (-34., 112.),
        ],
        BLACK,
    );
}

/// The palmchat, beside a nest like a block of flats.
pub fn palmchat(a: &mut Art) {
    let blue = hex(0x2094c0);
    sky(a, blue);
    disc(a, blue, (-30., 128.), 40., hex(0xffe890));
    a.limb(
        &[(70., -6., 20.), (64., 60., 18.), (66., 130., 16.)],
        hex(0xa86c48),
    );
    for tip in [(6., 182.), (34., 196.), (94., 190.)] {
        leaf(a, (66., 138.), tip, 22., hex(0x0c7858));
    }
    // Sticks, with a front door for each pair.
    let straw = hex(0xc08848);
    a.blob(
        &[
            (34., 140.),
            (60., 152.),
            (92., 142.),
            (94., 78.),
            (60., 68.),
            (36., 84.),
        ],
        straw,
    );
    for (x, y, lean) in [
        (46., 132., 12.),
        (68., 142., -9.),
        (62., 112., 9.),
        (48., 92., -10.),
        (68., 82., 12.),
        (68., 116., -12.),
    ] {
        a.line(
            &[(x - 14., y - lean / 2.), (x + 14., y + lean / 2.)],
            3.,
            hex(0x7c4c30),
        );
    }
    for (x, y) in [(56., 126.), (76., 128.), (58., 100.), (78., 100.)] {
        a.dot((x, y), (6., 6.), hex(0x3c1c2c));
    }
    branch(a, 46.);
    a.within((-14., -12.), 0., Vec2::ONE, |a| {
        songster(
            a,
            &Songster {
                crown: hex(0x7c5444),
                cheek: hex(0x9c7458),
                back: hex(0x7c6c40),
                breast: hex(0xfff0d0),
                tail: (52., 34.),
                bill: hex(0xc89048),
            },
        );
        for (x, y) in [
            (-26., 116.),
            (-14., 118.),
            (-28., 100.),
            (-16., 102.),
            (-4., 104.),
            (-20., 86.),
            (-8., 88.),
            (4., 90.),
            (-4., 76.),
        ] {
            a.stripe(&[(x, y + 5., 4.), (x + 1., y - 5., 3.)], hex(0x6c4438));
        }
    });
    toes(a, [-20., -6.], 46., HORN);
}

/// The hoatzin: a blue face, red eyes and a crest like a bad morning.
pub fn hoatzin(a: &mut Art) {
    let rose = hex(0xe85868);
    sky(a, rose);
    disc(a, rose, (-14., 124.), 50., hex(0xffdc80));
    leaves(a, hex(0x0c6c60));
    let (brown, buff) = (hex(0x6c3c34), hex(0xf0b468));
    a.limb(&[(26., 78., 20.), (46., 36., 22.), (60., 2., 24.)], brown);
    a.limb(&[(58., 8., 24.), (60., -2., 24.)], buff);
    for (x, y) in [
        (-26., 180.),
        (-10., 186.),
        (6., 184.),
        (20., 176.),
        (28., 164.),
    ] {
        leaf(a, (-12., 142.), (x, y), 9., hex(0xd87838));
    }
    a.limb(&[(0., 100., 32.), (-6., 134., 22.)], buff);
    a.blob(
        &[
            (-14., 118.),
            (-30., 92.),
            (-20., 62.),
            (4., 50.),
            (28., 62.),
            (32., 92.),
            (14., 116.),
        ],
        buff,
    );
    a.blob(
        &[
            (6., 116.),
            (0., 92.),
            (14., 62.),
            (48., 48.),
            (48., 48.),
            (44., 90.),
            (26., 116.),
        ],
        brown,
    );
    for y in [92., 80., 68.] {
        a.line(&[(10., y), (26., y - 10.), (40., y - 6.)], 3., buff);
    }
    a.ball((-12., 142.), (20., 17.), hex(0xb0602c));
    a.dot((-18., 143.), (14., 12.), hex(0x3c94d8));
    a.blob(
        &[(-28., 149.), (-46., 141.), (-42., 132.), (-28., 134.)],
        HORN,
    );
    a.eye((-18., 145.), 5.4, hex(0xe01c28), (-0.2, 0.));
    branch(a, 42.);
    toes(a, [-10., 8.], 42., HORN);
}

/// The bird-of-paradise, with its plumes up.
pub fn bird_of_paradise(a: &mut Art) {
    let teal = hex(0x086c7c);
    sky(a, teal);
    disc(a, teal, (-24., 128.), 40., hex(0xffe890));
    leaves(a, hex(0x0c4850));
    for (k, (x, y)) in [
        (88., 60.),
        (92., 88.),
        (90., 118.),
        (80., 146.),
        (60., 168.),
        (36., 180.),
    ]
    .into_iter()
    .enumerate()
    {
        let colour = [hex(0xf05030), hex(0xff8c40)][k % 2];
        leaf(a, (8., 82.), (x, y), 30., colour);
        a.line(
            &[(20., 88.), (x * 0.86 + 2., y * 0.92 + 7.)],
            2.,
            hex(0xffd090),
        );
    }
    for x in [36., 50.] {
        a.line(&[(16., 70.), (x, 30.), (x - 8., 0.)], 2.4, INK);
    }
    let brown = hex(0x8c3c34);
    a.blob(
        &[
            (-12., 120.),
            (-28., 98.),
            (-22., 68.),
            (2., 54.),
            (26., 60.),
            (28., 90.),
            (10., 118.),
        ],
        brown,
    );
    a.blob(
        &[
            (4., 112.),
            (-2., 90.),
            (12., 66.),
            (40., 52.),
            (40., 52.),
            (34., 90.),
            (20., 112.),
        ],
        hex(0x6c2834),
    );
    a.ball((-12., 130.), (20., 19.), GOLD);
    a.mark(
        &[
            (-32., 132.),
            (-20., 134.),
            (-6., 120.),
            (-10., 108.),
            (-24., 110.),
        ],
        hex(0x109c60),
    );
    a.cut(&[(-29., 137.), (-52., 128.), (-29., 126.)], hex(0xa8c0d8));
    a.eye((-17., 136.), 5., GOLD, (-0.3, 0.));
    branch(a, 46.);
    toes(a, [-12., 6.], 46., HORN);
}

/// The scarlet ibis, wading.
pub fn scarlet_ibis(a: &mut Art) {
    let teal = hex(0x10889c);
    sky(a, teal);
    disc(a, teal, (20., 122.), 46., hex(0xffe8a0));
    water(a, 44., hex(0x0c4c80));
    let (red, dark) = (hex(0xf0303c), hex(0xb81c40));
    for (x, knee) in [(2., 10.), (20., 28.)] {
        a.limb(
            &[(x, 76., 8.), (knee, 44., 5.), (knee - 6., 8., 5.)],
            hex(0xf08c90),
        );
    }
    a.blob(
        &[
            (-20., 106.),
            (-14., 78.),
            (12., 64.),
            (44., 72.),
            (70., 80.),
            (70., 80.),
            (44., 106.),
            (10., 118.),
        ],
        red,
    );
    a.blob(
        &[
            (4., 108.),
            (0., 90.),
            (22., 76.),
            (76., 76.),
            (76., 76.),
            (48., 100.),
            (24., 112.),
        ],
        dark,
    );
    a.limb(&[(48., 90., 12.), (78., 74., 8.)], INK);
    a.limb(
        &[
            (-10., 98., 24.),
            (-26., 122., 14.),
            (-12., 142., 13.),
            (-18., 156., 14.),
        ],
        red,
    );
    a.ball((-20., 158.), (14., 12.), red);
    a.limb(
        &[
            (-28., 158., 9.),
            (-54., 150., 7.),
            (-70., 128., 5.),
            (-72., 112., 3.),
        ],
        hex(0x5c3444),
    );
    a.bead((-22., 161.), 3.8);
}

/// The secretarybird: an eagle on stilts, with pens behind its ears.
pub fn secretarybird(a: &mut Art) {
    let dusk = hex(0xf09038);
    sky(a, dusk);
    disc(a, dusk, (-26., 124.), 42., hex(0xfff0a0));
    ground(a, &[24., 32., 26., 34., 26.], hex(0x9c3c4c));
    let (grey, black) = (hex(0xc0c8dc), BLACK);
    a.limb(&[(34., 94., 14.), (66., 70., 9.), (82., 40., 4.)], grey);
    for (x, knee, foot) in [(4., 0., -2.), (22., 34., 26.)] {
        a.limb(&[(knee, 52., 7.), (foot, 14., 5.)], hex(0xf0a878));
        a.limb(&[(x, 88., 24.), (knee, 50., 9.)], black);
        a.line(&[(foot - 12., 12.), (foot + 5., 13.)], 4.4, hex(0xf0a878));
    }
    for tip in [(18., 180.), (34., 174.), (44., 162.), (46., 148.)] {
        leaf(a, (-14., 154.), tip, 9., black);
    }
    a.limb(
        &[(8., 98., 34.), (-14., 126., 18.), (-20., 152., 16.)],
        grey,
    );
    a.blob(
        &[
            (-14., 108.),
            (-12., 84.),
            (10., 74.),
            (36., 82.),
            (46., 98.),
            (24., 114.),
        ],
        grey,
    );
    a.mark(
        &[
            (6., 104.),
            (10., 86.),
            (32., 82.),
            (58., 84.),
            (58., 84.),
            (36., 102.),
        ],
        black,
    );
    a.ball((-22., 156.), (16., 14.), grey);
    a.dot((-27., 157.), (11., 9.), hex(0xff7830));
    hooked(a, (-34., 157.), 15., HORN);
    a.eye((-25., 159.), 4., hex(0xffe490), (-0.3, 0.));
    for (x, y) in [(-64., 16.), (-48., 20.), (60., 18.)] {
        leaf(a, (x, y - 8.), (x - 5., y + 20.), 7., hex(0xf8c060));
        leaf(a, (x, y - 8.), (x + 8., y + 16.), 7., hex(0xf8c060));
    }
}

/// A bird cut from soapstone, on its pillar.
pub fn stone_bird(a: &mut Art) {
    let violet = hex(0x6c2c98);
    sky(a, violet);
    disc(a, violet, (0., 122.), 50., hex(0xffb850));
    ground(a, &[30., 40., 28., 38., 30.], hex(0x3c1c6c));
    let stone = hex(0x94a89c);
    a.cut(&[(-24., -6.), (24., -6.), (20., 58.), (-20., 58.)], stone);
    a.cut(&[(-27., 56.), (27., 56.), (27., 68.), (-27., 68.)], stone);
    let line = hex(0x44585c);
    for y in [12., 28.] {
        a.line(
            &[(-18., y), (-9., y + 9.), (0., y), (9., y + 9.), (18., y)].map(|(x, y)| (x, y + 4.)),
            3.4,
            line,
        );
    }
    // It has legs like a person, and stands up straight.
    for x in [-9., 9.] {
        a.limb(&[(x, 92., 17.), (x, 68., 13.)], stone);
    }
    a.blob(
        &[
            (-16., 146.),
            (-24., 118.),
            (-18., 88.),
            (4., 80.),
            (22., 84.),
            (32., 70.),
            (32., 70.),
            (30., 112.),
            (14., 146.),
        ],
        stone,
    );
    a.line(&[(4., 134.), (0., 108.), (12., 88.), (26., 78.)], 3.4, line);
    for y in [122., 108., 95.] {
        a.line(&[(8., y), (24., y - 6.)], 3., line);
    }
    a.limb(&[(-2., 134., 28.), (-6., 158., 23.)], stone);
    a.blob(
        &[
            (-12., 170.),
            (-30., 164.),
            (-40., 150.),
            (-38., 142.),
            (-28., 148.),
            (-12., 148.),
        ],
        stone,
    );
    a.dot((-12., 160.), (4.4, 4.4), line);
    specks(
        a,
        &[(12., 60., 1.8), (-10., 100., 2.), (6., 142., 1.6)],
        line,
    );
}
