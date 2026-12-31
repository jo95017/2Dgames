//! Bonny, the smallest exhibit: a young dinosaur's skeleton who walks upright, with a large
//! skull, bright eyes, a flower, a scarf and a lantern. She comes to bits when she is bumped,
//! and does not mind much.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::figure::{Figure, P, Rim, arc};
use super::paint::{GOLD, INK, PINK, TEAL, VIOLET};
use crate::shared::ink::{Ink, Place, fade, hex, mix};
use crate::shared::model::joint;

/// Paler and greener than any bone that is to be found.
const BONE: Color = hex(0xdcfff2);
const FLAME: Color = hex(0xffb83c);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// For so many seconds.
    Waiting(f32),
    /// How far round the walk she is, in radians.
    Walking(f32),
    Climbing(f32),
    /// Up is less than nothing.
    Jumping(f32),
    Falling,
    /// Both arms up.
    Cheering,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Bright,
    Glad,
    Shock,
    Dizzy,
}

/// From the ground to the top of her head, at a size of 1. She is a metre tall.
pub const TALL: f32 = 54.0;

#[derive(Debug, Clone, Copy)]
pub struct Bonny {
    pub doing: Doing,
    pub mood: Mood,
    /// -1 for left, or 1 for right.
    pub facing: f32,
    /// What she looks at, in the picture.
    pub looks: Vec2,
    pub time: f32,
    /// 1, or less for a moment after she lands.
    pub squash: f32,
    /// Whether her lantern lights whatever is behind her.
    pub lit: bool,
}

/// The line round her, which nothing else has.
fn rim(size: f32) -> Rim {
    let wide = size.sqrt();
    Rim {
        dark: 2.3 * wide,
        glow: 2.0 * wide,
        colour: TEAL,
    }
}

/// Seconds of waiting before she takes her head off to look at it, and how often.
const HEAD_OFF: f32 = 5.0;
const EVERY: f32 = 11.0;

