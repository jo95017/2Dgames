//! Fighting: both sides' weapons, what they hit, and where the fighters come from.

use macroquad::math::{Vec2, vec2};

use super::{COMBO_TIME, MAST_WARNING, PATROLS, Phase, TOP_COMBO, World};
use crate::storm_petrel::Input;
use crate::storm_petrel::aircraft::Flight;
use crate::storm_petrel::course::{FINISH, Stage};
use crate::storm_petrel::enemies::{Enemy, Fire, Formation, Kind, Target};
use crate::storm_petrel::events::{Blast, Event};
use crate::storm_petrel::weapons::{self, Bomb, Missile, Pass, Rocket, Shell, Shot};

impl World {
    pub(super) fn fire(&mut self, input: &Input, dt: f32) {
        if self.phase != Phase::Flying || self.aircraft.flight != Flight::Flying {
            return;
        }

        let pos = self.aircraft.pos;
        let vel = self.aircraft.vel;
        let heading = self.aircraft.heading();

        let was_overheated = self.aircraft.overheated;
        if self.aircraft.work_cannon(input.cannon, dt) {
            let aim = Vec2::from_angle(self.random.spread(0.008)).rotate(heading);
            self.shots.push(Shot {
                shell: Shell::Round,
                pos: pos + heading * 46.0,
                vel: aim * 1150.0 + vec2(vel.x, 0.0) * 0.6,
                life: 0.75,
                pass: Pass::new(),
            });
            self.events.push(Event::Cannon);
        }
        if self.aircraft.overheated && !was_overheated {
            self.events.push(Event::Overheated);
        }

        if input.rocket && !self.held.rocket {
            if self.aircraft.rockets > 0 {
                self.aircraft.rockets -= 1;
                self.launches += 1;
                self.rockets.push(Rocket {
                    serial: self.launches,
                    pos: pos + heading * 20.0 - vec2(0.0, 12.0),
                    vel: heading * (vel.length() + 160.0),
                    life: 1.6,
                });
                self.events.push(Event::RocketAway);
            } else {
                self.events.push(Event::Empty);
            }
        }

        if input.bomb && !self.held.bomb {
            if self.aircraft.bombs > 0 {
                self.aircraft.bombs -= 1;
                self.bombs.push(Bomb {
                    pos: pos - vec2(0.0, 14.0),
                    vel,
                });
                self.events.push(Event::BombAway);
            } else {
                self.events.push(Event::Empty);
            }
        }
    }

    pub(super) fn move_shots(&mut self, dt: f32) {
        let mut shots = std::mem::take(&mut self.shots);

        shots.retain_mut(|shot| {
            shot.pos += shot.vel * dt;
            shot.life -= dt;
            match shot.shell {
                Shell::Round => self.move_round(shot),
                Shell::Tracer => self.move_tracer(shot),
                Shell::Flak => self.move_flak(shot),
            }
        });
        self.shots = shots;
    }

    /// Whether a cannon round flies on.
    pub(super) fn move_round(&mut self, shot: &Shot) -> bool {
        if shot.life <= 0.0 {
            return false;
        }
        if self.hits_landscape(shot.pos) {
            self.events.push(if self.course.is_water(shot.pos.x) {
                Event::Splash {
                    at: shot.pos,
                    big: false,
                }
            } else {
                Event::Dust { at: shot.pos }
            });
            return false;
        }
        if let Some(i) = self
            .missiles
            .iter()
            .position(|m| m.pos.distance(shot.pos) < 22.0)
        {
            let missile = self.missiles.swap_remove(i);
            self.award(missile.pos, 75, false);
            self.explode(missile.pos, Blast::Small);
            return false;
        }

        match self.enemies.iter().position(|e| e.touches(shot.pos, 5.0)) {
            Some(i) => {
                // The domes' armour shrugs off most of a round.
                let armour = if self.enemies[i].kind == Kind::Dome {
                    0.3
                } else {
                    1.0
                };
                self.strike(i, weapons::ROUND_POWER * armour, shot.pos);
                false
            }
            None => true,
        }
    }

    pub(super) fn move_tracer(&mut self, shot: &mut Shot) -> bool {
        if shot.life <= 0.0 || self.hits_landscape(shot.pos) {
            return false;
        }
        if !self.can_be_hit() {
            return true;
        }
        if self.aircraft.touches(shot.pos, 6.0) {
            self.hurt(8.0);
            return false;
        }
        self.watch_pass(&mut shot.pass, shot.pos);
        true
    }

    pub(super) fn move_flak(&mut self, shot: &mut Shot) -> bool {
        let close = self.can_be_hit() && self.aircraft.touches(shot.pos, 26.0);
        if shot.life > 0.0 && !close {
            return !self.hits_landscape(shot.pos);
        }

        self.events.push(Event::Flak { at: shot.pos });
        if self.can_be_hit() {
            if self.aircraft.touches(shot.pos, weapons::FLAK_REACH) {
                self.hurt(13.0);
            } else if self.aircraft.touches(shot.pos, weapons::FLAK_REACH + 40.0) {
                self.near_miss(shot.pos);
            }
        }
        false
    }

