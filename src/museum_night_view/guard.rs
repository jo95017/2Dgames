//! The night guard: small, round, and very keen, in a uniform that was made for somebody
//! else. The figure is 100 high with its cap, faces right, and stands at the origin.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::kit::{BRASS, Brush, CREAM, DARK, GOLD, P, SCARLET, WARM};
use crate::shared::ink::{Ink, fade, hex, mix};

const SKIN: Color = hex(0xe8a070);
const HAIR: Color = hex(0x5c2c48);
const BOOT: Color = hex(0x4c3488);
const PEAK: Color = hex(0x382468);

/// What the guard is up to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// On duty. It is hard to keep still.
    Stand,
    Walk,
    Climb,
    Jump,
    Fall,
    /// Down on the floor with the cap jammed on: by armour, and for this many seconds.
    Bonked(f32),
    /// Spun round by a goose.
    Spun(f32),
    /// Flat on the back, after a long fall.
    Flat(f32),
    /// Past bedtime.
    Asleep,
    Salute,
    Cheer,
}

#[derive(Debug, Clone, Copy)]
pub struct Guard {
    pub doing: Doing,
    pub time: f32,
    /// How far along a walk or a climb it is, in turns.
    pub stride: f32,
    /// How squashed by a landing, from 0 to 1, or stretched, below 0.
    pub squash: f32,
    /// Where the eyes turn, from -1 to 1 each way.
    pub look: Vec2,
    pub torch: bool,
    /// Whether the cap is still on.
    pub hat: bool,
}

impl Guard {
    pub fn new(doing: Doing, time: f32) -> Self {
        Self {
            doing,
            time,
            stride: 0.0,
            squash: 0.0,
            look: vec2(0.6, 0.0),
            torch: true,
            hat: true,
        }
    }

    /// Draws the guard with its feet here, facing right if `size.x` is more than nothing.
    pub fn draw(&self, ink: &mut Ink, at: Vec2, size: Vec2, edge: f32) {
        let turn = match self.doing {
            Doing::Spun(age) if age < 0.9 => (age * 22.0).cos(),
            _ => 1.0,
        };
        // Never quite edge on, or there would be nothing to see.
        let turn = if turn.abs() < 0.25 {
            0.25_f32.copysign(turn)
        } else {
            turn
        };
        let squash = vec2(1.0 + 0.24 * self.squash, 1.0 - 0.22 * self.squash);
        let mut brush = Brush::new(ink, at, size * squash * vec2(turn, 1.0));
        brush.edged(edge, |brush| match self.doing {
            Doing::Bonked(_) => self.seated(brush, true),
            Doing::Spun(age) if age >= 0.9 => self.seated(brush, false),
            Doing::Flat(_) => self.flat(brush),
            Doing::Climb => self.climbing(brush),
            _ => self.upright(brush),
        });
        match self.doing {
            Doing::Bonked(age) => self.stars(&mut brush, 88.0, age),
            Doing::Spun(age) if age >= 0.9 => self.stars(&mut brush, 98.0, age),
            Doing::Flat(age) => self.stars(&mut brush, 62.0, age),
            _ => {}
        }
    }

    /// Where the light comes out of the torch, from the feet.
    pub fn torch_at(&self) -> P {
        let (x, y) = self.hands().1;
        (x + 15.0, y + 2.0)
    }

    /// The far hand and the near one.
    fn hands(&self) -> (P, P) {
        let swing = (self.stride * TAU).sin();
        match self.doing {
            Doing::Walk => ((12.0 + 9.0 * swing, 32.0), (23.0 - 2.0 * swing, 37.0)),
            Doing::Jump => ((22.0, 72.0), (28.0, 46.0)),
            Doing::Fall => {
                let flap = 9.0 * (self.time * 26.0).sin();
                ((26.0, 70.0 + flap), (-24.0, 70.0 - flap))
            }
            Doing::Cheer => {
                let wave = 4.0 * (self.time * 9.0).sin();
                ((29.0, 84.0 + wave), (-28.0, 84.0 - wave))
            }
            Doing::Salute => ((31.0, 72.0), (-14.0, 24.0)),
            Doing::Asleep => ((14.0, 22.0), (-12.0, 22.0)),
            _ => ((10.0, 30.0), (24.0, 38.0)),
        }
    }

