//! The eight villages: a sky of rings, and things that stand in it, each drawn twice, by night
//! and with the lamps lit. Light spreads from the last lamp to be hung, and each thing jumps
//! as it reaches it.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::houses::{self, GOURDS};
use super::palette::{
    AMBER, CORAL, EMERALD, EYE, GILT, Hue, LEAF, LILAC, MOSS, Nest, PAPER, ROSE, RUBY, SAPPHIRE,
    SKY, STEEL, TEAL, VIOLET, WHITE, WINE, pen,
};
use super::plants::{bells, blade, clock, fern, flower, leaf, mound, reed, stalk};
use crate::fairy_lights::VILLAGES;
use crate::shared::ink::{Ink, Print, hex, mix};
use crate::shared::model::Pen;
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

/// Where everything stands.
pub const GROUND: f32 = 612.0;

/// How fast light spreads over the garden, and how long a thing takes to come to rest.
const SPREAD: f32 = 1_050.0;
const JUMP: f32 = 0.9;

/// Seconds between steps of a dance. The people keep to it, and so do the houses.
pub const BEAT: f32 = 0.5;

pub const NAMES: [&str; VILLAGES] = [
    "TEAPOT LANE",
    "BOOT END",
    "PUMPKIN ROW",
    "TOADSTOOL GREEN",
    "CAGE HEIGHTS",
    "LITTLE WATERING",
    "SUNKEN BOATHAM",
    "HOLLOW OAK",
];

struct Sky {
    middle: Vec2,
    /// The moon, and how wide each ring round it is.
    moon: f32,
    ring: f32,
    /// By night, from the moon outwards.
    night: [Color; 6],
    /// The same when the lamps are lit.
    lit: [Color; 6],
}

const SKIES: [Sky; VILLAGES] = [
    Sky {
        middle: vec2(330.0, 250.0),
        moon: 130.0,
        ring: 130.0,
        night: [
            hex(0x2c5c88),
            hex(0x1b4674),
            hex(0x163a68),
            hex(0x12305c),
            hex(0x0f2850),
            hex(0x0c2046),
        ],
        lit: [
            hex(0xfff3b0),
            hex(0x58d0c0),
            hex(0x2cb0b8),
            hex(0x1c8cac),
            hex(0x186c9c),
            hex(0x164e88),
        ],
    },
    Sky {
        middle: vec2(900.0, 210.0),
        moon: 110.0,
        ring: 145.0,
        night: [
            hex(0x6c3c80),
            hex(0x4c2468),
            hex(0x40205e),
            hex(0x351b54),
            hex(0x2b174a),
            hex(0x221240),
        ],
        lit: [
            hex(0xfff0b0),
            hex(0xff9c8c),
            hex(0xf0688c),
            hex(0xc8448c),
            hex(0x983090),
            hex(0x6c2488),
        ],
    },
    Sky {
        middle: vec2(640.0, 560.0),
        moon: 250.0,
        ring: 130.0,
        night: [
            hex(0x1e5a50),
            hex(0x174a48),
            hex(0x133e42),
            hex(0x10343c),
            hex(0x0d2b36),
            hex(0x0a2230),
        ],
        lit: [
            hex(0xfff0a0),
            hex(0xffc850),
            hex(0xf89840),
            hex(0xe4683c),
            hex(0xb83c50),
            hex(0x802858),
        ],
    },
    Sky {
        middle: vec2(990.0, 170.0),
        moon: 104.0,
        ring: 150.0,
        night: [
            hex(0x8a3468),
            hex(0x601c54),
            hex(0x50184c),
            hex(0x431444),
            hex(0x36103c),
            hex(0x2a0d34),
        ],
        lit: [
            hex(0xfff4c0),
            hex(0xffb4a0),
            hex(0xff80a0),
            hex(0xe850a0),
            hex(0xb438a4),
            hex(0x7c2c98),
        ],
    },
    Sky {
        middle: vec2(640.0, 250.0),
        moon: 270.0,
        ring: 130.0,
        night: [
            hex(0x28489c),
            hex(0x1c3884),
            hex(0x182f74),
            hex(0x142764),
            hex(0x112056),
            hex(0x0e1a48),
        ],
        lit: [
            hex(0xffeeb0),
            hex(0x9cd4f4),
            hex(0x64b0f4),
            hex(0x4488ec),
            hex(0x3464d4),
            hex(0x2c48b4),
        ],
    },
    Sky {
        middle: vec2(250.0, 190.0),
        moon: 96.0,
        ring: 165.0,
        night: [
            hex(0x3c7a58),
            hex(0x1c5440),
            hex(0x18483a),
            hex(0x143c34),
            hex(0x10312e),
            hex(0x0d2728),
        ],
        lit: [
            hex(0xfff8c0),
            hex(0xd0ec78),
            hex(0x90d868),
            hex(0x50bc68),
            hex(0x2c9c6c),
            hex(0x1c7868),
        ],
    },
    Sky {
        middle: vec2(700.0, -60.0),
        moon: 190.0,
        ring: 120.0,
        night: [
            hex(0x3c8c94),
            hex(0x1c6474),
            hex(0x165466),
            hex(0x114558),
            hex(0x0d374a),
            hex(0x0a2a3e),
        ],
        lit: [
            hex(0xfffad0),
            hex(0xa4f0d8),
            hex(0x60dccc),
            hex(0x30c0c4),
            hex(0x1c98b0),
            hex(0x187498),
        ],
    },
    Sky {
        middle: vec2(640.0, 330.0),
        moon: 210.0,
        ring: 125.0,
        night: [
            hex(0x50409c),
            hex(0x3c2e84),
            hex(0x322672),
            hex(0x291f62),
            hex(0x211a54),
            hex(0x1a1546),
        ],
        lit: [
            hex(0xfff2a8),
            hex(0xffd060),
            hex(0xffa458),
            hex(0xf07068),
            hex(0xc04c88),
            hex(0x7c3c9c),
        ],
    },
];

