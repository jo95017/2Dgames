//! Both sides' shots: letting them go, and what they hit.

use macroquad::math::{Vec2, vec2};

use super::invaders::Kind;
use super::mothership::{Mothership, Struck};
use super::powers::{Capsule, Ship};
use super::world::{Phase, World};
use super::{CANNON_Y, Event, GROUND};

const SHOT_SPEED: f32 = 620.0;

/// A shot this high has missed.
const CEILING: f32 = 44.0;

/// How far each shot of a pair is from the cannon's middle.
const PAIR: f32 = 12.0;

/// Half the cannon's width and height, as the invaders' shots see it.
const CANNON: Vec2 = vec2(22.0, 15.0);

/// An enemy shot takes at least this long to land, and those that land within
/// `TOGETHER` seconds of each other are at least `GAP` apart: the cannon always has
/// somewhere to go, and time to get there.
const NOTICE: f32 = 0.6;
const TOGETHER: f32 = 0.45;
const GAP: f32 = 130.0;

/// The same gap beside a hawk's dive, which is wider than a shot.
const DIVE_GAP: f32 = 180.0;

/// One of the player's shots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    pub at: Vec2,
}

/// One of the invaders' shots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bomb {
    pub at: Vec2,
    pub speed: f32,
    pub from: Kind,
}

impl Bomb {
    /// Seconds until it is down to the top of the cannon.
    pub fn lands_in(&self) -> f32 {
        (CANNON_Y - CANNON.y - self.at.y) / self.speed
    }
}

impl World {
    pub(super) fn fire(&mut self) {
        let barrels: &[f32] = if self.double > 0.0 {
            &[-PAIR, PAIR]
        } else {
            &[0.0]
        };
        if self.reload > 0.0 || self.shots.len() + barrels.len() > self.skill.shots * barrels.len()
        {
            return;
        }
        self.reload = self.skill.reload;
        let muzzle = self.cannon.place() - vec2(0.0, 22.0);
        self.shots.extend(barrels.iter().map(|&off| Shot {
            at: muzzle + vec2(off, 0.0),
        }));
        self.events.push(Event::Fired);
    }

    /// Lets the invaders fire when it is time, if a shot would be fair.
    pub(super) fn answer_fire(&mut self, dt: f32) {
        self.until_bomb -= dt;
        if self.until_bomb > 0.0 || self.bombs.len() >= self.skill.bombs {
            return;
        }

        let muzzles = self.muzzles();
        if muzzles.is_empty() {
            return;
        }
        let aimed = self.random.unit() < self.skill.aim;
        let first = if aimed {
            let off = |i: &usize| (muzzles[*i].0.x - self.cannon.x).abs();
            (0..muzzles.len())
                .min_by(|a, b| off(a).total_cmp(&off(b)))
                .unwrap_or(0)
        } else {
            (self.random.unit() * muzzles.len() as f32) as usize
        };

        let fair = (0..muzzles.len()).find_map(|i| {
            let (at, from) = muzzles[(first + i) % muzzles.len()];
            let bomb = Bomb {
                at,
                speed: self.skill.bomb_speed,
                from,
            };
            self.is_fair(&bomb).then_some(bomb)
        });
        let Some(bomb) = fair else {
            self.until_bomb = 0.1;
            return;
        };
        self.bombs.push(bomb);
        self.events.push(Event::Bombed { at: bomb.at });
        self.until_bomb = self.skill.lull * self.random.range(0.6, 1.4) / self.heat();
    }

    /// The invaders with nobody in front of them, and the mothership's pods.
    fn muzzles(&self) -> Vec<(Vec2, Kind)> {
        let places: Vec<(Vec2, Kind)> = self
            .invaders
            .iter()
            .filter(|i| i.dive.is_none())
            .map(|i| (self.place(i), i.kind))
            .collect();
        let clear = |at: Vec2| {
            !places
                .iter()
                .any(|(other, _)| other.y > at.y + 10.0 && (other.x - at.x).abs() < 40.0)
        };
        let mut muzzles: Vec<(Vec2, Kind)> = places
            .iter()
            .filter(|(at, _)| clear(*at))
            .map(|&(at, kind)| (at + vec2(0.0, kind.half().y), kind))
            .collect();
        if let Some(mothership) = &self.mothership {
            let pods = mothership.targets().into_iter();
            muzzles.extend(pods.map(|at| (at, Kind::Hawk)));
        }
        muzzles
    }

    fn is_fair(&self, bomb: &Bomb) -> bool {
        let lands = bomb.lands_in();
        let apart = |x: f32, gap: f32| (x - bomb.at.x).abs() >= gap;
        let beside_bombs = self
            .bombs
            .iter()
            .all(|other| (other.lands_in() - lands).abs() > TOGETHER || apart(other.at.x, GAP));
        let beside_dives = self.invaders.iter().filter_map(|i| i.dive).all(|dive| {
            let (from, to) = dive.low();
            lands < from - TOGETHER || lands > to + TOGETHER || apart(dive.target, DIVE_GAP)
        });
        lands >= NOTICE && beside_bombs && beside_dives
    }

    /// Whether a hawk could come down at `x` now and leave room beside every shot.
    pub(super) fn may_dive_at(&self, x: f32, low: (f32, f32)) -> bool {
        self.bombs.iter().all(|bomb| {
            let lands = bomb.lands_in();
            lands < low.0 - TOGETHER
                || lands > low.1 + TOGETHER
                || (bomb.at.x - x).abs() >= DIVE_GAP
        })
    }

