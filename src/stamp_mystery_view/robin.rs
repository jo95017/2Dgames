//! The postmaster: a robin, no bigger than his own rubber stamp, who lives in the album.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{Art, INK, WHITE};
use crate::shared::ink::{Ink, fade, hex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Calm,
    /// Peering through his glass.
    Thinking,
    Glad,
    /// Hanging on to his rubber stamp.
    Riding,
    /// It was the wrong country, and there is ink on him.
    Shocked,
    /// The letter could not be posted.
    Sad,
}

const BROWN: Color = hex(0x9c5c3c);
const DARK: Color = hex(0x5c3038);
const RED: Color = hex(0xff5426);
const BAND: Color = hex(0x8ca8c8);
const BELLY: Color = hex(0xfff0dc);
const CAP: Color = hex(0x2440b0);
const GOLD: Color = hex(0xffc848);

/// How he stands: his mood, and where he looks, each way from -1 to 1.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub mood: Mood,
    pub look: Vec2,
    pub time: f32,
}

impl Pose {
    /// For a picture that does not move.
    pub fn still(mood: Mood) -> Self {
        Self {
            mood,
            look: vec2(0.0, 0.2),
            time: 0.25,
        }
    }
}

/// Draws him with his feet at `at`. He is 134 high, cap and all.
pub fn robin(ink: &mut Ink, at: Vec2, size: f32, pose: &Pose) {
    let hop = match pose.mood {
        Mood::Glad => 16.0 * (pose.time * 7.0).sin().abs(),
        _ => 0.0,
    };
    figure(
        &mut Art::moving(ink, at - vec2(0.0, hop * size), size),
        pose,
    );
}

/// The same, on a picture.
pub fn figure(a: &mut Art, pose: &Pose) {
    let Pose { mood, look, time } = *pose;
    let breath = 1.0 + 0.012 * (time * 2.6).sin();
    let droop = if mood == Mood::Sad { -16. } else { 0. };
    a.limb(
        &[
            (26., 34., 16.),
            (54., 20. + droop * 0.4, 15.),
            (70., 22. + droop, 9.),
        ],
        DARK,
    );
    for x in [-13., 13.] {
        a.limb(&[(x, 20., 4.5), (x * 1.1, 4., 4.)], hex(0xb06038));
        for toe in [-9., 0., 9.] {
            a.limb(
                &[(x * 1.1, 5., 4.), (x * 1.1 + toe, 0.5, 3.4)],
                hex(0xb06038),
            );
        }
    }
    a.within((0., 12.), 0.0, vec2(2.0 - breath, breath), |a| {
        body(a, mood);
        let tilt = match mood {
            Mood::Thinking => 0.1,
            Mood::Shocked => 0.1 * (time * 18.0).sin(),
            Mood::Sad => -0.14,
            _ => 0.03 * (time * 1.7).sin(),
        };
        a.turned((0., 50.), tilt, |a| face(a, mood, look, time));
    });
    wings(a, mood, time);
}

fn body(a: &mut Art, mood: Mood) {
    a.whole(
        &[
            (0., 104.),
            (28., 98.),
            (46., 72.),
            (48., 38.),
            (30., 10.),
            (0., 2.),
        ],
        BROWN,
    );
    a.whole(
        &[(0., 62.), (34., 60.), (38., 34.), (24., 10.), (0., 3.)],
        BELLY,
    );
    a.whole(
        &[
            (0., 98.),
            (26., 94.),
            (41., 72.),
            (38., 44.),
            (18., 26.),
            (0., 22.),
        ],
        BAND,
    );
    a.whole(
        &[
            (0., 96.),
            (23., 91.),
            (35., 70.),
            (32., 46.),
            (15., 31.),
            (0., 28.),
        ],
        RED,
    );
    if matches!(mood, Mood::Shocked | Mood::Sad) {
        // Ink gets everywhere.
        for (at, radii) in [
            ((-20., 24.), (9., 7.)),
            ((-9., 17.), (3.4, 3.)),
            ((22., 40.), (5., 6.)),
        ] {
            a.dot(at, radii, hex(0x3048b8));
        }
    }
}

