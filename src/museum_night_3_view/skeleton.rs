//! The dinosaurs as they are shown: printed joint by joint, so that they can fly together,
//! wake up and move, and made small for the gauges.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::carve::{JOINTS, Joint, Rig};
use super::dinosaurs::{BREEDS, Breed};
use super::figure::{Figure, Rim};
use super::paint::{CREAM, INK, Slim, TEAL};
use crate::museum_night::{PARTS, Part, WIDTH};
use crate::shared::ink::{Ink, Place, Print, fade, mix};

/// The size of the small outline in the gauges, against the whole.
const SMALL: f32 = 0.125;

/// And of the one that dances at the end.
const PARADE: f32 = 0.3;

/// A turn and then a move, with y down.
#[derive(Debug, Clone, Copy)]
struct Motion {
    turn: Vec2,
    by: Vec2,
}

impl Motion {
    const NONE: Self = Self {
        turn: Vec2::X,
        by: Vec2::ZERO,
    };

    fn apply(&self, at: Vec2) -> Vec2 {
        self.turn.rotate(at) + self.by
    }

    /// Turns about a hinge first, anticlockwise.
    fn hinged(&self, hinge: Vec2, angle: f32) -> Self {
        let turn = Vec2::from_angle(-angle);
        Self {
            turn: self.turn.rotate(turn),
            by: self.apply(hinge - turn.rotate(hinge)),
        }
    }
}

/// How far each joint is turned.
pub type Pose = [f32; 12];

/// Where a bone is on its way to its place: how far off, how it is turned, and its size.
#[derive(Debug, Clone, Copy)]
pub struct Flight {
    pub off: Vec2,
    pub angle: f32,
    pub size: f32,
}

pub const HOME: Flight = Flight {
    off: Vec2::ZERO,
    angle: 0.0,
    size: 1.0,
};

/// Whether its eye is open yet, and where it looks.
#[derive(Debug, Clone, Copy)]
pub enum Gaze {
    Asleep,
    At(Vec2),
    /// Shut with pleasure.
    Glad,
}

struct Prints {
    rim: Print,
    bones: Print,
    skin: Print,
    skin_rim: Print,
}

pub struct Skeleton {
    prints: Vec<Prints>,
    hinges: [Vec2; 12],
    /// The middle of each part, which it turns about on its way.
    middles: [Vec2; 7],
    eye: Vec2,
    eye_size: f32,
    pub hot: Color,
    pub size: f32,
    /// How high the small one in the gauges is.
    pub small_high: f32,
    /// How long a metre of the real one is, at that size.
    pub metre: f32,
    /// How far to the left of its middle Bonny stands.
    pub beside: f32,
    plated: bool,
    /// Each part found, and not found yet.
    small: Vec<[Print; 2]>,
    /// The whole of it, painted, in one piece.
    parade: Slim,
}

fn rig(breed: &Breed, at: Vec2, scale: f32, fine: bool) -> Rig {
    let place = Place::new(at).scaled(scale, scale);
    let mut rig = Rig::new(place, fine, breed.coat, breed.hot);
    (breed.build)(&mut rig);
    rig
}

/// Whether some of a joint's bones are outside the painted hide, and need a line round them.
fn sticks_out(joint: Joint, plated: bool) -> bool {
    match joint {
        Joint::Back | Joint::Tail | Joint::Neck => plated,
        Joint::Whip | Joint::Skull | Joint::Arm | Joint::Hand => true,
        _ => false,
    }
}

fn index(part: Part) -> usize {
    PARTS.iter().position(|&it| it == part).unwrap_or(0)
}