/// Something that stands in a village.
struct Thing {
    foot: Vec2,
    dark: Print,
    lit: Print,
}

pub struct Village {
    sky: &'static Sky,
    things: Vec<Thing>,
    windows: Vec<Vec2>,
    /// Where the people come out.
    pub doors: Vec<Vec2>,
}

/// How a village looks at a moment.
#[derive(Debug, Clone, Copy, Default)]
pub struct Glow {
    /// Where the light began, and how many seconds ago.
    pub since: Option<(Vec2, f32)>,
    pub time: f32,
}

/// Puts things into a village, from the back to the front.
struct Builder {
    night: Color,
    village: Village,
}

impl Builder {
    fn put(&mut self, x: f32, draw: impl Fn(&mut Pen, &mut Hue)) {
        self.put_at(vec2(x, GROUND), 1.0, draw);
    }

    /// The same anywhere, and at any size.
    fn put_at(&mut self, foot: Vec2, size: f32, draw: impl Fn(&mut Pen, &mut Hue)) {
        let print = |night| {
            let mut hue = Hue::new(night);
            let print = Print::new(1.5, |ink| {
                let light = hue.light();
                draw(&mut pen(ink, light, foot, size), &mut hue);
            });
            (print, hue)
        };
        let (dark, hue) = print(Some(self.night));
        let (lit, _) = print(None);
        self.village.windows.extend(hue.windows);
        self.village.doors.extend(hue.doors);
        self.village.things.push(Thing { foot, dark, lit });
    }

    fn leaf(&mut self, root: Vec2, tip: Vec2, wide: f32, colour: Color) {
        let along = vec2(tip.x - root.x, root.y - tip.y);
        self.put_at(root, 1.0, |pen, hue| {
            leaf(pen, hue, Vec2::ZERO, along, wide, colour)
        });
    }
}

/// A place in a thing's own space, from plain numbers.
fn p(x: f32, y: f32) -> Vec2 {
    vec2(x, y)
}

