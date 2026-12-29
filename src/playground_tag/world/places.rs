//! Where the children and the marbles start.

use super::World;
use crate::playground_tag::child::Child;
use crate::playground_tag::maze::Cell;
use crate::playground_tag::{CHILDREN, PLAYER};

impl World {
    /// The player starts below the middle, clear of the card that opens a playtime, and
    /// the others well apart. Every second playtime is the player's turn to be it. In the
    /// rest, whoever is it starts farthest away.
    pub(super) fn scatter_children(&mut self) {
        let (across, down) = (self.maze.width() / 2, self.maze.height() * 3 / 4);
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

    pub(super) fn scatter_marbles(&mut self) {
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
}
