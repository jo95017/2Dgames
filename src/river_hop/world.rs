//! A whole game: five farms, five kittens at each, and nine lives.

use macroquad::math::vec2;

use super::events::{Event, Mishap};
use super::farm::{BASKETS, COLUMN, FARMS, Farm, HOME, MIDDLE, REACH, START, WIDE, basket_x};
use super::route;
use super::skill::Skill;
use crate::shared::random::Random;

pub const LIVES: u32 = 9;

/// Seconds in the air. A kitten in the air cannot be bumped.
pub const HOP: f32 = 8.0 / 60.0;

/// Seconds that the farm's name, a mishap, a kitten in its basket and a finished farm are shown.
const ARRIVING: f32 = 1.8;
const TROUBLE: f32 = 1.4;
const CURLING: f32 = 0.9;
const RESTING: f32 = 3.2;
/// Seconds before the last scene gives way to the ending.
const ENDING: f32 = 2.0;

/// Seconds within which a crossing counts as quick, and the longest a way home may take
/// where there is no clock.
const QUICK: f32 = 30.0;
const PATIENCE: f32 = 40.0;
/// Farms drawn before the last is taken as it is.
const TRIES: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hop {
    Up,
    Down,
    Left,
    Right,
}

impl Hop {
    /// Where a hop from a place leads, if there is a row there.
    pub fn from(self, row: usize, x: f32) -> Option<(usize, f32)> {
        match self {
            Self::Up => Some((row + 1, x)),
            Self::Down => Some((row.checked_sub(1)?, x)),
            Self::Left => Some((row, x - COLUMN)),
            Self::Right => Some((row, x + COLUMN)),
        }
    }
}

/// What the player does in one step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// A key pressed in this step.
    pub hop: Option<Hop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Arriving,
    Hopping,
    /// The kitten has come to grief.
    Trouble,
    /// A kitten is curling up in its basket.
    Curling,
    FarmDone,
    Won,
    Lost,
}

/// The kitten that is crossing. In the air, it already counts as where it will land.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kitten {
    pub row: usize,
    pub x: f32,
    /// Where it hopped from, and what is left of the hop in seconds.
    pub from: (usize, f32),
    pub air: f32,
    pub faces: Hop,
}

