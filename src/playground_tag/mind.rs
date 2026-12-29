//! How the other children decide which way to go.

use super::child::{Child, Nature};
use super::maze::{Cell, Dir, Maze};
use super::skill::Skill;
use super::{CHILDREN, PLAYER};
use crate::shared::random::Random;

/// Seconds before a child may double back again, so that nobody dithers.
const SETTLED: f32 = 0.6;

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
    pub maze: &'a Maze,
    pub children: &'a [Child; CHILDREN],
    pub it: usize,
    /// Seconds until whoever is it may move.
    pub head_start: f32,
    /// Seconds for which nobody hunts the player.
    pub mercy: f32,
    pub skill: &'a Skill,
    /// The pace of whoever is it, in squares a second.
    pub threat: f32,
}

/// Somewhere a runner reaches before the chaser can.
#[derive(Debug, Clone, Copy)]
pub struct Refuge {
    pub cell: Cell,
    /// The first step of the way there. None for staying put.
    pub first: Option<Dir>,
    pub steps: u8,
}

impl Scene<'_> {
    /// Steps from whoever is it to a square, by the way they are already going.
    pub fn danger(&self, cell: Cell) -> u8 {
        let it = &self.children[self.it];
        self.maze
            .steps(it.cell, cell)
            .min(self.maze.steps(it.next(self.maze), cell))
    }

    /// Everywhere a runner at `from` gets to safely, nearest first.
    pub fn refuges(&self, from: Cell, pace: f32) -> Vec<Refuge> {
        let holds = |cell, steps: u8| {
            f32::from(steps) / pace + MARGIN
                < self.head_start + f32::from(self.danger(cell)) / self.threat
        };
        let mut found = vec![Refuge {
            cell: from,
            first: None,
            steps: 0,
        }];
        let mut next = 0;
        while let Some(&here) = found.get(next) {
            next += 1;
            for (dir, cell) in self.maze.exits(here.cell) {
                let steps = here.steps + 1;
                if holds(cell, steps) && found.iter().all(|r| r.cell != cell) {
                    found.push(Refuge {
                        cell,
                        first: here.first.or(Some(dir)),
                        steps,
                    });
                }
            }
        }
        found
    }

    /// The step that leads farthest from whoever is it, when nowhere is safe.
    pub fn step_away(&self, from: Cell) -> Option<Dir> {
        self.maze
            .exits(from)
            .max_by_key(|&(_, cell)| self.danger(cell))
            .map(|(dir, _)| dir)
    }

    /// A place to head for when chasing somebody: where they are, or a little ahead.
    pub fn aim(&self, from: Cell, target: usize, foresight: usize) -> Cell {
        let runner = &self.children[target];
        let mut cell = runner.next(self.maze);
        let near = usize::from(self.maze.steps(from, cell)) <= foresight;
        if let (Some(dir), false) = (runner.heading, near) {
            for _ in 0..foresight {
                if !self.maze.leads(cell, dir) {
                    break;
                }
                cell = self.maze.beside(cell, dir);
            }
        }
        cell
    }

    /// Picks another child's way on from the middle of a square.
    pub fn decide(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Dir> {
        let way = if self.it == me {
            self.chase(me, child, random)
        } else {
            self.keep_away(me, child, random)
        }?;

        let back = child.facing.opposite();
        if way != back {
            return Some(way);
        }
        if child.mind.turned > SETTLED {
            child.mind.turned = 0.0;
            return Some(way);
        }
        let mut on = self.maze.exits(child.cell).map(|(dir, _)| dir);
        on.find(|&dir| dir != back).or(Some(way))
    }

    fn chase(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Dir> {
        let here = child.cell;
        child.mind.calm = false;
        child.mind.goal = None;

        let friend = self.friend(me);
        let cost = |who: usize| {
            let runner = &self.children[who];
            let mut cost = f32::from(self.maze.steps(here, runner.cell));
            if who == PLAYER {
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
        let gap = self.maze.steps(here, self.children[target].cell);

        match child.nature {
            Some(Nature::Sprinter) if gap < 7 => child.mind.start_sprint(),
            Some(Nature::Dreamer) if gap > 4 => {
                if child.mind.dream > 0.0 {
                    return None;
                }
                if random.unit() < 0.09 / self.skill.wits {
                    child.mind.dream = random.range(0.6, 1.4);
                }
            }
            _ => {}
        }

        let aim = self.aim(here, target, self.skill.foresight);
        let straight = child.heading.filter(|&dir| self.maze.leads(here, dir));
        self.maze
            .toward(here, aim)
            .or(self.children[target].heading)
            .filter(|&dir| self.maze.leads(here, dir))
            .or(straight)
    }

    fn keep_away(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Dir> {
        let danger = self.danger(child.cell);
        let notice = self.skill.wits
            * match child.nature {
                Some(Nature::Careful) => 11.0,
                Some(Nature::Dreamer) => 5.0,
                _ => 7.0,
            };

        child.mind.calm = f32::from(danger) > notice;
        if child.mind.calm {
            return self.stroll(me, child, random);
        }

        child.mind.dream = 0.0;
        if child.nature == Some(Nature::Sprinter) && danger < 6 && self.head_start <= 0.0 {
            child.mind.start_sprint();
        }

        let refuges = self.refuges(child.cell, self.skill.flee_pace);
        let kept = child
            .mind
            .goal
            .filter(|&goal| goal != child.cell)
            .and_then(|goal| refuges.iter().find(|r| r.cell == goal));
        if let Some(refuge) = kept {
            return refuge.first;
        }

        // The whim keeps two runners from always choosing the same way.
        let best = refuges
            .iter()
            .filter(|refuge| refuge.steps > 0)
            .map(|refuge| {
                let far = f32::from(self.danger(refuge.cell));
                let worth =
                    far - 0.4 * f32::from(refuge.steps) + random.range(0.0, self.skill.whim);
                (refuge, worth)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match best {
            Some((refuge, _)) => {
                child.mind.goal = Some(refuge.cell);
                refuge.first
            }
            None => self.step_away(child.cell),
        }
    }

    /// What each child does while nobody is after them.
    fn stroll(&self, me: usize, child: &mut Child, random: &mut Random) -> Option<Dir> {
        let here = child.cell;
        match child.nature {
            Some(Nature::Careful) => {
                let hide = child.mind.goal.unwrap_or_else(|| self.hiding_place(here));
                child.mind.goal = Some(hide);
                self.maze.toward(here, hide)
            }
            Some(Nature::Follower) => {
                let friend = self.children[self.friend(me)].cell;
                let gap = self.maze.steps(here, friend);
                let near = if child.heading.is_some() { 1 } else { 3 };
                child.mind.goal = None;
                if gap <= near {
                    return None;
                }
                self.maze.toward(here, friend)
            }
            Some(Nature::Dreamer) => {
                if child.mind.dream > 0.0 {
                    return None;
                }
                if child.heading.is_some() && random.unit() < 0.10 {
                    child.mind.dream = random.range(1.0, 2.6);
                    return None;
                }
                child.mind.goal = None;
                self.wander(child, random)
            }
            _ => {
                let arrived = child.mind.goal.is_none_or(|goal| goal == here);
                if arrived {
                    let open = self.maze.open();
                    let pick = (random.unit() * open.len() as f32) as usize;
                    child.mind.goal = open.get(pick).copied();
                }
                self.maze.toward(here, child.mind.goal?)
            }
        }
    }

    /// Any way on but back.
    fn wander(&self, child: &Child, random: &mut Random) -> Option<Dir> {
        let back = child.facing.opposite();
        let ways: Vec<Dir> = self
            .maze
            .exits(child.cell)
            .map(|(dir, _)| dir)
            .filter(|&dir| dir != back)
            .collect();
        let pick = (random.unit() * ways.len() as f32) as usize;
        ways.get(pick).copied().or(Some(back))
    }

    /// Far from whoever is it, and beside something to stand behind.
    fn hiding_place(&self, from: Cell) -> Cell {
        let things = self.maze.things();
        let worth = |cell: Cell| {
            let danger = i32::from(self.danger(cell));
            let walk = i32::from(self.maze.steps(from, cell));
            // Never past whoever is it.
            if walk >= danger {
                return i32::MIN;
            }
            let behind = things.iter().any(|thing| {
                (thing.corner.x..thing.corner.x + thing.size.x).contains(&cell.x)
                    && (cell.y == thing.corner.y - 1 || cell.y == thing.corner.y + thing.size.y)
            });
            danger - walk / 3 + if behind { 6 } else { 0 }
        };
        let open = self.maze.open().iter().copied();
        open.max_by_key(|&cell| worth(cell)).unwrap_or(from)
    }

    /// Whom a follower follows: the sprinter, or somebody else while that one is it.
    fn friend(&self, me: usize) -> usize {
        [Nature::Sprinter, Nature::Dreamer]
            .iter()
            .filter_map(|&nature| self.children.iter().position(|c| c.nature == Some(nature)))
            .find(|&who| who != self.it && who != me)
            .unwrap_or(PLAYER)
    }

    /// Steps from a square to the nearest child other than `me`.
    pub fn nearest(&self, me: usize, from: Cell) -> u8 {
        (0..CHILDREN)
            .filter(|&who| who != me)
            .map(|who| self.maze.steps(from, self.children[who].cell))
            .min()
            .unwrap_or(0)
    }
}
