//! The endless table: its cloth, what is laid on it, and the floor on either side.

use macroquad::prelude::{Color, Vec2, vec2};

use super::palette::*;
use super::sketch::{Part, Pen, bar, corners, dot, oval};
use crate::clean_plate::LANE;
use crate::shared::ink::{Ink, Place, mix};
use crate::shared::random::hash;
use crate::shared::stage::{HEIGHT, WIDTH};

/// The cloth hangs this far past the edges of play.
const OVERHANG: f32 = 16.0;
const LEFT: f32 = LANE.0 - OVERHANG;
const RIGHT: f32 = LANE.1 + OVERHANG;

/// Height of the frill where one cloth ends and the next begins.
const FRILL: f32 = 15.0;

/// A cloth, and how far the table had slid when its front edge came into the picture.
#[derive(Clone, Copy)]
pub struct Cloth {
    pub look: Look,
    pub from: f32,
}

/// Draws every cloth in view. `cloths` is in the order they came.
pub fn draw(ink: &mut Ink, cloths: &[Cloth], slid: f32) {
    for (i, cloth) in cloths.iter().enumerate() {
        let bottom = (slid - cloth.from - 30.0).min(HEIGHT);
        let top = cloths
            .get(i + 1)
            .map_or(0.0, |next| (slid - next.from - 30.0).max(0.0));
        if bottom <= 0.0 || top >= HEIGHT {
            continue;
        }
        let part = Stretch {
            look: cloth.look,
            slid,
            top,
            bottom,
        };
        part.floor(ink);
        part.cloth(ink);
        if bottom < HEIGHT {
            part.frill(ink);
        }
    }
}

/// The part of the picture that one cloth covers.
struct Stretch {
    look: Look,
    slid: f32,
    top: f32,
    bottom: f32,
}

impl Stretch {
    /// Calls `mark` for each repeat of a pattern in view, with its number and its height
    /// in the picture. `reach` is how far a mark spreads.
    fn repeats(&self, pitch: f32, reach: f32, mut mark: impl FnMut(i64, f32)) {
        let first = ((self.slid - self.bottom - reach) / pitch).floor() as i64;
        let last = ((self.slid - self.top + reach) / pitch).ceil() as i64;
        for cell in first..=last {
            mark(cell, self.slid - cell as f32 * pitch);
        }
    }

    /// A bar across, cut to this stretch.
    fn band(&self, ink: &mut Ink, left: f32, right: f32, y: f32, tall: f32, colour: Color) {
        let (top, bottom) = (y.max(self.top), (y + tall).min(self.bottom));
        if bottom > top {
            ink.rect(left, top, right - left, bottom - top, colour);
        }
    }

    fn holds(&self, y: f32) -> bool {
        (self.top..self.bottom).contains(&y)
    }

