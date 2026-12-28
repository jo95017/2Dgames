//! The Tarn Combine's machines and how they behave.

use macroquad::math::{Vec2, vec2};

use super::course::Course;
use super::random::Random;
use super::skill::Skill;

/// Seconds of warning before a gun fires.
pub const WINDUP: f32 = 0.45;

/// Seconds a launcher must see the aircraft before it can fire.
const LOCK_TIME: f32 = 1.3;

const GUN_RANGE: f32 = 880.0;
const RADAR_RANGE: f32 = 1050.0;

/// Fighters that come from behind chase and shoot, then overtake and weave ahead, then
/// wheel round to attack head-on. These are the times the second and third parts begin.
const OVERTAKE_AT: f32 = 3.6;
const WHEEL_AT: f32 = 8.0;

/// Closest and furthest a fighter's missile can lock.
const FIGHTER_LOCK: (f32, f32) = (240.0, 950.0);

/// Height a fighter keeps from the aircraft as it goes by.
const CLEARANCE: f32 = 85.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Boat,
    Corvette,
    GunPit,
    Mast,
    Launcher,
    Drone,
    Crane,
    Dome,
    Shed,
    Fighter,
}

impl Kind {
    pub fn half_size(self) -> Vec2 {
        match self {
            Self::Boat => vec2(60.0, 18.0),
            Self::Corvette => vec2(165.0, 42.0),
            Self::GunPit => vec2(36.0, 18.0),
            Self::Mast => vec2(20.0, 78.0),
            Self::Launcher => vec2(40.0, 24.0),
            Self::Drone => vec2(20.0, 18.0),
            Self::Crane => vec2(46.0, 84.0),
            Self::Dome => vec2(105.0, 55.0),
            Self::Shed => vec2(95.0, 30.0),
            Self::Fighter => vec2(42.0, 12.0),
        }
    }

    pub fn toughness(self) -> f32 {
        match self {
            Self::Drone => 2.0,
            Self::Fighter | Self::GunPit => 4.0,
            Self::Boat | Self::Mast | Self::Launcher => 5.0,
            Self::Shed => 6.0,
            Self::Crane => 9.0,
            Self::Dome => 14.0,
            Self::Corvette => 26.0,
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Self::Drone | Self::Crane | Self::Shed => 100,
            Self::Boat => 150,
            Self::GunPit => 200,
            Self::Launcher => 250,
            Self::Mast | Self::Fighter => 300,
            Self::Corvette => 1000,
            Self::Dome => 1500,
        }
    }

    /// Whether it fights back, rather than just standing there.
    pub fn is_armed(self) -> bool {
        !matches!(self, Self::Mast | Self::Crane | Self::Dome | Self::Shed)
    }

    fn has_radar(self) -> bool {
        matches!(self, Self::Corvette | Self::Launcher)
    }
}

/// A fighter's part in its formation.
#[derive(Debug, Clone, Copy)]
pub struct Formation {
    pub behind: bool,
    /// Place relative to the leader.
    pub slot: Vec2,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: Kind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub toughness: f32,
    pub age: f32,
    /// 0 to 1 while a gun is about to fire.
    pub windup: f32,
    /// 0 to 1 as a launcher locks on.
    pub lock: f32,
    pub formation: Option<Formation>,
    wait: f32,
    burst: u32,
    /// A fighter's one missile has gone.
    spent: bool,
}

/// What a fighter is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tactic {
    Chase,
    Weave,
    HeadOn,
}

/// What an enemy knows about the aircraft it is fighting.
pub struct Target {
    pub pos: Vec2,
    pub vel: Vec2,
    /// High enough for radar to see.
    pub visible: bool,
}

/// Something an enemy fires.
pub enum Fire {
    Tracer {
        from: Vec2,
        vel: Vec2,
    },
    Flak {
        from: Vec2,
        vel: Vec2,
        fuse: f32,
    },
    /// From a launcher: it leaves steeply and slowly.
    Missile {
        from: Vec2,
    },
    /// From a fighter: it leaves along the fighter's own path.
    AirMissile {
        from: Vec2,
        vel: Vec2,
    },
}

impl Enemy {
    pub fn new(kind: Kind, pos: Vec2, random: &mut Random) -> Self {
        Self {
            kind,
            pos,
            vel: Vec2::ZERO,
            toughness: kind.toughness(),
            age: random.range(0.0, 6.0),
            windup: 0.0,
            lock: 0.0,
            formation: None,
            wait: random.range(0.6, 1.6),
            burst: 0,
            spent: false,
        }
    }

    pub fn fighter(pos: Vec2, formation: Formation, random: &mut Random) -> Self {
        Self {
            age: 0.0,
            wait: 1.1 + random.range(0.0, 0.5),
            formation: Some(formation),
            ..Self::new(Kind::Fighter, pos, random)
        }
    }

