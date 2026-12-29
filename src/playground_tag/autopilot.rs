//! A steady player, for tests and captures.

use macroquad::math::Vec2;

use super::PLAYER;
use super::world::{Input, World};
use super::yard::Cell;

/// Squares at which whoever is it is too close to think of marbles.
const CLOSE: f32 = 4.0;

impl World {
    /// What a steady player would press now.
    pub fn autopilot(&self) -> Input {
        let me = &self.children[PLAYER];
        let from = me.cell();
        let scene = self.scene();
        let toward = |place: Option<Vec2>, dash: bool| Input {
            want: place
                .and_then(|place| self.yard.steer(me.at, place))
                .unwrap_or(Vec2::ZERO),
            dash,
        };

        if self.it == PLAYER {
            // Somebody out of puff is the best catch.
            let effort = |who: usize| {
                let other = &self.children[who];
                let rest = if other.mind.puffed > 0.0 { 5.0 } else { 0.0 };
                let wait = if other.safe > 0.5 { 20.0 } else { 0.0 };
                self.yard.steps(from, other.cell()) + wait - rest
            };
            let target = (1..self.children.len()).min_by(|&a, &b| effort(a).total_cmp(&effort(b)));
            return toward(
                target.map(|who| scene.intercept(me.at, who, 3.0)),
                target.is_some_and(|who| self.yard.steps(from, self.children[who].cell()) < 4.0),
            );
        }

        let danger = scene.danger(from);
        let hunted = self.children[self.it].mind.target == Some(PLAYER);
        let dash = danger < 3.0 && hunted && self.counting().is_none();

        let refuges = scene.refuges(from, self.skill.player_pace);
        let wanted = |cell: Cell| {
            self.marbles.contains(&cell) || self.treat.is_some_and(|treat| treat.cell == cell)
        };
        // Nothing is worth being cornered for.
        let prize = refuges
            .onward()
            .filter(|r| wanted(r.cell) && (danger > CLOSE || scene.danger(r.cell) > CLOSE))
            .min_by(|a, b| a.steps.total_cmp(&b.steps));
        // Carrying on is better than changing between two ways that are as good.
        let onward = |cell: Cell| {
            let way = (cell.centre() - me.at).normalize_or_zero();
            me.heading.map_or(0.0, |heading| heading.dot(way))
        };
        let worth = |cell: Cell, steps: f32| scene.danger(cell) * 2.0 - steps + onward(cell) * 2.0;
        let away = || {
            refuges
                .onward()
                .max_by(|a, b| worth(a.cell, a.steps).total_cmp(&worth(b.cell, b.steps)))
        };
        let place = prize
            .or_else(away)
            .and_then(|refuge| refuges.way(&self.yard, me.at, refuge.cell))
            .or_else(|| scene.step_away(from));
        toward(place, dash)
    }

    /// What to press to lose: run to whoever is it, and then tag nobody.
    pub fn give_up(&self) -> Input {
        let me = &self.children[PLAYER];
        let place = if self.it == PLAYER {
            let scene = self.scene();
            let far = |cell: Cell| scene.nearest(PLAYER, cell);
            self.yard
                .exits(me.cell())
                .map(|(cell, _)| cell)
                .max_by(|&a, &b| far(a).total_cmp(&far(b)))
                .map(Cell::centre)
        } else {
            Some(self.children[self.it].at)
        };
        Input {
            want: place
                .and_then(|place| self.yard.steer(me.at, place))
                .unwrap_or(Vec2::ZERO),
            dash: false,
        }
    }
}
