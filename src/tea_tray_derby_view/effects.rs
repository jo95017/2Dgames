//! Snow in the air, feathers, stars, paper, and points on their way up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, Vec3, vec2, vec3};
use macroquad::prelude::Color;

use super::palette::{CORAL, GOLD, MINT, Mountain, SKY, SOOT, WHITE, pen};
use super::riders::{self, star};
use super::view::{ACROSS, View};
use crate::shared::ink::{Ink, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{chip, raised};
use crate::shared::random::hash;
use crate::tea_tray_derby::{Event, Kind, Phase, RIVALS, TRAY, World};

const FALL: f32 = 260.0;
/// Enough to look like a good deal of snow, and few enough to draw.
const MOST: usize = 90;

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Puff,
    Paper,
    Feather,
    Star,
}

struct Bit {
    /// Across, down the course, and up.
    at: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    size: f32,
    look: Look,
    colour: Color,
}

struct Note {
    at: Vec2,
    text: String,
    colour: Color,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    notes: Vec<Note>,
    /// Things that have been run into, and how lately, from 1 to 0.
    knocks: Vec<(usize, f32)>,
    pub shake: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(61, self.count)
    }

    fn spread(&mut self, size: f32) -> f32 {
        (self.chance() * 2.0 - 1.0) * size
    }

    fn throw(&mut self, look: Look, at: Vec3, vel: Vec3, size: f32, life: f32, colour: Color) {
        if self.bits.len() < MOST {
            self.bits.push(Bit {
                at,
                vel,
                age: 0.0,
                life,
                size,
                look,
                colour,
            });
        }
    }

    /// A cloud of one thing from a place on the snow.
    fn burst(&mut self, look: Look, at: Vec2, count: usize, force: f32, colours: &[Color]) {
        for k in 0..count {
            let vel = vec3(
                self.spread(force),
                self.spread(force),
                force * (0.4 + 0.7 * self.chance()),
            );
            let (size, life) = (5.0 + 7.0 * self.chance(), 0.6 + 0.6 * self.chance());
            let place = vec3(at.x + self.spread(TRAY), at.y + self.spread(8.0), 6.0);
            self.throw(look, place, vel, size, life, colours[k % colours.len()]);
        }
    }

    fn say(&mut self, at: Vec2, text: String, colour: Color) {
        self.notes.push(Note {
            at,
            text,
            colour,
            age: 0.0,
        });
    }

    /// How lately a thing was run into, from 1 to 0.
    pub fn knock(&self, thing: usize) -> f32 {
        self.knocks
            .iter()
            .find(|(k, _)| *k == thing)
            .map_or(0.0, |&(_, left)| left)
    }

    pub fn react(&mut self, event: &Event, world: &World, mountain: &Mountain) {
        let place = |who: Option<usize>| {
            let sled = who.map_or(&world.player, |k| &world.rivals[k].sled);
            vec2(sled.x, sled.along)
        };
        let snow = [WHITE, mountain.heap[1]];
        match *event {
            Event::RunStarted => {
                *self = Self {
                    count: self.count,
                    ..Self::default()
                }
            }
            Event::Tumbled { who, on } => {
                let here = place(who);
                let hit = (0..world.course.things.len()).min_by(|&a, &b| {
                    let far = |k: usize| {
                        let thing = &world.course.things[k];
                        vec2(thing.at(world.run_time), thing.along).distance(here)
                    };
                    far(a).total_cmp(&far(b))
                });
                if let Some(thing) = hit {
                    self.knocks.retain(|(k, _)| *k != thing);
                    self.knocks.push((thing, 1.0));
                }
                self.burst(Look::Puff, here, 16, 120.0, &snow);
                let there = here + vec2(0.0, 40.0);
                match on {
                    Kind::Goose => self.burst(
                        Look::Feather,
                        there,
                        14,
                        110.0,
                        &[WHITE, mix(WHITE, SKY, 0.4)],
                    ),
                    Kind::Tree => self.burst(Look::Puff, there, 12, 90.0, &snow),
                    Kind::Rock => self.burst(Look::Star, there, 5, 120.0, &[GOLD]),
                }
                if who.is_none() {
                    self.shake = 0.5;
                }
            }
            Event::Bumped { who, with, hard } if hard > 0.2 => {
                let middle = (place(who) + place(Some(with))) / 2.0;
                self.burst(Look::Star, middle, 3, 90.0, &[GOLD]);
            }
            Event::ThroughGate { points, .. } => {
                let here = place(None);
                self.burst(Look::Paper, here, 16, 130.0, &[GOLD, MINT, CORAL, WHITE]);
                self.say(here, format!("+{points}"), GOLD);
            }
            Event::TookOff { who } => self.burst(Look::Puff, place(who), 7, 80.0, &snow),
            Event::Landed { who } => self.burst(Look::Puff, place(who), 15, 110.0, &snow),
            Event::IntoDeepSnow => self.burst(Look::Puff, place(None), 18, 130.0, &snow),
            Event::Home { who } => {
                self.burst(Look::Paper, place(Some(who)), 8, 120.0, &mountain.bunting);
            }
            Event::Finished { points, .. } => {
                self.burst(Look::Paper, place(None), 46, 190.0, &mountain.bunting);
                self.say(place(None), format!("+{points}"), GOLD);
            }
            _ => {}
        }
    }

    /// What trays throw up as they go.
    pub fn spray(&mut self, world: &World, braking: bool) {
        if !matches!(world.phase, Phase::Racing | Phase::Home | Phase::Short) {
            return;
        }
        for who in 0..=RIVALS {
            let sled = riders::sled(world, who);
            let fast = sled.speed / world.skill.speed;
            if sled.is_flying() || fast < 0.15 || (sled.along - world.player.along).abs() > 700.0 {
                continue;
            }
            let slews = (sled.sideways / world.skill.turn).abs();
            let hard = if who == RIVALS && braking { 1.0 } else { slews };
            if self.chance() > 0.16 * fast + 0.4 * hard {
                continue;
            }
            let side = if slews > 0.25 {
                -sled.sideways.signum()
            } else {
                self.spread(1.0).signum()
            };
            let at = vec3(sled.x + side * TRAY * 0.9, sled.along - 4.0, 2.0);
            let vel = vec3(
                side * (20.0 + 60.0 * hard) + self.spread(14.0),
                sled.speed * if braking { 0.9 } else { 0.35 },
                46.0 + 60.0 * hard * self.chance(),
            );
            let size = 4.0 + 5.0 * self.chance() + 3.0 * hard;
            let colour = if world.course.is_icy(sled.along) {
                SKY
            } else {
                WHITE
            };
            self.throw(Look::Puff, at, vel, size, 0.5, colour);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 1.8 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            let light = matches!(bit.look, Look::Feather | Look::Paper);
            bit.vel.z -= FALL * dt * if light { 0.5 } else { 1.0 };
            if light {
                bit.vel *= 1.0 - 1.6 * dt;
            }
            bit.at += bit.vel * dt;
            bit.at.z = bit.at.z.max(0.0);
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for note in &mut self.notes {
            note.age += dt;
        }
        self.notes.retain(|note| note.age < 1.2);
        for (_, left) in &mut self.knocks {
            *left -= dt / 1.6;
        }
        self.knocks.retain(|(_, left)| *left > 0.0);
    }

    /// Snow in the air, which is drawn behind the kittens so that it never hides a face.
    pub fn draw_snow(&self, ink: &mut Ink, view: &View, mountain: &Mountain) {
        for bit in self.bits.iter().filter(|bit| bit.look == Look::Puff) {
            let at = view.above(bit.at.x, bit.at.y, bit.at.z);
            let left = 1.0 - bit.age / bit.life;
            let radius = bit.size * ACROSS * (0.35 + 0.65 * left);
            let ball = |at: Vec2, radius: f32| -> [Vec2; 8] {
                std::array::from_fn(|k| at + Vec2::from_angle(k as f32 * TAU / 8.0) * radius)
            };
            // White on white needs an edge.
            ink.hard = true;
            ink.convex(&ball(at + vec2(1.2, 1.6), radius), mountain.heap[1]);
            ink.hard = false;
            ink.convex(&ball(at, radius * 0.86), bit.colour);
        }
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering, view: &View, mountain: &Mountain) {
        for bit in &self.bits {
            let at = view.above(bit.at.x, bit.at.y, bit.at.z);
            let left = 1.0 - bit.age / bit.life;
            let size = bit.size * ACROSS;
            match bit.look {
                Look::Puff => {}
                Look::Paper => chip(ink, at, size * (0.5 + 0.5 * left), bit.colour),
                Look::Feather => {
                    let way = Vec2::from_angle(bit.age * 5.0 + bit.size) * size;
                    let thin = way.perp() * 0.28;
                    ink.convex(&[at - way, at + thin, at + way, at - thin], SOOT);
                    ink.convex(
                        &[
                            at - way * 0.8,
                            at + thin * 0.6,
                            at + way * 0.8,
                            at - thin * 0.6,
                        ],
                        bit.colour,
                    );
                }
                Look::Star => star(
                    &mut pen(ink, mountain.light, at, 1.0),
                    Vec2::ZERO,
                    size * left,
                    bit.age * 3.0,
                ),
            }
        }
        for note in &self.notes {
            let rise = 46.0 * (1.0 - (1.0 - note.age / 1.2).powi(2));
            let at = view.at(note.at.x, note.at.y) - vec2(0.0, 92.0 + rise);
            let style = Style::new(30.0, note.colour).weight(0.21).centred();
            raised(ink, letters, &note.text, at, &style, SOOT);
        }
    }
}
