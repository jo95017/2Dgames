//! The player: a child in striped pyjamas, dinosaur slippers and a head torch, who was meant
//! to be asleep.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DARK, GOLD, P};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::model::joint;

const PYJAMA: Color = hex(0xff7a1f);
const STRIPE: Color = hex(0xffe08a);
const SLIPPER: Color = hex(0x3ccf4e);
const SKIN: Color = hex(0xb06a3c);
const HAIR: Color = hex(0x4a2038);
const MOUTH: Color = hex(0x7a1838);

/// How tall the drawing is.
const TALL: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// For how long.
    Waiting(f32),
    /// How far through a pair of steps, in turns.
    Walking(f32),
    Climbing(f32),
    Rising,
    Falling,
    /// Dizzy, for how long.
    Bumped(f32),
    Cheering,
    /// Looking up at something wonderful.
    Gazing,
}

#[derive(Debug, Clone, Copy)]
pub struct Kid {
    pub doing: Doing,
    pub facing: f32,
    pub time: f32,
    /// From 0 to 1 just after a landing: knees bent.
    pub squash: f32,
    /// Leaves off the slippers, which are somewhere else.
    pub barefoot: bool,
    /// How far over the whole child is turned, and how much wider and taller than usual.
    pub spin: f32,
    pub stretch: Vec2,
}

struct Pose {
    /// Where the feet are, and how much each is tipped up.
    feet: [(P, f32); 2],
    hands: [P; 2],
    /// How far the hips are up, and the lean of all above them.
    hips: f32,
    lean: f32,
    head: f32,
}

impl Kid {
    pub fn new(doing: Doing, facing: f32, time: f32) -> Self {
        Self {
            doing,
            facing,
            time,
            squash: 0.0,
            barefoot: false,
            spin: 0.0,
            stretch: Vec2::ONE,
        }
    }

    fn pose(&self) -> Pose {
        let time = self.time;
        let mut pose = Pose {
            feet: [((-7.0, 0.0), 0.0), ((8.0, 0.0), 0.0)],
            hands: [(-19.0, 30.0), (19.0, 30.0)],
            hips: 28.0,
            lean: 0.0,
            head: 0.0,
        };
        match self.doing {
            Doing::Waiting(age) => {
                let breath = (time * 2.6).sin();
                pose.hips += 0.6 * breath;
                match (age * 0.4) as i32 % 5 {
                    // Taps a slipper, scratches, yawns, and hops from foot to foot.
                    1 => pose.feet[1].1 = 0.5 * (time * 14.0).sin().max(0.0),
                    2 => pose.hands[1] = (17.0, 82.0 + 3.0 * (time * 18.0).sin()),
                    3 => {
                        pose.hands = [(-36.0, 78.0), (36.0, 78.0)];
                        pose.head = 0.16;
                    }
                    4 => {
                        let hop = (time * 9.0).sin();
                        pose.feet[0].0.1 = 7.0 * hop.max(0.0);
                        pose.feet[1].0.1 = 7.0 * (-hop).max(0.0);
                        pose.lean = 0.1 * hop;
                    }
                    _ => {}
                }
            }
            Doing::Walking(turn) => {
                let step = |turn: f32| {
                    let angle = turn * TAU;
                    let lift = angle.sin().max(0.0);
                    ((17.0 * -angle.cos(), 11.0 * lift), 0.7 * lift - 0.2)
                };
                pose.feet = [step(turn), step(turn + 0.5)];
                let swing = (turn * TAU).cos() * 17.0;
                pose.hands = [(-swing - 4.0, 35.0), (swing + 6.0, 35.0)];
                pose.hips += 3.0 * (turn * TAU * 2.0).sin();
                pose.lean = -0.12;
                pose.head = 0.05 * (turn * TAU * 2.0).cos();
            }
            Doing::Climbing(turn) => {
                let swing = (turn * TAU).sin();
                pose.feet = [
                    ((-10.0, 9.0 + 9.0 * swing), 0.0),
                    ((10.0, 9.0 - 9.0 * swing), 0.0),
                ];
                pose.hands = [(-14.0, 74.0 - 13.0 * swing), (14.0, 74.0 + 13.0 * swing)];
                pose.lean = 0.05 * swing;
                pose.hips = 31.0;
            }
            Doing::Rising => {
                pose.feet = [((-14.0, 7.0), -0.7), ((13.0, 14.0), 0.1)];
                pose.hands = [(-22.0, 42.0), (23.0, 88.0)];
                pose.hips = 34.0;
                pose.lean = -0.08;
                pose.head = 0.12;
            }
            Doing::Falling => {
                let flap = 9.0 * (time * 26.0).sin();
                pose.feet = [((-15.0, 10.0), 0.5), ((15.0, 5.0), 0.6)];
                pose.hands = [(-31.0, 74.0 + flap), (31.0, 74.0 - flap)];
                pose.hips = 34.0;
                pose.head = -0.1;
            }
            Doing::Bumped(_) => {
                pose.feet = [((-14.0, 5.0), 0.8), ((16.0, 8.0), 1.0)];
                pose.hands = [(-30.0, 62.0), (30.0, 58.0)];
                pose.head = 0.2 * (time * 9.0).sin();
            }
            Doing::Cheering => {
                let hop = (time * 8.0).sin().abs();
                pose.feet = [
                    ((-9.0, 10.0 * hop), 0.2 * hop),
                    ((10.0, 10.0 * hop), 0.2 * hop),
                ];
                pose.hips += 10.0 * hop;
                let wave = 5.0 * (time * 16.0).sin();
                pose.hands = [
                    (-38.0, 78.0 + 10.0 * hop + wave),
                    (38.0, 78.0 + 10.0 * hop - wave),
                ];
            }
            Doing::Gazing => {
                pose.hands = [(-13.0, 33.0), (17.0, 60.0 + (time * 3.0).sin())];
                pose.head = 0.22;
                pose.lean = 0.05;
            }
        }
        pose.hips -= 9.0 * self.squash;
        pose
    }