    pub(super) fn move_rockets(&mut self, dt: f32) {
        let mut rockets = std::mem::take(&mut self.rockets);

        rockets.retain_mut(|rocket| {
            rocket.fly(dt);
            // A fuse sets it off beside a fighter, which would otherwise dodge it.
            let struck = self.enemies.iter().any(|e| {
                let fuse = if e.kind == Kind::Fighter {
                    weapons::ROCKET_FUSE
                } else {
                    10.0
                };
                e.touches(rocket.pos, fuse)
            });
            if rocket.life > 0.0 && !struck && !self.hits_landscape(rocket.pos) {
                return true;
            }
            self.explode(rocket.pos, Blast::Medium);
            self.blast(rocket.pos, weapons::ROCKET_REACH, weapons::ROCKET_POWER);
            false
        });
        self.rockets = rockets;
    }

    pub(super) fn move_bombs(&mut self, dt: f32) {
        let mut bombs = std::mem::take(&mut self.bombs);

        bombs.retain_mut(|bomb| {
            bomb.fall(dt);
            let struck = self.enemies.iter().any(|e| e.touches(bomb.pos, 6.0));
            if !struck && !self.hits_landscape(bomb.pos) {
                return true;
            }
            if !struck && self.course.is_water(bomb.pos.x) {
                self.events.push(Event::Splash {
                    at: bomb.pos,
                    big: true,
                });
            } else {
                self.explode(bomb.pos, Blast::Medium);
            }
            self.blast(bomb.pos, weapons::BOMB_REACH, weapons::BOMB_POWER);
            false
        });
        self.bombs = bombs;
    }

    pub(super) fn move_missiles(&mut self, dt: f32) {
        let mut missiles = std::mem::take(&mut self.missiles);
        let target = (self.can_be_hit() && self.is_visible()).then_some(self.aircraft.pos);

        missiles.retain_mut(|missile| {
            missile.fly(target, self.skill.missile_turn, dt);

            if missile.life <= 0.0 || self.hits_landscape(missile.pos) {
                self.explode(missile.pos, Blast::Small);
                return false;
            }
            if !self.can_be_hit() {
                return true;
            }
            if self.aircraft.touches(missile.pos, 14.0) {
                self.explode(missile.pos, Blast::Medium);
                self.hurt(32.0);
                return false;
            }
            self.watch_pass(&mut missile.pass, missile.pos);
            true
        });
        self.missiles = missiles;
    }

    pub(super) fn can_be_hit(&self) -> bool {
        self.phase == Phase::Flying
    }

    pub(super) fn hits_landscape(&self, at: Vec2) -> bool {
        at.y <= self.course.surface(at.x)
    }

    pub(super) fn explode(&mut self, at: Vec2, size: Blast) {
        self.events.push(Event::Explosion { at, size });
    }

    /// Damages everything near a point, less the further away it is.
    pub(super) fn blast(&mut self, at: Vec2, reach: f32, power: f32) {
        for i in (0..self.enemies.len()).rev() {
            let half = self.enemies[i].kind.half_size();
            let gap = ((at - self.enemies[i].pos).abs() - half)
                .max(Vec2::ZERO)
                .length();
            if gap < reach {
                self.strike(i, power * (1.0 - 0.6 * gap / reach), at);
            }
        }
    }

    pub(super) fn strike(&mut self, i: usize, power: f32, at: Vec2) {
        self.enemies[i].toughness -= power;
        if self.enemies[i].toughness > 0.0 {
            self.events.push(Event::Struck { at });
            return;
        }

        let enemy = self.enemies.swap_remove(i);
        self.tally.kills += 1;
        match enemy.kind {
            Kind::Dome => self.tally.domes += 1,
            Kind::Mast => self.tally.masts += 1,
            _ => {}
        }

        let size = match enemy.kind {
            Kind::Dome | Kind::Corvette => Blast::Large,
            Kind::Drone => Blast::Small,
            _ => Blast::Medium,
        };
        self.explode(enemy.pos, size);
        self.award(enemy.pos, enemy.kind.points(), enemy.kind == Kind::Dome);
    }

    /// Scores a kill, multiplied by the run of kills it belongs to.
    pub(super) fn award(&mut self, at: Vec2, points: u32, dome: bool) {
        let points = points * self.combo;
        self.score += points;
        self.events.push(Event::Kill {
            at,
            points,
            combo: self.combo,
            dome,
        });
        self.tally.best_combo = self.tally.best_combo.max(self.combo);
        self.combo = (self.combo + 1).min(TOP_COMBO);
        self.combo_left = COMBO_TIME;
    }

