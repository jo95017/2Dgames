//! Mortimer Droop, private detective: a large dog in a coat that has been slept in. And Miss
//! Wren, who does the thinking.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::pictures::kit::{CREAM, DARK, Eye, Gaze, Sketch, Temper, bead, draw_eye, iris, whole};
use crate::shared::ink::{Ink, Place, hex, mix};

const FUR: Color = hex(0xb8683c);
const EAR: Color = hex(0x7c3c34);
const MUZZLE: Color = hex(0xf6dcb8);
const COAT: Color = hex(0xd8a45c);
const LINING: Color = hex(0x8c5040);
const FELT: Color = hex(0x3c3478);
const BAND: Color = hex(0xe02858);
const TIE: Color = hex(0x0ca08c);

/// How he takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feel {
    /// Half asleep, which is how he does his best work.
    Calm,
    /// A paw to his chin.
    Think,
    /// The answer was yes,
    Yes,
    /// or no.
    No,
    /// He has it!
    Sure,
    Oops,
    Glad,
    /// Not a clue.
    Stumped,
}

#[derive(Debug, Clone, Copy)]
pub struct Droop {
    pub feel: Feel,
    /// Somebody else has his hat in a swapped case.
    pub hat: bool,
    pub towards: Vec2,
    pub time: f32,
}

/// Draws a sketch whose origin is here, then its eyes.
pub fn figure(ink: &mut Ink, at: Vec2, size: Vec2, gaze: &Gaze, draw: impl FnOnce(&mut Sketch)) {
    let mut eyes: Vec<Eye> = Vec::new();
    draw(&mut Sketch {
        ink,
        eyes: &mut eyes,
        place: Place::new(at).scaled(size.x, size.y),
        coarse: 1.0,
    });
    for eye in &eyes {
        draw_eye(ink, &Place::new(Vec2::ZERO), eye, gaze, 0.6);
    }
}

/// He stands behind something: the origin is at its edge. He is about 220 wide and 300 high.
pub fn droop(ink: &mut Ink, at: Vec2, size: f32, dog: &Droop) {
    let temper = match dog.feel {
        Feel::Glad => Temper::Glad,
        _ => Temper::Itself,
    };
    let time = dog.time;
    let towards = match dog.feel {
        // Up there, where answers come from.
        Feel::Think => at + vec2(-130.0, -500.0) * size,
        Feel::Stumped => at + vec2(200.0 * (time * 1.3).sin(), -500.0) * size,
        _ => dog.towards,
    };
    let gaze = Gaze {
        temper,
        towards,
        time,
    };
    figure(ink, at, Vec2::splat(size), &gaze, |p| {
        body(p);
        let (tilt, nod) = match dog.feel {
            Feel::Think => (0.09, 0.0),
            Feel::Yes => (0.0, -7.0 * (time * 13.0).sin().max(0.0)),
            Feel::No => (0.11 * (time * 13.0).sin(), 0.0),
            Feel::Glad => (0.05 * (time * 8.0).sin(), 3.0),
            Feel::Oops => (-0.1, -6.0),
            Feel::Stumped => (-0.16, -10.0),
            _ => (0.02 * (time * 0.9).sin(), 0.0),
        };
        p.within((0.0, 112.0 + nod), tilt, 1.0, |p| head(p, dog));
        hands(p, dog);
    });
}

fn body(p: &mut Sketch) {
    p.coat(
        &whole(&[
            (0.0, 122.0),
            (44.0, 116.0),
            (82.0, 96.0),
            (100.0, 60.0),
            (108.0, -14.0),
            (0.0, -14.0),
        ]),
        COAT,
    );
    // A shirt that was white, and a tie that has met an egg.
    p.chip(&[(-26.0, 112.0), (26.0, 112.0), (0.0, 18.0)], CREAM);
    p.block(
        &[
            (-9.0, 96.0),
            (9.0, 96.0),
            (13.0, 44.0),
            (0.0, 24.0),
            (-11.0, 46.0),
        ],
        TIE,
    );
    p.block(
        &[(-10.0, 104.0), (10.0, 104.0), (7.0, 88.0), (-7.0, 88.0)],
        mix(TIE, CREAM, 0.25),
    );
    p.dot((3.0, 60.0), 4.0, 5.0, hex(0xffd04c));
    p.both(|p| {
        p.block(
            &[
                (24.0, 118.0),
                (52.0, 112.0),
                (58.0, 76.0),
                (44.0, 70.0),
                (50.0, 58.0),
                (4.0, 10.0),
                (8.0, 34.0),
            ],
            mix(COAT, CREAM, 0.3),
        );
        p.line(&[(4.0, 12.0), (3.0, -14.0)], 2.0, LINING);
        // The collar, up. It is always about to rain.
        p.block(
            &[
                (20.0, 120.0),
                (40.0, 140.0),
                (68.0, 126.0),
                (58.0, 92.0),
                (30.0, 104.0),
            ],
            COAT,
        );
        p.ball((22.0, 22.0), 5.0, 5.0, LINING);
        p.line(&[(80.0, 62.0), (74.0, 30.0), (76.0, -12.0)], 2.6, LINING);
        p.block(
            &[(66.0, 104.0), (86.0, 90.0), (92.0, 78.0), (72.0, 92.0)],
            mix(COAT, LINING, 0.3),
        );
    });
}