    /// `at` is the middle of the feet. In play there is a pale line all round, so that nobody
    /// has to look for the player.
    pub fn draw(&self, ink: &mut Ink, at: Vec2, tall: f32, bold: bool) {
        let scale = tall / TALL;
        let wide = (tall / 90.0).max(1.0);
        let edges = [(2.6 * wide, CREAM), (1.3 * wide, DARK)];
        // Turned about the middle, and stretched from the feet.
        let middle = vec2(0.0, -0.42 * tall * self.stretch.y);
        let turned = Vec2::from_angle(-self.spin * self.facing).rotate(-middle);
        let mut brush = Brush::new(ink, at + middle + turned, scale)
            .facing(self.facing)
            .turned(self.spin);
        brush.place.scale *= self.stretch;
        if bold {
            brush.outlined(&edges, |b| self.figure(b));
        } else {
            brush.outlined(&[(1.6, DARK)], |b| self.figure(b));
        }
    }

    fn figure(&self, b: &mut Brush) {
        let pose = self.pose();
        let back = matches!(self.doing, Doing::Climbing(_));
        let hips = (0.0, pose.hips);
        let far = mix(PYJAMA, DARK, 0.26);
        let leg = |b: &mut Brush, k: usize, colour: Color| {
            let ((x, y), tip) = pose.feet[k];
            let hip = (if k == 0 { -5.0 } else { 5.0 }, hips.1);
            let ankle = (x - 1.0, y + 8.0);
            let knee = joint(vec2(hip.0, hip.1), vec2(ankle.0, ankle.1), 12.0, 12.0, 1.0);
            b.limb(hip, (knee.x, knee.y), 7.5, 6.6, colour);
            b.limb((knee.x, knee.y), ankle, 6.6, 6.0, colour);
            if !self.barefoot {
                slipper(b, (x, y), tip, back);
            } else {
                b.limb((x - 2.0, y + 4.0), (x + 7.0, y + 3.0), 4.4, 3.8, SKIN);
            }
        };
        leg(b, 0, far);
        b.within((0.0, hips.1), pose.lean, (1.0, 1.0), |b| {
            if !back {
                self.arm(b, &pose, 0, far);
            }
        });
        leg(b, 1, PYJAMA);
        b.within((0.0, hips.1), pose.lean, (1.0, 1.0), |b| {
            b.coat(
                &[
                    (-13.0, -4.0),
                    (-14.0, 10.0),
                    (-10.0, 27.0),
                    (0.0, 31.0),
                    (10.0, 27.0),
                    (14.0, 10.0),
                    (13.0, -4.0),
                    (0.0, -6.0),
                ],
                PYJAMA,
            );
            for y in [2.0, 11.0, 20.0] {
                let wide = 12.0 - 0.1 * y;
                b.line(&[(-wide, y), (0.0, y - 1.6), (wide, y)], 3.4, STRIPE);
            }
            if !back {
                b.mark(&[(-6.0, 29.0), (3.0, 20.0), (9.0, 28.0)], CREAM);
            }
            b.within((0.0, 39.0), pose.head, (1.0, 1.0), |b| self.head(b, back));
            if back {
                self.arm(b, &pose, 0, PYJAMA);
            }
            self.arm(b, &pose, 1, PYJAMA);
        });
    }

