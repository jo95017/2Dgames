//! A picture to copy: lines on the paving, and where the snail begins.

use macroquad::math::{DVec2, Vec2, vec2};

use super::order::{Order, spell_out};
use super::pictures;
use super::skill::Skill;
use super::walk::ahead;
use crate::shared::random::Random;

/// How wide and how high the paving is, in steps.
pub const FIELD: Vec2 = vec2(14.0, 10.0);

/// How far a trail may be from a line and still be on it.
const NEAR: f32 = 0.05;
/// How far apart the places are at which that is looked into.
const APART: f32 = 0.1;

pub type Line = (Vec2, Vec2);

#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub name: &'static str,
    /// As the snail would draw them by the answer. Some may be drawn twice.
    pub lines: Vec<Line>,
    pub start: Vec2,
    /// Which way the snail faces at the start, in degrees clockwise from straight up.
    pub facing: u16,
    pub(super) answer: Vec<Order>,
    pub(super) spaces: usize,
}

fn from_line(point: Vec2, (a, b): Line) -> f32 {
    let along = (point - a).dot(b - a) / (b - a).length_squared();
    point.distance(a.lerp(b, along.clamp(0.0, 1.0)))
}

/// Whether the whole of a line is on some others.
fn is_covered((a, b): Line, by: &[Line]) -> bool {
    let count = (a.distance(b) / APART).ceil().max(1.0) as usize;
    (0..=count).all(|k| {
        let point = a.lerp(b, k as f32 / count as f32);
        by.iter().any(|&line| from_line(point, line) < NEAR)
    })
}

impl Picture {
    /// One of the pictures for a skill, perhaps the other way round.
    pub fn new(skill: &Skill, which: usize, random: &mut Random) -> Self {
        let (name, orders) = pictures::of(skill.level)[which];
        let mut answer = pictures::read(orders);
        if random.unit() < 0.5 {
            for order in &mut answer {
                *order = match *order {
                    Order::Left(angle) => Order::Right(angle),
                    Order::Right(angle) => Order::Left(angle),
                    other => other,
                };
            }
        }
        Self::from_answer(name, answer, skill)
    }

    fn from_answer(name: &'static str, answer: Vec<Order>, skill: &Skill) -> Self {
        let (mut at, mut facing) = (DVec2::ZERO, 0);
        let mut lines = Vec::new();
        for (_, order) in spell_out(&answer) {
            match order {
                Order::Forward(long) => {
                    let from = at;
                    at += ahead(facing) * f64::from(long);
                    lines.push((from.as_vec2(), at.as_vec2()));
                }
                Order::Left(angle) => facing -= i32::from(angle),
                Order::Right(angle) => facing += i32::from(angle),
                Order::Repeat(_) | Order::End => {}
            }
        }

        // In the middle of the paving.
        let ends = || lines.iter().flat_map(|&(a, b)| [a, b]);
        let low = ends().fold(Vec2::MAX, Vec2::min);
        let high = ends().fold(Vec2::MIN, Vec2::max);
        let start = (FIELD - (high + low)) / 2.0;
        for line in &mut lines {
            line.0 += start;
            line.1 += start;
        }

        let spaces = answer.len() + skill.spare;
        Self {
            name,
            lines,
            start,
            facing: 0,
            answer,
            spaces,
        }
    }

    /// Whether a line is all on the picture.
    pub fn holds(&self, from: Vec2, to: Vec2) -> bool {
        is_covered((from, to), &self.lines)
    }

    /// Whether a trail is all of the picture, and nothing else.
    pub fn is_drawn_by(&self, trail: &[Line]) -> bool {
        trail.iter().all(|&line| is_covered(line, &self.lines))
            && self.lines.iter().all(|&line| is_covered(line, trail))
    }
}