    /// Whether a round object overlaps it.
    pub fn touches(&self, at: Vec2, radius: f32) -> bool {
        let half = self.kind.half_size();
        let gap = (at - self.pos).abs() - half;
        gap.max(Vec2::ZERO).length() < radius
    }

    /// Whether a fighter has finished its attack and flown out of sight.
    pub fn has_left(&self, target: Vec2) -> bool {
        self.formation.is_some() && self.age > 1.0 && {
            let gap = self.pos - target;
            gap.x < -950.0 || gap.x > 1500.0 || gap.y.abs() > 800.0
        }
    }

    /// Moves and fights for one step.
    pub fn act(
        &mut self,
        target: &Target,
        course: &Course,
        skill: &Skill,
        random: &mut Random,
        dt: f32,
    ) -> Option<Fire> {
        self.age += dt;
        self.travel(target, course, dt);

        if !self.kind.is_armed() || self.kind == Kind::Drone {
            return None;
        }

        if self.kind.has_radar() && self.track(target, skill, dt) {
            return Some(Fire::Missile {
                from: self.pos + vec2(0.0, self.kind.half_size().y),
            });
        }

        if self.kind == Kind::Launcher {
            return None;
        }
        if self.kind == Kind::Fighter && self.lock_on(target, dt) {
            return Some(Fire::AirMissile {
                from: self.pos,
                vel: self.vel,
            });
        }
        self.shoot(target, skill, random, dt)
    }

    fn travel(&mut self, target: &Target, course: &Course, dt: f32) {
        match self.kind {
            Kind::Boat => {
                self.vel.x = -28.0;
                if !course.is_water(self.pos.x - 90.0) {
                    self.vel.x = 0.0;
                }
            }
            Kind::Corvette => self.vel.x = -14.0,
            Kind::Drone => self.vel.y = (self.age * 1.7).sin() * 34.0,
            Kind::Fighter => self.steer(target, course, dt),
            _ => return,
        }
        self.pos += self.vel * dt;
    }

    fn tactic(&self) -> Tactic {
        match self.formation {
            Some(Formation { behind: true, .. }) if self.age < OVERTAKE_AT => Tactic::Chase,
            Some(Formation { behind: true, .. }) if self.age < WHEEL_AT => Tactic::Weave,
            _ => Tactic::HeadOn,
        }
    }

    /// The leader of a formation carries one missile. Returns true when it leaves.
    fn lock_on(&mut self, target: &Target, dt: f32) -> bool {
        let leads = self.formation.is_some_and(|f| f.slot == Vec2::ZERO);
        let gap = target.pos.x - self.pos.x;
        let ahead = match self.tactic() {
            Tactic::Chase => gap,
            Tactic::Weave => return self.lose_lock(dt),
            Tactic::HeadOn => -gap,
        };

        let in_reach = (FIGHTER_LOCK.0..FIGHTER_LOCK.1).contains(&ahead);
        if !leads || self.spent || !target.visible || !in_reach {
            return self.lose_lock(dt);
        }
        self.lock += dt / LOCK_TIME;
        if self.lock < 1.0 {
            return false;
        }
        self.lock = 0.0;
        self.spent = true;
        true
    }

    fn lose_lock(&mut self, dt: f32) -> bool {
        self.lock = (self.lock - dt * 1.6).max(0.0);
        false
    }

    fn steer(&mut self, target: &Target, course: &Course, dt: f32) {
        let Some(Formation { slot, .. }) = self.formation else {
            return;
        };

        let follow = |place: Vec2| {
            target.vel + ((target.pos + place - self.pos) * 1.6).clamp_length_max(420.0)
        };
        let wanted = match self.tactic() {
            Tactic::Chase => follow(vec2(-350.0, 0.0) + slot),
            Tactic::Weave => {
                let weave = vec2(0.0, (self.age * 1.9 + slot.x * 0.02).sin() * 70.0);
                follow(vec2(470.0, 20.0) + slot * vec2(-1.0, 1.0) + weave)
            }
            Tactic::HeadOn => {
                let sway = (self.age * 1.6 + slot.y * 0.02).sin() * 46.0;
                let level = target.pos.y + slot.y - self.pos.y;
                vec2(-210.0, sway + (level * 0.7).clamp(-150.0, 150.0))
            }
        };
        self.vel += (wanted - self.vel) * 3.2 * dt;

        // It passes above or below the aircraft, never through it, and only below where
        // there is room.
        let floor = course.highest(self.pos.x - 40.0, self.pos.x + 160.0) + 70.0;
        let gap = self.pos - target.pos;
        if gap.x.abs() < 340.0 && gap.y.abs() < CLEARANCE {
            let room_below = target.pos.y - CLEARANCE > floor;
            let below = room_below && gap.y + slot.y * 0.5 < 0.0;
            let side = if below { -1.0 } else { 1.0 };
            self.vel.y += side * (CLEARANCE - gap.y.abs()) * 40.0 * dt;
        }

        if self.pos.y < floor {
            self.vel.y = self.vel.y.max((floor - self.pos.y) * 4.0);
        }
    }