    fn arm(&self, b: &mut Brush, pose: &Pose, k: usize, colour: Color) {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let shoulder = vec2(8.0 * side, 23.0);
        let hand = vec2(pose.hands[k].0, pose.hands[k].1 - pose.hips);
        let reach = (hand - shoulder).clamp_length_max(33.0);
        let hand = shoulder + reach;
        let elbow = joint(shoulder, hand, 17.0, 17.0, -side);
        b.limb(
            (shoulder.x, shoulder.y),
            (elbow.x, elbow.y),
            6.4,
            5.6,
            colour,
        );
        let cuff = elbow.lerp(hand, 0.8);
        b.limb((elbow.x, elbow.y), (cuff.x, cuff.y), 5.6, 5.4, colour);
        b.ball((hand.x, hand.y), 5.2, 5.2, SKIN);
    }

    fn head(&self, b: &mut Brush, back: bool) {
        // Hair that has been slept on.
        b.ball((-17.0, 14.0), 9.0, 9.0, HAIR);
        b.ball((-13.0, 2.0), 7.0, 8.0, HAIR);
        b.coat(
            &[
                (-20.0, 4.0),
                (-19.0, 20.0),
                (-8.0, 31.0),
                (6.0, 32.0),
                (18.0, 24.0),
                (20.0, 12.0),
                (12.0, 2.0),
                (-8.0, -4.0),
            ],
            HAIR,
        );
        b.block(
            &[
                (-6.0, 28.0),
                (-9.0, 40.0),
                (0.0, 33.0),
                (6.0, 41.0),
                (8.0, 28.0),
            ],
            HAIR,
        );
        if back {
            b.line(
                &[(-20.0, 17.0), (0.0, 15.0), (20.0, 17.0)],
                4.4,
                hex(0x18b8c8),
            );
            return;
        }
        b.ball((-10.0, 8.0), 4.4, 5.0, SKIN);
        b.coat(
            &[
                (-9.0, 18.0),
                (6.0, 21.0),
                (18.0, 17.0),
                (20.5, 7.0),
                (15.0, -5.0),
                (4.0, -9.0),
                (-6.0, -4.0),
                (-10.0, 6.0),
            ],
            SKIN,
        );
        self.face(b);
        b.block(
            &[
                (-20.0, 17.0),
                (-20.0, 22.0),
                (8.0, 25.0),
                (18.0, 22.0),
                (18.0, 17.0),
                (6.0, 20.0),
            ],
            hex(0x18b8c8),
        );
        // The head torch.
        b.block(
            &[(7.0, 16.0), (7.0, 28.0), (17.0, 28.0), (17.0, 16.0)],
            hex(0x4a5a8c),
        );
        b.coat(
            &[(15.0, 15.0), (14.0, 29.0), (22.0, 28.0), (23.0, 16.0)],
            GOLD,
        );
        b.dot((20.0, 22.0), 3.4, 5.0, CREAM);
    }