fn furnish(b: &mut Builder, number: usize) {
    match number {
        0 => {
            b.put(0.0, |pen, hue| {
                fern(
                    pen,
                    hue,
                    [p(30.0, 0.0), p(60.0, 420.0), p(330.0, 560.0)],
                    120.0,
                    EMERALD,
                )
            });
            b.put(1_280.0, |pen, hue| {
                fern(
                    pen,
                    hue,
                    [p(-20.0, 0.0), p(-30.0, 400.0), p(-250.0, 590.0)],
                    130.0,
                    TEAL,
                )
            });
            b.put(690.0, |pen, hue| {
                stalk(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(-16.0, 260.0), p(20.0, 480.0)],
                    13.0,
                    LEAF,
                );
                flower(pen, hue, p(20.0, 486.0), 84.0, 11, ROSE);
            });
            b.put(905.0, houses::teapot);
            b.put(420.0, |pen, hue| houses::teacup(pen, hue, CORAL));
            b.put(238.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, Vec2::splat(0.78), |pen| {
                    houses::teacup(pen, hue, EMERALD)
                })
            });
        }
        1 => {
            b.put(1_160.0, |pen, hue| {
                clock(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(-30.0, 260.0), p(-40.0, 450.0)],
                    98.0,
                )
            });
            b.put(60.0, |pen, hue| {
                blade(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(20.0, 380.0), p(170.0, 520.0)],
                    54.0,
                    MOSS,
                );
                blade(
                    pen,
                    hue,
                    [p(-40.0, 0.0), p(-20.0, 300.0), p(40.0, 600.0)],
                    60.0,
                    EMERALD,
                );
                blade(
                    pen,
                    hue,
                    [p(40.0, 0.0), p(80.0, 200.0), p(210.0, 300.0)],
                    40.0,
                    LEAF,
                );
            });
            b.put(700.0, |pen, hue| {
                clock(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(20.0, 200.0), p(40.0, 330.0)],
                    72.0,
                )
            });
            b.put(392.0, |pen, hue| houses::boot(pen, hue, hex(0xa84a30)));
            b.put(880.0, |pen, hue| houses::wellington(pen, hue, RUBY));
            b.put(1_100.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, vec2(-0.74, 0.74), |pen| {
                    houses::wellington(pen, hue, TEAL)
                })
            });
        }
        2 => {
            // One vine, whose leaves are as big as roofs.
            b.leaf(vec2(90.0, 620.0), vec2(190.0, 190.0), 150.0, EMERALD);
            b.leaf(vec2(1_210.0, 620.0), vec2(1_060.0, 120.0), 170.0, LEAF);
            b.leaf(vec2(520.0, 600.0), vec2(440.0, 260.0), 90.0, TEAL);
            b.put(300.0, |pen, hue| {
                houses::tendril(pen, hue, p(0.0, 220.0), 46.0, 1.0)
            });
            b.put(1_240.0, |pen, hue| {
                houses::tendril(pen, hue, p(-60.0, 200.0), 50.0, -1.0)
            });
            b.put(690.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, Vec2::splat(1.5), |pen| {
                    houses::pumpkin(pen, hue, GOURDS[0])
                })
            });
            b.put(340.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, vec2(0.92, 0.84), |pen| {
                    houses::pumpkin(pen, hue, GOURDS[1])
                })
            });
            b.put(1_040.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, vec2(0.84, 0.94), |pen| {
                    houses::pumpkin(pen, hue, GOURDS[2])
                })
            });
        }
        3 => {
            b.put(40.0, |pen, hue| {
                bells(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(10.0, 420.0), p(250.0, 500.0)],
                    1.9,
                    LILAC,
                )
            });
            b.put(1_250.0, |pen, hue| {
                blade(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(-20.0, 340.0), p(-90.0, 560.0)],
                    64.0,
                    TEAL,
                )
            });
            b.put(840.0, |pen, hue| {
                houses::toadstool(pen, hue, 130.0, 84.0, AMBER, VIOLET)
            });
            b.put(560.0, |pen, hue| {
                houses::toadstool(pen, hue, 250.0, 236.0, RUBY, TEAL)
            });
            b.put(1_060.0, |pen, hue| {
                houses::toadstool(pen, hue, 176.0, 134.0, VIOLET, EMERALD)
            });
            b.put(262.0, |pen, hue| {
                houses::toadstool(pen, hue, 112.0, 98.0, CORAL, SAPPHIRE)
            });
        }
        4 => {
            b.put(0.0, |pen, hue| {
                flower(pen, hue, p(150.0, 420.0), 120.0, 9, VIOLET);
                flower(pen, hue, p(36.0, 220.0), 96.0, 9, LILAC);
            });
            b.put(1_280.0, |pen, hue| {
                stalk(
                    pen,
                    hue,
                    [p(-120.0, 0.0), p(-160.0, 260.0), p(-130.0, 440.0)],
                    13.0,
                    LEAF,
                );
                flower(pen, hue, p(-130.0, 440.0), 118.0, 9, RUBY);
            });
            b.put(290.0, |pen, hue| {
                blade(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(20.0, 180.0), p(-60.0, 330.0)],
                    44.0,
                    EMERALD,
                )
            });
            b.put(980.0, |pen, hue| {
                blade(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(0.0, 160.0), p(90.0, 300.0)],
                    46.0,
                    EMERALD,
                )
            });
            b.put(640.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, vec2(1.28, 1.2), |pen| {
                    houses::birdcage(pen, hue)
                })
            });
        }
        5 => {
            b.leaf(vec2(1_300.0, 560.0), vec2(1_010.0, 60.0), 150.0, EMERALD);
            b.leaf(vec2(-20.0, 640.0), vec2(190.0, 300.0), 110.0, TEAL);
            b.put(600.0, |pen, hue| {
                stalk(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(-26.0, 300.0), p(-10.0, 500.0)],
                    15.0,
                    LEAF,
                );
                flower(pen, hue, p(-10.0, 496.0), 104.0, 13, WHITE);
            });
            b.put(780.0, |pen, hue| houses::watering_can(pen, hue, SKY));
            b.put(330.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, Vec2::splat(1.3), |pen| {
                    houses::flowerpot(pen, hue, hex(0xe0683c), TEAL)
                })
            });
            b.put(1_150.0, |pen, hue| {
                houses::flowerpot(pen, hue, AMBER, VIOLET)
            });
        }
        6 => {
            // From the bottom of a pond, lily pads are the sky.
            for (x, y, wide, long) in [
                (210.0, 30.0, 190.0, 30.0),
                (1_090.0, 22.0, 220.0, 34.0),
                (560.0, 8.0, 120.0, 20.0),
            ] {
                b.put_at(vec2(x, y), 1.0, |pen, hue| {
                    stalk(
                        pen,
                        hue,
                        [p(20.0, 0.0), p(-50.0, -300.0), p(30.0, -590.0)],
                        9.0,
                        LEAF,
                    );
                    pen.bold(&pen.oval(Vec2::ZERO, p(wide, long)), hue.of(LEAF));
                    pen.dot(
                        p(wide * 0.05, -long * 0.2),
                        p(wide * 0.8, long * 0.5),
                        hue.of(mix(LEAF, TEAL, 0.5)),
                    );
                });
            }
            b.put(60.0, |pen, hue| {
                blade(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(-70.0, 200.0), p(50.0, 430.0)],
                    46.0,
                    EMERALD,
                );
                blade(
                    pen,
                    hue,
                    [p(50.0, 0.0), p(120.0, 160.0), p(60.0, 330.0)],
                    36.0,
                    MOSS,
                );
            });
            b.put(1_216.0, |pen, hue| {
                reed(
                    pen,
                    hue,
                    [p(0.0, 0.0), p(0.0, 200.0), p(-50.0, 420.0)],
                    MOSS,
                );
                reed(
                    pen,
                    hue,
                    [p(40.0, 0.0), p(40.0, 160.0), p(20.0, 330.0)],
                    EMERALD,
                );
            });
            b.put(590.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, Vec2::splat(1.12), |pen| {
                    houses::rowing_boat(pen, hue, CORAL)
                })
            });
            b.put(1_050.0, |pen, hue| houses::shell(pen, hue, ROSE));
            b.put(210.0, |pen, hue| {
                pen.within(Vec2::ZERO, 0.0, vec2(-0.7, 0.7), |pen| {
                    houses::shell(pen, hue, LILAC)
                })
            });
        }
        _ => {
            b.put(640.0, houses::oak);
            for (x, y, wide, high, colour) in [
                (150.0, 60.0, 210.0, 120.0, EMERALD),
                (1_130.0, 50.0, 220.0, 130.0, EMERALD),
                (430.0, 10.0, 210.0, 92.0, LEAF),
                (860.0, 6.0, 220.0, 96.0, LEAF),
                (650.0, -8.0, 170.0, 70.0, EMERALD),
            ] {
                b.put_at(vec2(x, y), 1.0, |pen, hue| {
                    houses::clump(pen, hue, Vec2::ZERO, p(wide, high), colour)
                });
            }
            for x in [300.0, 980.0] {
                b.put(x, |pen, hue| houses::acorn(pen, hue));
            }
            b.put(150.0, |pen, hue| {
                houses::toadstool(pen, hue, 96.0, 74.0, CORAL, TEAL)
            });
            b.put(1_146.0, |pen, hue| {
                houses::toadstool(pen, hue, 116.0, 86.0, GILT, WINE)
            });
        }
    }
    if number == 1 || number == 4 {
        for x in [200.0, 1_012.0, 1_052.0].into_iter().skip(number / 4) {
            b.put(x, |pen, hue| houses::peg(pen, hue));
        }
    }
    // Moss and stones along the foot of it all.
    let (one, two) = [
        (MOSS, STEEL),
        (MOSS, AMBER),
        (WINE, MOSS),
        (TEAL, ROSE),
        (EMERALD, PAPER),
        (MOSS, STEEL),
        (GILT, TEAL),
        (MOSS, CORAL),
    ][number];
    for k in 0..9 {
        let chance = |i: i64| hash(40 + number as u64, k * 3 + i);
        let radii = p(46.0 + 56.0 * chance(1), 16.0 + 12.0 * chance(2));
        b.put(150.0 * k as f32 + 60.0 * chance(0), |pen, hue| {
            mound(
                pen,
                hue,
                p(0.0, -2.0),
                radii,
                if k % 3 == 1 { two } else { one },
            );
        });
    }
}

