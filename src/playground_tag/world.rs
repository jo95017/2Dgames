//! The state of a game of tag, and the rules that move it on.

mod places;
mod running;

use macroquad::math::Vec2;

use super::child::{Child, Nature};
pub use super::events::{Event, Input, Outcome, Phase, Treat};
use super::mind::{Mind, Scene};
use super::playgrounds::PLANS;
use super::skill::Skill;
use super::yard::{Cell, Yard};
use super::{CHILDREN, PLAYER};
use crate::shared::random::Random;

pub use running::DASH_REST;

pub const ROUNDS: usize = PLANS.len();

/// Seconds the playground's name is shown before anyone moves.
pub const READY: f32 = 2.6;

/// Seconds between the bell and the next playground, and after the last.
pub const REST: f32 = 3.6;

/// How near the player must pass to pick something up, in squares.
const PICK_UP: f32 = 0.6;

/// How far the player must go to be somewhere else, in squares.
const HAUNT: f32 = 3.0;

/// Seconds for each number while the player counts to three.
const PLAYER_BEAT: f32 = 0.5;

/// Seconds after the count for which another child who has just been it cannot be tagged.
const NO_TAG_BACK: f32 = 1.5;

/// Seconds of speed a treat gives, and how long one waits to be eaten.
pub const TREAT: f32 = 5.0;
const TREAT_WAITS: f32 = 14.0;

/// Share of the clock left when each treat arrives.
const TREATS: [f32; 2] = [0.8, 0.4];

/// Every child but the player, in order.
const NATURES: [Nature; CHILDREN - 1] = [
    Nature::Sprinter,
    Nature::Careful,
    Nature::Follower,
    Nature::Dreamer,
];

pub struct World {
    pub skill: Skill,
    pub yard: Yard,
    /// Which playground this is, counting from 0.
    pub round: usize,
    pub phase: Phase,
    /// Seconds in this phase.
    pub phase_time: f32,
    pub time: f32,
    pub children: [Child; CHILDREN],
    pub it: usize,
    pub stars: u8,
    pub score: u32,
    /// Seconds until the bell.
    pub clock: f32,
    pub marbles: Vec<Cell>,
    pub treat: Option<Treat>,
    treats_come: usize,

    /// Seconds left of the count to three, and in each number of it.
    count: f32,
    beat: f32,
    /// Seconds the player has been it since they last lost a star for it.
    pub it_time: f32,
    mercy: f32,
    /// Where the player has been hanging about, and for how long.
    haunt: Vec2,
    hanging: f32,

    dash: f32,
    /// Seconds until the player can dash again.
    pub dash_rest: f32,
    /// Seconds of a treat's speed left.
    pub boost: f32,

    random: Random,
    events: Vec<Event>,
}

impl World {
    pub fn new(level: u8, seed: u64) -> Self {
        Self::on_playground(level, seed, 0)
    }

    pub fn on_playground(level: u8, seed: u64, round: usize) -> Self {
        let skill = Skill::new(level);
        let round = round.min(ROUNDS - 1);
        let mut world = Self {
            skill,
            yard: Yard::new(&PLANS[round]),
            round,
            phase: Phase::Ready,
            phase_time: 0.0,
            time: 0.0,
            children: std::array::from_fn(|who| {
                let nature = who.checked_sub(1).map(|other| NATURES[other]);
                Child::new(nature, Cell::default())
            }),
            it: 1,
            stars: skill.stars,
            score: 0,
            clock: skill.clock,
            marbles: Vec::new(),
            treat: None,
            treats_come: 0,
            count: 0.0,
            beat: PLAYER_BEAT,
            it_time: 0.0,
            mercy: skill.mercy,
            haunt: Vec2::ZERO,
            hanging: 0.0,
            dash: 0.0,
            dash_rest: 0.0,
            boost: 0.0,
            random: Random::new(seed),
            events: Vec::new(),
        };
        world.fill_playground();
        world
    }

    fn open_next_playground(&mut self) {
        self.round += 1;
        self.yard = Yard::new(&PLANS[self.round]);
        self.phase = Phase::Ready;
        self.phase_time = 0.0;
        self.clock = self.skill.clock;
        self.treat = None;
        self.treats_come = 0;
        self.it_time = 0.0;
        self.mercy = self.skill.mercy;
        self.hanging = 0.0;
        self.dash = 0.0;
        self.dash_rest = 0.0;
        self.boost = 0.0;
        self.fill_playground();
    }