impl Bonny {
    /// Draws her with her feet at `at`. She is about 48 units high at a size of 1.
    pub fn draw(&self, ink: &mut Ink, at: Vec2, size: f32) {
        let place =
            Place::new(at).scaled(size * self.facing * (2.0 - self.squash), size * self.squash);
        let mut f = Figure::placed(place);
        let t = self.time;
        let far = mix(BONE, VIOLET, 0.5);

        let mut hip = vec2(-2.0, 15.0);
        let mut feet = [vec2(3.0, 0.0), vec2(-4.0, 0.0)];
        // The far hand, then the near one, with the lantern.
        let mut hands = [vec2(9.0, 17.0), vec2(13.0, 20.0)];
        let (mut nod, mut lift, mut spin) = (0.0, 0.0, 0.0);
        let mut swing = 0.12 * (t * 2.4).sin();
        match self.doing {
            Doing::Waiting(age) => {
                hip.y += 0.5 * (t * 2.6).sin();
                nod = 0.04 * (t * 1.7).sin();
                let turn = age % EVERY;
                if turn > 2.0 && turn < HEAD_OFF {
                    // She taps a foot.
                    feet[0].y = 2.6 * (t * 11.0).sin().max(0.0);
                } else if turn > HEAD_OFF && turn < HEAD_OFF + 2.0 {
                    // Off comes her head, once round, and on again.
                    let part = (turn - HEAD_OFF) / 2.0;
                    lift = 9.0 * (part * PI).sin().sqrt();
                    let whirl = ((part - 0.25) / 0.5).clamp(0.0, 1.0);
                    spin = whirl * whirl * (3.0 - 2.0 * whirl) * TAU;
                    let up = 27.0 + lift;
                    hands = [vec2(14.0, up), vec2(-8.0, up)];
                }
            }
            Doing::Walking(round) => {
                feet = [0.0, PI].map(|half| {
                    let (sin, cos) = (round + half).sin_cos();
                    vec2(8.0 * cos, 5.5 * sin.max(0.0))
                });
                hip.y += 1.3 * (round * 2.0).sin();
                nod = 0.07 * (round * 2.0).cos();
                hands[0] = vec2(6.0 - 7.0 * round.cos(), 18.0);
                hands[1].y += 1.4 * (round * 2.0).cos();
                swing = 0.25 * round.sin();
            }
            Doing::Climbing(round) => {
                let up = round.sin();
                hip = vec2(0.0, 16.0);
                feet = [vec2(6.0, 4.0 - 4.0 * up), vec2(-6.0, 4.0 + 4.0 * up)];
                hands = [vec2(16.0, 33.0 + 5.0 * up), vec2(-12.0, 33.0 - 5.0 * up)];
                nod = 0.08 * up;
                swing = 0.3 * up;
            }
            Doing::Jumping(speed) => {
                let rise = (-speed / 540.0).clamp(-1.0, 1.0);
                feet = [vec2(8.0, 5.0 - 3.0 * rise), vec2(-9.0, 1.0 - 3.0 * rise)];
                hands = [vec2(12.0, 27.0 + 7.0 * rise), vec2(14.0, 24.0)];
                nod = 0.12 * rise;
                swing = -0.5 * rise;
            }
            Doing::Falling => {
                let flap = (t * 24.0).sin();
                feet = [vec2(8.0, 2.0 + 3.0 * flap), vec2(-7.0, 2.0 - 3.0 * flap)];
                hands = [vec2(12.0, 36.0 + 4.0 * flap), vec2(-9.0, 36.0 - 4.0 * flap)];
                swing = 0.7;
            }
            Doing::Cheering => {
                let hop = (t * 9.0).sin().abs();
                hip.y += 2.0 * hop;
                feet = [vec2(5.0, 3.0 * hop), vec2(-6.0, 3.0 * hop)];
                hands = [vec2(13.0, 38.0 + 3.0 * hop), vec2(-9.0, 38.0 + 3.0 * hop)];
                nod = 0.09 * (t * 9.0).sin();
                swing = 0.5 * (t * 14.0).sin();
            }
        }

        let chest = hip + vec2(3.0, 9.0);
        let neck = chest + vec2(1.0, 6.0);
        let climbs = matches!(self.doing, Doing::Climbing(_));
        // On a ladder she needs both hands, and it hangs from her hip.
        let carries = if climbs {
            hip + vec2(5.0, 2.0)
        } else {
            hands[1]
        };
        if self.lit {
            self.halo(ink, f.at((carries.x + 1.0, carries.y - 5.0)), size);
        }

        tail(&mut f, hip, swing);
        arm(&mut f, chest, hands[0], far, size);
        leg(&mut f, hip + vec2(1.5, 0.0), feet[0], far);
        leg(&mut f, hip - vec2(0.5, 0.0), feet[1], BONE);
        trunk(&mut f, hip, chest);
        scarf(&mut f, neck, t, swing);
        let head = neck + vec2(0.0, 1.0 + lift);
        f.turned((head.x + 4.0, head.y + 7.0), nod - spin, |f| {
            f.turned((-4.0, -7.0), 0.0, |f| {
                skull(f, self.mood == Mood::Shock);
            });
        });
        arm(&mut f, chest + vec2(-1.0, 0.0), hands[1], BONE, size);
        lantern(&mut f, carries);
        // Lines inside her only show when she is large.
        f.draw(
            ink,
            rim(size),
            if size > 1.6 { 0.5 * size.sqrt() } else { 0.0 },
        );

        let mut face = Figure::placed(place);
        face.turned((head.x + 4.0, head.y + 7.0), nod - spin, |f| {
            f.turned((-4.0, -7.0), 0.0, |f| self.eyes(f));
        });
        face.draw(
            ink,
            Rim {
                dark: 0.0,
                ..rim(size)
            },
            0.0,
        );
    }

    /// Lantern light on whatever is behind.
    fn halo(&self, ink: &mut Ink, at: Vec2, size: f32) {
        let flicker = 1.0 + 0.05 * (self.time * 13.0).sin();
        for (radius, strength) in [(34.0, 0.12), (21.0, 0.2)] {
            ink.circle(at, radius * size * flicker, fade(FLAME, strength));
        }
    }