    /// Moves the player's shots up, and sees what they hit.
    pub(super) fn fly_shots(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            let from = shot.at.y;
            shot.at.y -= SHOT_SPEED * dt;
            !self.shot_meets(shot.at, from) && shot.at.y > CEILING
        });
        self.shots = shots;
    }

    /// Answers one shot that has risen from `from`. Returns whether it is spent.
    fn shot_meets(&mut self, at: Vec2, from: f32) -> bool {
        let bite = self.skill.bite * 0.75;
        for shield in &mut self.shields {
            if let Some(at) = shield.strike(at.x, from, at.y, bite, &mut self.random) {
                self.events.push(Event::Crumbled { at });
                return true;
            }
        }

        let met =
            |b: &Bomb| (b.at.x - at.x).abs() < 12.0 && b.at.y > at.y - 8.0 && b.at.y < from + 8.0;
        if let Some(i) = self.bombs.iter().position(met) {
            let at = self.bombs.swap_remove(i).at;
            self.events.push(Event::Met { at });
            return true;
        }

        // The last invader is quick, so a near miss is good enough.
        let near = if self.invaders.len() == 1 { 12.0 } else { 3.0 };
        let hit = |middle: Vec2, half: Vec2| {
            (middle.x - at.x).abs() < half.x + near
                && at.y < middle.y + half.y
                && from > middle.y - half.y
        };

        if let Some(ship) = self.ship.filter(|ship| hit(ship.at, Ship::HALF)) {
            self.ship = None;
            let points = self.earn(150);
            self.events.push(Event::ShipDestroyed {
                at: ship.at,
                points,
            });
            self.capsule = Some(Capsule {
                power: ship.cargo,
                at: ship.at,
                rest: 0.0,
            });
            return true;
        }

        let struck = (0..self.invaders.len()).find(|&i| {
            let invader = &self.invaders[i];
            hit(self.place(invader), invader.kind.half())
        });
        if let Some(i) = struck {
            self.strike_invader(i);
            return true;
        }

        let over = self
            .mothership
            .as_ref()
            .is_some_and(|m| hit(m.at, Mothership::HALF));
        if over {
            self.strike_mothership(at);
        }
        over
    }

    fn strike_invader(&mut self, i: usize) {
        let at = self.place(&self.invaders[i]);
        if self.invaders[i].shield {
            self.invaders[i].shield = false;
            self.events.push(Event::Bared { at });
            return;
        }

        let gone = self.invaders.swap_remove(i);
        if gone.kind == Kind::Splitter {
            for side in [-17.0, 17.0] {
                self.next_id += 1;
                self.invaders.push(super::Invader {
                    id: self.next_id,
                    kind: Kind::Shard,
                    home: gone.home + vec2(side, 0.0),
                    ..gone
                });
            }
        }
        let points = self.earn(gone.kind.points());
        self.events.push(Event::Destroyed {
            kind: gone.kind,
            at,
            points,
        });
    }

    fn strike_mothership(&mut self, at: Vec2) {
        let Some(mothership) = &mut self.mothership else {
            return;
        };
        let at = vec2(at.x, mothership.at.y + Mothership::HALF.y);
        let middle = mothership.at;
        match mothership.strike(at.x) {
            Struck::Armour => self.events.push(Event::Glanced { at }),
            Struck::Pod => self.events.push(Event::PodHit { at }),
            Struck::Core => self.events.push(Event::CoreHit { at }),
            struck @ (Struck::PodLost | Struck::LastPodLost) => {
                let points = self.earn(100);
                self.events.push(Event::PodLost { at, points });
                if struck == Struck::LastPodLost {
                    self.events.push(Event::CoreBared);
                }
            }
            Struck::CoreLost => {
                let points = self.earn(1_000);
                self.mothership = None;
                self.events
                    .push(Event::MothershipLost { at: middle, points });
                // Its escort goes up with it.
                for invader in std::mem::take(&mut self.invaders) {
                    self.events.push(Event::Destroyed {
                        kind: invader.kind,
                        at: invader.place(&self.squads[invader.squad]),
                        points: 0,
                    });
                }
                self.bombs.clear();
                self.enter(Phase::Won);
                self.events.push(Event::Won);
            }
        }
    }

    /// Moves the invaders' shots down, and sees what they hit.
    pub(super) fn drop_bombs(&mut self, dt: f32) {
        let mut bombs = std::mem::take(&mut self.bombs);
        let standing = self.phase == Phase::Fighting && self.cannon.safe == 0.0;
        let mut struck = false;
        bombs.retain_mut(|bomb| {
            let from = bomb.at.y;
            bomb.at.y += bomb.speed * dt;
            for shield in &mut self.shields {
                let bite = self.skill.bite;
                if let Some(at) = shield.strike(bomb.at.x, from, bomb.at.y, bite, &mut self.random)
                {
                    self.events.push(Event::Crumbled { at });
                    return false;
                }
            }
            if standing && !struck && self.cannon.touches(bomb.at, Vec2::ZERO) {
                struck = true;
                return false;
            }
            if bomb.at.y > GROUND {
                self.events.push(Event::Grounded {
                    at: vec2(bomb.at.x, GROUND),
                });
                return false;
            }
            true
        });
        self.bombs = bombs;
        if struck {
            self.lose_cannon();
        }
    }
}

impl super::Cannon {
    /// Whether something of half size `half` touches the cannon.
    pub(super) fn touches(&self, at: Vec2, half: Vec2) -> bool {
        let off = (at - self.place()).abs();
        off.x < CANNON.x + half.x && off.y < CANNON.y + half.y
    }
}
