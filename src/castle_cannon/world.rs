//! One game: eight castles, a cannon, and the pumpkins there are to fire.

use std::cell::OnceCell;

use macroquad::math::{Vec2, vec2};

use super::castle::{BOX_WIDE, Castle, Wall};
use super::events::Event;
use super::flight::{BOUNCES, Ball, Meets, PUSH, Pumpkin, STEP, Scene};
use super::land::{CASTLES, Land};
use super::skill::Skill;
use crate::shared::random::Random;

pub const CANNON_X: f32 = 112.0;
/// From the ground up to the barrel's hinge, and from there to its mouth.
const HINGE: f32 = 34.0;
const BARREL: f32 = 58.0;

const ANGLES: (f32, f32) = (5.0, 85.0);
const POWERS: (f32, f32) = (20.0, 100.0);
const START: Aim = Aim {
    angle: 45.0,
    power: 50.0,
};

/// Good shots a new castle must allow, out of about 1,100 tried.
const FEWEST: usize = 6;
/// Castles drawn before the best of them is taken as it is.
const TRIES: u32 = 40;

const ARRIVE: f32 = 1.6;
const LANDED: f32 = 0.7;
const FALLING: f32 = 3.0;
const RESTOCK: f32 = 2.2;
const ENDING: f32 = 2.6;

/// Whole degrees up from level, and whole points of power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub angle: f32,
    pub power: f32,
}

impl Aim {
    /// Moves both to the nearest whole number the cannon can take.
    fn settled(self, was: Self) -> Self {
        let settle = |value: f32, was: f32, (low, high): (f32, f32)| {
            if value.is_nan() {
                was
            } else {
                value.round().clamp(low, high)
            }
        };
        Self {
            angle: settle(self.angle, was.angle, ANGLES),
            power: settle(self.power, was.power, POWERS),
        }
    }

    fn way(self) -> Vec2 {
        let angle = self.angle.to_radians();
        vec2(angle.cos(), -angle.sin())
    }
}

/// What the player does in a step.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// Held: above nothing raises the barrel, and below lowers it.
    pub raise: f32,
    /// Held: above nothing adds power, and below takes it away.
    pub push: f32,
    /// Where the mouse aims.
    pub aim: Option<Aim>,
    pub fire: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A new castle comes into view.
    Arriving,
    Aiming,
    Flying,
    /// The shot is over and changed nothing much.
    Landed,
    /// The castle comes down.
    Falling,
    /// Another cart arrives.
    Restocking,
    Won,
    Lost,
}

/// Grows while a key is held, so that a tap moves by one and holding runs on.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Hold {
    way: f32,
    time: f32,
    moved: f32,
}

impl Hold {
    fn step(&mut self, way: f32, dt: f32) -> f32 {
        let way = if way > 0.0 {
            1.0
        } else if way < 0.0 {
            -1.0
        } else {
            0.0
        };
        if way != self.way {
            *self = Self {
                way,
                ..Self::default()
            };
        }
        if way == 0.0 {
            return 0.0;
        }
        let long = (self.time - 0.3).max(0.0);
        let due = 1.0 + (14.0 * long + 12.0 * long * long).floor();
        let now = due - self.moved;
        self.moved = due;
        self.time += dt;
        way * now
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    /// From 1 to 8.
    pub castle: usize,
    pub carts: u32,
    pub score: u32,
    pub phase: Phase,
    pub phase_time: f32,
    pub time: f32,

    pub aim: Aim,
    /// Pumpkins on the cart. The first goes next.
    pub waiting: Vec<Pumpkin>,
    pub flying: Vec<Ball>,
    /// The paths of the last shot that landed.
    pub paths: Vec<Vec<Vec2>>,
    /// Shots at this castle, over every cart.
    pub fired: u32,

    pub land: Land,
    pub fort: Castle,
    pub wall: Option<Wall>,
    /// Above nothing blows away from the cannon.
    pub wind: i32,

    /// The fort as it was before anything hit it.
    whole: Castle,
    landed: Vec<Vec<Vec2>>,
    holds: [Hold; 2],
    answer: OnceCell<Option<Aim>>,
    seed: u64,
    events: Vec<Event>,
}

/// Everything about a castle that is drawn at random.
struct Site {
    land: Land,
    fort: Castle,
    wall: Option<Wall>,
    wind: i32,
}

impl Site {
    fn new(castle: usize, skill: &Skill, random: &mut Random) -> Self {
        let wide = Castle::size(castle) as f32 * BOX_WIDE;
        let x = random.range(760.0, 1_190.0 - wide);
        let land = Land::new(castle, x - 20.0, random);
        let rides = skill.has_moving_flag(castle);
        let fort = Castle::new(castle, x, land.at(x + wide / 2.0), rides, random);

        let wall = skill.has_wall(castle).then(|| {
            let at = random.range(x - 260.0, x - 90.0);
            Wall {
                x: at,
                half: 15.0,
                top: land.at(at).min(fort.base) - random.range(110.0, 210.0),
            }
        });

        let (strong, weak) = skill.wind;
        let force = random.range(weak as f32, strong as f32 + 0.999) as i32;
        let wind = if random.unit() < 0.5 { -force } else { force };
        Self {
            land,
            fort,
            wall,
            wind,
        }
    }

