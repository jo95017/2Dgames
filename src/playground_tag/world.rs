//! The state of a game of tag, and the rules that move it on.

use super::child::{Child, Nature};
use super::maze::{Cell, Dir, Maze};
use super::mind::{Mind, Scene};
use super::playgrounds::PLANS;
use super::skill::Skill;
use super::{CHILDREN, PLAYER};
use crate::shared::random::Random;

pub const ROUNDS: usize = PLANS.len();

/// Seconds the playground's name is shown before anyone moves.
pub const READY: f32 = 2.6;

/// Seconds between the bell and the next playground, and after the last.
pub const REST: f32 = 3.6;

/// Seconds for each number while the player counts to three.
const PLAYER_BEAT: f32 = 0.5;

/// Seconds after the count for which the last child to be it cannot be tagged.
const NO_TAG_BACK: f32 = 1.5;

/// Seconds a turn is remembered after its key is let go.
const REMEMBER: f32 = 0.9;

/// How far past a corner a new press still means that corner, in squares.
const LATE: f32 = 0.3;

const DASH: f32 = 0.5;
pub const DASH_REST: f32 = 5.0;
const DASH_PACE: f32 = 1.7;

/// Seconds of speed a treat gives, and how long one waits to be eaten.
pub const TREAT: f32 = 5.0;
const TREAT_PACE: f32 = 1.45;
const TREAT_WAITS: f32 = 14.0;

/// Share of the clock left when each treat arrives.
const TREATS: [f32; 2] = [0.8, 0.4];

/// Pace through a tunnel, as a share of a run.
const CRAWL: f32 = 0.6;

/// Every child but the player, in order.
const NATURES: [Nature; CHILDREN - 1] = [
    Nature::Sprinter,
    Nature::Careful,
    Nature::Follower,
    Nature::Dreamer,
];

/// What the player presses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Input {
    /// The way they want to go. None carries on.
    pub want: Option<Dir>,
    pub dash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The playground's name is on show.
    Ready,
    Playing,
    /// The playtime is over, and how it went is on show.
    Rest(Outcome),
    Finished,
}

/// How a playtime ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    AllMarbles,
    /// The bell went while somebody else was it.
    Free,
    /// The bell went while the player was it.
    Caught,
    OutOfStars,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Marble {
        at: Cell,
    },
    TreatArrives {
        at: Cell,
    },
    TreatEaten {
        at: Cell,
    },
    Tagged {
        by: usize,
        who: usize,
    },
    /// Whoever is it calls one, two or three.
    Count {
        number: u8,
    },
    /// The count is over, and the chase is on.
    Chase,
    Dash,
    StarLost,
    StarWon,
    /// The player has been it for too long.
    TooLong,
    /// One of the last ten seconds.
    Tick,
    Bell {
        outcome: Outcome,
    },
    /// The next playground opens.
    Opens,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Treat {
    pub cell: Cell,
    pub left: f32,
}

pub struct World {
    pub skill: Skill,
    pub maze: Maze,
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

    /// What was pressed in the step before.
    want: Option<Dir>,
    wish: Option<Dir>,
    wish_left: f32,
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
            maze: Maze::new(&PLANS[round]),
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
            want: None,
            wish: None,
            wish_left: 0.0,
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
        self.maze = Maze::new(&PLANS[self.round]);
        self.phase = Phase::Ready;
        self.phase_time = 0.0;
        self.clock = self.skill.clock;
        self.treat = None;
        self.treats_come = 0;
        self.it_time = 0.0;
        self.mercy = self.skill.mercy;
        self.want = None;
        self.wish = None;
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