fn head(p: &mut Sketch, dog: &Droop) {
    let time = dog.time;
    let swing = match dog.feel {
        Feel::Yes | Feel::Glad => 0.24 * (time * 13.0).sin(),
        Feel::No => 0.4 * (time * 13.0 + 1.0).sin().abs(),
        Feel::Sure => 0.3,
        _ => 0.04 * (time * 0.9).sin(),
    };
    p.both(|p| {
        p.within((42.0, 84.0), 0.1 + swing, 1.0, |p| {
            p.coat(
                &[
                    (-8.0, 12.0),
                    (12.0, 10.0),
                    (32.0, -16.0),
                    (44.0, -58.0),
                    (36.0, -88.0),
                    (16.0, -86.0),
                    (4.0, -50.0),
                    (-6.0, -20.0),
                ],
                EAR,
            );
            p.taper(
                &[(14.0, -8.0), (27.0, -40.0), (28.0, -74.0)],
                5.0,
                2.0,
                mix(EAR, DARK, 0.25),
            );
        });
    });
    p.coat(
        &whole(&[
            (0.0, 112.0),
            (30.0, 108.0),
            (48.0, 88.0),
            (52.0, 58.0),
            (46.0, 30.0),
            (30.0, 12.0),
            (0.0, 4.0),
        ]),
        FUR,
    );
    // A white blaze, and a brow with a lifetime of worry in it.
    p.patch(
        &whole(&[
            (0.0, 110.0),
            (6.0, 96.0),
            (5.0, 74.0),
            (13.0, 50.0),
            (0.0, 44.0),
        ]),
        MUZZLE,
    );
    for y in [95.0, 86.0] {
        p.both(|p| {
            p.line(
                &[(7.0, y - 3.0), (16.0, y + 1.0), (27.0, y - 5.0)],
                2.4,
                EAR,
            )
        });
    }
    let raised = match dog.feel {
        Feel::Oops | Feel::Stumped => 5.0,
        Feel::Sure | Feel::Yes => 3.0,
        _ => 0.0,
    };
    let (droop, frown) = match dog.feel {
        Feel::Calm => (0.42, -0.26),
        Feel::Think => (0.3, -0.1),
        Feel::Sure => (0.18, 0.3),
        Feel::No => (0.4, -0.05),
        Feel::Oops | Feel::Stumped => (0.02, -0.3),
        Feel::Yes | Feel::Glad => (0.08, -0.1),
    };
    p.both(|p| {
        // Bags under his eyes, packed for a long trip.
        p.patch(
            &[
                (12.0, 64.0),
                (24.0, 55.0),
                (38.0, 60.0),
                (38.0, 72.0),
                (14.0, 74.0),
            ],
            hex(0xdc8c78),
        );
        p.line(&[(12.0, 60.0), (24.0, 51.0), (38.0, 56.0)], 2.2, EAR);
        p.eye(
            (24.0, 71.0),
            13.0,
            13.0,
            iris(hex(0x9c5c28), FUR).droop(droop).frown(frown),
        );
        let lean = if dog.feel == Feel::Sure { -5.0 } else { 3.0 };
        p.taper(
            &[
                (11.0, 86.0 + raised + lean),
                (24.0, 91.0 + raised),
                (38.0, 85.0 + raised - lean),
            ],
            8.0,
            4.0,
            EAR,
        );
    });
    mouth(p, dog);
    p.both(|p| {
        p.coat(
            &[
                (0.0, 50.0),
                (18.0, 48.0),
                (36.0, 34.0),
                (42.0, 12.0),
                (34.0, -10.0),
                (18.0, -12.0),
                (4.0, 6.0),
                (0.0, 20.0),
            ],
            MUZZLE,
        );
        for at in [(20.0, 20.0), (29.0, 14.0), (22.0, 8.0)] {
            p.dot(at, 1.8, 1.8, EAR);
        }
    });
    p.line(&[(0.0, 36.0), (0.0, 10.0)], 2.6, DARK);
    p.coat(
        &whole(&[
            (0.0, 56.0),
            (15.0, 54.0),
            (21.0, 44.0),
            (12.0, 34.0),
            (0.0, 31.0),
        ]),
        hex(0x342040),
    );
    p.dot((-7.0, 49.0), 5.0, 2.8, mix(CREAM, DARK, 0.25));
    if dog.hat {
        let up = match dog.feel {
            Feel::Yes | Feel::Glad => 6.0 + 7.0 * (time * 13.0).sin().abs(),
            Feel::Oops => 14.0,
            _ => 0.0,
        };
        p.within((0.0, 98.0 + up), -0.06, 1.0, hat);
    } else {
        p.tufts(
            (0.0, 104.0),
            (22.0, 6.0),
            (30.0, 22.0),
            6,
            (0.5, 2.7),
            1.4,
            FUR,
        );
    }
}

