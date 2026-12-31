//! What dinosaurs are built with: vertebrae, ribs, legs and claws, hung on twelve joints that
//! can turn. A dinosaur is drawn from its right side, so that it faces left, with its feet at
//! nothing and y up.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::figure::{Figure, P, along};
use super::paint::{INK, IVORY, VIOLET};
use crate::museum_night::Part;
use crate::shared::ink::{Place, mix};

/// Everything that turns by itself, from the back of the picture to the front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joint {
    FarArm,
    FarLeg,
    /// The end of the tail.
    Whip,
    Tail,
    Back,
    Ribs,
    Neck,
    Jaw,
    Skull,
    Leg,
    Arm,
    Hand,
}

use Joint::*;

pub const JOINTS: [Joint; 12] = [
    FarArm, FarLeg, Whip, Tail, Back, Ribs, Neck, Jaw, Skull, Leg, Arm, Hand,
];

impl Joint {
    /// What it hangs from.
    pub fn parent(self) -> Option<Joint> {
        match self {
            Back | Leg | FarLeg => None,
            Tail | Ribs | Neck | Arm | FarArm => Some(Back),
            Whip => Some(Tail),
            Skull => Some(Neck),
            Jaw => Some(Skull),
            Hand => Some(Arm),
        }
    }

    /// The bone that it belongs to.
    pub fn part(self) -> Part {
        match self {
            FarArm | Arm | Hand => Part::FrontLegs,
            FarLeg | Leg => Part::BackLegs,
            Whip | Tail => Part::Tail,
            Back => Part::Back,
            Ribs => Part::Ribs,
            Neck => Part::Neck,
            Jaw | Skull => Part::Skull,
        }
    }
}

/// The bones on the far side are in shadow.
pub const FAR: Color = mix_const(IVORY, VIOLET, 0.52);

const fn mix_const(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}

/// A dinosaur being built.
pub struct Rig {
    pub bones: [Figure; 12],
    /// The painted animal round them.
    pub flesh: [Figure; 12],
    pub hinges: [Vec2; 12],
    /// Which joint an eye is on, where, and its size.
    pub eye: (P, f32),
    /// How far it is along the spine so far, without the head.
    pub long: f32,
    /// Whether there is room for every rib and tooth.
    pub fine: bool,
    /// Whether it is so small that every bone must be thicker than it was.
    pub stout: bool,
    /// The two paints of the animal.
    pub coat: Color,
    pub hot: Color,
}

/// Something that depends on how far along it is, from 0 to 1.
pub type Along<'a> = &'a dyn Fn(f32) -> f32;

impl Rig {
    pub fn new(place: Place, fine: bool, coat: Color, hot: Color) -> Self {
        let empty = || std::array::from_fn(|_| Figure::placed(place));
        Self {
            bones: empty(),
            flesh: empty(),
            hinges: [Vec2::ZERO; 12],
            eye: ((0.0, 0.0), 1.0),
            long: 0.0,
            fine,
            stout: false,
            coat,
            hot,
        }
    }

    /// The bones of a joint, which turns about `hinge`.
    pub fn hang(&mut self, joint: Joint, hinge: P) -> &mut Figure {
        self.hinges[joint as usize] = vec2(hinge.0, hinge.1);
        &mut self.bones[joint as usize]
    }

    pub fn on(&mut self, joint: Joint) -> &mut Figure {
        &mut self.bones[joint as usize]
    }

    /// The painted animal, on a joint.
    pub fn skin(&mut self, joint: Joint) -> &mut Figure {
        &mut self.flesh[joint as usize]
    }

