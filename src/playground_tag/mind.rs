//! How the other children decide which way to go.

use macroquad::math::Vec2;

use super::child::{Child, Nature};
use super::skill::Skill;
use super::yard::{Cell, Yard};
use super::{CHILDREN, PLAYER};
use crate::shared::random::Random;

/// Seconds between one thought and the next.
const THOUGHT: f32 = 0.1;

/// Seconds before a child may double back again, so that nobody dithers.
const SETTLED: f32 = 0.5;

/// Seconds a sprint lasts, and the puffing after it.
const SPRINT: f32 = 1.5;
const PUFF: f32 = 2.6;

/// Seconds a child gives up on the player after losing interest.
const BORED: f32 = 9.0;

/// Time a runner wants in hand before a chaser reaches the same square, in seconds.
const MARGIN: f32 = 0.25;

/// What a child is thinking about.
#[derive(Debug, Clone, Default)]
pub struct Mind {
    /// Where they are running to now. None for nowhere.
    aim: Option<Vec2>,
    /// Seconds until they think again.
    thought: f32,
    pub goal: Option<Cell>,
    pub target: Option<usize>,
    /// Seconds of sprint left.
    pub sprint: f32,
    /// Seconds of puffing left.
    pub puffed: f32,
    /// Seconds of standing and dreaming left.
    pub dream: f32,
    /// Whether they are strolling, with nobody near.
    pub calm: bool,
    /// The way they last ran, even if they have stopped since.
    ran: Vec2,
    /// Seconds since they last doubled back.
    turned: f32,
    /// Seconds spent chasing the player, and then of trying others.
    hunt: f32,
    bored: f32,
}

impl Mind {
    pub fn pass_time(&mut self, dt: f32, hunting: bool, interest: f32) {
        let sprinting = self.sprint > 0.0;
        self.sprint = (self.sprint - dt).max(0.0);
        if sprinting && self.sprint == 0.0 {
            self.puffed = PUFF;
        }
        self.puffed = (self.puffed - dt).max(0.0);
        self.dream = (self.dream - dt).max(0.0);
        self.bored = (self.bored - dt).max(0.0);
        self.turned += dt;
        self.thought -= dt;

        self.hunt = if hunting && self.target == Some(PLAYER) {
            self.hunt + dt
        } else {
            0.0
        };
        if self.hunt > interest {
            self.bored = BORED;
        }
    }

    fn start_sprint(&mut self) {
        if self.sprint <= 0.0 && self.puffed <= 0.0 {
            self.sprint = SPRINT;
        }
    }
}

/// Everything a child can see.
pub struct Scene<'a> {
    pub yard: &'a Yard,
    pub children: &'a [Child; CHILDREN],
    pub it: usize,
    /// Seconds until whoever is it may move.
    pub head_start: f32,
    /// Seconds for which nobody hunts the player.
    pub mercy: f32,
    /// Whether the player has hung about for too long in one place.
    pub spotted: bool,
    pub skill: &'a Skill,
    /// The pace of whoever is it, in squares a second.
    pub threat: f32,
}

/// Somewhere a runner reaches before the chaser can.
#[derive(Debug, Clone, Copy)]
pub struct Refuge {
    pub cell: Cell,
    pub steps: f32,
    /// The place in the list of the one before it on the way there.
    before: usize,
}

/// Everywhere a runner gets to safely. The first is where they are.
pub struct Refuges(Vec<Refuge>);

impl Refuges {
    /// Where to go, and not where they are already.
    pub fn onward(&self) -> impl Iterator<Item = &Refuge> {
        self.0.iter().skip(1)
    }

    /// Where to run first from `at` to reach one of them by the safe way.
    pub fn way(&self, yard: &Yard, at: Vec2, to: Cell) -> Option<Vec2> {
        let mut step = self.0.iter().position(|refuge| refuge.cell == to)?;
        while step != 0 {
            let place = self.0[step].cell.centre();
            let before = self.0[step].before;
            if before == 0 || yard.is_clear(at, place) {
                return Some(place);
            }
            step = before;
        }
        None
    }
}

