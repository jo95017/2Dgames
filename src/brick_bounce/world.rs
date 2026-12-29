//! The whole state of a game, and one step of it.

mod breaking;
mod catching;
mod flight;

use super::ball::Ball;
use super::bricks::Brick;
use super::events::Event;
use super::gifts::{Bag, Gift};
use super::skill::Skill;
use super::walls::{self, WALLS};
use super::{LEFT, RIGHT};
use crate::shared::random::Random;

pub const BAT_TALL: f32 = 20.0;

/// Where the net hangs, under the bat.
pub const NET_Y: f32 = 702.0;

/// Seconds a cleared wall, a won game and a lost one stay in view.
const CLEARED: f32 = 1.9;
const WON: f32 = 5.0;
const LOST: f32 = 1.8;

/// What the player is doing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Held: -1 is left, 1 is right.
    pub steer: f32,
    /// Where the mouse is, only when it has just moved.
    pub pointer: Option<f32>,
    pub launch: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A ball waits on the bat.
    Serve,
    Play,
    Cleared,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct Bat {
    pub x: f32,
    pub half: f32,
    pub vel: f32,
    /// Where the mouse has sent it.
    target: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds since the phase began.
    pub phase_time: f32,
    pub time: f32,
    /// From 1 to [`WALLS`].
    pub wall: usize,
    pub bat: Bat,
    pub balls: Vec<Ball>,
    pub bricks: Vec<Brick>,
    pub gifts: Vec<Gift>,
    pub lives: u32,
    /// Balls the net will still catch.
    pub net: u32,
    pub score: u32,
    /// Bricks hit since a ball last touched the bat.
    pub run: u32,
    pub best_run: u32,

    /// Seconds left of each gift, or catches for the magnet.
    pub wide: f32,
    pub slow: f32,
    pub rush: f32,
    pub magnet: u32,

    /// Times a ball has met the bat.
    pub returns: u32,
    /// Seconds of play since a brick was last hit.
    pub idle: f32,
    wall_time: f32,
    quickness: f32,
    /// Eases towards what the slow and rush gifts ask for.
    pace: f32,
    until_gift: u32,
    bag: Bag,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_wall(level, seed, 1)
    }

    /// Starts at a later wall.
    pub fn at_wall(level: u8, seed: u64, wall: usize) -> Self {
        let skill = Skill::new(level);
        let mut world = Self {
            skill,
            phase: Phase::Serve,
            phase_time: 0.0,
            time: 0.0,
            wall: 0,
            bat: Bat {
                x: (LEFT + RIGHT) / 2.0,
                half: skill.bat,
                vel: 0.0,
                target: None,
            },
            balls: Vec::new(),
            bricks: Vec::new(),
            gifts: Vec::new(),
            lives: skill.lives,
            net: 0,
            score: 0,
            run: 0,
            best_run: 0,
            wide: 0.0,
            slow: 0.0,
            rush: 0.0,
            magnet: 0,
            returns: 0,
            idle: 0.0,
            wall_time: 0.0,
            quickness: 1.0,
            pace: 1.0,
            until_gift: 3,
            bag: Bag::new(skill.mixes_blessings()),
            random: Random::new(seed),
            events: Vec::new(),
        };
        world.build(wall.clamp(1, WALLS));
        world
    }

    fn build(&mut self, wall: usize) {
        self.wall = wall;
        self.bricks = walls::build(wall, &self.skill);
        self.wall_time = 0.0;
        self.events.push(Event::WallStarted);
        self.serve();
    }

    /// Puts one new ball on the bat, with the net mended.
    fn serve(&mut self) {
        self.balls = vec![Ball::resting(self.bat.half * 0.2)];
        self.balls[0].at = self.seat(self.bat.half * 0.2);
        self.gifts.clear();
        self.net = self.net.max(self.skill.net);
        self.run = 0;
        self.idle = 0.0;
        self.quickness = 1.0;
        self.slow = 0.0;
        self.rush = 0.0;
        self.magnet = 0;
        self.enter(Phase::Serve);
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have passed.
    pub fn is_finished(&self) -> bool {
        match self.phase {
            Phase::Won => self.phase_time > WON,
            Phase::Lost => self.phase_time > LOST,
            _ => false,
        }
    }

    pub fn ball_speed(&self) -> f32 {
        self.skill.speed * self.quickness * self.pace
    }

    /// Bricks still to break in this wall.
    pub fn remaining(&self) -> usize {
        self.bricks.iter().filter(|b| b.is_breakable()).count()
    }

    /// Whether only the last few bricks are left, for a ball to be helped to.
    pub fn is_ending(&self) -> bool {
        self.open() <= self.skill.few
    }

    fn open(&self) -> usize {
        self.bricks.iter().filter(|b| b.is_open()).count()
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        self.wall_time += dt;
        let from = self.bat.x;
        self.move_bat(input, dt);
        for brick in self.bricks.iter_mut().filter(|brick| brick.moves()) {
            brick.move_to(self.wall_time, dt);
        }

        match self.phase {
            Phase::Serve | Phase::Play => {
                if input.launch {
                    self.launch();
                }
                self.move_balls(from, dt);
                self.burn_fuses(dt);
                self.move_gifts(dt);
                self.tidy(dt);
            }
            Phase::Cleared if self.phase_time > CLEARED => {
                if self.lives < self.skill.lives {
                    self.lives = (self.lives + self.skill.mended).min(self.skill.lives);
                    self.events.push(Event::LifeWon);
                }
                self.build(self.wall + 1);
            }
            _ => {}
        }
    }

    /// Clears away what broke, and moves the wall on.
    fn tidy(&mut self, dt: f32) {
        self.bricks.retain(|brick| brick.hits > 0);
        if self.phase == Phase::Play && self.balls.iter().any(|ball| ball.resting.is_none()) {
            self.idle += dt;
            self.wide = (self.wide - dt).max(0.0);
            self.slow = (self.slow - dt).max(0.0);
            self.rush = (self.rush - dt).max(0.0);
        }

        if self.remaining() == 0 {
            self.balls.clear();
            self.gifts.clear();
            let last = self.wall == WALLS;
            self.events
                .push(if last { Event::Won } else { Event::WallCleared });
            self.enter(if last { Phase::Won } else { Phase::Cleared });
            return;
        }
        if self.open() == 0 {
            self.unlock();
        }
        if self.is_ending() && self.idle > self.skill.spark {
            self.spark();
        }

        if self.balls.is_empty() {
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 {
                self.events.push(Event::Lost);
                self.enter(Phase::Lost);
            } else {
                self.events.push(Event::LifeLost);
                self.serve();
            }
        }
    }
}
