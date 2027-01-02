//! Crumbs, sprinkles, flying vegetables, snapping bins and floating points.

use macroquad::prelude::{Color, Vec2, vec2};

use super::foods;
use super::palette::*;
use super::plate::heap;
use super::sketch::{Mood, Part, Pen, bar, dot, label, oval};
use crate::clean_plate::{Event, Kind, World};
use crate::shared::ink::{Ink, Place};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::Random;

/// The most bits in the air at once.
const MOST: usize = 260;
const MOST_POPUPS: usize = 7;

/// Seconds a caught vegetable takes to hop on to the pile, and a banked one to leave it.
const HOP: f32 = 0.26;
const LEAP: f32 = 0.42;

#[derive(Clone, Copy)]
enum Look {
    Crumb(Color),
    Sprinkle(Color),
    Cream(Color),
    Star,
    Shard,
    Morsel(Kind),
}

struct Bit {
    look: Look,
    pos: Vec2,
    vel: Vec2,
    fall: f32,
    spin: f32,
    age: f32,
    life: f32,
    size: f32,
}

/// A bin that has just swallowed something: it snaps shut, hops and drops away.
struct Snap {
    pos: Vec2,
    age: f32,
    /// It swallowed a vegetable, and is sorry.
    sorry: bool,
}

/// A vegetable on its way to the pile or to the lunchbox.
struct Hop {
    kind: Kind,
    from: Vec2,
    to: Option<Vec2>,
    /// Below zero, it has yet to leave.
    age: f32,
}

struct Popup {
    pos: Vec2,
    age: f32,
    text: String,
    size: f32,
    colour: Color,
}

pub struct Effects {
    bits: Vec<Bit>,
    snaps: Vec<Snap>,
    hops: Vec<Hop>,
    popups: Vec<Popup>,
    random: Random,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            bits: Vec::new(),
            snaps: Vec::new(),
            hops: Vec::new(),
            popups: Vec::new(),
            random: Random::new(77),
        }
    }
}

impl Effects {
    fn bit(&mut self, look: Look, pos: Vec2, vel: Vec2, life: f32, size: f32) {
        if self.bits.len() < MOST {
            let spin = self.random.spread(9.0);
            self.bits.push(Bit {
                look,
                pos,
                vel,
                fall: 700.0,
                spin,
                age: 0.0,
                life,
                size,
            });
        }
    }

    /// Throws bits out from a place.
    fn spray(&mut self, at: Vec2, count: usize, speed: f32, look: impl Fn(usize) -> Look) {
        for i in 0..count {
            let way = Vec2::from_angle(self.random.range(0.0, std::f32::consts::TAU));
            let vel = way * speed * self.random.range(0.4, 1.0) - vec2(0.0, speed * 0.35);
            let life = self.random.range(0.45, 0.8);
            let size = self.random.range(0.7, 1.25);
            self.bit(look(i), at + way * 8.0, vel, life, size);
        }
    }

    fn popup(&mut self, pos: Vec2, text: String, size: f32, colour: Color) {
        if self.popups.len() == MOST_POPUPS {
            self.popups.remove(0);
        }
        self.popups.push(Popup {
            pos,
            age: 0.0,
            text,
            size,
            colour,
        });
    }

    pub fn confetti(&mut self, at: Vec2, count: usize) {
        self.spray(at, count, 520.0, |i| {
            Look::Sprinkle(SWEETS[i % SWEETS.len()])
        });
    }

    fn tumble(&mut self, pile: &[Kind], from: usize, at: Vec2) {
        for (i, &kind) in pile.iter().enumerate().skip(from) {
            let off = heap(i, 0.0);
            let vel = vec2(
                off.x * 3.0 + self.random.spread(130.0),
                self.random.range(-420.0, -200.0),
            );
            self.bit(Look::Morsel(kind), at + vec2(off.x, -off.y), vel, 1.1, 1.0);
        }
    }