impl Skeleton {
    fn new(breed: &Breed) -> Self {
        let whole = rig(breed, Vec2::ZERO, 1.0, true);
        let glow = mix(breed.hot, CREAM, 0.1);
        let print = |draw: &dyn Fn(&mut Ink)| Print::new(1.5, draw);
        let edge = |glow_wide: f32, colour: Color| Rim {
            dark: 3.0,
            glow: glow_wide,
            colour,
        };
        let none = edge(0.0, INK);
        let prints = JOINTS.map(|joint| {
            let (bones, skin) = (&whole.bones[joint as usize], &whole.flesh[joint as usize]);
            Prints {
                rim: print(&|ink| bones.draw_rim(ink, edge(3.4, glow))),
                bones: print(&|ink| bones.draw(ink, Rim { dark: 0.0, ..none }, 1.5)),
                skin: print(&|ink| skin.draw(ink, Rim { dark: 0.0, ..none }, 0.0)),
                skin_rim: print(&|ink| skin.draw_rim(ink, edge(4.4, breed.hot))),
            }
        });
        let small = rig(breed, Vec2::ZERO, SMALL, false);
        let tops = small.bones.iter().filter_map(Figure::bounds);
        let small_high = tops.map(|(low, _)| -low.y).fold(0.0, f32::max);
        let small = PARTS
            .map(|part| {
                [(CREAM, INK), (hex_dim(), hex_dim())].map(|(solid, marks)| {
                    Print::new(1.5, |ink| {
                        for joint in JOINTS.into_iter().filter(|joint| joint.part() == part) {
                            small.bones[joint as usize].draw_flat(ink, solid, marks);
                        }
                    })
                })
            })
            .into();
        let parade = Slim::new(330.0, vec2(165.0, 200.0), |ink, at| {
            let some = rig(breed, at, PARADE, false);
            let line = Rim {
                dark: 2.0,
                glow: 2.4,
                colour: breed.hot,
            };
            let out = JOINTS
                .into_iter()
                .filter(|&joint| sticks_out(joint, breed.plated));
            let out = out.map(|joint| &some.bones[joint as usize]);
            for figure in out.chain(&some.flesh) {
                figure.draw_rim(ink, line);
            }
            for figure in some.flesh.iter().chain(&some.bones) {
                figure.draw_hard(ink);
            }
        });
        let down = |at: Vec2| vec2(at.x, -at.y);
        let middle = |part: Part| {
            let of = JOINTS.into_iter().filter(|joint| joint.part() == part);
            let sum: Vec2 = of.clone().map(|joint| whole.hinges[joint as usize]).sum();
            down(sum / of.count() as f32)
        };
        let ((x, y), eye_size) = whole.eye;
        // From the top of the neck to the tip of the snout, which is that of the jaw as well.
        let head = down(whole.hinges[Joint::Skull as usize]);
        let snout = whole.bones[Joint::Jaw as usize].reach(head);
        Self {
            prints: prints.into(),
            hinges: whole.hinges.map(down),
            middles: PARTS.map(middle),
            eye: vec2(x, -y),
            eye_size,
            hot: breed.hot,
            size: breed.size,
            small_high,
            metre: (whole.long + snout) * breed.size / breed.metres,
            beside: breed.beside,
            plated: breed.plated,
            small,
            parade,
        }
    }

    pub fn all() -> Vec<Self> {
        BREEDS.iter().map(Self::new).collect()
    }

    fn motions(&self, pose: &Pose) -> [Motion; 12] {
        let mut motions = [Motion::NONE; 12];
        // Those that others hang from come first.
        for joint in [
            Joint::Back,
            Joint::Leg,
            Joint::FarLeg,
            Joint::Tail,
            Joint::Ribs,
            Joint::Neck,
            Joint::Arm,
            Joint::FarArm,
            Joint::Whip,
            Joint::Skull,
            Joint::Jaw,
            Joint::Hand,
        ] {
            let from = joint
                .parent()
                .map_or(Motion::NONE, |parent| motions[parent as usize]);
            let i = joint as usize;
            motions[i] = from.hinged(self.hinges[i], pose[i]);
        }
        motions
    }

    /// The middle of a part, from the ground under its own middle.
    pub fn middle(&self, part: usize) -> Vec2 {
        self.middles[part]
    }

    /// Where its eye is, in a picture that has its feet at `at`.
    pub fn eye_at(&self, at: Vec2, scale: f32, pose: &Pose) -> Vec2 {
        at + self.motions(pose)[Joint::Skull as usize].apply(self.eye) * scale
    }