fn mouth(p: &mut Sketch, dog: &Droop) {
    let tongue = hex(0xf08098);
    match dog.feel {
        Feel::Yes | Feel::Glad | Feel::Sure => {
            p.patch(
                &whole(&[(0.0, 12.0), (24.0, 6.0), (22.0, -18.0), (0.0, -28.0)]),
                hex(0x6c1c3c),
            );
            let loll = if dog.feel == Feel::Sure { 0.0 } else { 12.0 };
            p.coat(
                &[
                    (-11.0, -6.0),
                    (11.0, -6.0),
                    (13.0, -22.0 - loll),
                    (0.0, -30.0 - loll),
                    (-12.0, -22.0 - loll),
                ],
                tongue,
            );
        }
        Feel::Oops | Feel::Stumped => {
            p.patch(
                &whole(&[(0.0, 6.0), (13.0, 0.0), (12.0, -18.0), (0.0, -24.0)]),
                hex(0x6c1c3c),
            );
        }
        _ => p.coat(
            &whole(&[(0.0, 6.0), (20.0, 0.0), (14.0, -16.0), (0.0, -20.0)]),
            mix(MUZZLE, FUR, 0.35),
        ),
    }
}

/// It has kept off rain, sun and, once, a piano.
pub fn hat(p: &mut Sketch) {
    p.coat(
        &[
            (-92.0, 4.0),
            (-60.0, 14.0),
            (0.0, 18.0),
            (60.0, 14.0),
            (94.0, 8.0),
            (72.0, -8.0),
            (0.0, -14.0),
            (-70.0, -10.0),
        ],
        FELT,
    );
    p.coat(
        &[
            (-54.0, 6.0),
            (-50.0, 42.0),
            (-34.0, 62.0),
            (-8.0, 54.0),
            (18.0, 66.0),
            (42.0, 52.0),
            (52.0, 8.0),
            (0.0, 0.0),
        ],
        FELT,
    );
    p.patch(
        &[(-14.0, 54.0), (0.0, 40.0), (16.0, 63.0), (-2.0, 52.0)],
        mix(FELT, DARK, 0.5),
    );
    p.block(
        &[
            (-54.0, 6.0),
            (0.0, 0.0),
            (53.0, 8.0),
            (51.0, 24.0),
            (0.0, 15.0),
            (-53.0, 22.0),
        ],
        BAND,
    );
}

fn paw(p: &mut Sketch, at: (f32, f32), turn: f32) {
    p.within(at, turn, 1.0, |p| {
        p.coat(
            &[
                (-21.0, -12.0),
                (-20.0, 8.0),
                (0.0, 16.0),
                (20.0, 8.0),
                (21.0, -12.0),
                (0.0, -16.0),
            ],
            FUR,
        );
        for x in [-7.0, 7.0] {
            p.line(&[(x, 2.0), (x, -13.0)], 2.4, EAR);
        }
    });
}

fn hands(p: &mut Sketch, dog: &Droop) {
    let time = dog.time;
    let mut arm = |elbow: (f32, f32), hand: (f32, f32), turn: f32| {
        p.limb((elbow.0.signum() * 84.0, 70.0), elbow, 22.0, 20.0, COAT);
        p.limb(elbow, hand, 20.0, 16.0, COAT);
        paw(p, hand, turn);
    };
    match dog.feel {
        Feel::Think | Feel::Stumped => {
            arm((96.0, 6.0), (62.0, -2.0), 0.0);
            let scratch = if dog.feel == Feel::Stumped {
                60.0 + 5.0 * (time * 11.0).sin()
            } else {
                0.0
            };
            arm(
                (-100.0, 20.0 + scratch * 0.6),
                (-34.0 - scratch * 0.2, 100.0 + scratch * 1.6),
                2.6,
            );
        }
        Feel::Glad | Feel::Yes => {
            let wave = 9.0 * (time * 13.0).sin();
            arm((-116.0, 84.0), (-108.0, 146.0 + wave), 3.1);
            arm((116.0, 84.0), (108.0, 146.0 - wave), 3.1);
        }
        Feel::Sure => {
            arm((96.0, 6.0), (62.0, -2.0), 0.0);
            arm((-118.0, 80.0), (-132.0, 142.0), 2.9);
            // One claw up: the great moment.
            p.limb((-134.0, 156.0), (-138.0, 186.0), 8.0, 7.0, FUR);
        }
        Feel::No => {
            arm((-112.0, 40.0), (-118.0, 86.0), 1.9);
            arm((112.0, 40.0), (118.0, 86.0), -1.9);
        }
        _ => {
            arm((-96.0, 6.0), (-60.0, -2.0), 0.0);
            arm((96.0, 6.0), (60.0, -2.0), 0.0);
        }
    }
}