    /// A line of vertebrae from the head's end to the tail's. `thick`, `up` and `down` say how
    /// large each is, and how long the spines above and below it are.
    pub fn spine(
        &mut self,
        joint: Joint,
        path: &[P],
        count: usize,
        (thick, up, down): (Along, Along, Along),
    ) {
        let (fine, stout) = (self.fine, self.stout);
        self.long += (0..24)
            .map(|k| {
                along(path, k as f32 / 24.0)
                    .0
                    .distance(along(path, (k + 1) as f32 / 24.0).0)
            })
            .sum::<f32>();
        let f = self.on(joint);
        if !fine && !stout {
            f.rope(path, thick(0.0) * 1.2, thick(1.0) * 1.2, IVORY);
        }
        // A few large ones stand for many.
        let count = match (fine, stout) {
            (true, _) => count,
            (_, true) => count.div_ceil(3).min(6),
            _ => count.div_ceil(2),
        };
        let swell = if stout { 2.1 } else { 1.0 };
        let half_share = 0.5 / count as f32;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let (at, way) = along(path, t);
            let step = along(path, t - half_share)
                .0
                .distance(along(path, t + half_share).0);
            let out = if way.perp().y > 0.0 {
                way.perp()
            } else {
                -way.perp()
            };
            let (half, r) = (step * 0.41, thick(t) * swell / 2.0);
            let place = |along: f32, away: f32| {
                let at = at + way * along + out * away;
                (at.x, at.y)
            };
            if up(t) > 2.0 && (fine || up(t) > 25.0) {
                let (tall, lean) = (r + up(t), up(t) * 0.22);
                f.block(
                    &[
                        place(-half * 0.5, r * 0.5),
                        place(half * 0.75, r * 0.5),
                        place(lean + half * 0.75, tall),
                        place(lean - half * 0.45, tall),
                    ],
                    IVORY,
                );
            }
            if down(t) > 2.0 && fine {
                let (low, lean) = (-r - down(t), down(t) * 0.4);
                f.block(
                    &[
                        place(-half * 0.4, -r * 0.5),
                        place(half * 0.5, -r * 0.5),
                        place(lean + half * 0.5, low),
                        place(lean - half * 0.2, low),
                    ],
                    IVORY,
                );
            }
            if fine || stout {
                f.block(
                    &[
                        place(-half, r),
                        place(0.0, r * 0.76),
                        place(half, r),
                        place(half, -r),
                        place(0.0, -r * 0.76),
                        place(-half, -r),
                    ],
                    IVORY,
                );
            }
        }
    }

    /// Ribs that hang from a line of the back, `long` at each place.
    pub fn ribs(&mut self, path: &[P], count: usize, long: Along, wide: f32) {
        let count = if self.fine { count } else { count.div_ceil(3) };
        let wide = match (self.fine, self.stout) {
            (true, _) => wide,
            (_, true) => wide * 2.3,
            _ => wide * 1.6,
        };
        self.hinges[Ribs as usize] = along(path, 0.5).0;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let (at, _) = along(path, t);
            let long = long(t);
            let place = |x: f32, y: f32| (at.x + x * long, at.y - y * long);
            self.on(Ribs).rope(
                &[
                    place(0.02, 0.02),
                    place(-0.06, 0.3),
                    place(-0.01, 0.68),
                    place(0.14, 1.0),
                ],
                wide,
                wide * 0.62,
                IVORY,
            );
        }
        if self.stout {
            // Something to hang from.
            self.on(Ribs).rope(path, wide * 1.2, wide * 1.2, IVORY);
        }
    }

    /// The hip bones, about a socket. `size` is their width.
    pub fn pelvis(&mut self, hip: P, size: f32, bird: bool) {
        let at = |x: f32, y: f32| (hip.0 + x * size, hip.1 + y * size);
        // In half of the dinosaurs the lower bones both point back, as a bird's do.
        let front = if bird { 0.3 } else { -0.24 };
        let f = self.on(Back);
        f.rope(
            &[at(0.0, 0.0), at(0.24, -0.3), at(0.52, -0.55)],
            size * 0.13,
            size * 0.09,
            IVORY,
        );
        f.rope(
            &[at(-0.06, 0.0), at(front * 0.6, -0.3), at(front, -0.62)],
            size * 0.13,
            size * 0.1,
            IVORY,
        );
        f.coat(
            &[
                at(-0.62, 0.06),
                at(-0.5, 0.3),
                at(0.0, 0.38),
                at(0.48, 0.28),
                at(0.6, 0.06),
                at(0.18, -0.08),
                at(-0.18, -0.1),
            ],
            IVORY,
        );
        f.dot(at(0.0, 0.04), size * 0.1, size * 0.1, INK);
    }

    /// A shoulder blade, from the shoulder up and back along the ribs.
    pub fn shoulder(&mut self, joint: Joint, at: P, long: f32, rise: f32) {
        let place = |x: f32, y: f32| {
            let turned = Vec2::from_angle(rise).rotate(vec2(x, y) * long);
            (at.0 + turned.x, at.1 + turned.y)
        };
        self.on(joint).coat(
            &[
                place(-0.16, -0.12),
                place(-0.14, 0.1),
                place(0.2, 0.1),
                place(0.7, 0.13),
                place(1.0, 0.18),
                place(1.02, -0.1),
                place(0.5, -0.06),
                place(0.12, -0.18),
            ],
            IVORY,
        );
    }

    /// A leg, given by its joints from the hip to where the toes begin.
    pub fn leg(&mut self, joint: Joint, hinge: P, joints: &[P; 4], thick: f32, foot: Foot) {
        let paint = if matches!(joint, FarArm | FarLeg) {
            FAR
        } else {
            IVORY
        };
        let hot = self.hot;
        let thick = if self.stout { thick * 1.35 } else { thick };
        let f = self.hang(joint, hinge);
        let [hip, knee, ankle, toes] = *joints;
        foot.draw(f, ankle, toes, thick, paint, hot);
        let beside = |at: P, by: f32| (at.0 + by, at.1);
        f.rope(
            &[beside(knee, thick * 0.5), beside(ankle, thick * 0.5)],
            thick * 0.5,
            thick * 0.4,
            paint,
        );
        f.bone(knee, ankle, thick * 0.72, paint);
        f.bone(hip, knee, thick, paint);
    }

    /// The same leg of the painted animal, with half its width at the hip, knee and ankle.
    pub fn haunch(&mut self, joint: Joint, joints: &[P; 4], wide: [f32; 3]) {
        let far = matches!(joint, FarArm | FarLeg);
        let coat = if far {
            mix(self.coat, INK, 0.45)
        } else {
            self.coat
        };
        let [hip, knee, ankle, toes] = *joints;
        let f = self.skin(joint);
        // Its foot is flat on the ground.
        let sole = wide[2] * 0.75;
        f.limb(
            (ankle.0 - 4.0, ankle.1),
            (toes.0 - sole * 0.6, toes.1 + sole),
            wide[2],
            sole,
            coat,
        );
        f.limb(knee, ankle, wide[1], wide[2], coat);
        f.limb(hip, knee, wide[0], wide[1], coat);
    }
}