    fn face(&self, b: &mut Brush) {
        let (near, far): (P, P) = ((4.0, 7.0), (15.0, 7.0));
        let time = self.time;
        let blink = (time + 0.7) % 3.1 < 0.12;
        match self.doing {
            Doing::Bumped(_) => {
                // Eyes that go round.
                for (k, at) in [near, far].into_iter().enumerate() {
                    b.dot(at, 5.0, 5.6, CREAM);
                    let angle = time * 12.0 + k as f32 * PI;
                    b.dot(
                        (at.0 + 2.4 * angle.cos(), at.1 + 2.4 * angle.sin()),
                        2.0,
                        2.0,
                        DARK,
                    );
                }
                b.dot((10.0, -3.0), 3.4, 2.8, MOUTH);
            }
            Doing::Cheering => {
                for (x, y) in [near, far] {
                    b.line(
                        &[(x - 3.8, y - 1.0), (x, y + 3.0), (x + 3.8, y - 1.0)],
                        2.2,
                        DARK,
                    );
                }
                b.mark(&[(3.0, 0.0), (17.0, 0.0), (14.0, -5.0), (7.0, -5.6)], MOUTH);
                b.mark(&[(3.0, 0.0), (17.0, 0.0), (16.0, -1.8), (4.4, -1.8)], CREAM);
            }
            _ if blink => {
                for (x, y) in [near, far] {
                    b.line(&[(x - 3.6, y), (x + 3.6, y)], 2.0, DARK);
                }
                b.line(&[(6.0, -2.0), (10.0, -4.0), (15.0, -1.6)], 1.8, MOUTH);
            }
            _ => {
                let wide = match self.doing {
                    Doing::Falling | Doing::Gazing => 1.2,
                    _ => 1.0,
                };
                let up = match self.doing {
                    Doing::Falling => -1.6,
                    Doing::Gazing | Doing::Rising => 1.8,
                    _ => 0.0,
                };
                for (x, y) in [near, far] {
                    b.dot((x, y), 4.4 * wide, 5.4 * wide, CREAM);
                    b.dot((x + 1.4, y + up), 2.6, 3.3, DARK);
                    b.dot((x + 0.6, y + up + 1.4), 1.0, 1.1, CREAM);
                }
                let yawns =
                    matches!(self.doing, Doing::Waiting(age) if (age * 0.4) as i32 % 5 == 3);
                match self.doing {
                    Doing::Falling => b.dot((10.0, -3.4), 3.6, 3.2, MOUTH),
                    _ if yawns => b.dot((10.0, -3.0), 4.4, 4.2, MOUTH),
                    Doing::Gazing | Doing::Rising => {
                        b.mark(
                            &[(5.0, -1.0), (16.0, -0.6), (13.0, -5.4), (7.0, -5.0)],
                            MOUTH,
                        );
                    }
                    _ => b.line(&[(5.0, -1.6), (10.0, -4.0), (15.6, -1.0)], 1.9, MOUTH),
                }
            }
        }
    }
}

/// A slipper in the shape of a small dinosaur, with its mouth open at the toe. `tip` is how
/// far the toe is up.
pub fn slipper(b: &mut Brush, at: P, tip: f32, back: bool) {
    b.within(at, tip, (1.0, 1.0), |b| {
        if back {
            b.coat(
                &[
                    (-8.0, 0.0),
                    (-8.0, 9.0),
                    (0.0, 12.0),
                    (8.0, 9.0),
                    (8.0, 0.0),
                ],
                SLIPPER,
            );
            return;
        }
        for x in [-8.0, -2.0] {
            b.block(
                &[(x - 3.0, 9.0), (x - 1.0, 16.0), (x + 3.0, 9.0)],
                hex(0xff4d8d),
            );
        }
        b.coat(
            &[
                (-10.0, 0.0),
                (-11.0, 8.0),
                (-3.0, 12.0),
                (7.0, 12.0),
                (17.0, 9.0),
                (20.0, 4.0),
                (18.0, 0.0),
            ],
            SLIPPER,
        );
        b.mark(&[(7.0, 4.6), (20.0, 5.4), (18.6, 1.0), (9.0, 1.6)], MOUTH);
        for x in [10.0, 13.4, 16.8] {
            b.mark(&[(x - 1.7, 5.4), (x + 1.7, 5.4), (x, 2.0)], CREAM);
        }
        b.ball((7.0, 12.0), 3.6, 3.8, SLIPPER);
        b.dot((7.6, 12.6), 2.6, 2.8, CREAM);
        b.dot((8.6, 12.6), 1.3, 1.6, DARK);
    });
}

/// The light of the head torch, in two hard-edged cones.
pub fn beam(ink: &mut Ink, at: Vec2, tall: f32, facing: f32, long: f32) {
    let scale = tall / TALL;
    let lamp = at + vec2(22.0 * facing, -91.0) * scale;
    for (reach, open, paint) in [(1.0, 0.27, 0.10), (0.72, 0.19, 0.13)] {
        let far = vec2(long * reach * facing, long * reach * 0.16);
        let side = vec2(0.0, long * open);
        ink.convex(
            &[
                lamp - vec2(0.0, 4.0 * scale),
                lamp + far - side,
                lamp + far * 1.08,
                lamp + far + side,
                lamp + vec2(0.0, 4.0 * scale),
            ],
            fade(hex(0xfff0a0), paint),
        );
    }
}
