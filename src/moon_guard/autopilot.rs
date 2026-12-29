//! A steady player, for tests, captures and measuring how hard each skill is.

use super::invaders::MARGIN;
use super::world::{Phase, World};
use super::{CANNON_Y, Input};
use crate::shared::stage::WIDTH;
use macroquad::math::Vec2;

/// Seconds ahead that it watches for danger.
const WATCH: f32 = 0.9;

/// Half the width it keeps clear of a shot.
const BERTH: f32 = 33.0;

/// How far off its aim may be when it fires.
const TRUE: f32 = 14.0;

const SPEED: f32 = 340.0;
const SHOT: f32 = 620.0;

/// Something to keep away from: where, how wide, and when it arrives and leaves.
struct Danger {
    x: f32,
    reach: f32,
    from: f32,
    to: f32,
}

impl World {
    /// What a steady player would press now.
    pub fn autopilot(&self) -> Input {
        if self.phase == Phase::Down {
            return Input::default();
        }
        let aim = self.aim();
        let off = aim - self.cannon.x;
        let wish = if off.abs() < 4.0 { 0.0 } else { off.signum() };

        let dangers = self.dangers();
        let safe = |way: f32| self.is_safe(way, &dangers);
        let across = if self.cannon.safe > 0.6 || safe(wish) {
            wish
        } else {
            [0.0, 1.0, -1.0]
                .into_iter()
                .find(|&way| safe(way))
                .unwrap_or_else(|| self.nearest_way_out(&dangers))
        };

        let covered = self.shields.iter().any(|s| s.covers(self.cannon.x));
        Input {
            across,
            fire: off.abs() < TRUE && !covered,
        }
    }

    /// Where to stand for the next shot.
    fn aim(&self) -> f32 {
        let here = self.cannon.x;
        if let Some(capsule) = &self.capsule {
            return capsule.at.x;
        }

        let rise = |at: Vec2| ((CANNON_Y - at.y) / SHOT).max(0.0);
        let mut best = (f32::INFINITY, here);
        let mut weigh = |x: f32, worth: f32| {
            if !(40.0..WIDTH - 40.0).contains(&x) {
                return;
            }
            let covered = self.shields.iter().any(|s| s.covers(x));
            let cost = (x - here).abs() - worth + if covered { 140.0 } else { 0.0 };
            if cost < best.0 {
                best = (cost, x);
            }
        };

        let rooms: Vec<f32> = (0..self.squads.len()).map(|i| self.room(i)).collect();
        for invader in &self.invaders {
            let at = self.place(invader);
            let (way, room) = if invader.is_flying() {
                (0.0, 0.0)
            } else {
                (self.squads[invader.squad].way, rooms[invader.squad])
            };
            let after = |time: f32| {
                let gone = self.pace() * time;
                // Past the edge it is on its way back.
                at.x + way * (room - (room - gone).abs())
            };
            // Where they will be when the cannon has got there and the shot has risen.
            let mut drive = 0.0;
            for _ in 0..4 {
                drive = (after(drive + rise(at)) - here).abs() / SPEED;
            }
            weigh(after(drive + rise(at)), at.y * 0.5);
        }
        if let Some(ship) = &self.ship {
            let speed = ship.way * self.skill.ship_speed;
            weigh(ship.at.x + speed * (rise(ship.at) + 0.1), 330.0);
        }
        if let Some(mothership) = &self.mothership {
            let speed = mothership.way * mothership.speed(&self.skill) * self.haste();
            for at in mothership.targets() {
                weigh(at.x + speed * (rise(at) + 0.05), 190.0);
            }
        }
        best.1
    }

    /// How far a squad can march before it turns.
    fn room(&self, squad: usize) -> f32 {
        let way = self.squads[squad].way;
        self.invaders
            .iter()
            .filter(|i| i.squad == squad)
            .map(|i| {
                let x = self.squads[squad].at.x + i.home.x;
                let edge = if way > 0.0 { WIDTH - x } else { x };
                edge - i.kind.half().x - MARGIN
            })
            .fold(WIDTH, f32::min)
            .max(0.0)
    }

    fn dangers(&self) -> Vec<Danger> {
        let bombs = self.bombs.iter().map(|bomb| Danger {
            x: bomb.at.x,
            reach: BERTH,
            from: bomb.lands_in(),
            to: bomb.lands_in() + 34.0 / bomb.speed,
        });
        let dives = self.invaders.iter().filter_map(|i| i.dive).map(|dive| {
            let (from, to) = dive.low();
            Danger {
                x: dive.target,
                reach: BERTH + 26.0,
                from: from - 0.3,
                to: to + 0.2,
            }
        });
        bombs
            .chain(dives)
            .filter(|danger| danger.to > 0.0 && danger.from < WATCH)
            .collect()
    }

    /// Whether going one way for a moment, then standing still, keeps clear of it all.
    fn is_safe(&self, way: f32, dangers: &[Danger]) -> bool {
        let at = |time: f32| {
            let x = self.cannon.x + way * SPEED * time.min(0.12);
            x.clamp(34.0, WIDTH - 34.0)
        };
        dangers.iter().all(|danger| {
            [danger.from.max(0.0), danger.to]
                .into_iter()
                .all(|time| (at(time) - danger.x).abs() > danger.reach)
        })
    }

    /// Towards the nearest place that nothing is about to hit.
    fn nearest_way_out(&self, dangers: &[Danger]) -> f32 {
        let clear = |x: f32| dangers.iter().all(|d| (x - d.x).abs() > d.reach);
        (1..60)
            .flat_map(|i| [1.0, -1.0].map(|way| (way, self.cannon.x + way * 6.0 * i as f32)))
            .find(|&(_, x)| (34.0..WIDTH - 34.0).contains(&x) && clear(x))
            .map_or(0.0, |(way, _)| way)
    }
}
