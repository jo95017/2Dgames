//! The dinner table and everything on it, stepped at a steady rate.

use macroquad::math::{Vec2, vec2};

use super::autopilot;
use super::cake::Cake;
use super::course::{COURSE_TIME, Course};
use super::events::Event;
use super::food::{Food, Kind};
use super::mouse::Mouse;
use super::plate::Plate;
use super::skill::Skill;
use super::waves::{Arrival, Waves};
use super::{Input, LANE};

mod meetings;

/// Seconds before the first food, while pictures show what to do.
const READY_TIME: f32 = 3.4;

pub const BIN_SPEED: f32 = 640.0;

/// The table slides a little slower than the food on it.
const TABLE: f32 = 0.8;

const PUDDLE: Vec2 = vec2(62.0, 40.0);

/// Seconds of sliding after a puddle.
const SLIDE: f32 = 0.2;

/// Seconds after which the cake serves treats alone, and they are worth nothing. Without an
/// end to its points it would pay to leave the cake standing.
const CAKE_TIME: f32 = 120.0;

/// Seconds before ice cream leaves its puddle.
const MELT_TIME: f32 = 1.1;

/// Seconds a tap waits for the next bin to be ready.
const PATIENCE: f32 = 0.18;

/// Good shots and catches in a row to raise the multiplier, and the most it reaches.
const RUN_STEP: u32 = 8;
const MOST_TIMES: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Pictures show what to do.
    Ready,
    Serving,
    Cake,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy)]
pub struct Bin {
    pub pos: Vec2,
    pub age: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Lunchbox {
    pub pos: Vec2,
    /// Seconds since it was filled.
    pub full: Option<f32>,
}

#[derive(Debug, Clone, Copy)]
pub struct Puddle {
    pub pos: Vec2,
    pub age: f32,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    pub course: Course,
    pub time: f32,
    /// Seconds since the course, or the cake, began.
    pub course_time: f32,
    /// Seconds since the end.
    pub ended: f32,
    /// How far the table has slid.
    pub slid: f32,

    pub plate: Plate,
    /// Plates left, with the one in play.
    pub plates: u32,
    pub score: u32,
    /// Good shots and catches since a vegetable was last wasted.
    pub run: u32,

    pub foods: Vec<Food>,
    pub bins: Vec<Bin>,
    pub puddles: Vec<Puddle>,
    pub lunchbox: Option<Lunchbox>,
    pub mouse: Option<Mouse>,
    pub cake: Option<Cake>,

    /// None on a bare table.
    waves: Option<Waves>,
    until_mouse: f32,
    until_bin: f32,
    /// Seconds for which a tap still asks for a bin.
    asked: f32,
    serial: u32,
    events: Vec<Event>,
}

/// Whether two places are within an oval of each other.
fn meets(a: Vec2, b: Vec2, reach: Vec2) -> bool {
    ((a - b) / reach).length_squared() < 1.0
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        let skill = Skill::new(level);
        Self {
            skill,
            phase: Phase::Ready,
            course: Course::Breakfast,
            time: 0.0,
            course_time: 0.0,
            ended: 0.0,
            slid: 0.0,
            plate: Plate::default(),
            plates: skill.plates,
            score: 0,
            run: 0,
            foods: Vec::new(),
            bins: Vec::new(),
            puddles: Vec::new(),
            lunchbox: None,
            mouse: None,
            cake: None,
            waves: Some(Waves::new(seed)),
            until_mouse: 3.0,
            until_bin: 0.0,
            asked: 0.0,
            serial: 0,
            events: Vec::new(),
        }
    }

    /// A table on which nothing arrives, to try things out on.
    pub fn bare(level: u8) -> Self {
        Self {
            phase: Phase::Serving,
            waves: None,
            ..Self::new(level, 0)
        }
    }

    pub fn put(&mut self, kind: Kind, x: f32, y: f32) {
        self.serve(kind, vec2(x, y), x);
    }

