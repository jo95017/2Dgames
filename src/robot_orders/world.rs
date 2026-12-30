//! A whole game: ten rooms, and a list to write for each.

use super::events::Event;
use super::maker::{self, Puzzle};
use super::order::{LONGEST, Lists, Order, Place, spell_out};
use super::room::{Cell, Robot, Room, State, Stumble};
use super::skill::Skill;
use crate::shared::random::Random;

pub const ROOMS: usize = 10;

/// Batteries at the start.
const BATTERIES: u32 = 3;

/// Seconds for one order, for later ones in a long list, and for any in a hurry.
const PACE: f32 = 0.46;
const BRISK: f32 = 0.3;
const HURRIED: f32 = 0.13;
/// Orders done before the robot steps up its pace.
const WARM: usize = 14;

/// Seconds that a new room, a robot sitting down, a robot charging and a spent battery are
/// shown.
const ARRIVING: f32 = 1.4;
const SITTING: f32 = 1.7;
const CHARGING: f32 = 2.6;
const SWAPPING: f32 = 2.2;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// Something done to the lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    /// Puts an order in at the cursor.
    Add(Order),
    /// Puts in a Repeat and its End, with the cursor between them.
    Loop(u8),
    /// Changes how many times the Repeat before the cursor goes round.
    Times(u8),
    /// Takes out the order before the cursor.
    Rub,
    /// Empties the list that the cursor is in.
    Clear,
    /// Moves the cursor along its list.
    Move(i32),
    /// Puts the cursor in a list, before an order.
    Pick(usize, usize),
    /// Moves the cursor to the other list.
    Swap,
    /// Sends the robot off, or hurries it along.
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
    Running,
    /// The robot has gone wrong, and sits where it is.
    Sitting,
    Charging,
    /// A battery is spent on another room.
    Swapping,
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
    pub batteries: u32,
    /// Which room, from 1.
    pub number: usize,
    pub room: Room,
    pub robot: Robot,
    pub lists: Lists,
    /// Which list is being written, and how many of its orders are before the cursor.
    pub cursor: Place,
    /// Tries at this room that came to nothing.
    pub failures: u32,
    /// Why the robot last sat down.
    pub stumble: Stumble,
    pub hurried: bool,
    state: State,
    /// What is left of the lists, spelt out, and how far the robot has got.
    script: Vec<(Place, Order)>,
    done: usize,
    /// Seconds since the robot began the order it is doing.
    pub doing: f32,
    /// What the robot is running into.
    pub bumped: Option<Stumble>,
    answer: Lists,
    spaces: [usize; 2],
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_room(level, seed, 1)
    }

    /// A game that begins at a later room, for tests and pictures.
    pub fn at_room(level: u8, seed: u64, number: usize) -> Self {
        let skill = Skill::new(level);
        let number = number.clamp(1, ROOMS);
        let mut random = Random::new(seed ^ (number as u64) << 32 ^ u64::from(level) << 40);
        let puzzle = maker::make(&skill, number, &mut random);
        let state = puzzle.room.state();
        Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            score: 0,
            batteries: BATTERIES,
            number,
            room: puzzle.room,
            robot: state.robot,
            lists: Lists::default(),
            cursor: (0, 0),
            failures: 0,
            stumble: Stumble::NoMoreOrders,
            hurried: false,
            state,
            script: Vec::new(),
            done: 0,
            doing: 0.0,
            bumped: None,
            answer: puzzle.answer,
            spaces: puzzle.spaces,
            random,
            events: vec![Event::RoomStarted],
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    /// The orders given at this skill.
    pub fn orders(&self) -> &'static [Order] {
        self.skill.orders
    }

    /// How long each list may be. The second has no spaces at the skills without one.
    pub fn spaces(&self) -> [usize; 2] {
        self.spaces
    }

    /// Lists that solve this room.
    pub fn answer(&self) -> &Lists {
        &self.answer
    }

    /// None if there are as many as you like.
    pub fn tries_left(&self) -> Option<u32> {
        self.skill
            .tries
            .map(|tries| tries.saturating_sub(self.failures))
    }

    pub fn bolts_left(&self) -> &[Cell] {
        &self.state.bolts
    }

    pub fn is_open(&self, door: usize) -> bool {
        self.state.open.get(door).copied().unwrap_or(false)
    }

    /// The order that the robot is doing: which list it is in, and where.
    pub fn running(&self) -> Option<Place> {
        if self.phase != Phase::Running {
            return None;
        }
        self.script
            .get(self.done.saturating_sub(1))
            .map(|&(place, _)| place)
    }

    /// Seconds that the order being done takes.
    pub fn pace(&self) -> f32 {
        match self.hurried {
            true => HURRIED,
            false if self.done > WARM => BRISK,
            false => PACE,
        }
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
            Phase::Running => {
                self.hurried |= input.edit == Some(Edit::Go);
                self.doing += dt;
                if self.doing >= self.pace() {
                    self.finish_order();
                }
            }
            Phase::Sitting if self.phase_time > SITTING => self.get_up(),
            Phase::Charging if self.phase_time > CHARGING => {
                if self.number == ROOMS {
                    self.enter(Phase::Won);
                    self.events.push(Event::Won);
                } else {
                    self.number += 1;
                    self.new_room();
                }
            }
            Phase::Swapping if self.phase_time > SWAPPING => self.new_room(),
            _ => {}
        }
    }

    // --- writing -------------------------------------------------------------------------

    fn edit(&mut self, edit: Edit) {
        let (which, at) = self.cursor;
        let long = self.lists[which].len();
        let changed = match edit {
            Edit::Go => {
                self.set_off();
                return;
            }
            Edit::Add(order) => self.put_in(&[order], 1),
            Edit::Loop(times) => self.put_in(&[Order::Repeat(times.clamp(2, 9)), Order::End], 1),
            Edit::Times(times) => self.change_times(times),
            Edit::Rub if at > 0 => {
                self.lists[which].remove(at - 1);
                self.cursor.1 -= 1;
                self.events.push(Event::Rubbed);
                return;
            }
            Edit::Clear if long > 0 => {
                self.lists[which].clear();
                self.cursor.1 = 0;
                self.events.push(Event::Rubbed);
                return;
            }
            Edit::Rub | Edit::Clear => false,
            Edit::Move(by) => {
                self.cursor.1 = at.saturating_add_signed(by as isize).min(long);
                return;
            }
            Edit::Pick(list, index) if self.spaces.get(list).is_some_and(|&spaces| spaces > 0) => {
                self.cursor = (list, index.min(self.lists[list].len()));
                return;
            }
            Edit::Swap if self.spaces[1] > 0 => {
                self.cursor = (1 - which, self.lists[1 - which].len());
                return;
            }
            Edit::Pick(..) | Edit::Swap => return,
        };
        self.events.push(if changed {
            Event::Written
        } else {
            Event::Refused
        });
    }

    /// Whether an order may be written at all, and in this list.
    fn allows(&self, order: Order, which: usize) -> bool {
        let given = |wanted: fn(&Order) -> bool| self.orders().iter().any(wanted);
        match order {
            // The second list may not call itself, or it would never end.
            Order::Call => which == 0 && self.orders().contains(&Order::Call),
            Order::Repeat(times) => {
                (2..=9).contains(&times) && given(|order| matches!(order, Order::Repeat(_)))
            }
            Order::End => given(|order| matches!(order, Order::Repeat(_))),
            order => self.orders().contains(&order),
        }
    }

    fn put_in(&mut self, orders: &[Order], along: usize) -> bool {
        let (which, at) = self.cursor;
        let list = &self.lists[which];
        let fits = list.len() + orders.len() <= self.spaces[which];
        if !fits || !orders.iter().all(|&order| self.allows(order, which)) {
            return false;
        }
        self.lists[which].splice(at..at, orders.iter().copied());
        self.cursor.1 += along;
        true
    }

    fn change_times(&mut self, times: u8) -> bool {
        let (which, at) = self.cursor;
        let before = self.lists[which][..at]
            .iter_mut()
            .rev()
            .find(|order| matches!(order, Order::Repeat(_)));
        match before {
            Some(order) if (2..=9).contains(&times) => {
                *order = Order::Repeat(times);
                true
            }
            _ => false,
        }
    }

    // --- running -------------------------------------------------------------------------

    fn set_off(&mut self) {
        self.script = spell_out(&self.lists);
        if self.script.is_empty() {
            self.events.push(Event::Refused);
            return;
        }
        self.done = 0;
        self.hurried = false;
        self.enter(Phase::Running);
        self.events.push(Event::SetOff);
        self.next_order();
    }

    fn next_order(&mut self) {
        self.doing = 0.0;
        if self.done >= LONGEST {
            self.sit_down(Stumble::TiredOut);
            return;
        }
        let Some(&(place, order)) = self.script.get(self.done) else {
            self.sit_down(Stumble::NoMoreOrders);
            return;
        };
        self.done += 1;
        let (bolts, open) = (self.state.bolts.clone(), self.state.open.clone());
        if let Err(why) = self.state.obey(&self.room, order) {
            // It runs into whatever it is before it sits down.
            self.robot = self.state.robot;
            self.bumped = Some(why);
            self.events.push(Event::Bumped);
            return;
        }
        self.robot = self.state.robot;
        let Robot { at, way } = self.robot;
        self.events.push(Event::Did {
            order,
            place,
            at,
            way,
        });
        if self.state.bolts.len() < bolts.len() {
            self.events.push(Event::BoltTaken { at });
        }
        for (i, door) in self.room.doors.iter().enumerate() {
            if self.state.open[i] && !open[i] {
                self.events.push(Event::DoorOpened { at: door.at });
            }
        }
    }

    fn finish_order(&mut self) {
        if let Some(why) = self.bumped.take() {
            self.sit_down(why);
            return;
        }
        if !self.state.is_done(&self.room) {
            self.next_order();
            return;
        }
        let saved = 3_u32.saturating_sub(self.failures);
        let unused: usize = (0..2).map(|i| self.spaces[i] - self.lists[i].len()).sum();
        let points = (100 + 40 * saved + 10 * unused as u32) * self.skill.points();
        self.score += points;
        self.events.push(Event::Charged { points });
        self.enter(Phase::Charging);
    }

    fn sit_down(&mut self, why: Stumble) {
        self.stumble = why;
        self.failures += 1;
        self.events.push(Event::SatDown { why });
        self.enter(Phase::Sitting);
    }

    /// Back to the start, with the list as it was. Or to another room, if that was the last
    /// try.
    fn get_up(&mut self) {
        if self.tries_left() != Some(0) {
            self.state = self.room.state();
            self.robot = self.state.robot;
            self.enter(Phase::Writing);
            return;
        }
        self.batteries -= 1;
        if self.batteries == 0 {
            self.enter(Phase::Lost);
            self.events.push(Event::Lost);
        } else {
            self.enter(Phase::Swapping);
            self.events.push(Event::BatterySpent);
        }
    }

    fn new_room(&mut self) {
        let mut puzzle = maker::make(&self.skill, self.number, &mut self.random);
        while puzzle.room == self.room {
            puzzle = maker::make(&self.skill, self.number, &mut self.random);
        }
        let Puzzle {
            room,
            answer,
            spaces,
        } = puzzle;
        self.state = room.state();
        self.robot = self.state.robot;
        self.room = room;
        self.answer = answer;
        self.spaces = spaces;
        self.lists = Lists::default();
        self.cursor = (0, 0);
        self.failures = 0;
        self.enter(Phase::Arriving);
        self.events.push(Event::RoomStarted);
    }
}