impl Scene<'_> {
    /// How far whoever is it must run to reach a square.
    pub fn danger(&self, cell: Cell) -> f32 {
        self.yard.steps(self.children[self.it].cell(), cell)
    }

    /// Everywhere a runner at `from` gets to safely.
    pub fn refuges(&self, from: Cell, pace: f32) -> Refuges {
        let mut found = vec![Refuge {
            cell: from,
            steps: 0.0,
            before: 0,
        }];
        // Where each square is in the list.
        let mut listed = vec![None; self.yard.squares()];
        listed[self.yard.index(from)] = Some(0);

        let mut next = 0;
        while let Some(&here) = found.get(next) {
            for (cell, step) in self.yard.exits(here.cell) {
                let steps = here.steps + step;
                let known = &mut listed[self.yard.index(cell)];
                match *known {
                    // A shorter way to somewhere not yet passed through.
                    Some(place) if place > next && steps < found[place].steps => {
                        found[place].steps = steps;
                        found[place].before = next;
                    }
                    Some(_) => {}
                    None => {
                        let mine = steps / pace + MARGIN;
                        if mine < self.head_start + self.danger(cell) / self.threat {
                            *known = Some(found.len());
                            found.push(Refuge {
                                cell,
                                steps,
                                before: next,
                            });
                        }
                    }
                }
            }
            next += 1;
        }
        Refuges(found)
    }

    /// The square beside this one that is farthest from whoever is it, when nowhere is safe.
    pub fn step_away(&self, from: Cell) -> Option<Vec2> {
        self.yard
            .exits(from)
            .map(|(cell, _)| cell)
            .max_by(|&a, &b| self.danger(a).total_cmp(&self.danger(b)))
            .map(Cell::centre)
    }

    /// Where to run to catch somebody: at them, or a little ahead.
    pub fn intercept(&self, from: Vec2, target: usize, foresight: f32) -> Vec2 {
        let runner = &self.children[target];
        let ahead = foresight.min(from.distance(runner.at) * 0.5);
        runner
            .heading
            .map(|way| runner.at + way * ahead)
            .filter(|&place| self.yard.is_clear(runner.at, place))
            .unwrap_or(runner.at)
    }

    /// Picks the way another child runs now. None stands still.
    pub fn decide(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Vec2> {
        if child.mind.thought <= 0.0 {
            child.mind.thought = THOUGHT;
            child.mind.aim = if self.it == me {
                self.chase(me, child, random)
            } else {
                self.keep_away(me, child, random)
            };
        }
        let way = self.yard.steer(child.at, child.mind.aim?)?;

        let back = child.mind.ran.dot(way) < -0.3;
        if back && child.mind.turned < SETTLED {
            return Some(child.mind.ran);
        }
        if back {
            child.mind.turned = 0.0;
        }
        child.mind.ran = way;
        Some(way)
    }

    fn chase(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Vec2> {
        let here = child.cell();
        child.mind.calm = false;
        child.mind.goal = None;

        let friend = self.friend(me);
        let cost = |who: usize| {
            let runner = &self.children[who];
            let mut cost = self.yard.steps(here, runner.cell());
            if who == PLAYER && self.spotted {
                cost -= 12.0;
            } else if who == PLAYER {
                cost += self.skill.kindness;
                if self.mercy > 0.0 || child.mind.bored > 0.0 {
                    cost += 60.0;
                }
            }
            if child.mind.target == Some(who) {
                cost -= 3.0;
            }
            if runner.safe > 0.0 {
                cost += 25.0;
            }
            // Somebody puffing is a temptation.
            if runner.mind.puffed > 0.0 {
                cost -= 4.0;
            }
            if child.nature == Some(Nature::Follower) && who == friend {
                cost += 12.0;
            }
            cost
        };
        let target = (0..CHILDREN)
            .filter(|&who| who != me)
            .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))?;
        child.mind.target = Some(target);
        let gap = self.yard.steps(here, self.children[target].cell());

        match child.nature {
            Some(Nature::Sprinter) if gap < 5.0 => child.mind.start_sprint(),
            Some(Nature::Dreamer) if gap > 4.0 => {
                if child.mind.dream > 0.0 {
                    return None;
                }
                if random.unit() < 0.02 / self.skill.wits {
                    child.mind.dream = random.range(0.6, 1.4);
                }
            }
            _ => {}
        }
        Some(self.intercept(child.at, target, self.skill.foresight))
    }

    fn keep_away(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Vec2> {
        let here = child.cell();
        let danger = self.danger(here);
        let notice = self.skill.wits
            * match child.nature {
                Some(Nature::Careful) => 9.0,
                Some(Nature::Dreamer) => 4.0,
                _ => 6.0,
            };

        child.mind.calm = danger > notice;
        if child.mind.calm {
            return self.stroll(me, child, random);
        }

        child.mind.dream = 0.0;
        if child.nature == Some(Nature::Sprinter) && danger < 4.0 && self.head_start <= 0.0 {
            child.mind.start_sprint();
        }

        let refuges = self.refuges(here, self.skill.flee_pace);
        let kept = child
            .mind
            .goal
            .and_then(|goal| refuges.way(self.yard, child.at, goal));
        if kept.is_some() {
            return kept;
        }

        // The whim keeps two runners from always choosing the same way.
        let best = refuges
            .onward()
            .map(|refuge| {
                let worth = self.danger(refuge.cell) - 0.4 * refuge.steps
                    + random.range(0.0, self.skill.whim);
                (refuge.cell, worth)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match best {
            Some((goal, _)) => {
                child.mind.goal = Some(goal);
                refuges.way(self.yard, child.at, goal)
            }
            None => self.step_away(here),
        }
    }

    /// What each child does while nobody is after them.
    fn stroll(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Vec2> {
        let here = child.cell();
        match child.nature {
            Some(Nature::Careful) => {
                let hide = child.mind.goal.unwrap_or_else(|| self.hiding_place(here));
                child.mind.goal = Some(hide);
                Some(hide.centre())
            }
            Some(Nature::Follower) => {
                let friend = &self.children[self.friend(me)];
                let near = if child.heading.is_some() { 1.4 } else { 3.0 };
                child.mind.goal = None;
                (self.yard.steps(here, friend.cell()) > near).then_some(friend.at)
            }
            Some(Nature::Dreamer) => {
                if child.mind.dream > 0.0 {
                    return None;
                }
                if child.heading.is_some() && random.unit() < 0.02 {
                    child.mind.dream = random.range(1.0, 2.6);
                    return None;
                }
                self.wander(child, random)
            }
            _ => self.wander(child, random),
        }
    }

    /// To anywhere at all, and then to somewhere else.
    fn wander(&self, child: &mut Child, random: &mut Random) -> Option<Vec2> {
        let here = child.cell();
        if child.mind.goal.is_none_or(|goal| goal == here) {
            let open = self.yard.open();
            let pick = (random.unit() * open.len() as f32) as usize;
            child.mind.goal = open.get(pick).copied();
        }
        child.mind.goal.map(Cell::centre)
    }

    /// Far from whoever is it, and beside something to stand behind.
    fn hiding_place(&self, from: Cell) -> Cell {
        let things = self.yard.things();
        let worth = |cell: Cell| {
            let danger = self.danger(cell);
            let walk = self.yard.steps(from, cell);
            // Never past whoever is it.
            if walk >= danger {
                return f32::NEG_INFINITY;
            }
            let behind = things.iter().any(|thing| {
                (thing.corner.x..thing.corner.x + thing.size.x).contains(&cell.x)
                    && (cell.y == thing.corner.y - 1 || cell.y == thing.corner.y + thing.size.y)
            });
            danger - walk / 3.0 + if behind { 6.0 } else { 0.0 }
        };
        let open = self.yard.open().iter().copied();
        open.max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
            .unwrap_or(from)
    }

    /// Whom a follower follows: the sprinter, or somebody else while that one is it.
    fn friend(&self, me: usize) -> usize {
        [Nature::Sprinter, Nature::Dreamer]
            .iter()
            .filter_map(|&nature| self.children.iter().position(|c| c.nature == Some(nature)))
            .find(|&who| who != self.it && who != me)
            .unwrap_or(PLAYER)
    }

    /// How far a square is from the nearest child other than `me`.
    pub fn nearest(&self, me: usize, from: Cell) -> f32 {
        (0..CHILDREN)
            .filter(|&who| who != me)
            .map(|who| self.yard.steps(from, self.children[who].cell()))
            .fold(f32::MAX, f32::min)
    }
}