    pub fn put_lunchbox(&mut self, x: f32, y: f32) {
        self.lunchbox = Some(Lunchbox {
            pos: vec2(x, y),
            full: None,
        });
    }

    pub fn put_puddle(&mut self, x: f32, y: f32) {
        self.puddles.push(Puddle {
            pos: vec2(x, y),
            age: 0.0,
        });
    }

    pub fn put_cake(&mut self) {
        self.phase = Phase::Cake;
        self.course_time = 0.0;
        self.cake = Some(Cake::new(&self.skill));
        self.events.push(Event::CakeArrived);
    }

    /// Skips to a course.
    pub fn put_course(&mut self, course: Course) {
        self.phase = Phase::Serving;
        self.course = course;
        self.course_time = 0.0;
        self.until_mouse = 3.0;
        if let Some(waves) = &mut self.waves {
            waves.begin(course);
        }
        self.events.push(Event::CourseBegan(course));
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost)
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn autopilot(&self) -> Input {
        autopilot::play(self)
    }

    /// How fast food slides now.
    pub fn fall_speed(&self) -> f32 {
        self.skill.fall * self.course.haste()
    }

    /// What everything is worth, times over, thanks to the run.
    pub fn times(&self) -> u32 {
        (1 + self.run / RUN_STEP).min(MOST_TIMES)
    }

    /// How far the run is towards the next rise, from 0 to 1.
    pub fn towards_rise(&self) -> f32 {
        if self.times() == MOST_TIMES {
            1.0
        } else {
            (self.run % RUN_STEP) as f32 / RUN_STEP as f32
        }
    }

    /// What the pile would earn in a lunchbox now.
    pub fn pile_worth(&self) -> u32 {
        let count = self.plate.pile.len() as u32;
        count * (10 + 2 * count) * self.times()
    }

    /// Whether a treat would crack a plate at `at`.
    pub fn would_crack(&self, at: Vec2, food: &Food) -> bool {
        food.kind.is_treat() && meets(at, food.pos, self.skill.hurt)
    }

    /// Whether the cake has been left standing too long to give points for its food.
    fn cake_is_stale(&self) -> bool {
        self.phase == Phase::Cake && self.course_time > CAKE_TIME
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.course_time += dt;
        if self.is_over() {
            self.ended += dt;
        }
        if self.phase == Phase::Ready && self.time >= READY_TIME {
            self.put_course(Course::Breakfast);
        }

        self.slide(dt);
        if self.phase != Phase::Lost {
            self.move_plate(input, dt);
        }
        if !self.is_over() {
            self.fire(input, dt);
            self.meet_bins();
            self.meet_plate();
            self.run_mouse(dt);
            self.go_on(dt);
        }
        self.clear_away();
    }

    /// Slides everything down the table, and bins up it.
    fn slide(&mut self, dt: f32) {
        let fall = self.fall_speed();
        let table = fall * TABLE;
        self.slid += table * dt;

        for food in &mut self.foods {
            food.slide(fall, dt);
        }
        for bin in &mut self.bins {
            bin.pos.y -= BIN_SPEED * dt;
            bin.age += dt;
        }
        for puddle in &mut self.puddles {
            puddle.pos.y += table * dt;
            puddle.age += dt;
        }
        if let Some(lunchbox) = &mut self.lunchbox {
            lunchbox.pos.y += fall * dt;
            lunchbox.full = lunchbox.full.map(|age| age + dt);
        }
        if let Some(cake) = &mut self.cake {
            cake.glide(dt);
        }

        self.melt();
        self.burst_pods();
    }

    fn melt(&mut self) {
        if !self.skill.melts {
            return;
        }
        for food in &mut self.foods {
            if food.kind == Kind::IceCream && !food.melted && food.age > MELT_TIME {
                food.melted = true;
                self.puddles.push(Puddle {
                    pos: food.pos,
                    age: 0.0,
                });
                self.events.push(Event::Melted { at: food.pos });
            }
        }
    }