    fn fill_playground(&mut self) {
        self.scatter_children();
        self.scatter_marbles();
        self.events.push(Event::Opens);
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn is_finished(&self) -> bool {
        self.phase == Phase::Finished
    }

    pub fn is_won(&self) -> bool {
        self.is_finished() && self.stars > 0
    }

    /// The number being called while whoever is it counts to three.
    pub fn counting(&self) -> Option<u8> {
        (self.count > 0.0).then(|| 3 - ((self.count / self.beat) as u8).min(2))
    }

    /// Makes a child it, and starts their count.
    pub fn make_it(&mut self, who: usize) {
        self.it = who;
        self.beat = if who == PLAYER {
            PLAYER_BEAT
        } else {
            self.skill.count_beat
        };
        // A hair short, so that the first number is "one".
        self.count = self.beat * 2.999;
        self.it_time = 0.0;
        let child = &mut self.children[who];
        child.safe = 0.0;
        child.mind = Mind::default();
        self.events.push(Event::Count { number: 1 });
    }

    pub fn finish_count(&mut self) {
        self.count = 0.0;
    }

    pub fn drop_treat(&mut self, cell: Cell) {
        self.treat = Some(Treat {
            cell,
            left: TREAT_WAITS,
        });
        self.events.push(Event::TreatArrives { at: cell });
    }

    pub(super) fn scene(&self) -> Scene<'_> {
        Scene {
            yard: &self.yard,
            children: &self.children,
            it: self.it,
            head_start: self.count,
            mercy: self.mercy,
            spotted: self.hanging > self.skill.blind_eye,
            skill: &self.skill,
            threat: self.pace(self.it),
        }
    }