fn face(a: &mut Art, mood: Mood, look: Vec2, time: f32) {
    let blink = (time + 0.7) % 3.9 < 0.13;
    let gaze = (look.x, look.y);
    for (x, lens) in [(-15., false), (15., mood == Mood::Thinking)] {
        let at = (x, 30.);
        if lens {
            continue;
        }
        match mood {
            Mood::Glad => {
                a.line(&[(x - 8., 27.), (x, 35.), (x + 8., 27.)], 3.4, INK);
            }
            _ if blink => a.line(&[(x - 8., 30.), (x, 27.), (x + 8., 30.)], 3., INK),
            Mood::Sad => {
                a.eye(at, 11., WHITE, (0., -0.5));
                a.lid(at, 11., 0.8, if x < 0. { 5. } else { -5. }, RED);
            }
            Mood::Shocked | Mood::Riding => a.eye(at, 12., WHITE, (0., -0.2)),
            _ => a.eye(at, 9.5, WHITE, gaze),
        }
    }
    let brow = match mood {
        Mood::Shocked | Mood::Riding => 6.,
        Mood::Thinking => -3.,
        _ => 1.,
    };
    for side in [-1., 1.] {
        let x = side * 16.;
        let (inner, outer) = if mood == Mood::Sad {
            (56., 45.)
        } else {
            (42. + brow, 43. - brow * 0.4)
        };
        a.line(&[(x - side * 8., inner), (x + side * 7., outer)], 3.4, DARK);
    }
    // A short beak, open when there is something to say.
    let open = match mood {
        Mood::Glad => 9.,
        Mood::Shocked | Mood::Riding => 11.,
        _ => 0.,
    };
    if open > 1. {
        a.blob(
            &[(-8., 20.), (8., 20.), (0., 14. - open), (0., 14. - open)],
            hex(0xd88428),
        );
        a.mark(
            &[(-5., 20.), (5., 20.), (0., 17. - open * 0.7)],
            hex(0x7c1038),
        );
    }
    a.blob(
        &[
            (-9., 19.),
            (-5., 26.),
            (5., 26.),
            (9., 19.),
            (0., 13.),
            (0., 13.),
        ],
        hex(0xffb838),
    );
    if mood == Mood::Thinking {
        glass(a, (17., 29.), 0.3, 1.0);
        a.eye((17., 30.), 16., WHITE, gaze);
    }
    cap(a, mood);
}

fn cap(a: &mut Art, mood: Mood) {
    let (lift, lean) = match mood {
        Mood::Shocked | Mood::Riding => (12., 0.12),
        Mood::Sad => (9., 0.2),
        _ => (0., -0.05),
    };
    a.turned((0., 48. + lift), lean, |a| {
        a.blob(
            &[
                (-34., 6.),
                (-40., 26.),
                (-20., 36.),
                (14., 37.),
                (42., 29.),
                (34., 6.),
            ],
            CAP,
        );
        a.cut(
            &[(-34., -1.), (-35., 10.), (35., 10.), (34., -1.)],
            hex(0xe02048),
        );
        a.blob(
            &[(-34., 1.), (34., 1.), (26., -8.), (0., -11.), (-26., -8.)],
            INK,
        );
        // The badge is a very small envelope.
        a.cut(&[(-9., 9.), (9., 9.), (9., 23.), (-9., 23.)], GOLD);
        a.line(
            &[(-9., 22.), (0., 14.), (0., 14.), (9., 22.)],
            2.,
            hex(0x8c4820),
        );
    });
}

fn wings(a: &mut Art, mood: Mood, time: f32) {
    let flap = (time * 14.0).sin();
    match mood {
        Mood::Glad => {
            for side in [-1., 1.] {
                a.limb(
                    &[
                        (side * 40., 70., 22.),
                        (side * 62., 88. + 8. * flap, 21.),
                        (side * 78., 112. + 12. * flap, 9.),
                    ],
                    BROWN,
                );
            }
        }
        Mood::Thinking => {
            a.limb(
                &[(-42., 70., 22.), (-54., 46., 20.), (-46., 24., 9.)],
                BROWN,
            );
            folded(a, [(43., 70., 21.), (60., 46., 20.), (34., 33., 11.)]);
        }
        Mood::Riding => {
            // Both hold the knob that he stands on.
            for side in [-1., 1.] {
                a.limb(
                    &[
                        (side * 42., 70., 22.),
                        (side * 52., 34., 18.),
                        (side * 20., 0., 10.),
                    ],
                    BROWN,
                );
            }
        }
        Mood::Sad => {
            for side in [-1., 1.] {
                a.limb(
                    &[
                        (side * 42., 68., 22.),
                        (side * 50., 40., 19.),
                        (side * 44., 10., 9.),
                    ],
                    BROWN,
                );
            }
        }
        Mood::Shocked => {
            folded(a, [(-42., 70., 22.), (-62., 86., 19.), (-46., 108., 10.)]);
            folded(a, [(42., 70., 22.), (62., 86., 19.), (46., 108., 10.)]);
        }
        Mood::Calm => {
            a.limb(
                &[(-42., 70., 22.), (-54., 46., 20.), (-46., 24., 9.)],
                BROWN,
            );
            glass(a, (62., 74.), 0.25, 0.8);
            a.limb(&[(42., 70., 22.), (56., 50., 19.), (62., 42., 11.)], BROWN);
        }
    }
}

