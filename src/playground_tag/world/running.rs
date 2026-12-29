//! How fast everyone goes, and how the player's keys and the others' minds steer them.

use super::{Input, World};
use crate::playground_tag::child::Nature;
use crate::playground_tag::maze::Dir;
use crate::playground_tag::{CHILDREN, Event, PLAYER};

/// Seconds a turn is remembered after its key is let go.
const REMEMBER: f32 = 0.9;

/// How far past a corner a new press still means that corner, in squares.
const LATE: f32 = 0.3;

const DASH: f32 = 0.5;
pub const DASH_REST: f32 = 5.0;
const DASH_PACE: f32 = 1.7;

const TREAT_PACE: f32 = 1.45;

/// Pace through a tunnel, as a share of a run.
const CRAWL: f32 = 0.6;

impl World {
    /// Whether the player is running faster than usual.
    pub fn is_dashing(&self) -> bool {
        self.dash > 0.0
    }

    /// How fast a child runs now, in squares a second.
    pub(super) fn pace(&self, who: usize) -> f32 {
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

    /// Notes what the player wants, and remembers it for a moment.
    pub(super) fn hear(&mut self, input: &Input, dt: f32) {
        self.wish_left -= dt;
        if input.want.is_some() {
            self.wish = input.want;
            self.wish_left = REMEMBER;
        } else if self.wish_left <= 0.0 {
            self.wish = None;
        }
    }

    /// Whether a child must stand and count.
    fn stands(&self, who: usize) -> bool {
        who == self.it && self.count > 0.0
    }

    /// Answers the dash key, and a press to turn round or to take a corner just missed.
    pub(super) fn run_player(&mut self, input: &Input) {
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

    pub(super) fn move_player(&mut self, distance: f32) {
        if self.stands(PLAYER) {
            return;
        }
        let (maze, wish) = (&self.maze, self.wish);
        self.children[PLAYER].run(maze, distance, |child| {
            let open = |dir: &Dir| maze.leads(child.cell, *dir);
            let ahead = child.heading;
            wish.filter(open).or(ahead.filter(open)).or_else(|| {
                // A bend with one way on needs no key, unless one is held against it.
                let back = ahead?.opposite();
                let mut on = maze
                    .exits(child.cell)
                    .map(|(dir, _)| dir)
                    .filter(|&d| d != back);
                on.next()
                    .filter(|_| on.next().is_none())
                    .filter(|way| wish != Some(way.opposite()))
            })
        });
    }

    pub(super) fn run_others(&mut self, dt: f32) {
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
}