    fn floor(&self, ink: &mut Ink) {
        let look = &self.look;
        let sides = [(-12.0, LEFT), (RIGHT, WIDTH + 12.0)];
        for (left, right) in sides {
            self.band(ink, left, right, self.top - 12.0, HEIGHT + 24.0, look.floor);
        }
        match look.ground {
            Ground::Tiles => self.repeats(58.0, 58.0, |cell, y| {
                for column in 0..23 {
                    let x = column as f32 * 58.0 - 6.0;
                    let between = x > LEFT - 58.0 && x < RIGHT;
                    if !between && (cell + column) % 2 == 0 {
                        self.band(ink, x, x + 58.0, y, 58.0, look.floor_dark);
                    }
                }
            }),
            Ground::Boards => {
                for i in 0..5 {
                    let x = i as f32 * 58.0;
                    for x in [x, RIGHT + 6.0 + x] {
                        self.band(ink, x, x + 4.0, self.top, HEIGHT, look.floor_dark);
                    }
                }
                self.repeats(120.0, 10.0, |cell, y| {
                    for i in 0..4 {
                        let x = i as f32 * 58.0;
                        let y = y + hash(3, cell * 4 + i) * 90.0;
                        self.band(ink, x, x + 58.0, y, 4.0, look.floor_dark);
                        let x = RIGHT + 6.0 + x;
                        self.band(ink, x, x + 58.0, y, 4.0, look.floor_dark);
                    }
                });
            }
            Ground::Grass => self.repeats(46.0, 10.0, |cell, y| {
                for side in 0..2 {
                    let seed = cell * 2 + side;
                    let x = hash(5, seed) * 214.0 + 6.0 + side as f32 * (RIGHT + 4.0);
                    if !self.holds(y) {
                        continue;
                    }
                    let mut pen = Pen::new(ink, vec2(x, y));
                    if hash(6, seed) < 0.35 {
                        daisy(&mut pen);
                    } else {
                        for lean in [-7.0, 0.0, 7.0] {
                            pen.parts(&[bar((0.0, 0.0), (lean, 13.0), 4.0, look.floor_dark)]);
                        }
                    }
                }
            }),
            Ground::Carpet => {
                for x in [20.0, 196.0, RIGHT + 26.0, WIDTH - 32.0] {
                    self.band(ink, x, x + 10.0, self.top, HEIGHT, look.floor_dark);
                }
                self.repeats(84.0, 24.0, |_, y| {
                    for x in [113.0, (RIGHT + WIDTH) / 2.0] {
                        if self.holds(y) {
                            let turned = Place::new(vec2(x, y)).turned(0.785);
                            let gem = corners(-15.0, -15.0, 15.0, 15.0);
                            Pen::with(ink, turned).parts(&[Part::Slab(&gem, 3.0, look.floor_dark)]);
                        }
                    }
                });
            }
        }
        if look.ground != Ground::Grass {
            self.chairs(ink);
        }
        for (x, way) in [(LEFT, -1.0), (RIGHT, 1.0)] {
            let edge = x + way * 14.0;
            let shade = mix(look.floor_dark, INK, 0.22);
            self.band(ink, x.min(edge), x.max(edge), self.top, HEIGHT, shade);
        }
    }

    fn chairs(&self, ink: &mut Ink) {
        self.repeats(410.0, 70.0, |_, y| {
            for (x, y) in [(LEFT - 12.0, y), (RIGHT + 12.0, y + 190.0)] {
                if y - 64.0 < self.top || y + 64.0 > self.bottom {
                    continue;
                }
                let seat = corners(-28.0, -44.0, 28.0, 44.0);
                let pad = corners(-18.0, -32.0, 18.0, 32.0);
                let mut pen = Pen::new(ink, vec2(x, y));
                pen.figure(&[Part::Slab(&seat, 14.0, self.look.chair)]);
                pen.parts(&[Part::Slab(&pad, 10.0, mix(self.look.chair, WHITE, 0.35))]);
            }
        });
    }