/// Miss Wren. She weighs less than his biscuit. The origin is at her feet, and she is about
/// 60 high. She faces left.
pub fn wren(ink: &mut Ink, at: Vec2, size: f32, feel: Feel, towards: Vec2, time: f32) {
    const BROWN: Color = hex(0xa8623c);
    const BAR: Color = hex(0x5c3038);
    const PALE: Color = hex(0xf8dcb0);
    let glad = matches!(feel, Feel::Yes | Feel::Glad | Feel::Sure);
    let hop = if glad {
        9.0 * (time * 15.0).sin().abs()
    } else {
        0.0
    };
    let gaze = Gaze {
        temper: if feel == Feel::Glad {
            Temper::Glad
        } else {
            Temper::Itself
        },
        towards,
        time,
    };
    figure(
        ink,
        at - vec2(0.0, hop * size),
        Vec2::splat(size),
        &gaze,
        |p| {
            for x in [-4.0, 5.0] {
                p.line(
                    &[(x + 1.0, 14.0), (x, 1.0), (x - 6.0, 0.0)],
                    2.2,
                    hex(0xd88c74),
                );
            }
            // Her tail goes up when she is right, so it is usually up.
            let flick = 0.1 * (time * 6.0).sin().max(0.0);
            p.within((20.0, 28.0), flick, 1.0, |p| {
                p.block(
                    &[(-8.0, -6.0), (4.0, -4.0), (22.0, 32.0), (10.0, 38.0)],
                    BROWN,
                );
                for t in [0.35, 0.6, 0.85] {
                    p.line(
                        &[
                            (-8.0 + 18.0 * t, -6.0 + 42.0 * t),
                            (4.0 + 17.0 * t, -4.0 + 35.0 * t),
                        ],
                        2.4,
                        BAR,
                    );
                }
            });
            p.coat(
                &[
                    (-26.0, 48.0),
                    (-10.0, 56.0),
                    (8.0, 44.0),
                    (24.0, 32.0),
                    (22.0, 16.0),
                    (4.0, 7.0),
                    (-14.0, 11.0),
                    (-24.0, 28.0),
                ],
                BROWN,
            );
            p.patch(
                &[
                    (-24.0, 36.0),
                    (-14.0, 32.0),
                    (-6.0, 20.0),
                    (-2.0, 9.0),
                    (-14.0, 12.0),
                    (-23.0, 24.0),
                ],
                PALE,
            );
            p.coat(
                &[
                    (-4.0, 34.0),
                    (14.0, 32.0),
                    (24.0, 20.0),
                    (8.0, 14.0),
                    (-4.0, 22.0),
                ],
                mix(BROWN, BAR, 0.3),
            );
            p.line(&[(4.0, 31.0), (10.0, 18.0)], 2.0, BAR);
            p.line(&[(12.0, 29.0), (17.0, 19.0)], 2.0, BAR);
            // A bill as sharp as her remarks, open when she makes one.
            let gape = if glad || feel == Feel::Oops { 3.6 } else { 0.0 };
            p.chip(&[(-23.0, 45.0), (-45.0, 41.0 + gape), (-24.0, 40.0)], BAR);
            p.chip(&[(-23.0, 41.0), (-41.0, 40.0 - gape), (-23.0, 37.0)], BAR);
            p.taper(&[(-26.0, 52.0), (-12.0, 53.0), (0.0, 48.0)], 3.6, 1.6, PALE);
            p.eye((-15.0, 45.0), 5.6, 5.8, bead(BROWN).droop(0.16).frown(-0.3));
            // Her pencil, behind where her ear would be.
            p.within((-4.0, 54.0), 0.5, 1.0, |p| {
                p.block(
                    &[(-12.0, 0.0), (14.0, 0.0), (14.0, 5.0), (-12.0, 5.0)],
                    hex(0xffc83c),
                );
                p.chip(&[(-12.0, 0.0), (-12.0, 5.0), (-20.0, 2.5)], CREAM);
                p.block(
                    &[(14.0, 0.0), (19.0, 0.0), (19.0, 5.0), (14.0, 5.0)],
                    hex(0xf07090),
                );
            });
        },
    );
}