    fn upright(&self, brush: &mut Brush) {
        let time = self.time;
        let turn = self.stride * TAU;
        let (near, far): (P, P) = match self.doing {
            Doing::Walk => (
                (14.0 * turn.cos(), (10.0 * turn.sin()).max(0.0)),
                (-14.0 * turn.cos(), (-10.0 * turn.sin()).max(0.0)),
            ),
            Doing::Jump => ((-13.0, 9.0), (13.0, 14.0)),
            Doing::Fall => (
                (-10.0 + 5.0 * (time * 22.0).sin(), 5.0),
                (12.0 - 5.0 * (time * 22.0).sin(), 8.0),
            ),
            Doing::Cheer => ((-11.0, 0.0), (11.0, 0.0)),
            // Up on tiptoe now and then, to see better.
            _ => ((-9.0, 0.0), (9.0, 0.0)),
        };
        let up = match self.doing {
            Doing::Walk => 3.0 * (turn * 2.0).cos().abs(),
            Doing::Stand => 2.0 * ((time * 1.7).sin().max(0.6) - 0.6) * 2.5,
            Doing::Asleep => (time * 2.0).sin(),
            _ => 0.0,
        };
        let sway = match self.doing {
            Doing::Walk => -4.0 + 2.0 * turn.sin(),
            Doing::Jump => -3.0,
            _ => 0.0,
        };
        let (far_hand, near_hand) = self.hands();

        self.leg(brush, far, true);
        self.leg(brush, near, false);
        brush.turned((0.0, up), 0.0, |brush| {
            self.arm(brush, (11.0, 48.0), far_hand, true);
            self.coat(brush, sway);
            let nod = match self.doing {
                Doing::Asleep => -0.35 + 0.06 * (time * 2.0).sin(),
                Doing::Walk => 0.03 * (turn * 2.0).sin(),
                Doing::Stand => 0.05 * (time * 0.8).sin(),
                Doing::Jump => 0.12,
                Doing::Fall => -0.1,
                _ => 0.0,
            };
            brush.turned((1.0, 52.0), nod, |brush| self.head(brush));
            self.arm(brush, (-11.0, 48.0), near_hand, false);
        });
    }

    fn leg(&self, brush: &mut Brush, foot: P, far: bool) {
        let (x, y) = foot;
        let hip = (x * 0.35, 22.0);
        let cloth = if far { mix(PEAK, DARK, 0.4) } else { PEAK };
        brush.limb(hip, (x, y + 8.0), 7.0, 6.0, cloth);
        let boot = if far { mix(BOOT, DARK, 0.35) } else { BOOT };
        brush.form(
            &[
                (x - 8.0, y),
                (x - 8.0, y + 8.0),
                (x - 1.0, y + 11.0),
                (x + 8.0, y + 9.0),
                (x + 14.0, y + 4.0),
                (x + 13.0, y),
            ],
            boot,
        );
    }