    /// Runs one step of `dt` seconds.
    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Ready => {
                if self.phase_time >= READY {
                    self.phase = Phase::Playing;
                    self.phase_time = 0.0;
                    self.make_it(self.it);
                }
            }
            Phase::Playing => self.play(input, dt),
            Phase::Rest(_) => {
                if self.phase_time < REST {
                    return;
                }
                if self.stars == 0 || self.round + 1 == ROUNDS {
                    self.phase = Phase::Finished;
                } else {
                    self.open_next_playground();
                }
            }
            Phase::Finished => {}
        }
    }

    fn play(&mut self, input: &Input, dt: f32) {
        self.pass_count(dt);
        for left in [
            &mut self.boost,
            &mut self.dash,
            &mut self.dash_rest,
            &mut self.mercy,
        ] {
            *left = (*left - dt).max(0.0);
        }
        for (who, child) in self.children.iter_mut().enumerate() {
            child.safe = (child.safe - dt).max(0.0);
            child
                .mind
                .pass_time(dt, who == self.it, self.skill.interest);
        }

        self.run_player(input, dt);
        self.watch_for_hanging_about(dt);
        self.run_others(dt);
        self.gather();
        self.touch();
        self.mind_the_time(dt);
    }

    fn pass_count(&mut self, dt: f32) {
        let Some(before) = self.counting() else {
            return;
        };
        self.count = (self.count - dt).max(0.0);
        match self.counting() {
            None => self.events.push(Event::Chase),
            Some(number) if number != before => self.events.push(Event::Count { number }),
            Some(_) => {}
        }
    }

    fn player_is_on(&self, cell: Cell) -> bool {
        self.children[PLAYER].at.distance(cell.centre()) < PICK_UP
    }

    /// A player who stays in one part of the playground is soon noticed.
    fn watch_for_hanging_about(&mut self, dt: f32) {
        let at = self.children[PLAYER].at;
        if self.it == PLAYER || at.distance(self.haunt) > HAUNT {
            self.haunt = at;
            self.hanging = 0.0;
        } else {
            self.hanging += dt;
        }
    }

    /// Picks up whatever the player is standing on.
    fn gather(&mut self) {
        let found = (0..self.marbles.len()).find(|&i| self.player_is_on(self.marbles[i]));
        if let Some(i) = found
            && self.it != PLAYER
        {
            let at = self.marbles.swap_remove(i);
            self.score += 10;
            self.events.push(Event::Marble { at });
        }

        if let Some(treat) = self.treat
            && self.player_is_on(treat.cell)
        {
            self.treat = None;
            self.boost = TREAT;
            self.score += 25;
            self.events.push(Event::TreatEaten { at: treat.cell });
        }
    }

    /// Passes being it on to anybody near enough.
    fn touch(&mut self) {
        if self.count > 0.0 {
            return;
        }
        let from = self.children[self.it].at;
        let near = |who: usize| {
            let reach = if self.it == PLAYER {
                self.skill.player_reach
            } else if who == PLAYER {
                self.skill.other_reach
            } else {
                0.7
            };
            let child = &self.children[who];
            who != self.it && child.safe <= 0.0 && from.distance(child.at) < reach
        };
        let Some(who) = (0..CHILDREN).find(|&who| near(who)) else {
            return;
        };

        let by = self.it;
        self.events.push(Event::Tagged { by, who });
        self.make_it(who);
        let shelter = if by == PLAYER {
            self.skill.shelter
        } else {
            NO_TAG_BACK
        };
        self.children[by].safe = self.count + shelter;
        if by == PLAYER {
            self.score += 50;
            self.mercy = self.skill.mercy;
        }
        if who == PLAYER {
            self.dash = 0.0;
            self.lose_star();
        }
    }

    /// Takes a star, and ends the game with the last one.
    fn lose_star(&mut self) {
        self.stars = self.stars.saturating_sub(1);
        self.events.push(Event::StarLost);
        if self.stars == 0 {
            self.rest(Outcome::OutOfStars);
        }
    }

    fn rest(&mut self, outcome: Outcome) {
        self.phase = Phase::Rest(outcome);
        self.phase_time = 0.0;
        self.count = 0.0;
    }

    fn mind_the_time(&mut self, dt: f32) {
        if self.it == PLAYER && self.count <= 0.0 && self.phase == Phase::Playing {
            self.it_time += dt;
            if self.it_time >= self.skill.patience {
                self.it_time = 0.0;
                self.events.push(Event::TooLong);
                self.lose_star();
            }
        }
        if self.phase != Phase::Playing {
            return;
        }

        if self.marbles.is_empty() {
            self.score += 500 + 10 * self.clock as u32;
            self.ring(Outcome::AllMarbles);
            return;
        }

        let before = self.clock.ceil();
        self.clock = (self.clock - dt).max(0.0);
        if self.clock == 0.0 {
            let caught = self.it == PLAYER;
            self.ring(if caught {
                Outcome::Caught
            } else {
                Outcome::Free
            });
            return;
        }
        if self.clock < 10.0 && self.clock.ceil() < before {
            self.events.push(Event::Tick);
        }
        self.mind_the_treat(dt);
    }

    /// Rings the bell, which gives a star or takes one.
    fn ring(&mut self, outcome: Outcome) {
        self.events.push(Event::Bell { outcome });
        self.rest(outcome);
        if outcome == Outcome::Caught {
            self.lose_star();
            return;
        }

        if outcome == Outcome::Free {
            self.score += 300;
        }
        if self.stars < self.skill.stars {
            self.stars += 1;
            self.events.push(Event::StarWon);
        }
        if self.round + 1 == ROUNDS {
            self.score += 200 * u32::from(self.stars);
        }
    }

    fn mind_the_treat(&mut self, dt: f32) {
        if let Some(treat) = &mut self.treat {
            treat.left -= dt;
            if treat.left <= 0.0 {
                self.treat = None;
            }
        }

        let due = TREATS
            .get(self.treats_come)
            .is_some_and(|share| self.clock < share * self.skill.clock);
        if !due {
            return;
        }
        self.treats_come += 1;
        let player = self.children[PLAYER].cell();
        let places: Vec<Cell> = self
            .yard
            .open()
            .iter()
            .copied()
            .filter(|&cell| (4.0..12.0).contains(&self.yard.steps(player, cell)))
            .filter(|cell| !self.marbles.contains(cell))
            .collect();
        let pick = (self.random.unit() * places.len() as f32) as usize;
        if let Some(&cell) = places.get(pick) {
            self.drop_treat(cell);
        }
    }
}
