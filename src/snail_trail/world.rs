//! A whole game: ten pictures, and a list to write for each.

use macroquad::math::Vec2;

use super::events::Event;
use super::order::{Order, depth, end_of};
use super::picture::Picture;
use super::pictures;
use super::skill::{LONG, Skill, TIMES};
use super::walk::{Snail, Step, Walk};
use crate::shared::random::Random;

pub const PICTURES: usize = 10;

/// Lettuces at the start.
const LETTUCES: u32 = 3;

/// Seconds that a new picture, a wrong trail, a right one and a spent lettuce are shown.
pub const ARRIVING: f32 = 1.2;
pub const WRONG: f32 = 1.5;
pub const RIGHT: f32 = 3.0;
pub const SPENT: f32 = 2.4;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// How much faster the snail goes when it is hurried along.
const HURRY: f32 = 3.0;

/// Points before the skill level multiplies them: for a picture, for each of the first three
/// tries not needed, and for each space left over.
const DRAWING: u32 = 100;
const TRY: u32 = 40;
const SPACE: u32 = 10;

/// Something done to the list, or to the numbers that go into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Puts an order in at the cursor, with the number that was used last.
    Forward,
    Left,
    Right,
    /// Puts in a Repeat and its End, with the cursor between them.
    Loop(u8),
    /// The length or the angle to use. It also changes the order before the cursor, if that is
    /// of the same kind.
    Length(u8),
    Angle(u16),
    /// Changes the Repeat before the cursor.
    Times(u8),
    /// A digit of the number of the order before the cursor. Digits typed together make one
    /// number.
    Digit(u8),
    /// The next number up or down for the order before the cursor. If that has none, turns the
    /// dial.
    Nudge(i32),
    /// Takes out the order before the cursor. A Repeat and its End go together.
    Rub,
    Clear,
    /// Moves the cursor along the list.
    Move(i32),
    /// Puts the cursor before an order.
    Pick(usize),
    /// Sends the snail off, or hurries it along.
    Go,
}

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    pub edit: Option<Edit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    Writing,
    Drawing,
    /// The trail is not the picture. The list and the trail stay.
    Wrong,
    Right,
    /// A lettuce is spent on another picture.
    Spent,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub score: u32,
    pub lettuces: u32,
    /// Which picture, from 1.
    pub number: usize,
    pub picture: Picture,
    pub list: Vec<Order>,
    /// How many orders are before the cursor.
    pub cursor: usize,
    /// What the next Forward and the next turn will be. The dial shows the angle.
    pub length: u8,
    pub angle: u16,
    /// Tries at this picture that came to nothing.
    pub failures: u32,
    /// Where in the list the last try first left the picture.
    pub marked: Option<usize>,
    pub hurried: bool,
    /// Digits typed one after another for the order before the cursor.
    typed: u16,
    walk: Walk,
    strayed: bool,
    /// Pictures in the order that they will come.
    queue: Vec<usize>,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_picture(level, seed, 1)
    }

    /// A game that begins at a later picture, for tests.
    pub fn at_picture(level: u8, seed: u64, number: usize) -> Self {
        let skill = Skill::new(level);
        let number = number.clamp(1, PICTURES);
        let mut random = Random::new(seed ^ u64::from(level) << 40);
        let queue = queue(pictures::of(skill.level).len(), &mut random);
        let picture = Picture::new(&skill, queue[number - 1], &mut random);
        Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            lettuces: LETTUCES,
            number,
            picture,
            list: Vec::new(),
            cursor: 0,
            length: 3,
            angle: 90,
            failures: 0,
            marked: None,
            hurried: false,
            typed: 0,
            walk: Walk::default(),
            strayed: false,
            queue,
            random,
            events: vec![Event::PictureStarted],
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// How long the list may be.
    pub fn spaces(&self) -> usize {
        self.picture.spaces
    }

    /// A list that draws this picture.
    pub fn answer(&self) -> &[Order] {
        &self.picture.answer
    }

    /// None if there are as many as you like.
    pub fn tries_left(&self) -> Option<u32> {
        let tries = self.skill.tries?;
        Some(tries.saturating_sub(self.failures))
    }

    /// Where the snail is, and which way it faces.
    pub fn snail(&self) -> Snail {
        self.walk.snail().unwrap_or(Snail {
            at: self.picture.start,
            facing: f32::from(self.picture.facing),
        })
    }

    /// The lines drawn so far. After a wrong try they stay until the next one.
    pub fn trail(&self) -> Vec<(Vec2, Vec2)> {
        self.walk.trail()
    }

    /// The step that the snail is doing, or about to.
    pub fn doing(&self) -> Option<&Step> {
        self.walk.current()
    }

    /// Where in the list the order that the snail is doing is written.
    pub fn running(&self) -> Option<usize> {
        let moving = self.phase == Phase::Drawing || (self.at_once() && !self.walk.is_over());
        let last = self.walk.steps.last();
        moving
            .then(|| self.walk.current().or(last).map(|step| step.index))
            .flatten()
    }

    /// Whether the snail is drawing what is written as it is written.
    fn at_once(&self) -> bool {
        self.skill.at_once && self.phase == Phase::Writing
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Writing),
            Phase::Writing => {
                if let Some(edit) = input.edit {
                    self.edit(edit);
                }
                if self.at_once() {
                    self.follow(dt);
                    if self.walk.is_over() && self.picture.is_drawn_by(&self.walk.trail()) {
                        self.finish();
                    }
                }
            }
            Phase::Drawing => {
                self.hurried |= input.edit == Some(Edit::Go);
                self.follow(dt);
                if self.walk.is_over() {
                    self.judge();
                }
            }
            Phase::Wrong if self.phase_time > WRONG => self.try_again(),
            Phase::Right if self.phase_time > RIGHT => {
                if self.number == PICTURES {
                    self.enter(Phase::Won);
                    self.events.push(Event::Won);
                } else {
                    self.number += 1;
                    self.new_picture();
                }
            }
            Phase::Spent if self.phase_time > SPENT => self.new_picture(),
            _ => {}
        }
    }

    // --- writing -------------------------------------------------------------------------

    fn edit(&mut self, edit: Edit) {
        if !matches!(edit, Edit::Digit(_)) {
            self.typed = 0;
        }
        let long = self.list.len();
        let changed = match edit {
            Edit::Go => {
                self.set_off();
                return;
            }
            Edit::Move(by) => {
                self.cursor = self.cursor.saturating_add_signed(by as isize).min(long);
                return;
            }
            Edit::Pick(index) => {
                self.cursor = index.min(long);
                return;
            }
            Edit::Rub | Edit::Clear => {
                self.rub(edit == Edit::Clear);
                return;
            }
            Edit::Forward => self.put_in(&[Order::Forward(self.length)]),
            Edit::Left => self.put_in(&[Order::Left(self.angle)]),
            Edit::Right => self.put_in(&[Order::Right(self.angle)]),
            Edit::Loop(times) => {
                let times = times.clamp(2, TIMES);
                depth(&self.list, self.cursor) < self.skill.nesting
                    && self.put_in(&[Order::Repeat(times), Order::End])
            }
            Edit::Length(long) => self.set_length(long),
            Edit::Angle(angle) => self.set_angle(angle),
            Edit::Times(times) => self.set_times(times),
            Edit::Digit(digit) => self.type_digit(digit),
            Edit::Nudge(by) => self.nudge(by),
        };
        if changed {
            self.rewrite();
            self.events.push(Event::Written);
        } else {
            self.events.push(Event::Refused);
        }
    }

    /// The list is not what it was, so the mark no longer means anything.
    fn rewrite(&mut self) {
        self.marked = None;
        if self.skill.at_once {
            self.walk.change(Walk::new(&self.list, &self.picture));
            self.strayed = self.walk.strayed().is_some();
        }
    }

    fn put_in(&mut self, orders: &[Order]) -> bool {
        if self.list.len() + orders.len() > self.spaces() {
            return false;
        }
        self.list
            .splice(self.cursor..self.cursor, orders.iter().copied());
        self.cursor += 1;
        true
    }

    fn rub(&mut self, all: bool) {
        if all {
            self.list.clear();
            self.cursor = 0;
        } else if self.cursor > 0 {
            self.cursor -= 1;
            match self.list[self.cursor] {
                Order::Repeat(_) => {
                    let end = end_of(&self.list, self.cursor);
                    self.list.remove(end);
                }
                Order::End => {
                    let begin = (0..self.cursor)
                        .rev()
                        .find(|&at| end_of(&self.list, at) == self.cursor);
                    if let Some(begin) = begin {
                        self.list.remove(begin);
                        self.cursor -= 1;
                    }
                }
                _ => {}
            }
            self.list.remove(self.cursor);
        } else {
            self.events.push(Event::Refused);
            return;
        }
        self.rewrite();
        self.events.push(Event::Rubbed);
    }

    /// The order before the cursor.
    fn last(&mut self) -> Option<&mut Order> {
        self.list[..self.cursor].last_mut()
    }

    fn set_length(&mut self, long: u8) -> bool {
        if !(1..=LONG).contains(&long) {
            return false;
        }
        self.length = long;
        if let Some(Order::Forward(now)) = self.last() {
            *now = long;
        }
        true
    }

    fn set_angle(&mut self, angle: u16) -> bool {
        if !self.skill.allows_turn(angle) {
            return false;
        }
        self.angle = angle;
        if let Some(Order::Left(now) | Order::Right(now)) = self.last() {
            *now = angle;
        }
        true
    }

    /// Changes the Repeat just before the cursor, or the one that the cursor is inside.
    fn set_times(&mut self, times: u8) -> bool {
        if !(2..=TIMES).contains(&times) {
            return false;
        }
        let around = (0..self.cursor).rev().find(|&at| {
            matches!(self.list[at], Order::Repeat(_)) && end_of(&self.list, at) >= self.cursor
        });
        match around {
            Some(at) => {
                self.list[at] = Order::Repeat(times);
                true
            }
            None => false,
        }
    }

    fn set_number(&mut self, number: u16) -> bool {
        let small = u8::try_from(number).unwrap_or(0);
        match self.last() {
            Some(Order::Forward(_)) => self.set_length(small),
            Some(Order::Left(_) | Order::Right(_)) => self.set_angle(number),
            Some(Order::Repeat(_)) => self.set_times(small),
            Some(Order::End) | None => false,
        }
    }

    /// The first digits of a number may not be allowed by themselves, so they are only kept.
    fn type_digit(&mut self, digit: u8) -> bool {
        let digit = u16::from(digit.min(9));
        let together = (self.typed * 10 + digit) % 1_000;
        if self.set_number(together) {
            self.typed = together;
            return true;
        }
        // Not a number that goes on from the last, so perhaps one that begins again.
        let longer = self.typed > 0 && together < 360;
        self.typed = if longer { together } else { digit };
        self.set_number(digit)
    }

    fn nudge(&mut self, by: i32) -> bool {
        let next = |now: u8, most: u8, least: u8| {
            (i32::from(now) + by.signum()).clamp(i32::from(least), i32::from(most)) as u8
        };
        match self.last().copied() {
            Some(Order::Forward(long)) => self.set_length(next(long, LONG, 1)),
            Some(Order::Repeat(times)) => self.set_times(next(times, TIMES, 2)),
            _ => {
                let turns = self.skill.turns;
                let now = self.angle;
                let angle = if by > 0 {
                    turns.iter().copied().find(|&turn| turn > now)
                } else {
                    turns.iter().rev().copied().find(|&turn| turn < now)
                };
                // Round from the end to the beginning.
                let ends = if by > 0 { turns.first() } else { turns.last() };
                self.set_angle(angle.or(ends.copied()).unwrap_or(now))
            }
        }
    }

    // --- drawing -------------------------------------------------------------------------

    fn set_off(&mut self) {
        let walk = Walk::new(&self.list, &self.picture);
        if walk.steps.is_empty() {
            self.events.push(Event::Refused);
            return;
        }
        self.hurried = false;
        self.marked = None;
        if self.skill.at_once {
            // Most of it is drawn already.
            self.walk.change(walk);
        } else {
            self.walk = walk;
            self.strayed = false;
        }
        self.enter(Phase::Drawing);
        self.events.push(Event::SetOff);
    }

    fn follow(&mut self, dt: f32) {
        let step = self.walk.current().copied();
        let hurry = if self.hurried { HURRY } else { 1.0 };
        let begun = self.walk.go(dt, hurry);
        if let Some(Step { order, index, .. }) = step.filter(|_| begun) {
            self.events.push(Event::Began { order, index });
        }
        if !self.strayed && self.walk.strayed().is_some() {
            self.strayed = true;
            self.events.push(Event::Strayed);
        }
    }

    fn judge(&mut self) {
        if self.picture.is_drawn_by(&self.walk.trail()) {
            self.finish();
            return;
        }
        self.failures += 1;
        self.marked = self.walk.strayed();
        let strayed = self.marked.is_some();
        self.events.push(Event::WentWrong { strayed });
        self.enter(Phase::Wrong);
    }

    fn finish(&mut self) {
        let saved = 3_u32.saturating_sub(self.failures);
        let unused = (self.spaces() - self.list.len()) as u32;
        let points = (DRAWING + TRY * saved + SPACE * unused) * self.skill.points();
        self.score += points;
        self.events.push(Event::Right { points });
        self.enter(Phase::Right);
    }

    /// Back to the list, or to another picture if that was the last try.
    fn try_again(&mut self) {
        if self.tries_left() != Some(0) {
            self.enter(Phase::Writing);
            return;
        }
        self.lettuces -= 1;
        if self.lettuces == 0 {
            self.enter(Phase::Lost);
            self.events.push(Event::Lost);
        } else {
            self.enter(Phase::Spent);
            self.events.push(Event::LettuceSpent);
            // The one that was given up goes to the end, and an unused one takes its place.
            let spare = self.queue.remove(PICTURES);
            let old = std::mem::replace(&mut self.queue[self.number - 1], spare);
            self.queue.push(old);
        }
    }

    fn new_picture(&mut self) {
        self.picture = Picture::new(&self.skill, self.queue[self.number - 1], &mut self.random);
        self.list.clear();
        self.cursor = 0;
        self.failures = 0;
        self.marked = None;
        self.typed = 0;
        self.walk = Walk::default();
        self.strayed = false;
        self.enter(Phase::Arriving);
        self.events.push(Event::PictureStarted);
    }
}

/// Ten pictures out of `count`, easiest first, and then the rest in case they are needed.
fn queue(count: usize, random: &mut Random) -> Vec<usize> {
    let mut chosen: Vec<usize> = (0..count).collect();
    let mut spare = Vec::new();
    while chosen.len() > PICTURES {
        let at = (random.unit() * chosen.len() as f32) as usize;
        spare.push(chosen.remove(at));
    }
    chosen.extend(spare);
    chosen
}