    /// In the skull's own space.
    fn eyes(&self, f: &mut Figure) {
        let sides = [((2.0, 8.2), 5.7, 6.3), ((13.4, 9.4), 3.9, 5.2)];
        for (at, wide, high) in sides {
            let centre = f.at(at);
            let way = ((self.looks - centre) / 120.0).clamp_length_max(1.0);
            let way = vec2(way.x * self.facing, -way.y);
            let blinks = (self.time + 0.4) % 3.3 < 0.12;
            match self.mood {
                Mood::Glad => {
                    f.mark(
                        &arc((at.0, at.1 - 1.0), wide * 0.72, high * 0.75),
                        1.8,
                        GOLD,
                    );
                }
                Mood::Dizzy => {
                    // Stars go round in them.
                    let turn = self.time * 6.0;
                    for k in 0..3 {
                        let way = Vec2::from_angle(turn + k as f32 / 3.0 * TAU);
                        let spot = (at.0 + way.x * wide * 0.5, at.1 + way.y * high * 0.5);
                        f.dot(spot, wide * 0.26, wide * 0.26, GOLD);
                    }
                }
                _ if blinks => f.mark(
                    &[(at.0 - wide * 0.7, at.1), (at.0 + wide * 0.7, at.1)],
                    1.3,
                    GOLD,
                ),
                _ => {
                    let open = if self.mood == Mood::Shock { 0.95 } else { 0.8 };
                    f.dot(at, wide * open, high * open, hex(0xfff6c8));
                    let ball = (at.0 + way.x * wide * 0.32, at.1 + way.y * high * 0.32);
                    let small = if self.mood == Mood::Shock { 0.28 } else { 0.46 };
                    f.dot(ball, wide * small, high * small, INK);
                    f.dot(
                        (ball.0 - wide * 0.16, ball.1 + high * 0.17),
                        wide * 0.15,
                        wide * 0.15,
                        hex(0xffffff),
                    );
                }
            }
        }
    }
}

fn tail(f: &mut Figure, hip: Vec2, swing: f32) {
    f.turned((hip.x - 1.0, hip.y), -swing, |f| {
        f.rope(
            &[(0.0, 0.0), (-8.0, -3.0), (-15.0, 0.0), (-20.0, 7.0)],
            5.0,
            1.6,
            BONE,
        );
        f.ball((-20.0, 7.0), 1.2, 1.2, BONE);
        for (x, y) in [(-5.5, -1.8), (-10.0, -2.3), (-14.0, -0.3)] {
            f.dot((x, y), 0.7, 1.4, mix(BONE, VIOLET, 0.75));
        }
    });
}

fn leg(f: &mut Figure, hip: Vec2, foot: Vec2, paint: Color) {
    let ankle = foot + vec2(-1.5, 3.2);
    let knee = joint(hip, ankle, 7.6, 7.6, 1.0);
    f.limb(
        (ankle.x, ankle.y - 0.6),
        (foot.x + 5.2, foot.y + 1.5),
        2.0,
        1.5,
        paint,
    );
    f.limb((knee.x, knee.y), (ankle.x, ankle.y), 1.9, 1.8, paint);
    f.limb((hip.x, hip.y), (knee.x, knee.y), 2.3, 2.1, paint);
}

fn arm(f: &mut Figure, chest: Vec2, hand: Vec2, paint: Color, size: f32) {
    let from = chest + vec2(1.0, 3.0);
    let elbow = joint(from, hand, 7.4, 7.4, -1.0);
    f.limb((from.x, from.y), (elbow.x, elbow.y), 1.7, 1.5, paint);
    f.limb((elbow.x, elbow.y), (hand.x, hand.y), 1.5, 1.5, paint);
    f.dot((hand.x, hand.y), 2.2, 2.2, paint);
    if size > 1.6 {
        let way = (hand - elbow).normalize_or(Vec2::X);
        for turn in [-0.5, 0.0, 0.5] {
            let tip = hand + Vec2::from_angle(turn).rotate(way) * 4.4;
            f.limb((hand.x, hand.y), (tip.x, tip.y), 0.9, 0.6, paint);
        }
    }
}

fn trunk(f: &mut Figure, hip: Vec2, chest: Vec2) {
    f.ball((hip.x, hip.y), 4.6, 3.6, BONE);
    f.rope(&[(hip.x, hip.y), (chest.x - 1.0, chest.y)], 3.6, 3.6, BONE);
    let (x, y) = (chest.x, chest.y);
    f.coat(
        &[
            (x - 5.0, y + 5.0),
            (x + 3.0, y + 5.4),
            (x + 6.6, y + 1.0),
            (x + 5.6, y - 4.4),
            (x - 1.0, y - 5.6),
            (x - 5.6, y - 2.0),
        ],
        BONE,
    );
    for up in [2.4, -0.4, -3.1] {
        f.mark(
            &[
                (x - 2.8, y + up),
                (x + 2.0, y + up - 1.0),
                (x + 5.4, y + up - 0.2),
            ],
            1.3,
            INK,
        );
    }
}