impl Village {
    pub fn new(number: usize) -> Self {
        let sky = &SKIES[number];
        let mut builder = Builder {
            night: sky.night[3],
            village: Self {
                sky,
                things: Vec::new(),
                windows: Vec::new(),
                doors: Vec::new(),
            },
        };
        furnish(&mut builder, number);
        builder.village
    }

    pub fn all() -> Vec<Self> {
        (0..VILLAGES).map(Self::new).collect()
    }

    /// The deep colour that the village's sky ends in.
    pub fn dusk(&self) -> Color {
        self.sky.night[5]
    }

    pub fn draw(&self, ink: &mut Ink, glow: &Glow) {
        let Sky {
            middle,
            moon,
            ring,
            night,
            lit,
        } = self.sky;
        // Seconds since light came to a place.
        let reached = |place: Vec2| {
            let (from, age) = glow.since?;
            let since = age - from.distance(place) / SPREAD;
            (since >= 0.0).then_some(since)
        };
        let mut rings = [(0.0, WHITE); 6];
        for (k, band) in rings.iter_mut().enumerate() {
            let radius = if k == 5 {
                1_500.0
            } else {
                moon + ring * k as f32
            };
            // The sky is lit ring by ring, from the moon outwards.
            let share = glow.since.map_or(0.0, |(_, age)| {
                ((age - 0.1 - 0.12 * k as f32) / 0.16).clamp(0.0, 1.0)
            });
            *band = (radius, mix(night[k], lit[k], share));
        }
        ink.rect(-20.0, -20.0, WIDTH + 40.0, HEIGHT + 40.0, rings[5].1);
        ink.target(*middle, &rings);

        for (k, thing) in self.things.iter().enumerate() {
            let foot = thing.foot;
            let Some(since) = reached(foot - vec2(0.0, 120.0)) else {
                ink.print(&thing.dark);
                continue;
            };
            let jump = 0.16 * (-since * 5.0).exp() * (since * 19.0).sin();
            let settled = (since / JUMP).min(1.0);
            let beat = (glow.time / BEAT + 0.5 * (k % 2) as f32) * TAU / 2.0;
            let tall = 1.0 + jump + 0.02 * settled * beat.sin();
            let lean = 0.03 * settled * (beat * 0.5).sin();
            ink.print_by(&thing.lit, |at| {
                let up = at.y - foot.y;
                vec2(
                    foot.x + (at.x - foot.x) * (2.0 - tall) - up * lean,
                    foot.y + up * tall,
                )
            });
        }
        if glow.since.is_none() {
            self.watchers(ink, glow.time);
        }
    }