    /// Shows an event. `pile` is what the plate carried just before it.
    pub fn react(&mut self, event: &Event, world: &World, pile: &[Kind]) {
        let plate = world.plate.pos;
        match *event {
            Event::Caught { at, kind, points } => {
                let peas = if kind == Kind::PeaPod { 3 } else { 1 };
                for i in 0..peas {
                    self.hops.push(Hop {
                        kind,
                        from: at + vec2(20.0 * (i as f32 - (peas - 1) as f32 / 2.0), 0.0),
                        to: None,
                        age: 0.0,
                    });
                }
                self.spray(at, 5, 190.0, |_| Look::Star);
                self.popup(at - vec2(0.0, 30.0), format!("+{points}"), 20.0, LIME);
            }
            Event::Binned { at, kind, points } => {
                self.snaps.push(Snap {
                    pos: at,
                    age: 0.0,
                    sorry: false,
                });
                let crumb = crumbs(kind);
                self.spray(at, 9, 300.0, |i| match kind {
                    Kind::Doughnut if i % 2 == 0 => Look::Sprinkle(SWEETS[i % SWEETS.len()]),
                    Kind::IceCream | Kind::Jelly => Look::Cream(crumb),
                    _ => Look::Crumb(crumb),
                });
                self.popup(at - vec2(0.0, 34.0), format!("+{points}"), 22.0, SUN);
            }
            Event::Wobbled { at } => {
                self.spray(at, 5, 220.0, |_| Look::Cream(TOMATO));
            }
            Event::Wasted { at, kind, run } => {
                self.snaps.push(Snap {
                    pos: at,
                    age: 0.0,
                    sorry: true,
                });
                self.spray(at, 6, 200.0, |_| Look::Crumb(crumbs(kind)));
                let text = if run > 0 { "OH NO!" } else { "OOPS" };
                self.popup(at - vec2(0.0, 34.0), text.into(), 22.0, STEEL_LIT);
            }
            Event::RunGrew { times } => {
                let at = plate - vec2(0.0, 120.0);
                self.popup(at, format!("X{times}"), 46.0, SUN);
                self.confetti(plate, 12);
            }
            Event::Cracked { at, kind, spilt } => {
                self.hops.clear();
                self.spray(plate, 16, 420.0, |_| Look::Shard);
                self.spray(at, 10, 320.0, |_| Look::Cream(crumbs(kind)));
                self.tumble(pile, pile.len().saturating_sub(spilt), plate);
            }
            Event::Toppled { spilt } => {
                self.hops.clear();
                self.tumble(pile, pile.len().saturating_sub(spilt), plate);
                self.popup(plate - vec2(0.0, 110.0), "WHOOPS!".into(), 28.0, PINK);
            }
            Event::Banked { at, points, .. } => {
                self.hops.clear();
                for (i, &kind) in pile.iter().enumerate() {
                    let off = heap(i, world.plate.lean);
                    self.hops.push(Hop {
                        kind,
                        from: plate + vec2(off.x, -off.y),
                        to: Some(at),
                        age: -0.022 * i as f32,
                    });
                }
                let size = 30.0 + (points as f32 / 100.0).min(20.0);
                self.popup(at - vec2(0.0, 80.0), format!("+{points}"), size, MINT);
            }
            Event::PodBurst { at } => {
                self.spray(at, 9, 260.0, |_| Look::Crumb(FOREST));
            }
            Event::Melted { at } => self.spray(at, 4, 110.0, |_| Look::Cream(PINK)),
            Event::MouseStole { at } => self.spray(at, 4, 150.0, |_| Look::Star),
            Event::MouseScared { at, points } => {
                self.spray(at, 8, 260.0, |_| Look::Star);
                self.popup(at - vec2(0.0, 40.0), format!("+{points}"), 24.0, SUN);
            }
            Event::PlateMended => {
                self.spray(plate, 12, 260.0, |_| Look::Star);
            }
            Event::CakeHit { at } => self.spray(at, 6, 260.0, |i| {
                Look::Cream(if i % 2 == 0 { WHITE } else { PINK })
            }),
            Event::TierDown { at, .. } => {
                for off in [-70.0, 0.0, 70.0] {
                    self.spray(at + vec2(off, -20.0), 12, 430.0, |i| {
                        if i % 3 == 0 {
                            Look::Crumb(WAFFLE)
                        } else {
                            Look::Cream(if i % 2 == 0 { WHITE } else { PINK })
                        }
                    });
                }
            }
            Event::Won => {
                for x in [420.0, 640.0, 860.0] {
                    self.confetti(vec2(x, 240.0), 40);
                }
            }
            _ => {}
        }
    }

    pub fn update(&mut self, dt: f32) {
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel.y += bit.fall * dt;
            bit.pos += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for snap in &mut self.snaps {
            snap.age += dt;
        }
        self.snaps.retain(|snap| snap.age < 0.6);
        for hop in &mut self.hops {
            hop.age += dt;
        }
        self.hops
            .retain(|hop| hop.age < if hop.to.is_some() { LEAP } else { HOP });
        for popup in &mut self.popups {
            popup.age += dt;
        }
        self.popups.retain(|popup| popup.age < 0.9);
    }

    /// How many of the plate's vegetables are still in the air.
    pub fn arriving(&self) -> usize {
        self.hops.iter().filter(|hop| hop.to.is_none()).count()
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering, world: &World) {
        for bit in &self.bits {
            draw_bit(ink, bit);
        }
        for snap in &self.snaps {
            draw_snap(ink, snap);
        }

        let landing = world.plate.pile.len().saturating_sub(self.arriving());
        let mut order = 0;
        for hop in &self.hops {
            let (to, time) = match hop.to {
                Some(to) => (to, LEAP),
                None => {
                    let off = heap(landing + order, world.plate.lean);
                    order += 1;
                    (world.plate.pos + vec2(off.x, -off.y), HOP)
                }
            };
            let t = (hop.age / time).clamp(0.0, 1.0);
            let arc = 4.0 * t * (1.0 - t) * 46.0;
            let at = hop.from.lerp(to, t) - vec2(0.0, arc);
            let size = if hop.to.is_some() {
                1.1 - 0.4 * t
            } else {
                1.7 - 0.7 * t
            };
            let place = Place::new(at).turned(t * 5.0).scaled(size, size);
            foods::morsel(&mut Pen::with(ink, place), hop.kind);
        }

        for popup in &self.popups {
            let t = popup.age / 0.9;
            // It springs up, and shrinks away: fading would show its outline through it.
            let grow = 1.0 + 0.5 * (-popup.age * 14.0).exp();
            let size = popup.size * grow * ((1.0 - t) * 5.0).min(1.0);
            if size < 3.0 {
                continue;
            }
            let style = Style::new(size, popup.colour).weight(0.22).centred();
            let at = popup.pos - vec2(0.0, 46.0 * t + size / 2.0);
            label(
                ink,
                letters,
                &popup.text,
                at,
                &style,
                3.0 * (size / popup.size).min(1.0),
            );
        }
    }
}