    /// A sleeve that goes on well past the hand.
    fn arm(&self, brush: &mut Brush, shoulder: P, hand: P, far: bool) {
        let cloth = if far {
            mix(SCARLET, DARK, 0.35)
        } else {
            SCARLET
        };
        let (dx, dy) = (hand.0 - shoulder.0, hand.1 - shoulder.1);
        let long = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / long, dy / long);
        let busy = matches!(self.doing, Doing::Asleep | Doing::Cheer | Doing::Salute);
        if self.torch && !far && !busy {
            let (x, y) = hand;
            brush.block(
                &[
                    (x - 6.0, y - 2.5),
                    (x - 6.0, y + 5.5),
                    (x + 9.0, y + 5.5),
                    (x + 17.0, y + 9.0),
                    (x + 17.0, y - 6.0),
                    (x + 9.0, y - 2.5),
                ],
                BRASS,
            );
            brush.mark(
                &[
                    (x + 14.5, y + 8.0),
                    (x + 19.0, y + 7.0),
                    (x + 19.0, y - 4.0),
                    (x + 14.5, y - 5.0),
                ],
                hex(0xfffbd0),
            );
        }
        brush.oval((hand.0 + ux * 2.0, hand.1 + uy * 2.0), 5.0, 5.0, SKIN);
        let cuff = (hand.0 - ux * 3.0, hand.1 - uy * 3.0);
        brush.limb(shoulder, cuff, 7.5, 8.5, cloth);
        let (sx, sy) = (-uy * 8.6, ux * 8.6);
        let back = (cuff.0 - ux * 1.0, cuff.1 - uy * 1.0);
        let front = (cuff.0 + ux * 4.0, cuff.1 + uy * 4.0);
        brush.mark(
            &[
                (back.0 + sx, back.1 + sy),
                (front.0 + sx, front.1 + sy),
                (front.0 - sx, front.1 - sy),
                (back.0 - sx, back.1 - sy),
            ],
            if far { mix(GOLD, DARK, 0.3) } else { GOLD },
        );
    }

    fn coat(&self, brush: &mut Brush, sway: f32) {
        let billow = match self.doing {
            // It would make a parachute, if there were more of it.
            Doing::Fall => 9.0,
            Doing::Jump => 3.0,
            _ => 0.0,
        };
        let low = 14.0 + billow * 0.7 + if self.doing == Doing::Walk { 3.0 } else { 0.0 };
        brush.form(
            &[
                (-14.0, 54.0),
                (-20.0, 38.0),
                (-26.0 + sway - billow, low + 2.0),
                (-14.0 + sway, low - 3.0),
                (2.0 + sway, low - 4.0),
                (18.0 + sway, low - 3.0),
                (26.0 + sway * 0.6 + billow, low + 2.0),
                (20.0, 38.0),
                (15.0, 54.0),
                (0.0, 58.0),
            ],
            SCARLET,
        );
        brush.patch(
            &[
                (-25.0 + sway - billow, low + 2.0),
                (-12.0 + sway, low - 2.0),
                (3.0 + sway, low - 3.0),
                (18.0 + sway, low - 2.0),
                (25.0 + sway * 0.6 + billow, low + 2.0),
                (24.0 + sway * 0.6 + billow, low + 6.0),
                (3.0 + sway, low + 2.0),
                (-24.0 + sway - billow, low + 6.0),
            ],
            GOLD,
        );
        // The belt goes round nearly twice.
        brush.mark(
            &[(-21.0, 35.0), (22.0, 35.0), (22.5, 29.0), (-22.0, 29.0)],
            DARK,
        );
        brush.mark(
            &[(5.0, 37.0), (14.0, 37.0), (14.0, 27.0), (5.0, 27.0)],
            GOLD,
        );
        brush.mark(
            &[(7.5, 34.5), (11.5, 34.5), (11.5, 29.5), (7.5, 29.5)],
            DARK,
        );
        for (x, y) in [(5.0, 48.0), (14.0, 47.0), (5.0, 41.0), (14.0, 40.0)] {
            brush.dot((x, y), 2.0, 2.0, GOLD);
        }
        brush.mark(
            &[(-16.0, 53.0), (-7.0, 57.0), (-8.0, 52.0), (-17.0, 47.0)],
            GOLD,
        );
        brush.mark(
            &[(16.0, 53.0), (10.0, 56.0), (11.0, 51.0), (18.0, 48.0)],
            GOLD,
        );
    }

    /// The neck is at the origin.
    fn head(&self, brush: &mut Brush) {
        brush.oval((1.0, 13.0), 18.0, 16.0, SKIN);
        brush.oval((-15.0, 13.0), 4.5, 5.5, SKIN);
        brush.patch(
            &[
                (-16.0, 24.0),
                (-18.0, 14.0),
                (-12.0, 8.0),
                (-8.0, 16.0),
                (-6.0, 24.0),
            ],
            HAIR,
        );
        brush.dot((-2.0, 7.0), 4.2, 3.0, hex(0xf47870));
        self.face(brush);
        brush.oval((18.5, 11.0), 3.8, 3.2, mix(SKIN, SCARLET, 0.18));
        let hop = match self.doing {
            Doing::Fall => 9.0,
            Doing::Jump => 4.0,
            Doing::Cheer => 5.0 + 4.0 * (self.time * 9.0).sin(),
            _ => 0.0,
        };
        let slip = match self.doing {
            Doing::Stand => 0.07 * (self.time * 1.7).sin(),
            Doing::Asleep => -0.25,
            _ => 0.04 * (self.stride * TAU * 2.0).sin(),
        };
        if self.hat {
            brush.turned((0.0, 20.0 + hop), slip, cap);
        } else {
            brush.form(
                &[
                    (-18.0, 13.0),
                    (-21.0, 24.0),
                    (-12.0, 33.0),
                    (-3.0, 31.0),
                    (4.0, 37.0),
                    (9.0, 30.0),
                    (18.0, 29.0),
                    (17.0, 21.0),
                    (4.0, 24.0),
                    (-8.0, 21.0),
                ],
                HAIR,
            );
        }
    }

    fn face(&self, brush: &mut Brush) {
        let time = self.time;
        let blinks = (time + 0.8) % 3.4 < 0.12;
        match self.doing {
            Doing::Asleep | Doing::Cheer => {
                let bow = if self.doing == Doing::Cheer {
                    4.4
                } else {
                    -3.0
                };
                for x in [6.0, 15.0] {
                    let near = 14.0 + bow * 0.75;
                    brush.line(
                        &[
                            (x - 3.8, 14.0),
                            (x - 2.0, near),
                            (x, 14.0 + bow),
                            (x + 2.0, near),
                            (x + 3.8, 14.0),
                        ],
                        2.0,
                        2.0,
                        DARK,
                    );
                }
            }
            _ if blinks => {
                for x in [6.0, 15.0] {
                    brush.line(&[(x - 3.6, 13.0), (x + 3.6, 13.0)], 2.0, 2.0, DARK);
                }
            }
            _ => {
                let wide = if self.doing == Doing::Fall { 1.2 } else { 1.0 };
                for (x, size) in [(5.5, 4.6), (14.5, 4.2)] {
                    brush.dot((x, 14.0), size * wide, 5.8 * wide, CREAM);
                    let look = self.look * vec2(1.6, 1.8);
                    brush.dot((x + look.x, 13.8 + look.y), 2.4, 3.1, DARK);
                    brush.dot((x + look.x - 0.8, 15.2 + look.y), 0.9, 0.9, CREAM);
                }
            }
        }
        match self.doing {
            Doing::Fall => brush.dot((11.0, 2.5), 3.4, 4.0, hex(0x6c1038)),
            Doing::Cheer => {
                brush.patch(
                    &[(4.0, 5.0), (17.0, 5.5), (14.0, -0.5), (8.0, -0.5)],
                    hex(0x6c1038),
                );
                brush.mark(&[(5.0, 5.0), (16.0, 5.3), (15.0, 3.2), (6.0, 3.0)], CREAM);
            }
            // The mouth of somebody who takes the job seriously.
            _ => brush.line(&[(8.0, 3.0), (12.0, 4.4), (16.0, 3.6)], 1.8, 1.8, DARK),
        }
    }

    fn climbing(&self, brush: &mut Brush) {
        let turn = (self.stride * TAU).sin();
        for (side, up) in [(1.0, turn), (-1.0, -turn)] {
            let (x, y) = (8.0 * side, 6.0 + 7.0 * up.max(-0.3));
            brush.limb((x * 0.6, 24.0), (x, y + 7.0), 7.0, 6.0, PEAK);
            brush.oval((x, y + 3.0), 7.0, 6.0, BOOT);
        }
        let sway = 1.5 * turn;
        for (side, up) in [(1.0, -turn), (-1.0, turn)] {
            let hand = (16.0 * side + sway, 68.0 + 11.0 * up);
            self.arm(brush, (13.0 * side + sway, 48.0), hand, true);
        }
        // From behind there is no face, only a great deal of coat.
        brush.turned((sway, 0.0), 0.0, |brush| {
            brush.form(
                &[
                    (-15.0, 54.0),
                    (-20.0, 36.0),
                    (-24.0, 15.0),
                    (0.0, 9.0),
                    (24.0, 15.0),
                    (20.0, 36.0),
                    (15.0, 54.0),
                    (0.0, 58.0),
                ],
                SCARLET,
            );
            brush.patch(
                &[
                    (-23.5, 15.0),
                    (0.0, 10.0),
                    (23.5, 15.0),
                    (23.0, 19.0),
                    (0.0, 14.5),
                    (-23.0, 19.0),
                ],
                GOLD,
            );
            brush.mark(
                &[(-20.0, 35.0), (20.0, 35.0), (21.0, 29.0), (-21.0, 29.0)],
                DARK,
            );
            brush.line(
                &[(0.0, 28.0), (0.0, 13.0)],
                1.8,
                1.8,
                mix(SCARLET, DARK, 0.5),
            );
            for x in [-5.0, 5.0] {
                brush.dot((x, 40.0), 2.0, 2.0, GOLD);
            }
            brush.oval((0.0, 65.0), 17.0, 15.0, HAIR);
            for x in [-16.0, 16.0] {
                brush.oval((x, 64.0), 4.0, 5.0, SKIN);
            }
            brush.turned((0.0, 72.0), 0.05 * turn, |brush| {
                crown(brush);
                brush.mark(
                    &[(-21.0, 8.0), (21.0, 8.0), (20.5, 1.0), (-20.5, 1.0)],
                    GOLD,
                );
            });
        });
    }

    /// Sitting on the floor, with both boots out in front.
    fn seated(&self, brush: &mut Brush, jammed: bool) {
        let time = self.time;
        for (y, far) in [(9.0, true), (5.0, false)] {
            let cloth = if far { mix(PEAK, DARK, 0.4) } else { PEAK };
            brush.limb((6.0, y), (28.0, y - 1.0), 7.0, 6.0, cloth);
            let twitch = 1.6 * (time * 7.0 + y).sin();
            brush.form(
                &[
                    (28.0, y - 7.0),
                    (30.0 + twitch, y + 12.0),
                    (38.0 + twitch, y + 13.0),
                    (39.0, y + 2.0),
                    (37.0, y - 7.0),
                ],
                if far { mix(BOOT, DARK, 0.3) } else { BOOT },
            );
        }
        brush.turned((-4.0, -13.0), 0.08, |brush| {
            self.arm(brush, (13.0, 48.0), (30.0, 22.0), true);
            self.coat(brush, 0.0);
            let loll = 0.12 * (time * 3.0).sin();
            brush.turned((0.0, 52.0), loll, |brush| {
                brush.oval((1.0, 13.0), 18.0, 16.0, SKIN);
                if jammed {
                    // Down over the eyes. All that is left is a mouth.
                    brush.line(
                        &[(4.0, 2.5), (9.0, 5.0), (13.0, 2.0), (17.0, 4.5)],
                        2.0,
                        2.0,
                        DARK,
                    );
                    brush.turned((1.0, 9.0), 0.06, cap);
                } else {
                    for x in [6.0, 15.0] {
                        brush.dot((x, 14.0), 5.0, 6.0, CREAM);
                        let way = Vec2::from_angle(time * 9.0) * 2.0;
                        brush.dot((x + way.x, 14.0 + way.y), 2.2, 2.2, DARK);
                    }
                    brush.dot((11.0, 3.0), 3.0, 2.4, hex(0x6c1038));
                    brush.turned((-2.0, 29.0), 0.2, cap);
                    // A souvenir.
                    brush.turned((-14.0, 34.0), 0.5, feather);
                }
            });
            self.arm(brush, (-12.0, 48.0), (-20.0, 18.0), false);
        });
    }

    /// On the back, with both boots in the air.
    fn flat(&self, brush: &mut Brush) {
        let kick = 5.0 * (self.time * 8.0).sin();
        for (x, far) in [(20.0 + kick, true), (10.0 - kick, false)] {
            let cloth = if far { mix(PEAK, DARK, 0.4) } else { PEAK };
            brush.limb((10.0, 13.0), (x, 36.0), 7.0, 6.0, cloth);
            brush.form(
                &[
                    (x - 7.0, 36.0),
                    (x - 7.0, 46.0),
                    (x + 2.0, 53.0),
                    (x + 9.0, 50.0),
                    (x + 8.0, 36.0),
                ],
                if far { mix(BOOT, DARK, 0.3) } else { BOOT },
            );
        }
        brush.within((22.0, 25.0), PI / 2.0, Vec2::ONE, |brush| {
            brush.turned((0.0, -6.0), 0.0, |brush| {
                self.coat(brush, 0.0);
                brush.turned((0.0, 52.0), 0.0, |brush| {
                    brush.oval((1.0, 13.0), 18.0, 16.0, SKIN);
                    for x in [6.0, 15.0] {
                        brush.line(&[(x - 3.0, 17.0), (x + 3.0, 11.0)], 2.2, 2.2, DARK);
                        brush.line(&[(x - 3.0, 11.0), (x + 3.0, 17.0)], 2.2, 2.2, DARK);
                    }
                    brush.dot((11.0, 3.0), 3.0, 2.4, hex(0x6c1038));
                });
            });
        });
        self.arm(brush, (-20.0, 16.0), (-30.0, 4.0), false);
        // The cap has been left behind, and arrives now.
        let Doing::Flat(age) = self.doing else {
            return;
        };
        let drop = (1.0 - age / 0.5).max(0.0);
        brush.turned((-46.0, 26.0 + 130.0 * drop * drop), 0.5 + 5.0 * drop, cap);
    }

    /// Stars go round, as they must.
    fn stars(&self, brush: &mut Brush, y: f32, age: f32) {
        if age < 0.12 {
            return;
        }
        for k in 0..5 {
            let turn = age * 5.0 + k as f32 / 5.0 * TAU;
            let (x, dy) = (30.0 * turn.cos(), 7.0 * turn.sin());
            let size = 6.5 - 2.0 * turn.sin();
            star(brush, (x, y + dy), size, GOLD);
        }
    }
}