    pub(super) fn watch_pass(&mut self, pass: &mut Pass, at: Vec2) {
        if pass.watch(at.distance(self.aircraft.pos)) {
            self.near_miss(at);
        }
    }

    /// Rewards nerve: points, and a little longer to keep the combo going.
    pub(super) fn near_miss(&mut self, at: Vec2) {
        if self.aircraft.flight != Flight::Flying || self.aircraft.shielded > 0.0 {
            return;
        }
        let points = 25 * self.combo;
        self.score += points;
        self.tally.near_misses += 1;
        if self.combo_left > 0.0 {
            self.combo_left = COMBO_TIME;
        }
        self.events.push(Event::NearMiss { at, points });
    }

    pub(super) fn send_fighters(&mut self, dt: f32) {
        if self.phase != Phase::Flying {
            return;
        }

        let x = self.aircraft.pos.x;
        if let Some(&(at, behind)) = PATROLS.get(self.patrols_sent) {
            let early = if at > Stage::Caldera.start() {
                MAST_WARNING * self.masts_standing() as f32
            } else {
                0.0
            };
            if x > at - early {
                self.patrols_sent += 1;
                self.formation(behind);
            }
        }

        if self.stage == Stage::Storm && x < FINISH - 5_500.0 {
            self.next_fighters -= dt;
            let flying = self
                .enemies
                .iter()
                .filter(|e| e.formation.is_some())
                .count();
            if self.next_fighters <= 0.0 && flying <= self.skill.formation {
                self.next_fighters = self.fighter_delay();
                self.formation(true);
            }
        }
    }

    /// Sends a wedge of fighters.
    pub(super) fn formation(&mut self, behind: bool) {
        let lead = self.aircraft.pos + vec2(if behind { -760.0 } else { 1250.0 }, 40.0);

        for i in 0..self.skill.formation {
            let rank = i.div_ceil(2) as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let trail = if behind { -55.0 } else { 70.0 };
            let slot = vec2(rank * trail, rank * side * 58.0);

            let mut pos = lead + slot;
            pos.y = pos
                .y
                .max(self.course.highest(pos.x - 100.0, pos.x + 100.0) + 80.0);
            self.enemies.push(Enemy::fighter(
                pos,
                Formation { behind, slot },
                &mut self.random,
            ));
        }
        self.events.push(Event::Fighters { behind });
    }

    pub(super) fn move_enemies(&mut self, dt: f32) {
        let target = Target {
            pos: self.aircraft.pos,
            vel: self.aircraft.vel,
            visible: self.is_visible(),
        };
        let fighting = self.can_be_hit() && self.aircraft.flight == Flight::Flying;
        let most_missiles = if self.skill.level < 3 { 1 } else { 2 };

        self.enemies.retain(|enemy| !enemy.has_left(target.pos));

        for enemy in &mut self.enemies {
            if !(-1000.0..1600.0).contains(&(enemy.pos.x - target.pos.x)) {
                enemy.lock = 0.0;
                continue;
            }

            let fire = enemy.act(&target, &self.course, &self.skill, &mut self.random, dt);
            let Some(fire) = fire.filter(|_| fighting) else {
                continue;
            };

            let (shell, from, vel, life) = match fire {
                Fire::Missile { from } => {
                    if self.missiles.len() < most_missiles {
                        self.launches += 1;
                        self.missiles
                            .push(Missile::new(self.launches, from, target.pos));
                        self.events.push(Event::MissileAway { at: from });
                    }
                    continue;
                }
                Fire::AirMissile { from, vel } => {
                    if self.missiles.len() < most_missiles {
                        self.launches += 1;
                        self.missiles
                            .push(Missile::from_air(self.launches, from, vel));
                        self.events.push(Event::MissileAway { at: from });
                    }
                    continue;
                }
                Fire::Tracer { from, vel } => (Shell::Tracer, from, vel, 2.6),
                Fire::Flak { from, vel, fuse } => (Shell::Flak, from, vel, fuse),
            };
            self.shots.push(Shot {
                shell,
                pos: from,
                vel,
                life,
                pass: Pass::new(),
            });
            self.events.push(Event::EnemyShot { at: from });
        }
    }

    /// Flying into something hurts both sides.
    pub(super) fn check_collisions(&mut self) {
        if self.phase != Phase::Flying || self.aircraft.shielded > 0.0 {
            return;
        }

        let pos = self.aircraft.pos;
        let struck = self.enemies.iter().position(|enemy| {
            let half = enemy.kind.half_size() * 0.85;
            let gap = (pos - enemy.pos).abs() - half;
            gap.x < 32.0 && gap.y < 9.0
        });
        if let Some(i) = struck {
            let damage = if self.enemies[i].kind == Kind::Drone {
                12.0
            } else {
                24.0
            };
            self.strike(i, 6.0, pos);
            self.hurt(damage);
            self.aircraft.vel.y = self.aircraft.vel.y.max(120.0);
        }
    }
}