#[derive(Debug, Clone)]
pub struct World {
    pub skill: Skill,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    /// Seconds since the farm opened, by which everything on it moves.
    pub farm_time: f32,
    pub time: f32,
    pub score: u32,
    pub lives: u32,
    /// Which farm, from 1.
    pub farm: usize,
    pub home: [bool; BASKETS],
    pub kitten: Kitten,
    /// What the last mishap was.
    pub mishap: Mishap,
    /// Seconds that this kitten has been hopping, over all its tries.
    crossing: f32,
    /// Seconds of this try.
    trying: f32,
    /// The highest row this kitten has reached.
    best: usize,
    /// A key pressed in the air, which counts on landing.
    next: Option<Hop>,
    /// Hops so far.
    pub hops: u32,
    /// Seconds since the last landing.
    pub still: f32,
    lands: Farm,
    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::at_farm(level, seed, 1)
    }

    /// A game that begins at a later farm, for tests and pictures.
    pub fn at_farm(level: u8, seed: u64, farm: usize) -> Self {
        let skill = Skill::new(level);
        let farm = farm.clamp(1, FARMS);
        let mut random = Random::new(seed ^ (farm as u64) << 32 ^ u64::from(level) << 40);
        let lands = draw(farm, &skill, &mut random);
        Self {
            skill,
            phase: Phase::Arriving,
            phase_time: 0.0,
            farm_time: 0.0,
            time: 0.0,
            score: 0,
            lives: LIVES,
            farm,
            home: [false; BASKETS],
            kitten: Kitten::at(START, WIDE / 2.0),
            mishap: Mishap::Splash,
            crossing: 0.0,
            trying: 0.0,
            best: START,
            next: None,
            hops: 0,
            still: 0.0,
            lands,
            random,
            events: vec![Event::FarmStarted],
        }
    }

    pub fn lands(&self) -> &Farm {
        &self.lands
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// True once the game is over and its last moments have been seen.
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost) && self.phase_time > ENDING
    }

    pub fn in_air(&self) -> bool {
        self.kitten.air > 0.0
    }

    /// Seconds left to get this kitten home, at the skills with a clock.
    pub fn clock(&self) -> Option<f32> {
        self.skill.clock.map(|clock| (clock - self.trying).max(0.0))
    }

    pub fn has_dog(&self) -> bool {
        self.lands.has_dog()
    }

    pub fn has_divers(&self) -> bool {
        self.lands.has_divers()
    }

    /// What to press at each step from now to bring this kitten to a basket. None if the
    /// basket is taken, the kitten is not standing still or there is no way in time.
    pub fn way_home(&self, basket: usize) -> Option<Vec<Option<Hop>>> {
        if self.phase != Phase::Hopping || self.in_air() || *self.home.get(basket)? {
            return None;
        }
        let limit = self.clock().unwrap_or(PATIENCE);
        let from = (self.kitten.row, self.kitten.x);
        route::find(&self.lands, from, basket, self.farm_time, limit)
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_time = 0.0;
        self.next = None;
    }

    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        self.farm_time += dt;
        match self.phase {
            Phase::Arriving if self.phase_time > ARRIVING => self.enter(Phase::Hopping),
            Phase::Hopping => self.cross(input, dt),
            Phase::Trouble if self.phase_time > TROUBLE => {
                if self.lives == 0 {
                    self.enter(Phase::Lost);
                    self.events.push(Event::Lost);
                } else {
                    self.try_again();
                }
            }
            Phase::Curling if self.phase_time > CURLING => self.next_kitten(),
            Phase::FarmDone if self.phase_time > RESTING => self.next_farm(),
            _ => {}
        }
    }

    // --- crossing ------------------------------------------------------------------

    fn cross(&mut self, input: &Input, dt: f32) {
        self.crossing += dt;
        self.trying += dt;
        if self.clock().is_some_and(|left| left <= 0.0) {
            self.events.push(Event::OutOfTime);
            self.come_to_grief(Mishap::Late);
            return;
        }

        if self.in_air() {
            self.next = input.hop.or(self.next);
            self.kitten.air -= dt;
            // Half a step's grace, as steps do not add up exactly.
            if self.kitten.air > dt / 2.0 {
                return;
            }
            self.kitten.air = 0.0;
            self.still = 0.0;
            if self.kitten.row == HOME {
                self.arrive();
                return;
            }
            if self.kitten.row > MIDDLE {
                self.events.push(Event::Boarded);
            }
        } else {
            self.still += dt;
            let Kitten { row, x, .. } = self.kitten;
            if let Some(speed) = self.lands.carries(row, x, 0.0, self.farm_time - dt) {
                self.kitten.x += speed * dt;
            }
        }

        if let Some(mishap) = self.danger() {
            self.come_to_grief(mishap);
        } else if let Some(hop) = input.hop.or(self.next.take()) {
            self.hop(hop, dt);
        }
    }

    /// What befalls the kitten where it stands.
    fn danger(&self) -> Option<Mishap> {
        let Kitten { row, x, .. } = self.kitten;
        if row > MIDDLE {
            let dry = (0.0..=WIDE).contains(&x)
                && self.lands.carries(row, x, 0.0, self.farm_time).is_some();
            return (!dry).then_some(Mishap::Splash);
        }
        if !self.lands.bumps(row, x, 0.0, self.farm_time) {
            return None;
        }
        Some(
            self.lands
                .lane(row)
                .map_or(Mishap::Dog, |lane| Mishap::Bump(lane.kind)),
        )
    }

    fn hop(&mut self, hop: Hop, dt: f32) {
        let Kitten { row, x, .. } = self.kitten;
        self.kitten.faces = hop;
        let Some((to, across)) = hop.from(row, x) else {
            self.events.push(Event::Blocked);
            return;
        };
        let wet = to > MIDDLE && to < HOME;
        let sides = COLUMN / 2.0..=WIDE - COLUMN / 2.0;
        // The far bank is a hedge, but for its baskets. On the river nothing stops a kitten
        // from hopping off a log.
        let open = if to == HOME {
            self.basket_at(x).is_some()
        } else {
            wet || sides.contains(&across)
        };
        if !open {
            self.events.push(Event::Blocked);
            return;
        }
        self.kitten = Kitten {
            row: to,
            x: across,
            from: (row, x),
            // This step is the first of the hop.
            air: HOP - dt,
            faces: hop,
        };
        self.hops += 1;

        let mut points = 0;
        if to > self.best {
            self.best = to;
            points = 5 * self.skill.points();
            self.score += points;
        }
        self.events.push(Event::Hopped { hop, points });
    }

    /// The empty basket that a hop up from a place would reach.
    fn basket_at(&self, x: f32) -> Option<usize> {
        (0..BASKETS).find(|&k| !self.home[k] && (basket_x(k) - x).abs() < REACH)
    }

    fn come_to_grief(&mut self, mishap: Mishap) {
        let at = vec2(self.kitten.x, self.kitten.row as f32);
        match mishap {
            Mishap::Splash => self.events.push(Event::Splashed { at }),
            Mishap::Late => {}
            by => self.events.push(Event::Bumped { at, by }),
        }
        self.kitten.air = 0.0;
        self.mishap = mishap;
        self.lives -= 1;
        self.enter(Phase::Trouble);
    }

    /// Back to the start, or at skill 1 to the last patch of grass.
    fn try_again(&mut self) {
        let spared = self.skill.level == 1 && self.kitten.row > MIDDLE;
        self.kitten = if spared {
            let column = (self.kitten.x / COLUMN).round();
            Kitten::at(MIDDLE, column.clamp(1.0, 19.0) * COLUMN)
        } else {
            Kitten::at(START, WIDE / 2.0)
        };
        self.trying = 0.0;
        self.still = 0.0;
        self.enter(Phase::Hopping);
    }

    fn arrive(&mut self) {
        let Some(basket) = self.basket_at(self.kitten.x) else {
            return;
        };
        self.home[basket] = true;
        self.kitten.x = basket_x(basket);
        let quick = (QUICK - self.crossing).max(0.0) as u32;
        let points = (25 + 2 * quick) * self.skill.points();
        self.score += points;
        self.events.push(Event::Home { basket, points });
        if self.home.iter().all(|&home| home) {
            let points = 100 * self.skill.points();
            self.score += points;
            self.events.push(Event::FarmDone { points });
            self.enter(Phase::FarmDone);
        } else {
            self.enter(Phase::Curling);
        }
    }

    fn next_kitten(&mut self) {
        self.crossing = 0.0;
        self.best = START;
        self.kitten.row = START;
        self.try_again();
    }

    fn next_farm(&mut self) {
        if self.farm == FARMS {
            self.enter(Phase::Won);
            self.events.push(Event::Won);
            return;
        }
        self.farm += 1;
        self.lands = draw(self.farm, &self.skill, &mut self.random);
        self.home = [false; BASKETS];
        self.farm_time = 0.0;
        self.next_kitten();
        self.enter(Phase::Arriving);
        self.events.push(Event::FarmStarted);
    }
}

impl Kitten {
    fn at(row: usize, x: f32) -> Self {
        Self {
            row,
            x,
            from: (row, x),
            air: 0.0,
            faces: Hop::Up,
        }
    }
}

/// Draws a farm that opens with a clear first track, and with a way home.
fn draw(number: usize, skill: &Skill, random: &mut Random) -> Farm {
    let (row, x) = (START, WIDE / 2.0);
    let limit = skill.clock.unwrap_or(PATIENCE);
    // A beginner has longer to look about.
    let clear = if skill.level == 1 { 5.0 } else { 1.2 };
    let good = |farm: &Farm| {
        let mut moments = (0..=20).map(|k| ARRIVING + clear * k as f32 / 20.0);
        moments.all(|t| !farm.bumps(row + 1, x, 8.0, t))
            && route::find(farm, (row, x), 2, ARRIVING, limit).is_some()
    };
    let mut farm = Farm::new(number, skill, random);
    for _ in 1..TRIES {
        if good(&farm) {
            break;
        }
        farm = Farm::new(number, skill, random);
    }
    farm
}