/// What a leg ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foot {
    /// Short thick toes with hooves, as a heavy animal has.
    Pillar,
    /// Long toes with claws.
    Talons,
    /// The same, with one toe held up, and a great curved claw on it.
    Sickle,
}

impl Foot {
    fn draw(self, f: &mut Figure, ankle: P, toes: P, thick: f32, paint: Color, hot: Color) {
        let t = thick;
        if self == Foot::Pillar {
            for (k, x) in [0.45, 0.0, -0.45].into_iter().enumerate() {
                let foot = (toes.0 + (x - 0.35) * t * 1.7, toes.1 + t * 0.35);
                f.limb(
                    (ankle.0 + x * t * 0.7, ankle.1 - t * 0.3),
                    foot,
                    t * 0.3,
                    t * 0.34,
                    paint,
                );
                let nail = (foot.0 - t * 0.22, foot.1 - t * 0.06);
                f.block(
                    &[
                        (nail.0 - t * 0.38, toes.1),
                        (nail.0 - t * 0.2, nail.1 + t * 0.32),
                        (nail.0 + t * 0.26, nail.1 + t * 0.3),
                        (nail.0 + t * 0.32, toes.1),
                    ],
                    if k == 2 { mix(paint, hot, 0.25) } else { paint },
                );
            }
            return;
        }
        for x in [0.2, -0.2] {
            f.rope(
                &[
                    (ankle.0 + x * t, ankle.1),
                    (toes.0 + x * t * 1.6, toes.1 + t * 0.5),
                ],
                t * 0.62,
                t * 0.52,
                paint,
            );
        }
        for (x, long) in [(0.5, 1.9), (-0.3, 2.6)] {
            let from = (toes.0 + x * t, toes.1 + t * 0.45);
            let tip = from.0 - t * long;
            f.rope(
                &[
                    from,
                    (from.0 - t * long * 0.5, toes.1 + t * 0.6),
                    (tip, toes.1 + t * 0.3),
                ],
                t * 0.52,
                t * 0.4,
                paint,
            );
            claw(f, (tip, toes.1 + t * 0.34), t * 0.95, 0.35, paint);
        }
        // A small toe behind.
        claw(
            f,
            (toes.0 + t * 1.1, toes.1 + t * 0.7),
            t * -0.7,
            -0.2,
            paint,
        );
        if self == Foot::Sickle {
            let up = (toes.0 - t * 1.2, toes.1 + t * 2.5);
            f.rope(&[(toes.0, toes.1 + t * 0.9), up], t * 0.6, t * 0.5, paint);
            f.coat(
                &[
                    (up.0 + t * 0.5, up.1 + t * 0.2),
                    (up.0 - t * 0.6, up.1 + t * 1.15),
                    (up.0 - t * 2.3, up.1 + t * 0.7),
                    (up.0 - t * 3.1, up.1 - t * 1.3),
                    (up.0 - t * 2.0, up.1 - t * 0.15),
                    (up.0 - t * 0.4, up.1 - t * 0.35),
                ],
                mix(paint, hot, 0.62),
            );
        }
    }
}

/// A curved claw. It points left, or right if `long` is less than nothing.
pub fn claw(f: &mut Figure, at: P, long: f32, drop: f32, paint: Color) {
    let high = long.abs() * 0.24;
    f.coat(
        &[
            (at.0 + long * 0.1, at.1 + high),
            (at.0 - long * 0.5, at.1 + high * 0.9),
            (at.0 - long, at.1 - long.abs() * drop),
            (at.0 - long * 0.4, at.1 - high * 0.5),
            (at.0 + long * 0.1, at.1 - high),
        ],
        paint,
    );
}

/// A row of teeth from one place to another. They point down, or up if `long` is less than
/// nothing.
pub fn teeth(f: &mut Figure, from: P, to: P, count: usize, long: f32, paint: Color) {
    let (a, b) = (vec2(from.0, from.1), vec2(to.0, to.1));
    let half = a.distance(b) / count as f32 * 0.42;
    for k in 0..count {
        let t = (k as f32 + 0.5) / count as f32;
        let at = a.lerp(b, t);
        let long = long * [1.0, 0.76, 0.9][k % 3];
        f.block(
            &[
                (at.x - half, at.y),
                (at.x + half, at.y),
                (at.x + half * 0.5, at.y - long),
            ],
            paint,
        );
    }
}
