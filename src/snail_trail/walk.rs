//! The snail's way along a list of orders.

use macroquad::math::{DVec2, Vec2, dvec2};

use super::order::{Order, spell_out};
use super::picture::{FIELD, Picture};

/// Steps a second, and degrees.
const PACE: f32 = 4.5;
const TURNING: f32 = 260.0;
/// The least time that an order takes, so that it can be seen to light up.
const LEAST: f32 = 0.14;
/// Orders done at that pace before the snail warms up, and how much faster it goes then.
const WARM: usize = 14;
const BRISK: f32 = 2.6;

/// How far off the paving the snail goes before it stops.
const OVER: f32 = 0.7;

/// Where the snail is, and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snail {
    pub at: Vec2,
    /// Degrees clockwise from straight up. It may be more than 360, or less than 0.
    pub facing: f32,
}

/// One order, done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub order: Order,
    /// Where in the list it is written.
    pub index: usize,
    pub from: Snail,
    pub to: Snail,
    /// Whether it drew something that is not in the picture.
    pub strays: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Walk {
    pub steps: Vec<Step>,
    /// Steps finished, and seconds since the next was begun.
    pub done: usize,
    pub doing: f32,
}

/// One step that way.
pub fn ahead(facing: i32) -> DVec2 {
    let (sin, cos) = f64::from(facing).to_radians().sin_cos();
    dvec2(sin, -cos)
}

impl Walk {
    /// What a list would do with this picture. It ends where the snail leaves the paving.
    pub fn new(list: &[Order], picture: &Picture) -> Self {
        let (mut at, mut facing) = (picture.start.as_dvec2(), i32::from(picture.facing));
        let snail = |at: DVec2, facing: i32| Snail {
            at: at.as_vec2(),
            facing: facing as f32,
        };
        let mut steps = Vec::new();
        for (index, order) in spell_out(list) {
            let from = snail(at, facing);
            match order {
                Order::Forward(long) => at += ahead(facing) * f64::from(long),
                Order::Left(angle) => facing -= i32::from(angle),
                Order::Right(angle) => facing += i32::from(angle),
                Order::Repeat(_) | Order::End => {}
            }
            let to = snail(at, facing);
            let drew = matches!(order, Order::Forward(_));
            let strays = drew && !picture.holds(from.at, to.at);
            steps.push(Step {
                order,
                index,
                from,
                to,
                strays,
            });
            let low = Vec2::splat(-OVER);
            let on = to.at.cmpge(low).all() && to.at.cmple(FIELD - low).all();
            if !on {
                break;
            }
        }
        Self {
            steps,
            done: 0,
            doing: 0.0,
        }
    }

    /// Takes up another list. What the two have in common from the start stays drawn.
    pub fn change(&mut self, other: Walk) {
        let same = self
            .steps
            .iter()
            .zip(&other.steps)
            .take_while(|(one, two)| one.order == two.order)
            .count();
        if same <= self.done {
            self.doing = 0.0;
            self.done = same;
        }
        self.steps = other.steps;
    }

    pub fn is_over(&self) -> bool {
        self.done >= self.steps.len()
    }

    /// The step being done.
    pub fn current(&self) -> Option<&Step> {
        self.steps.get(self.done)
    }

    fn lasts(&self, step: &Step) -> f32 {
        let long = match step.order {
            Order::Forward(long) => f32::from(long) / PACE,
            Order::Left(angle) | Order::Right(angle) => f32::from(angle) / TURNING,
            Order::Repeat(_) | Order::End => 0.0,
        };
        long.max(LEAST)
    }

    /// Goes on for `dt` seconds, `hurry` times as fast. True if a step was finished, or begun.
    pub fn go(&mut self, dt: f32, hurry: f32) -> bool {
        let Some(step) = self.current() else {
            return false;
        };
        let lasts = self.lasts(step);
        let begun = self.doing == 0.0;
        let warm = if self.done >= WARM { BRISK } else { 1.0 };
        self.doing += dt * hurry * warm;
        if self.doing >= lasts {
            self.done += 1;
            self.doing = 0.0;
        }
        begun
    }

    /// How much of the current step is done, from 0 to 1.
    fn share(&self) -> f32 {
        self.current()
            .map_or(0.0, |step| (self.doing / self.lasts(step)).clamp(0.0, 1.0))
    }

    /// Where the snail is now. None if the list is empty.
    pub fn snail(&self) -> Option<Snail> {
        let Some(step) = self.current() else {
            return self.steps.last().map(|step| step.to);
        };
        let share = self.share();
        Some(Snail {
            at: step.from.at.lerp(step.to.at, share),
            facing: step.from.facing + (step.to.facing - step.from.facing) * share,
        })
    }

    /// The lines drawn so far.
    pub fn trail(&self) -> Vec<(Vec2, Vec2)> {
        let drew = |step: &&Step| matches!(step.order, Order::Forward(_));
        let mut lines: Vec<(Vec2, Vec2)> = self.steps[..self.done]
            .iter()
            .filter(drew)
            .map(|step| (step.from.at, step.to.at))
            .collect();
        if let (Some(step), Some(snail)) = (self.current().filter(drew), self.snail())
            && self.doing > 0.0
        {
            lines.push((step.from.at, snail.at));
        }
        lines
    }

    /// Where in the list the first step that strayed is written, out of those begun.
    pub fn strayed(&self) -> Option<usize> {
        let begun = self.done + usize::from(self.doing > 0.0);
        let steps = self.steps.iter().take(begun);
        steps
            .filter(|step| step.strays)
            .map(|step| step.index)
            .next()
    }
}