fn draw_bit(ink: &mut Ink, bit: &Bit) {
    let t = bit.age / bit.life;
    let size = bit.size * (1.0 - t * t * 0.8);
    let place = Place::new(bit.pos)
        .turned(bit.spin * bit.age)
        .scaled(size, size);
    let mut pen = Pen::with(ink, place);
    match bit.look {
        Look::Crumb(colour) => {
            let chip = [vec2(-4.0, -3.0), vec2(4.0, -2.0), vec2(1.0, 4.0)];
            pen.figure_with(&[Part::Slab(&chip, 2.0, colour)], 2.2);
        }
        Look::Sprinkle(colour) => {
            pen.figure_with(&[bar((-5.0, 0.0), (5.0, 0.0), 5.5, colour)], 1.8)
        }
        Look::Cream(colour) => pen.figure_with(&[dot(0.0, 0.0, 6.5, colour)], 2.2),
        Look::Star => star(&mut pen, 9.0),
        Look::Shard => {
            let shard = [vec2(-9.0, -6.0), vec2(8.0, -4.0), vec2(0.0, 9.0)];
            pen.figure_with(&[Part::Slab(&shard, 1.5, WHITE)], 2.8);
        }
        Look::Morsel(kind) => {
            let mut whole = pen.within(Vec2::ZERO, 1.25, 0.0);
            foods::morsel(&mut whole, kind);
        }
    }
}

fn draw_snap(ink: &mut Ink, snap: &Snap) {
    let t = snap.age;
    let lid = (1.0 - t * 16.0).max(0.0);
    // It gulps wide as the lid shuts, then jumps and shrinks away.
    let gulp = (-t * 10.0).exp();
    let shrink = 1.0 - ((t - 0.35) / 0.25).clamp(0.0, 1.0);
    let hop = if snap.sorry {
        -60.0 * t
    } else {
        120.0 * t - 420.0 * t * t
    };
    let size = 1.5 * shrink;
    let place = Place::new(snap.pos - vec2(0.0, hop))
        .turned(0.25 * (t * 34.0).sin() * (1.0 - t).max(0.0))
        .scaled(size * (1.0 + 0.55 * gulp), size * (1.0 - 0.3 * gulp));
    let mood = if snap.sorry { Mood::Worried } else { Mood::Joy };
    foods::bin(&mut Pen::with(ink, place), lid, mood);
}

pub fn star(pen: &mut Pen, size: f32) {
    let s = size;
    for (line, colour) in [(2.4, INK), (0.0, SUN)] {
        for turn in [0.0, std::f32::consts::FRAC_PI_2] {
            let mut arm = pen.within(Vec2::ZERO, 1.0, turn);
            let long = [
                vec2(-s, 0.0),
                vec2(0.0, -s * 0.3),
                vec2(s, 0.0),
                vec2(0.0, s * 0.3),
            ];
            arm.parts(&[Part::Slab(&long, 1.0 + line, colour)]);
        }
    }
}

/// Melted ice cream on the cloth.
pub fn puddle(ink: &mut Ink, at: Vec2, age: f32) {
    let spread = 1.0 - 0.8 * (-age * 5.0).exp();
    let place = Place::new(at).scaled(spread, spread);
    let mut pen = Pen::with(ink, place);
    pen.figure_with(
        &[
            oval(0.0, 0.0, 44.0, 22.0, PINK),
            oval(-34.0, 8.0, 17.0, 11.0, PINK),
            oval(32.0, -10.0, 19.0, 11.0, PINK),
            dot(50.0, 12.0, 6.0, PINK),
        ],
        3.0,
    );
    pen.parts(&[
        oval(-12.0, 7.0, 20.0, 5.0, CREAM),
        oval(20.0, 4.0, 5.0, 3.0, CREAM),
        oval(5.0, -12.0, 24.0, 4.0, ROSE),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clean_plate::LANE;

    /// The gauges on either side are drawn over the effects.
    #[test]
    fn the_stars_for_a_new_plate_are_not_hidden_by_the_gauges() {
        let mut effects = Effects::default();
        effects.react(&Event::PlateMended, &World::new(1, 1), &[]);
        assert!(!effects.bits.is_empty());
        for bit in &effects.bits {
            assert!((LANE.0..LANE.1).contains(&bit.pos.x), "{}", bit.pos);
        }
    }
}