    fn scene(&self, reach: f32) -> Scene<'_> {
        Scene {
            land: &self.land,
            castle: &self.fort,
            wall: self.wall.as_ref(),
            flag: self.fort.flag(None),
            reach,
        }
    }
}

/// The hinge of the barrel.
fn hinge(land: &Land) -> Vec2 {
    vec2(CANNON_X, land.at(CANNON_X) - HINGE)
}

fn mouth(land: &Land, aim: Aim) -> Vec2 {
    hinge(land) + aim.way() * BARREL
}

fn hits(scene: &Scene, aim: Aim, wind: i32) -> bool {
    scene.is_hit_by(mouth(scene.land, aim), aim.way() * aim.power * PUSH, wind)
}

/// Tries angles and powers all over. Returns how many hit, and the one with the most
/// others round it.
fn search(scene: &Scene, wind: i32) -> (usize, Option<Aim>) {
    const COLUMNS: usize = 27;
    const ROWS: usize = 41;
    let aim = |column: usize, row: usize| Aim {
        angle: 6.0 + 3.0 * column as f32,
        power: 20.0 + 2.0 * row as f32,
    };
    let mut good = [[false; ROWS]; COLUMNS];
    for (column, shots) in good.iter_mut().enumerate() {
        for (row, shot) in shots.iter_mut().enumerate() {
            *shot = hits(scene, aim(column, row), wind);
        }
    }

    let mut count = 0;
    let mut best: Option<(usize, Aim)> = None;
    for column in 0..COLUMNS {
        for row in 0..ROWS {
            if !good[column][row] {
                continue;
            }
            count += 1;
            let near = good[column.saturating_sub(1)..(column + 2).min(COLUMNS)]
                .iter()
                .flat_map(|shots| &shots[row.saturating_sub(1)..(row + 2).min(ROWS)])
                .filter(|shot| **shot)
                .count();
            if best.is_none_or(|(most, _)| near > most) {
                best = Some((near, aim(column, row)));
            }
        }
    }
    (count, best.map(|(_, aim)| aim))
}

/// The pumpkins on a cart. The special one comes second.
fn cart(castle: usize, skill: &Skill) -> Vec<Pumpkin> {
    let mut cart = vec![Pumpkin::Plain; skill.pumpkins];
    match castle {
        2 | 5 | 8 => cart.insert(1, Pumpkin::Splitting),
        3 | 6 => cart.insert(1, Pumpkin::Bouncing),
        _ => {}
    }
    cart
}