    /// Follows the aircraft on radar. Returns true when a missile should leave.
    fn track(&mut self, target: &Target, skill: &Skill, dt: f32) -> bool {
        self.wait -= dt;

        let gap = self.pos.x - target.pos.x;
        let sees = target.visible && (-150.0..RADAR_RANGE).contains(&gap) && self.wait <= 0.0;
        let change = if sees { dt / LOCK_TIME } else { -dt * 1.6 };
        self.lock = (self.lock + change).clamp(0.0, 1.0);

        if self.lock < 1.0 {
            return false;
        }
        self.lock = 0.0;
        self.wait = 4.2 * skill.reload;
        true
    }

    fn shoot(
        &mut self,
        target: &Target,
        skill: &Skill,
        random: &mut Random,
        dt: f32,
    ) -> Option<Fire> {
        let gap = target.pos - self.pos;
        let in_range = match self.formation {
            Some(_) => match self.tactic() {
                Tactic::Chase => gap.x > 150.0 && gap.y.abs() < 150.0,
                Tactic::Weave => false,
                Tactic::HeadOn => (-GUN_RANGE..-160.0).contains(&gap.x),
            },
            None => (-GUN_RANGE..160.0).contains(&gap.x),
        };

        if !in_range {
            self.windup = 0.0;
            self.burst = 0;
            // The corvette's radar shares its clock, so only a pure gun is held here.
            if !self.kind.has_radar() {
                self.wait = self.wait.max(WINDUP);
            }
            return None;
        }

        if self.kind == Kind::Corvette {
            // Its guns fire on their own rhythm, between missiles.
            let beat = 1.5 * skill.reload;
            let before = self.age % beat;
            self.windup = ((before - beat + WINDUP) / WINDUP).clamp(0.0, 1.0);
            return (before + dt >= beat).then(|| self.flak(gap, target.vel, skill, random));
        }

        self.wait -= dt;
        self.windup = if self.burst == 0 {
            (1.0 - self.wait / WINDUP).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if self.wait > 0.0 {
            return None;
        }

        if self.kind == Kind::GunPit {
            self.wait = 1.7 * skill.reload + random.range(0.0, 0.3);
            return Some(self.flak(gap, target.vel, skill, random));
        }

        self.burst += 1;
        if self.burst < 3 {
            self.wait = 0.13;
        } else {
            self.burst = 0;
            self.wait = 2.1 * skill.reload + random.range(0.0, 0.4);
        }
        let speed = if self.kind == Kind::Fighter {
            560.0
        } else {
            430.0
        };
        let from = self.pos + vec2(0.0, self.kind.half_size().y * 0.7);
        let base = if self.kind == Kind::Fighter {
            self.vel
        } else {
            Vec2::ZERO
        };
        let aim = lead(target.pos - from, target.vel - base, speed);
        let vel = base + Vec2::from_angle(random.spread(skill.aim_error)).rotate(aim) * speed;
        Some(Fire::Tracer { from, vel })
    }

    /// A shell timed to burst where the aircraft will be.
    fn flak(&self, gap: Vec2, target_vel: Vec2, skill: &Skill, random: &mut Random) -> Fire {
        let speed = 520.0;
        let aim = lead(gap, target_vel, speed);
        let fuse = meeting_time(gap, target_vel, speed) * (1.0 + random.spread(skill.aim_error));

        Fire::Flak {
            from: self.pos + vec2(0.0, self.kind.half_size().y),
            vel: Vec2::from_angle(random.spread(skill.aim_error)).rotate(aim) * speed,
            fuse: fuse.clamp(0.3, 2.2),
        }
    }
}

/// Seconds until something at `speed` can meet a moving target.
fn meeting_time(gap: Vec2, target_vel: Vec2, speed: f32) -> f32 {
    let mut time = gap.length() / speed;
    for _ in 0..4 {
        time = ((gap + target_vel * time).length() / speed).min(3.0);
    }
    time
}

/// Direction in which to fire to meet a moving target.
fn lead(gap: Vec2, target_vel: Vec2, speed: f32) -> Vec2 {
    (gap + target_vel * meeting_time(gap, target_vel, speed)).normalize_or(Vec2::X)
}