fn scarf(f: &mut Figure, neck: Vec2, t: f32, swing: f32) {
    let (x, y) = (neck.x, neck.y - 0.6);
    for (k, long) in [13.0, 10.0].into_iter().enumerate() {
        let wave = (t * 7.0 + k as f32).sin();
        let drop = 3.0 + 5.0 * swing + 3.0 * k as f32;
        // Its end is cut like the tail of a swallow.
        let (half, end) = (
            (x - 3.0 - long * 0.5, y - drop * 0.4 + wave),
            (x - 3.0 - long, y - drop - wave * 1.6),
        );
        f.block(
            &[
                (x - 3.0, y + 1.8),
                (half.0, half.1 + 2.1),
                (end.0 - 1.0, end.1 + 2.5),
                (end.0 + 1.8, end.1),
                (end.0 + 0.4, end.1 - 2.5),
                (half.0 + 0.6, half.1 - 2.1),
                (x - 3.0, y - 1.8),
            ],
            if k == 0 { PINK } else { mix(PINK, INK, 0.25) },
        );
    }
    f.coat(
        &[
            (x - 5.6, y + 1.8),
            (x + 4.6, y + 2.0),
            (x + 6.0, y - 1.6),
            (x, y - 3.4),
            (x - 5.6, y - 1.8),
        ],
        PINK,
    );
}

/// In a space of its own, from where the neck joins it.
fn skull(f: &mut Figure, open: bool) {
    let drop = if open { 3.0 } else { 0.0 };
    f.coat(
        &[
            (-3.0, -1.0),
            (7.0, -2.0 - drop * 0.4),
            (18.0, -0.6 - drop),
            (20.0, -2.4 - drop),
            (15.0, -5.6 - drop),
            (4.0, -6.0 - drop * 0.6),
            (-3.0, -4.0),
        ],
        BONE,
    );
    f.coat(
        &[
            (-9.0, 3.0),
            (-10.4, 11.0),
            (-6.0, 18.6),
            (3.0, 21.4),
            (11.0, 18.6),
            (16.0, 12.0),
            (22.0, 8.0),
            (23.4, 3.0),
            (18.6, -0.4),
            (8.0, -0.8),
            (-2.0, -2.0),
        ],
        BONE,
    );
    for x in [10.0, 13.4, 16.8] {
        f.block(&[(x - 1.3, 0.2), (x + 1.3, 0.2), (x, -2.8)], BONE);
    }
    f.dot((2.0, 8.2), 5.7, 6.3, INK);
    f.dot((13.4, 9.4), 3.9, 5.2, INK);
    f.dot((20.4, 5.2), 1.1, 0.9, INK);
    f.dot((5.6, 0.8), 1.8, 1.2, PINK);
    // A flower behind her brow, as if she had been going out.
    for k in 0..6 {
        let way = Vec2::from_angle(k as f32 / 6.0 * TAU + 0.3);
        f.ball((-5.4 + way.x * 3.3, 18.4 + way.y * 3.3), 2.3, 2.3, PINK);
    }
    f.dot((-5.4, 18.4), 2.2, 2.2, GOLD);
}

fn lantern(f: &mut Figure, hand: Vec2) {
    let (x, y) = (hand.x + 1.0, hand.y - 1.0);
    f.mark(
        &[(x - 2.4, y - 2.0), (x, y + 1.0), (x + 2.4, y - 2.0)],
        0.9,
        GOLD,
    );
    f.block(
        &[
            (x - 3.4, y - 2.2),
            (x + 3.4, y - 2.2),
            (x + 4.2, y - 9.0),
            (x - 4.2, y - 9.0),
        ],
        FLAME,
    );
    f.dot((x, y - 5.8), 2.0, 2.7, hex(0xfffbe0));
    f.chip(
        &[
            (x - 4.0, y - 1.6),
            (x + 4.0, y - 1.6),
            (x + 2.4, y + 0.6),
            (x - 2.4, y + 0.6),
        ],
        hex(0xb03c50),
    );
    f.chip(
        &[
            (x - 4.8, y - 8.6),
            (x + 4.8, y - 8.6),
            (x + 4.8, y - 10.4),
            (x - 4.8, y - 10.4),
        ],
        hex(0xb03c50),
    );
}

