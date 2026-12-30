//! Sparks, stars and points that float up.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::palette::{CORAL, GLOW, GOLD, MINT, PAPER, RUBY, SOOT, WHITE};
use super::room::{Plan, star};
use crate::robot_orders::{Event, World};
use crate::shared::ink::{Ink, fade};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::chip;
use crate::shared::random::hash;

const FALL: f32 = 640.0;

struct Bit {
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    colour: Color,
}

#[derive(Default)]
pub struct Effects {
    bits: Vec<Bit>,
    twinkles: Vec<(Vec2, f32)>,
    /// Points, where they rise from, and how old they are.
    words: Option<(String, Vec2, f32)>,
    pub shake: f32,
    count: i64,
}

impl Effects {
    fn chance(&mut self) -> f32 {
        self.count += 1;
        hash(25, self.count)
    }

    fn scatter(&mut self, at: Vec2, count: usize, speed: f32, colours: &[Color]) {
        for k in 0..count {
            let angle = -TAU / 2.0 * self.chance();
            let quick = speed * (0.4 + 0.6 * self.chance());
            let bit = Bit {
                at,
                vel: Vec2::from_angle(angle) * quick,
                age: 0.0,
                life: 0.4 + 0.7 * self.chance(),
                size: 5.0 + 6.0 * self.chance(),
                colour: colours[k % colours.len()],
            };
            self.bits.push(bit);
        }
    }

    fn twinkle(&mut self, at: Vec2, count: usize, reach: f32) {
        for k in 0..count {
            let off = Vec2::from_angle(TAU * self.chance()) * reach * self.chance();
            self.twinkles.push((at + off, -0.07 * k as f32));
        }
    }

    pub fn react(&mut self, event: &Event, world: &World) {
        let plan = Plan::of(&world.room);
        let robot = plan.at(world.robot.at);
        match *event {
            Event::Bumped => {
                self.shake = 0.7;
                self.scatter(robot - vec2(0.0, 30.0), 14, 260.0, &[GOLD, PAPER, CORAL]);
            }
            Event::BoltTaken { at } => {
                self.twinkle(plan.at(at) - vec2(0.0, 20.0), 9, plan.cell * 0.6);
            }
            Event::DoorOpened { at } => {
                self.scatter(plan.at(at), 12, 200.0, &[RUBY, WHITE]);
            }
            Event::Charged { points } => {
                self.scatter(robot, 46, 560.0, &[MINT, GOLD, GLOW, WHITE, CORAL]);
                self.twinkle(robot, 14, plan.cell * 1.5);
                self.words = Some((points.to_string(), robot - vec2(0.0, plan.cell), 0.0));
            }
            Event::RoomStarted => self.words = None,
            _ => {}
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.shake = (self.shake - 2.4 * dt).max(0.0);
        for bit in &mut self.bits {
            bit.age += dt;
            bit.vel.y += FALL * dt;
            bit.at += bit.vel * dt;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for (_, age) in &mut self.twinkles {
            *age += dt;
        }
        self.twinkles.retain(|(_, age)| *age < 0.7);
        if let Some((_, _, age)) = &mut self.words {
            *age += dt;
        }
        self.words.take_if(|(_, _, age)| *age > 2.0);
    }

    pub fn draw(&self, ink: &mut Ink, letters: &Lettering) {
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            chip(ink, bit.at, bit.size * (0.4 + 0.6 * left), bit.colour);
        }
        for &(at, age) in self.twinkles.iter().filter(|(_, age)| *age > 0.0) {
            let size = 22.0 * (age / 0.7 * TAU / 2.0).sin();
            star(ink, at, size, GOLD);
            star(ink, at, size * 0.55, WHITE);
        }
        if let Some((text, from, age)) = &self.words {
            let clear = ((2.0 - age) * 2.0).min(1.0);
            let at = vec2(from.x, (from.y - 34.0 * age).max(24.0));
            let edge = Style::new(46.0, fade(SOOT, clear)).weight(0.38).centred();
            letters.write(ink, text, at, &edge);
            let style = Style::new(46.0, fade(GOLD, clear)).weight(0.2).centred();
            letters.write(ink, text, at, &style);
        }
    }
}