pub fn star(brush: &mut Brush, at: P, size: f32, colour: Color) {
    let points: Vec<P> = (0..8)
        .map(|k| {
            let way = Vec2::from_angle(k as f32 / 8.0 * TAU);
            let reach = if k % 2 == 0 { size } else { size * 0.36 };
            (at.0 + way.x * reach, at.1 + way.y * reach)
        })
        .collect();
    brush.mark(&points, colour);
}

pub fn feather(brush: &mut Brush) {
    brush.form(
        &[
            (0.0, -12.0),
            (-5.0, 0.0),
            (-3.0, 11.0),
            (2.0, 16.0),
            (5.0, 4.0),
            (3.0, -6.0),
        ],
        CREAM,
    );
}

fn crown(brush: &mut Brush) {
    brush.form(
        &[
            (-20.0, 3.0),
            (-31.0, 15.0),
            (-25.0, 27.0),
            (2.0, 32.0),
            (28.0, 26.0),
            (31.0, 14.0),
            (20.0, 3.0),
        ],
        SCARLET,
    );
}

/// Several sizes too large, and worn with pride. The origin is the middle of its band.
pub fn cap(brush: &mut Brush) {
    crown(brush);
    brush.mark(
        &[
            (-21.0, 9.0),
            (-10.0, 6.5),
            (6.0, 5.5),
            (22.0, 8.0),
            (20.5, 1.0),
            (6.0, -2.0),
            (-10.0, -1.0),
            (-20.5, 2.0),
        ],
        GOLD,
    );
    // The badge.
    brush.form(
        &[
            (4.0, 12.0),
            (3.0, 21.0),
            (10.0, 25.0),
            (17.0, 21.0),
            (16.0, 12.0),
            (10.0, 8.0),
        ],
        GOLD,
    );
    brush.dot((10.0, 16.5), 3.0, 3.6, SCARLET);
    brush.form(
        &[
            (-3.0, -1.0),
            (8.0, 2.0),
            (22.0, 3.0),
            (37.0, -5.0),
            (33.0, -8.5),
            (16.0, -5.0),
        ],
        PEAK,
    );
}

/// The beam of the torch. It lights up what is in it, and hides nothing that is not.
pub fn beam(ink: &mut Ink, from: Vec2, way: Vec2, long: f32) {
    let side = way.perp();
    for (reach, wide, strength) in [(1.0, 0.30, 0.13), (0.86, 0.2, 0.13), (0.66, 0.11, 0.16)] {
        let (far, half) = (from + way * long * reach, side * long * reach * wide);
        ink.convex(
            &[
                from + side * 3.0,
                far + half,
                far + half * 0.5 + way * long * 0.05,
                far - half * 0.5 + way * long * 0.05,
                far - half,
                from - side * 3.0,
            ],
            fade(WARM, strength),
        );
    }
}