    /// Eyes at the dark windows, which come and go.
    fn watchers(&self, ink: &mut Ink, time: f32) {
        for (k, &at) in self.windows.iter().enumerate() {
            let turn = time / 3.4 + 0.37 * k as f32;
            let (shift, now) = (turn.floor() as i64, turn.fract());
            let blinks = (0.46..0.5).contains(&now);
            if hash(90 + k as u64, shift) < 0.45 || !(0.06..0.94).contains(&now) || blinks {
                continue;
            }
            let look = vec2(hash(91, shift + k as i64) - 0.5, 0.2) * 3.4;
            for x in [-5.6, 5.6] {
                let eye = at + vec2(x, 0.0);
                ink.ellipse(eye, vec2(4.6, 5.2), mix(self.sky.night[0], PAPER, 0.62));
                ink.ellipse(eye + look, vec2(2.3, 2.6), EYE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thing leaps and dances about its foot, so one that is far to the side of its foot, or
    /// very wide, slides along the ground.
    #[test]
    fn whatever_dances_has_its_foot_under_it() {
        for (number, village) in Village::all().iter().enumerate() {
            for (k, thing) in village.things.iter().enumerate() {
                let (low, high) = thing.lit.bounds();
                let (middle, half) = ((low.x + high.x) / 2.0, (high.x - low.x) / 2.0);
                assert!(
                    (thing.foot.x - middle).abs() < half + 60.0 && half < 500.0,
                    "{}, thing {k}: its foot is at {}, and it goes from {low} to {high}",
                    NAMES[number],
                    thing.foot
                );
            }
        }
    }
}