/// Draws castles until one can be hit in enough ways, and not by firing at once.
fn choose(castle: usize, skill: &Skill, seed: u64) -> Site {
    let mut random = Random::new(seed.wrapping_mul(1_009).wrapping_add(castle as u64));
    let mut best: Option<(usize, Site)> = None;
    for _ in 0..TRIES {
        let site = Site::new(castle, skill, &mut random);
        let scene = site.scene(skill.flag);
        let strongest = Aim {
            power: POWERS.1,
            ..START
        };
        let lucky = [START, strongest]
            .into_iter()
            .any(|aim| hits(&scene, aim, site.wind));
        let count = if lucky {
            0
        } else {
            search(&scene, site.wind).0
        };
        if count >= FEWEST {
            return site;
        }
        if best.as_ref().is_none_or(|(most, _)| count > *most) {
            best = Some((count, site));
        }
    }
    best.map_or_else(|| Site::new(castle, skill, &mut random), |(_, site)| site)
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_castle(level, seed, 1)
    }

    /// Starts at a castle from 1 to 8, for tests and captures.
    pub fn at_castle(level: u8, seed: u64, castle: usize) -> Self {
        let skill = Skill::new(level);
        let castle = castle.clamp(1, CASTLES);
        let site = choose(castle, &skill, seed);
        Self {
            castle,
            carts: skill.carts,
            score: 0,
            phase: Phase::Arriving,
            phase_time: 0.0,
            time: 0.0,
            aim: START,
            waiting: cart(castle, &skill),
            flying: Vec::new(),
            paths: Vec::new(),
            fired: 0,
            whole: site.fort.clone(),
            land: site.land,
            fort: site.fort,
            wall: site.wall,
            wind: site.wind,
            landed: Vec::new(),
            holds: [Hold::default(); 2],
            answer: OnceCell::new(),
            seed,
            events: vec![Event::CastleStarted],
            skill,
        }
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// Pumpkins left on the cart.
    pub fn pumpkins(&self) -> usize {
        self.waiting.len()
    }

    pub fn ground(&self, x: f32) -> f32 {
        self.land.at(x)
    }

    pub fn flag(&self) -> Vec2 {
        self.fort.flag(Some(self.time))
    }

    pub fn flag_moves(&self) -> bool {
        self.fort.rides
    }

    pub fn hinge(&self) -> Vec2 {
        hinge(&self.land)
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    fn scene(&self, flag: Vec2) -> Scene<'_> {
        Scene {
            land: &self.land,
            castle: &self.fort,
            wall: self.wall.as_ref(),
            flag,
            reach: self.skill.flag,
        }
    }

    /// A shot that would hit the flag, with room to spare. A riding flag is taken to be at
    /// the middle of its ride. None if boxes now hide it.
    pub fn answer(&self) -> Option<Aim> {
        *self
            .answer
            .get_or_init(|| search(&self.scene(self.fort.flag(None)), self.wind).1)
    }

    /// Whether a plain pumpkin fired now would hit the flag, wherever it has ridden to.
    pub fn would_hit(&self) -> bool {
        let start = mouth(&self.land, self.aim);
        let mut ball = Ball::new(
            start,
            self.aim.way() * self.aim.power * PUSH,
            Pumpkin::Plain,
        );
        while !ball.is_out() {
            ball.advance(self.wind);
            let flag = self.fort.flag(Some(self.time + ball.age));
            if let Some(met) = self.scene(flag).meets(ball.at) {
                return met == Meets::Flag;
            }
        }
        false
    }

    /// Dots along the start of the flight, at the skills that show them.
    pub fn preview(&self) -> Vec<Vec2> {
        const EVERY: u32 = 4;
        let start = mouth(&self.land, self.aim);
        let mut ball = Ball::new(
            start,
            self.aim.way() * self.aim.power * PUSH,
            Pumpkin::Plain,
        );
        let scene = self.scene(self.flag());
        let mut dots = Vec::new();
        for step in 1..=(self.skill.preview / STEP) as u32 {
            ball.advance(self.wind);
            if scene.meets(ball.at).is_some() {
                break;
            }
            if step % EVERY == 0 {
                dots.push(ball.at);
            }
        }
        dots
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        self.fort.step(dt);

        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVE => self.enter(Phase::Aiming),
            Phase::Aiming => self.take_aim(input, dt),
            Phase::Flying => self.fly(),
            Phase::Landed if self.phase_time > LANDED => self.after_landing(),
            Phase::Falling if self.phase_time > FALLING => self.next_castle(),
            Phase::Restocking if self.phase_time > RESTOCK => self.enter(Phase::Aiming),
            _ => {}
        }
    }

    fn take_aim(&mut self, input: &Input, dt: f32) {
        let before = self.aim;
        let moved = [
            self.holds[0].step(input.raise, dt),
            self.holds[1].step(input.push, dt),
        ];
        let wanted = input.aim.unwrap_or(Aim {
            angle: self.aim.angle + moved[0],
            power: self.aim.power + moved[1],
        });
        self.aim = wanted.settled(before);
        if self.aim != before {
            self.events.push(Event::Turned);
        }

        if input.fire && !self.waiting.is_empty() {
            let pumpkin = self.waiting.remove(0);
            let at = mouth(&self.land, self.aim);
            let vel = self.aim.way() * self.aim.power * PUSH;
            self.flying = vec![Ball::new(at, vel, pumpkin)];
            self.landed.clear();
            self.holds = [Hold::default(); 2];
            self.fired += 1;
            self.events.push(Event::Fired { at, pumpkin });
            self.enter(Phase::Flying);
        }
    }

    fn fly(&mut self) {
        /// Steps between two points of a path.
        const EVERY: f32 = 3.0;
        let flag = self.flag();
        let mut still = Vec::new();
        let mut struck = false;

        for mut ball in std::mem::take(&mut self.flying) {
            ball.advance(self.wind);
            if ball.kind == Pumpkin::Splitting && ball.vel.y > 0.0 {
                ball.path.push(ball.at);
                self.events.push(Event::Split { at: ball.at });
                for share in [0.84, 1.0, 1.16] {
                    let vel = vec2(ball.vel.x * share, ball.vel.y);
                    still.push(Ball::new(ball.at, vel, Pumpkin::Plain));
                }
                self.landed.push(ball.path);
                continue;
            }

            let steps = (ball.age / STEP).round();
            if steps % EVERY == 0.0 {
                ball.path.push(ball.at);
            }
            if ball.is_out() {
                self.events.push(Event::Gone);
                self.landed.push(ball.path);
                continue;
            }

            let Some(met) = self.scene(flag).meets(ball.at) else {
                still.push(ball);
                continue;
            };
            // For a moment after a bounce it may still touch what it bounced off.
            let leaves = |normal: Vec2| ball.bounces > 0 && ball.vel.dot(normal) >= 0.0;
            if met.normal().is_some_and(leaves) {
                still.push(ball);
                continue;
            }
            let normal = match met {
                Meets::Flag => {
                    struck = true;
                    ball.path.push(ball.at);
                    self.landed.push(ball.path);
                    continue;
                }
                Meets::Box {
                    column,
                    row,
                    normal,
                } => {
                    self.fort.knock(column, row);
                    self.answer = OnceCell::new();
                    self.events.push(Event::BoxHit {
                        at: ball.at,
                        column,
                    });
                    normal
                }
                Meets::Wall { normal } => {
                    self.events.push(Event::WallHit { at: ball.at });
                    normal
                }
                Meets::Ground { normal } => normal,
            };
            if ball.kind == Pumpkin::Bouncing && ball.bounces < BOUNCES {
                ball.path.push(ball.at);
                ball.bounce(normal);
                self.events.push(Event::Bounced { at: ball.at });
                still.push(ball);
            } else {
                ball.path.push(ball.at);
                self.events.push(Event::Splat { at: ball.at });
                self.landed.push(ball.path);
            }
        }

        self.flying = still;
        if struck {
            self.landed.extend(self.flying.drain(..).map(|b| b.path));
            let points = self.skill.points() * (1 + self.waiting.len() as u32);
            self.score += points;
            self.events.push(Event::CastleDown { at: flag, points });
            self.paths = std::mem::take(&mut self.landed);
            self.enter(Phase::Falling);
        } else if self.flying.is_empty() {
            self.paths = std::mem::take(&mut self.landed);
            self.enter(Phase::Landed);
        }
    }

    fn after_landing(&mut self) {
        if !self.waiting.is_empty() {
            self.enter(Phase::Aiming);
        } else if self.carts > 0 {
            self.carts -= 1;
            self.waiting = cart(self.castle, &self.skill);
            self.fort = self.whole.clone();
            self.answer = OnceCell::new();
            self.events.push(Event::CartSpent);
            self.enter(Phase::Restocking);
        } else {
            self.events.push(Event::Lost);
            self.enter(Phase::Lost);
        }
    }

    fn next_castle(&mut self) {
        if self.castle == CASTLES {
            self.events.push(Event::Won);
            self.enter(Phase::Won);
            return;
        }
        let next = Self::at_castle(self.skill.level, self.seed, self.castle + 1);
        let mut events = self.take_events();
        events.extend(next.events);
        *self = Self {
            events,
            carts: self.carts,
            score: self.score,
            time: self.time,
            ..next
        };
    }
}