    /// Draws it with the ground under its middle at `at`. It faces left. A part that has not
    /// set out yet has no flight.
    pub fn draw(
        &self,
        ink: &mut Ink,
        at: Vec2,
        scale: f32,
        pose: &Pose,
        flight: impl Fn(usize) -> Option<Flight>,
        painted: bool,
    ) {
        let motions = self.motions(pose);
        let mut show = |pick: &dyn Fn(&Prints) -> &Print, all: bool| {
            for joint in JOINTS {
                if !all && !sticks_out(joint, self.plated) {
                    continue;
                }
                let part = index(joint.part());
                let Some(flight) = flight(part) else {
                    continue;
                };
                let print = pick(&self.prints[joint as usize]);
                if print.corners() == 0 {
                    continue;
                }
                let motion = motions[joint as usize];
                let middle = self.middles[part];
                let turn = Vec2::from_angle(flight.angle) * flight.size;
                let place = |point: Vec2| {
                    let point = motion.apply(point);
                    at + (turn.rotate(point - middle) + middle + flight.off) * scale
                };
                // On the title, the end of the tail is past the edge of the picture.
                let from = place(self.hinges[joint as usize]);
                if joint == Joint::Whip && from.x > WIDTH + 60.0 {
                    continue;
                }
                ink.print_by(print, place);
            }
        };
        show(&|prints| &prints.rim, !painted);
        if painted {
            show(&|prints| &prints.skin_rim, true);
            show(&|prints| &prints.skin, true);
        }
        show(&|prints| &prints.bones, true);
    }

    /// The light in its eye.
    pub fn draw_eye(&self, ink: &mut Ink, at: Vec2, scale: f32, pose: &Pose, gaze: Gaze) {
        let eye = self.eye_at(at, scale, pose);
        let size = self.eye_size * scale;
        match gaze {
            Gaze::Asleep => {}
            Gaze::At(to) => {
                let way = ((to - eye) / 160.0).clamp_length_max(1.0);
                ink.circle(eye, size * 2.0, fade(TEAL, 0.25));
                ink.circle(eye, size, mix(TEAL, CREAM, 0.5));
                ink.circle(eye + way * size * 0.42, size * 0.55, INK);
                ink.circle(eye + way * size * 0.3 - size * 0.24, size * 0.2, CREAM);
            }
            Gaze::Glad => {
                let bow: Vec<Vec2> = (0..=6)
                    .map(|k| {
                        let t = k as f32 / 6.0;
                        let up = (t * std::f32::consts::PI).sin();
                        eye + vec2(t * 2.0 - 1.0, 0.4 - up) * size
                    })
                    .collect();
                ink.stroke(&bow, size * 0.42, TEAL, false);
            }
        }
    }

    /// The outline in the gauges, with the parts that are found filled in. `at` is the ground
    /// under its middle.
    pub fn draw_small(&self, ink: &mut Ink, at: Vec2, scale: f32, found: impl Fn(usize) -> bool) {
        for joint in [5, 1, 3, 2, 6, 0, 4] {
            let print = &self.small[joint][usize::from(!found(joint))];
            ink.print_at(print, at, scale);
        }
    }

    /// The small one that dances. `way` is 1 to face left, or -1.
    pub fn draw_dancing(&self, ink: &mut Ink, at: Vec2, way: f32, beat: f32) {
        // It rocks from foot to foot, and stretches as it hops.
        let (hop, lean) = (beat.sin().abs(), 0.09 * beat.sin());
        let turn = Vec2::from_angle(lean);
        self.parade.show_by(ink, |point| {
            let point = vec2(point.x * way, point.y * (0.96 + 0.08 * hop));
            at + turn.rotate(point) - vec2(0.0, 13.0 * hop)
        });
        let eye = vec2(self.eye.x * way, self.eye.y * (0.96 + 0.08 * hop)) * PARADE;
        let eye = at + turn.rotate(eye) - vec2(0.0, 13.0 * hop);
        ink.circle(eye, 3.6, mix(TEAL, CREAM, 0.5));
        ink.circle(eye, 1.8, INK);
    }
}

fn hex_dim() -> Color {
    crate::shared::ink::hex(0x5c3c84)
}
