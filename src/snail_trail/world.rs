//! A whole game: ten pictures, and a programme to write for each.

use macroquad::math::Vec2;

use super::code::{self, Fault, Word};
use super::events::Event;
use super::order::Order;
use super::picture::Picture;
use super::pictures;
use super::skill::Skill;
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

/// The most digits in a row: a turn, and then how many times a bracket is done.
const DIGITS: usize = 5;

/// Something done to the programme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Puts a character in at the cursor.
    Type(char),
    /// Takes out the character before the cursor.
    Rub,
    Clear,
    /// Moves the cursor along the programme.
    Move(i32),
    /// Puts the cursor after this many characters.
    Pick(usize),
    /// Plays the programme, or hurries the snail along.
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
    /// The trail is not the picture. The programme and the trail stay.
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
    /// The programme: letters, digits and brackets, and nothing else.
    pub code: String,
    /// How many characters are before the cursor.
    pub cursor: usize,
    /// What is wrong with the programme, if it could not be played.
    pub fault: Option<Fault>,
    /// Tries at this picture that came to nothing.
    pub failures: u32,
    /// Which word of the programme first left the picture in the last try.
    pub marked: Option<usize>,
    pub hurried: bool,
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
            code: String::new(),
            cursor: 0,
            fault: None,
            failures: 0,
            marked: None,
            hurried: false,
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

    /// How many letters and brackets the programme may have.
    pub fn spaces(&self) -> usize {
        self.picture.spaces
    }

    /// How many it has.
    pub fn used(&self) -> usize {
        self.code.chars().filter(|&key| code::counts(key)).count()
    }

    /// The programme in words: each letter or bracket with its number.
    pub fn words(&self) -> Vec<Word> {
        code::words(&self.code, &self.skill)
    }

    /// Orders that draw this picture.
    pub fn answer(&self) -> &[Order] {
        &self.picture.answer
    }

    /// None if there are as many as you like.
    pub fn tries_left(&self) -> Option<u32> {
        let tries = self.skill.tries?;
        Some(tries.saturating_sub(self.failures))
    }

    /// Where the snail is, and which way it faces. It waits at the start until it is sent off.
    pub fn snail(&self) -> Snail {
        let walk = (self.phase != Phase::Writing).then_some(&self.walk);
        walk.and_then(|walk| walk.snail()).unwrap_or(Snail {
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

    /// Which word of the programme the snail is doing.
    pub fn running(&self) -> Option<usize> {
        let last = self.walk.steps.last();
        (self.phase == Phase::Drawing)
            .then(|| self.walk.current().or(last).map(|step| step.index))
            .flatten()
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
        let long = self.code.len();
        match edit {
            Edit::Go => self.set_off(),
            Edit::Move(by) => {
                self.cursor = self.cursor.saturating_add_signed(by as isize).min(long);
            }
            Edit::Pick(place) => self.cursor = place.min(long),
            Edit::Type(key) => {
                if self.has_room_for(key) {
                    self.code.insert(self.cursor, key);
                    self.cursor += 1;
                    self.rewrite(Event::Written);
                } else {
                    self.events.push(Event::Refused);
                }
            }
            Edit::Rub if self.cursor > 0 => {
                self.cursor -= 1;
                self.code.remove(self.cursor);
                self.rewrite(Event::Rubbed);
            }
            Edit::Clear if long > 0 => {
                self.code.clear();
                self.cursor = 0;
                self.rewrite(Event::Rubbed);
            }
            Edit::Rub | Edit::Clear => self.events.push(Event::Refused),
        }
    }

    /// Whether a key may be typed. What it then means is looked into when it is played.
    fn has_room_for(&self, key: char) -> bool {
        if code::counts(key) {
            let bracket = matches!(key, '(' | ')');
            return self.used() < self.spaces() && (!bracket || self.skill.nesting > 0);
        }
        // All the digits that this one would stand among.
        let digit = |key: &char| key.is_ascii_digit();
        let before = self.code[..self.cursor].chars().rev().take_while(digit);
        let after = self.code[self.cursor..].chars().take_while(digit);
        digit(&key) && before.count() + after.count() < DIGITS
    }

    /// The programme is not what it was, so the marks no longer mean anything.
    fn rewrite(&mut self, event: Event) {
        self.marked = None;
        self.fault = None;
        self.events.push(event);
    }

    // --- drawing -------------------------------------------------------------------------

    fn set_off(&mut self) {
        let list = match code::read(&self.code, &self.skill) {
            Ok(list) => list,
            Err(fault) => {
                self.events.push(Event::Senseless(fault.why));
                self.fault = Some(fault);
                return;
            }
        };
        let walk = Walk::new(&list, &self.picture);
        if walk.steps.is_empty() {
            self.events.push(Event::Refused);
            return;
        }
        self.hurried = false;
        self.marked = None;
        self.walk = walk;
        self.strayed = false;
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
        let unused = self.spaces().saturating_sub(self.used()) as u32;
        let points = (DRAWING + TRY * saved + SPACE * unused) * self.skill.points();
        self.score += points;
        self.events.push(Event::Right { points });
        self.enter(Phase::Right);
    }

    /// Back to the programme, or to another picture if that was the last try.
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
        self.code.clear();
        self.cursor = 0;
        self.failures = 0;
        self.marked = None;
        self.fault = None;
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