    fn cloth(&self, ink: &mut Ink) {
        let look = &self.look;
        self.band(ink, LEFT, RIGHT, self.top, HEIGHT, look.cloth);
        match look.weave {
            Weave::Gingham => {
                let [single, double] = checks(look.cloth, look.thread);
                let columns = (0..8).map(|i| LANE.0 + 26.0 + i as f32 * 104.0);
                for x in columns.clone() {
                    self.band(ink, x, (x + 52.0).min(RIGHT), self.top, HEIGHT, single);
                }
                self.repeats(104.0, 104.0, |_, y| {
                    self.band(ink, LEFT, RIGHT, y, 52.0, single);
                    for x in columns.clone() {
                        self.band(ink, x, (x + 52.0).min(RIGHT), y, 52.0, double);
                    }
                });
            }
            Weave::Spots => self.repeats(56.0, 0.0, |cell, y| {
                if !self.holds(y - 14.0) || !self.holds(y + 14.0) {
                    return;
                }
                let shift = if cell % 2 == 0 { 0.0 } else { 48.0 };
                for i in 0..8 {
                    let x = LANE.0 + 30.0 + shift + i as f32 * 96.0;
                    ink.circle(vec2(x, y), 13.0, look.thread);
                }
            }),
            Weave::Zigzag => self.repeats(92.0, 40.0, |_, y| {
                if y - 30.0 < self.top || y + 30.0 > self.bottom {
                    return;
                }
                let points: Vec<Vec2> = (0..=20)
                    .map(|i| {
                        let x = LEFT + (RIGHT - LEFT) * i as f32 / 20.0;
                        vec2(x, y + if i % 2 == 0 { -14.0 } else { 14.0 })
                    })
                    .collect();
                ink.stroke(&points, 15.0, mix(look.cloth, look.thread, 0.5), false);
            }),
            Weave::Diamonds => self.repeats(78.0, 0.0, |cell, y| {
                if y - 26.0 < self.top || y + 26.0 > self.bottom {
                    return;
                }
                let shift = if cell % 2 == 0 { 0.0 } else { 65.0 };
                for i in 0..6 {
                    let x = LANE.0 + 32.0 + shift + i as f32 * 130.0;
                    let gem = [(0.0, -24.0), (19.0, 0.0), (0.0, 24.0), (-19.0, 0.0)]
                        .map(|(a, b)| vec2(x + a, y + b));
                    ink.convex(&gem, mix(look.cloth, look.thread, 0.75));
                    ink.circle(vec2(x, y), 5.0, look.cloth);
                }
            }),
            Weave::Doilies => self.repeats(170.0, 0.0, |cell, y| {
                if y - 62.0 < self.top || y + 62.0 > self.bottom {
                    return;
                }
                // Every other row has two, set between the three of the last.
                let (count, shift) = if cell % 2 == 0 { (3, 0.0) } else { (2, 130.0) };
                for i in 0..count {
                    doily(
                        ink,
                        vec2(LANE.0 + 130.0 + shift + i as f32 * 260.0, y),
                        look,
                    );
                }
            }),
        }

        self.laid(ink);
        for x in [LEFT, RIGHT - 11.0] {
            self.band(ink, x, x + 11.0, self.top, HEIGHT, look.hem);
        }
        for x in [LEFT - 3.0, RIGHT - 1.0] {
            self.band(ink, x, x + 4.0, self.top, HEIGHT, INK);
        }
    }

    /// Cutlery, glasses and napkins, pale enough not to be taken for food.
    fn laid(&self, ink: &mut Ink) {
        let wash = mix(self.look.cloth, self.look.thread, 0.3);
        self.repeats(236.0, 0.0, |cell, y| {
            if y - 70.0 < self.top || y + 70.0 > self.bottom {
                return;
            }
            for side in 0..2 {
                let seed = cell * 2 + side;
                let roll = hash(9, seed);
                let from_edge = 44.0 + 30.0 * hash(10, seed);
                let x = if side == 0 {
                    LANE.0 + from_edge
                } else {
                    LANE.1 - from_edge
                };
                let tilt = 0.5 * (hash(11, seed) - 0.5);
                let place = Place::new(vec2(x, y + 60.0 * (side as f32 - 0.5))).turned(tilt);
                let mut pen = Pen::with(ink, place).washed(wash, 0.52);
                match (roll * 6.0) as i32 {
                    0 => fork(&mut pen),
                    1 => knife(&mut pen),
                    2 => spoon(&mut pen),
                    3 => glass(&mut pen),
                    4 => napkin(&mut pen, self.look.hem),
                    _ => {}
                }
            }
        });
    }