    /// The player starts near the middle, with the others well apart. Every second
    /// playtime is the player's turn to be it. In the rest, whoever is it starts farthest
    /// away.
    fn scatter_children(&mut self) {
        let (across, down) = (self.maze.width() / 2, self.maze.height() / 2);
        let start = self
            .maze
            .open()
            .iter()
            .copied()
            .min_by_key(|c| (c.x - across).pow(2) + (c.y - down).pow(2))
            .unwrap_or_default();

        let mut places = vec![start];
        while places.len() < CHILDREN {
            let mut best = (start, f32::NEG_INFINITY);
            for &cell in self.maze.open() {
                if self.maze.is_tunnel(cell) {
                    continue;
                }
                let apart = places.iter().map(|&p| self.maze.steps(cell, p)).min();
                let worth = f32::from(apart.unwrap_or(0)) + self.random.range(0.0, 4.0);
                if worth > best.1 {
                    best = (cell, worth);
                }
            }
            places.push(best.0);
        }

        let others = CHILDREN - 1;
        let first = 1 + (self.random.unit() * others as f32) as usize;
        self.it = if self.round % 2 == 1 { PLAYER } else { first };
        for (who, child) in self.children.iter_mut().enumerate() {
            // The place found first is the farthest from the player.
            let place = if who == PLAYER {
                0
            } else {
                1 + (who + others - first) % others
            };
            *child = Child::new(child.nature, places[place]);
        }
    }