/// A wing bent sharply, in two parts, so that neither outline crosses itself.
fn folded(a: &mut Art, [shoulder, elbow, tip]: [(f32, f32, f32); 3]) {
    a.limb(&[shoulder, elbow], BROWN);
    a.limb(&[elbow, tip], BROWN);
}

/// His magnifying glass, by the middle of its lens.
pub fn glass(a: &mut Art, at: (f32, f32), lean: f32, size: f32) {
    a.within(at, lean, Vec2::splat(size), |a| {
        a.limb(&[(0., -22., 7.), (0., -50., 9.)], hex(0x8c3050));
        a.dot((0., 0.), (24., 24.), GOLD);
        a.dot((0., 0.), (19., 19.), hex(0xb8e8ff));
        a.stripe(&[(-11., 2., 3.), (-8., 9., 5.), (-1., 13., 3.)], WHITE);
    });
}

/// His head and shoulders in the cockpit, with goggles on his cap and a scarf in the wind. `at`
/// is his neck, and `side` is 1 when he flies to the right.
pub fn pilot(ink: &mut Ink, at: Vec2, size: f32, side: f32, mood: Mood, time: f32) {
    let mut art = Art::moving(ink, at, size);
    let a = &mut art;
    let wave = |k: f32| 6.0 * (time * 9.0 - k * 1.3).sin();
    let tail: Vec<(f32, f32, f32)> = (0..5)
        .map(|k| k as f32)
        .map(|k| (-side * (8. + 22. * k), 2. * k + wave(k) * k * 0.3, 17. - k))
        .collect();
    a.stripe(&tail, hex(0xffc848));
    a.whole(&[(0., 18.), (32., 10.), (36., -12.), (0., -16.)], BROWN);
    a.whole(&[(0., 16.), (27., 9.), (24., -7.), (0., -10.)], GOLD);
    a.whole(
        &[(0., 60.), (30., 54.), (40., 34.), (34., 12.), (0., 4.)],
        RED,
    );
    face(a, mood, vec2(side * 0.7, 0.0), time);
    a.line(&[(-36., 62.), (36., 60.)], 7., DARK);
    for x in [-14., 14.] {
        a.dot((x, 63.), (13., 12.), GOLD);
        a.dot((x, 63.), (8.5, 7.5), hex(0x90e0ff));
    }
}

/// A rubber stamp as large as he is. `at` is the middle of the rubber.
pub fn stamper(ink: &mut Ink, at: Vec2, size: f32, colour: Color) {
    let mut art = Art::moving(ink, at, size);
    let a = &mut art;
    a.limb(
        &[(0., 20., 20.), (0., 56., 15.), (0., 74., 26.)],
        hex(0xd87838),
    );
    a.ball((0., 84.), (24., 18.), hex(0xe88c40));
    a.cut(
        &[(-58., 10.), (-50., 28.), (50., 28.), (58., 10.)],
        hex(0x8c3c48),
    );
    a.cut(&[(-60., 0.), (-60., 11.), (60., 11.), (60., 0.)], GOLD);
    a.flat(&[(-56., -6.), (56., -6.), (56., 0.), (-56., 0.)], colour);
}

/// A shadow on whatever he stands on.
pub fn shadow(ink: &mut Ink, at: Vec2, wide: f32) {
    ink.ellipse(at, vec2(wide, wide * 0.14), fade(INK, 0.45));
}