    fn frill(&self, ink: &mut Ink) {
        let mut x = LEFT;
        while x < RIGHT - 13.0 {
            ink.circle(vec2(x + 13.0, self.bottom), FRILL + 3.5, INK);
            x += 26.0;
        }
        let mut x = LEFT;
        while x < RIGHT - 13.0 {
            ink.circle(vec2(x + 13.0, self.bottom), FRILL, self.look.hem);
            x += 26.0;
        }
        ink.rect(LEFT, self.bottom - 22.0, RIGHT - LEFT, 20.0, self.look.hem);
        ink.rect(LEFT, self.bottom - 10.0, RIGHT - LEFT, 4.0, self.look.cloth);
    }
}

/// The two shades of a check: one thread across the cloth, and two threads crossing. They
/// are mixed here, not painted see-through, because that would let the window's black show.
pub fn checks(cloth: Color, thread: Color) -> [Color; 2] {
    [mix(cloth, thread, 0.5), mix(cloth, thread, 0.8)]
}

fn daisy(pen: &mut Pen) {
    for i in 0..6 {
        let way = Vec2::from_angle(i as f32 * 1.047) * 6.0;
        pen.parts(&[dot(way.x, way.y, 4.4, WHITE)]);
    }
    pen.parts(&[dot(0.0, 0.0, 4.0, SUN)]);
}

fn doily(ink: &mut Ink, at: Vec2, look: &Look) {
    let lace = mix(look.cloth, look.thread, 0.65);
    for i in 0..14 {
        let way = Vec2::from_angle(i as f32 / 14.0 * std::f32::consts::TAU);
        ink.circle(at + way * 48.0, 9.0, lace);
    }
    ink.circle(at, 45.0, lace);
    ink.ring(at, 33.0, 5.0, look.cloth);
    ink.ring(at, 17.0, 4.0, look.cloth);
}

fn fork(pen: &mut Pen) {
    pen.figure(&[
        bar((0.0, -52.0), (0.0, 6.0), 9.0, STEEL_LIT),
        bar((-10.0, 14.0), (10.0, 14.0), 10.0, STEEL_LIT),
        bar((-11.0, 14.0), (-11.0, 46.0), 5.0, STEEL_LIT),
        bar((0.0, 14.0), (0.0, 48.0), 5.0, STEEL_LIT),
        bar((11.0, 14.0), (11.0, 46.0), 5.0, STEEL_LIT),
    ]);
}

fn knife(pen: &mut Pen) {
    let blade = [
        vec2(-4.0, 0.0),
        vec2(5.0, 0.0),
        vec2(5.0, 34.0),
        vec2(-2.0, 46.0),
    ];
    pen.figure(&[
        bar((0.0, -52.0), (0.0, -8.0), 11.0, TOMATO),
        Part::Slab(&blade, 3.0, STEEL_LIT),
    ]);
}

fn spoon(pen: &mut Pen) {
    pen.figure(&[
        bar((0.0, -52.0), (0.0, 16.0), 8.0, STEEL_LIT),
        oval(0.0, 32.0, 14.0, 20.0, STEEL_LIT),
    ]);
    pen.parts(&[oval(-2.0, 33.0, 8.0, 13.0, WHITE)]);
}

/// A glass of juice, from above.
fn glass(pen: &mut Pen) {
    pen.figure(&[dot(0.0, 0.0, 31.0, WHITE)]);
    pen.parts(&[
        dot(0.0, 0.0, 24.0, ORANGE),
        dot(-3.0, 3.0, 18.0, SUN),
        bar((8.0, -4.0), (34.0, 24.0), 7.0, TOMATO),
    ]);
}

fn napkin(pen: &mut Pen, colour: Color) {
    let fold = [vec2(-28.0, -28.0), vec2(28.0, -28.0), vec2(28.0, 28.0)];
    let square = corners(-30.0, -30.0, 30.0, 30.0);
    pen.figure(&[Part::Slab(&square, 5.0, colour)]);
    pen.figure(&[Part::Slab(&fold, 4.0, mix(colour, WHITE, 0.45))]);
    pen.parts(&[bar((21.0, -21.0), (21.0, 6.0), 4.0, WHITE)]);
}