    fn burst_pods(&mut self) {
        let ripe = |food: &Food| food.kind == Kind::PeaPod && food.pos.y > food.bursts_at;
        while let Some(i) = self.foods.iter().position(ripe) {
            let at = self.foods.swap_remove(i).pos;
            for (across, up) in [(-88.0, 0.0), (0.0, 26.0), (88.0, 0.0)] {
                let goal = (at.x + across).clamp(LANE.0 + 24.0, LANE.1 - 24.0);
                self.serve(Kind::Pea, at - vec2(0.0, up), goal);
            }
            self.events.push(Event::PodBurst { at });
        }
    }

    fn serve(&mut self, kind: Kind, at: Vec2, goal: f32) {
        self.serial += 1;
        self.foods.push(Food::new(self.serial, kind, at, goal));
    }

    fn move_plate(&mut self, input: &Input, dt: f32) {
        let before = self.plate.vel.x;
        self.plate.glide(input.across, input.upward, dt);

        let at = self.plate.pos;
        if self.puddles.iter().any(|p| meets(at, p.pos, PUDDLE)) {
            if self.plate.slipping == 0.0 {
                self.events.push(Event::Slipped);
            }
            self.plate.slipping = SLIDE;
        }

        let jolt = self.plate.vel.x - before;
        // A pile that has been counted at the end stays up.
        if self.plate.rock(jolt, &self.skill, dt) && !self.is_over() {
            let spilt = self.plate.spill();
            self.events.push(Event::Toppled { spilt });
        }
    }

    fn fire(&mut self, input: &Input, dt: f32) {
        self.until_bin = (self.until_bin - dt).max(0.0);
        self.asked = if input.tap {
            PATIENCE
        } else {
            (self.asked - dt).max(0.0)
        };

        let wanted = self.asked > 0.0 || (input.fire && self.skill.repeats);
        if wanted && self.until_bin == 0.0 {
            self.until_bin = self.skill.reload;
            self.asked = 0.0;
            let at = self.plate.pos - vec2(0.0, 40.0);
            self.bins.push(Bin { pos: at, age: 0.0 });
            self.events.push(Event::Fired { at });
        }
    }

    /// Sends what is due, and moves from course to course.
    fn go_on(&mut self, dt: f32) {
        let treats_only = self.cake_is_stale();
        let Some(waves) = &mut self.waves else {
            return;
        };
        if self.phase == Phase::Ready {
            return;
        }

        if self.phase == Phase::Serving && self.course_time >= COURSE_TIME {
            if self.plates < self.skill.plates {
                self.plates += 1;
                self.events.push(Event::PlateMended);
            }
            match self.course.next() {
                Some(course) => self.put_course(course),
                None => self.put_cake(),
            }
            return;
        }

        let hungry = self.plate.pile.is_empty() || self.lunchbox.is_some();
        let from = self.cake.as_ref().map(|cake| cake.pos - vec2(0.0, 24.0));
        for arrival in waves.step(dt, &self.skill, self.course, hungry) {
            match arrival {
                Arrival::Lunchbox { x } => self.put_lunchbox(x, -60.0),
                Arrival::Food { kind, .. } if treats_only && !kind.is_treat() => {}
                Arrival::Food { kind, x, roll } => {
                    self.serve(kind, from.unwrap_or(vec2(x, -50.0)), x);
                    if let (Some(roll), Some(food)) = (roll, self.foods.last_mut()) {
                        food.roll = roll;
                    }
                }
            }
        }
    }

    fn clear_away(&mut self) {
        self.foods.retain(|food| food.pos.y < 780.0);
        self.bins.retain(|bin| bin.pos.y > -40.0);
        self.puddles.retain(|puddle| puddle.pos.y < 780.0);
        if self.lunchbox.is_some_and(|lunchbox| lunchbox.pos.y > 800.0) {
            self.lunchbox = None;
        }
        if self.mouse.as_ref().is_some_and(Mouse::is_gone) {
            self.mouse = None;
        }
    }
}