    fn scatter_marbles(&mut self) {
        let start = self.children[PLAYER].cell;
        let mut places: Vec<Cell> = self
            .maze
            .open()
            .iter()
            .copied()
            .filter(|&cell| cell != start && !self.maze.is_tunnel(cell))
            .collect();
        self.marbles.clear();
        while self.marbles.len() < self.skill.marbles && !places.is_empty() {
            // The loneliest of a few, so that they spread over the whole playground.
            let mut best = (0, -1);
            for _ in 0..6 {
                let i = (self.random.unit() * places.len() as f32) as usize;
                let steps = |&other: &Cell| i32::from(self.maze.steps(places[i], other));
                let lonely = self.marbles.iter().map(steps).min().unwrap_or(i32::MAX);
                if lonely > best.1 {
                    best = (i, lonely);
                }
            }
            self.marbles.push(places.swap_remove(best.0));
        }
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
            maze: &self.maze,
            children: &self.children,
            it: self.it,
            head_start: self.count,
            mercy: self.mercy,
            skill: &self.skill,
            threat: self.pace(self.it),
        }
    }

    /// Whether the player is running faster than usual.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    /// How fast a child runs now, in squares a second.
    fn pace(&self, who: usize) -> f32 {
        let child = &self.children[who];
        let pace = if who == PLAYER {
            self.player_pace()
        } else {
            self.other_pace(who)
        };
        let crawls = self.maze.is_tunnel(child.cell) || self.maze.is_tunnel(child.next(&self.maze));
        if crawls { pace * CRAWL } else { pace }
    }

    fn player_pace(&self) -> f32 {
        let help = if self.dash > 0.0 {
            DASH_PACE
        } else if self.boost > 0.0 {
            TREAT_PACE
        } else {
            1.0
        };
        self.skill.player_pace * help
    }

    fn other_pace(&self, who: usize) -> f32 {
        let skill = &self.skill;
        let child = &self.children[who];
        let base = if who == self.it {
            skill.chase_pace
        } else if child.mind.calm {
            skill.flee_pace * 0.75
        } else if self.it == PLAYER {
            // They tire, so that the player is not it for ever.
            skill.flee_pace * (1.0 - skill.tiring * self.it_time / skill.patience)
        } else {
            skill.flee_pace
        };
        let puff = if child.mind.sprint > 0.0 {
            1.45
        } else if child.mind.puffed > 0.0 {
            0.55
        } else {
            1.0
        };
        let bent = match child.nature {
            Some(Nature::Careful) => 0.96,
            Some(Nature::Dreamer) => 0.93,
            _ => 1.0,
        };
        base * puff * bent
    }

    /// Runs one step of `dt` seconds.
    pub fn step(&mut self, input: &Input, dt: f32) {
        self.time += dt;
        self.phase_time += dt;
        match self.phase {
            Phase::Ready => {
                self.hear(input, dt);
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

    /// Notes what the player wants, and remembers it for a moment.
    fn hear(&mut self, input: &Input, dt: f32) {
        self.wish_left -= dt;
        if input.want.is_some() {
            self.wish = input.want;
            self.wish_left = REMEMBER;
        } else if self.wish_left <= 0.0 {
            self.wish = None;
        }
    }

    fn play(&mut self, input: &Input, dt: f32) {
        self.hear(input, dt);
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

        self.run_player(input);
        let distance = self.pace(PLAYER) * dt;
        self.move_player(distance);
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

    /// Whether a child must stand and count.
    fn stands(&self, who: usize) -> bool {
        who == self.it && self.count > 0.0
    }

    /// Answers the dash key, and a press to turn round or to take a corner just missed.
    fn run_player(&mut self, input: &Input) {
        let fresh = input.want.is_some() && input.want != self.want;
        self.want = input.want;
        if self.stands(PLAYER) {
            return;
        }

        let child = &mut self.children[PLAYER];
        let Some(heading) = child.heading else {
            return;
        };
        if input.dash && self.dash_rest <= 0.0 {
            self.dash = DASH;
            self.dash_rest = DASH_REST;
            self.events.push(Event::Dash);
        }

        if let Some(wish) = self.wish {
            let back = wish == heading.opposite();
            let missed = fresh
                && wish != heading
                && child.progress < LATE
                && self.maze.leads(child.cell, wish);
            if back || missed {
                child.turn_round(&self.maze);
            }
        }
    }

    fn move_player(&mut self, distance: f32) {
        if self.stands(PLAYER) {
            return;
        }
        let (maze, wish) = (&self.maze, self.wish);
        self.children[PLAYER].run(maze, distance, |child| {
            let open = |dir: &Dir| maze.leads(child.cell, *dir);
            let ahead = child.heading;
            wish.filter(open).or(ahead.filter(open)).or_else(|| {
                // A bend with one way on needs no key.
                let back = ahead?.opposite();
                let mut on = maze
                    .exits(child.cell)
                    .map(|(dir, _)| dir)
                    .filter(|&d| d != back);
                on.next().filter(|_| on.next().is_none())
            })
        });
    }

    fn run_others(&mut self, dt: f32) {
        for who in 1..CHILDREN {
            if self.stands(who) {
                continue;
            }
            let distance = self.pace(who) * dt;
            let mut child = self.children[who].clone();
            let mut random = self.random.clone();
            let scene = self.scene();
            child.run(scene.maze, distance, |child| {
                scene.decide(who, child, &mut random)
            });
            self.children[who] = child;
            self.random = random;
        }
    }

    fn player_is_on(&self, cell: Cell) -> bool {
        self.maze.gap(self.children[PLAYER].at(), cell.centre()) < 0.5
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
        let from = self.children[self.it].at();
        let near = |who: usize| {
            let reach = if self.it == PLAYER {
                self.skill.player_reach
            } else if who == PLAYER {
                self.skill.other_reach
            } else {
                0.7
            };
            let child = &self.children[who];
            who != self.it && child.safe <= 0.0 && self.maze.gap(from, child.at()) < reach
        };
        let Some(who) = (0..CHILDREN).find(|&who| near(who)) else {
            return;
        };

        let by = self.it;
        self.events.push(Event::Tagged { by, who });
        self.make_it(who);
        self.children[by].safe = self.count + NO_TAG_BACK;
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
        let player = self.children[PLAYER].cell;
        let places: Vec<Cell> = self
            .maze
            .open()
            .iter()
            .copied()
            .filter(|&cell| (5..14).contains(&self.maze.steps(player, cell)))
            .filter(|cell| !self.marbles.contains(cell) && !self.maze.is_tunnel(*cell))
            .collect();
        let pick = (self.random.unit() * places.len() as f32) as usize;
        if let Some(&cell) = places.get(pick) {
            self.drop_treat(cell);
        }
    }
}
