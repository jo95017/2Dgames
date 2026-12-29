//! A steady player, for tests and captures.

use super::maze::{Cell, Dir};
use super::mind::Refuge;
use super::world::{Input, World};
use super::{PLAYER, Phase};

/// Steps at which whoever is it is too close to think of marbles.
const CLOSE: u8 = 5;

impl World {
    /// What a steady player would press now.
    pub fn autopilot(&self) -> Input {
        let me = &self.children[PLAYER];
        let mut input = Input {
            want: me.heading,
            dash: false,
        };
        // A press just after a corner means that corner, so wait for the next.
        let just_left = me.heading.is_some() && me.progress < 0.4;
        if self.phase != Phase::Playing || just_left {
            return input;
        }

        let from = me.next(&self.maze);
        let scene = self.scene();
        if self.it == PLAYER {
            // Somebody out of puff is the best catch.
            let effort = |who: usize| {
                let other = &self.children[who];
                let rest = if other.mind.puffed > 0.0 { 5 } else { 0 };
                let wait = if other.safe > 0.5 { 20 } else { 0 };
                i32::from(self.maze.steps(from, other.cell)) + wait - rest
            };
            if let Some(target) = (1..self.children.len()).min_by_key(|&who| effort(who)) {
                let aim = scene.aim(from, target, 3);
                input.want = self.maze.toward(from, aim).or(input.want);
                input.dash = self.maze.steps(from, self.children[target].cell) < 5;
            }
            return input;
        }

        let danger = scene.danger(from);
        let hunted = self.children[self.it].mind.target == Some(PLAYER);
        input.dash = danger < 4 && hunted && self.counting().is_none();

        // Going back between two squares would only be thought better of a moment later, so
        // it is for when there is no way on.
        let back = me.heading.map(Dir::opposite);
        let refuges = scene.refuges(from, self.skill.player_pace);
        let onward = |refuge: &&Refuge| refuge.steps > 0 && refuge.first != back;
        let wanted = |cell: Cell| {
            self.marbles.contains(&cell) || self.treat.is_some_and(|treat| treat.cell == cell)
        };
        let prize = refuges
            .iter()
            .filter(onward)
            .filter(|r| wanted(r.cell))
            // Nothing is worth being cornered for.
            .find(|r| danger > CLOSE || scene.danger(r.cell) > CLOSE);
        let away = refuges
            .iter()
            .filter(onward)
            .max_by_key(|r| i32::from(scene.danger(r.cell)) * 2 - i32::from(r.steps));
        input.want = prize
            .or(away)
            .and_then(|refuge| refuge.first)
            .or_else(|| scene.step_away(from))
            .or(input.want);
        input
    }

    /// What to press to lose: run to whoever is it, and then tag nobody.
    pub fn give_up(&self) -> Input {
        let from = self.children[PLAYER].next(&self.maze);
        let want = if self.it == PLAYER {
            let scene = self.scene();
            self.maze
                .exits(from)
                .max_by_key(|&(_, cell)| scene.nearest(PLAYER, cell))
                .map(|(dir, _)| dir)
        } else {
            self.maze.toward(from, self.children[self.it].cell)
        };
        Input { want, dash: false }
    }
}
