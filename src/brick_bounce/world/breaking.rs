//! How bricks crack, break, set one another off and come free.

use macroquad::math::{Vec2, vec2};

use super::super::bricks::{Brick, Kind, Motion};
use super::super::events::Event;
use super::super::walls::VAULT;
use super::World;

/// The longest run that still raises a brick's worth.
const BEST_RUN: u32 = 10;

/// Seconds between a burst and the next one it sets off.
const FUSE: f32 = 0.09;

/// How far a burst reaches past its own edges.
const REACH: Vec2 = vec2(32.0, 26.0);

impl World {
    /// Hurts an open brick, and breaks it if that was the last hit it could take.
    pub(super) fn damage(&mut self, i: usize) {
        self.idle = 0.0;
        self.run += 1;
        self.best_run = self.best_run.max(self.run);

        let brick = &mut self.bricks[i];
        brick.hits = brick.hits.saturating_sub(1);
        let brick = self.bricks[i].clone();

        let mut worth = self.skill.points() * self.run.min(BEST_RUN);
        if self.rush > 0.0 {
            worth *= 2;
        }
        if brick.hits > 0 {
            self.score += worth / 2;
            self.events.push(Event::BrickHit {
                at: brick.at,
                id: brick.id,
                kind: brick.kind,
                run: self.run,
            });
            return;
        }

        if brick.kind == Kind::Core {
            worth += 1_000;
        }
        self.score += worth;
        self.events.push(Event::BrickBroken {
            at: brick.at,
            shape: brick.shape,
            kind: brick.kind,
            colour: brick.colour,
            run: self.run,
            points: worth,
        });
        if brick.kind == Kind::Burst {
            self.burst(&brick);
        }
        self.drop_gift(brick.at);
    }

    /// Sets off everything beside a burst: other bursts a moment later.
    fn burst(&mut self, centre: &Brick) {
        self.events.push(Event::Burst { at: centre.at });
        for i in 0..self.bricks.len() {
            let brick = &mut self.bricks[i];
            let off = (brick.at - centre.at).abs() - brick.half - centre.half;
            if !brick.is_open() || brick.hits == 0 || off.x > REACH.x || off.y > REACH.y {
                continue;
            }
            match brick.kind {
                Kind::Burst => brick.fuse = brick.fuse.or(Some(FUSE)),
                Kind::Core => self.damage(i),
                _ => {
                    brick.hits = 1;
                    self.damage(i);
                }
            }
        }
    }

    pub(super) fn burn_fuses(&mut self, dt: f32) {
        for i in 0..self.bricks.len() {
            let brick = &mut self.bricks[i];
            if let Some(fuse) = &mut brick.fuse {
                *fuse -= dt;
                if *fuse <= 0.0 && brick.hits > 0 {
                    self.damage(i);
                }
            }
        }
    }

    /// Frees the vault's next ring. Its heart, once free, swings from side to side.
    pub(super) fn unlock(&mut self) {
        let ring = self
            .bricks
            .iter()
            .filter(|brick| brick.is_breakable())
            .map(|brick| brick.lock)
            .min()
            .unwrap_or(0);
        let wall_time = self.wall_time;
        let hard = f32::from(self.skill.level - 1);
        for brick in self.bricks.iter_mut().filter(|brick| brick.lock > 0) {
            brick.lock -= ring;
            if brick.kind == Kind::Core && brick.lock == 0 {
                let period = 9.0 - hard;
                brick.motion = Motion::Slide {
                    home: VAULT,
                    span: vec2(120.0 + 40.0 * hard, 0.0),
                    period,
                    // Starts from the middle, where it is.
                    phase: -wall_time / period,
                };
            }
        }
        self.idle = 0.0;
        self.events.push(Event::Unlocked { ring });
    }

    /// Breaks one of the last few bricks for a player who has waited too long.
    pub(super) fn spark(&mut self) {
        let open: Vec<usize> = (0..self.bricks.len())
            .filter(|&i| self.bricks[i].is_open())
            .collect();
        let pick = (self.random.unit() * open.len() as f32) as usize;
        if let Some(&i) = open.get(pick) {
            self.events.push(Event::Zapped {
                at: self.bricks[i].at,
            });
            self.damage(i);
            // The next one comes sooner.
            self.idle = self.skill.spark - 5.0;
        }
    }
}