/// One of the bits she comes to, and how it flies: its speed across and up, its spin, and how
/// high above the ground its middle comes to rest.
const BITS: [(f32, f32, f32, f32); 7] = [
    (26.0, 330.0, 9.0, 8.0),
    (-34.0, 250.0, -8.0, 5.0),
    (70.0, 200.0, 12.0, 3.0),
    (-84.0, 220.0, -14.0, 3.0),
    (96.0, 270.0, 15.0, 2.5),
    (-58.0, 170.0, 13.0, 2.5),
    (44.0, 150.0, -5.0, 5.0),
];

/// She is in bits. `age` is the time since the bump, and `ground` how far below `at` they come
/// to rest. In the last part of `lasts` they jump together again.
pub fn in_bits(ink: &mut Ink, at: Vec2, ground: f32, age: f32, lasts: f32, size: f32, time: f32) {
    let place = Place::new(at).scaled(size, size);
    let mut f = Figure::placed(place);
    let mut head: Option<(P, f32)> = None;
    let gather = ((age - lasts + 0.35) / 0.35).clamp(0.0, 1.0);
    // The skull is the last, on top.
    for (k, (across, up, spin, rest)) in BITS.into_iter().enumerate().rev() {
        let height = 22.0 + 4.0 * (k % 3) as f32;
        let (mut x, mut y, mut angle) = (across * age, 0.0, spin * age);
        // It bounces twice, each time lower.
        let (mut speed, mut from, mut left) = (up, height, age);
        for bounce in 0..3 {
            const PULL: f32 = 1100.0;
            let low = rest - ground;
            let fall = (speed + (speed * speed + 2.0 * PULL * (from - low)).max(0.0).sqrt()) / PULL;
            if left < fall || bounce == 2 {
                let t = left.min(fall);
                y = from + speed * t - PULL * t * t / 2.0;
                if left >= fall {
                    let still = age - (left - fall);
                    (x, angle) = (across * still, spin * still);
                    y = low;
                }
                break;
            }
            left -= fall;
            speed = up * [0.42, 0.18][bounce];
            from = low;
        }
        if k == 0 && age > 0.5 {
            // It comes to rest the right way up, more or less, and looks about.
            angle = angle.rem_euclid(TAU);
            let settle = ((age - 0.5) / 0.4).min(1.0);
            angle += (TAU + 0.12 * (time * 5.0).sin() - angle) * settle;
        }
        let ease = gather * gather;
        let home = (0.0, height * 0.9);
        let spot = (x + (home.0 - x) * ease, y + (home.1 - y) * ease);
        if k == 0 {
            head = Some((spot, angle));
        }
        f.turned(spot, angle * (1.0 - ease), |f| match k {
            0 => f.turned((-6.0, -7.0), 0.0, |f| skull(f, age < 0.5)),
            1 => trunk(f, vec2(0.0, -4.0), vec2(1.0, 3.0)),
            2 | 3 => f.bone((-5.0, 0.0), (5.0, 0.0), 2.2, BONE),
            4 | 5 => f.bone((-4.0, 0.0), (4.0, 0.0), 1.8, mix(BONE, VIOLET, 0.3)),
            _ => lantern(f, vec2(0.0, 5.0)),
        });
    }
    f.draw(ink, rim(size), 0.0);
    if let Some((spot, angle)) = head {
        let bonny = Bonny {
            doing: Doing::Falling,
            mood: if age < 0.45 { Mood::Shock } else { Mood::Dizzy },
            facing: 1.0,
            looks: at,
            time,
            squash: 1.0,
            lit: false,
        };
        let mut face = Figure::placed(place);
        face.turned(spot, angle * (1.0 - gather * gather), |f| {
            f.turned((-6.0, -7.0), 0.0, |f| bonny.eyes(f));
        });
        face.draw(
            ink,
            Rim {
                dark: 0.0,
                glow: 0.0,
                colour: TEAL,
            },
            0.0,
        );
    }
}
