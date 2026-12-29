//! The Tarn Combine's machines and how they behave.

use macroquad::math::{Vec2, vec2};

use super::course::Course;
use super::skill::Skill;
use super::weapons::MISSILE_SPEED;
use crate::shared::random::Random;

/// Seconds of warning before a gun fires.
pub const WINDUP: f32 = 0.45;

/// Seconds a radar must see the aircraft before it can fire.
const LOCK_TIME: f32 = 1.3;

const GUN_RANGE: f32 = 880.0;
const RADAR_RANGE: f32 = 1050.0;

/// Closest and furthest at which a fighter's radar works.
const FIGHTER_RADAR: (f32, f32) = (240.0, 1500.0);

/// A fighter stops shooting closer than this.
const FIGHTER_BREAK: f32 = 160.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Boat,
    Corvette,
    GunPit,
    Mast,
    Launcher,
    Helicopter,
    Crane,
    Dome,
    Shed,
    Truck,
    /// A cargo ship.
    Freighter,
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
            Self::Helicopter => vec2(46.0, 18.0),
            Self::Crane => vec2(46.0, 84.0),
            Self::Dome => vec2(105.0, 55.0),
            Self::Shed => vec2(95.0, 30.0),
            Self::Truck => vec2(28.0, 13.0),
            Self::Freighter => vec2(135.0, 32.0),
            Self::Fighter => vec2(42.0, 12.0),
        }
    }

    pub fn toughness(self) -> f32 {
        match self {
            Self::Truck => 2.0,
            Self::Fighter | Self::GunPit => 4.0,
            Self::Boat | Self::Mast | Self::Launcher | Self::Helicopter => 5.0,
            Self::Shed => 6.0,
            Self::Crane | Self::Freighter => 9.0,
            Self::Dome => 14.0,
            Self::Corvette => 26.0,
        }
    }

    /// Whatever fights back is worth more than anything that does not, except the domes,
    /// which are the mission's main target.
    pub fn points(self) -> u32 {
        match self {
            Self::Crane | Self::Shed | Self::Truck => 50,
            Self::Freighter => 100,
            Self::Mast => 150,
            Self::Boat | Self::GunPit => 300,
            Self::Helicopter => 400,
            Self::Launcher | Self::Fighter => 500,
            Self::Corvette => 1500,
            Self::Dome => 1500,
        }
    }

    /// Whether it fights back, rather than just standing there.
    pub fn is_armed(self) -> bool {
        !matches!(
            self,
            Self::Mast | Self::Crane | Self::Dome | Self::Shed | Self::Truck | Self::Freighter
        )
    }

    /// How fast it moves, always towards the player.
    fn speed(self) -> f32 {
        match self {
            Self::Corvette => 14.0,
            Self::Freighter => 18.0,
            Self::Boat => 28.0,
            Self::Helicopter => 70.0,
            Self::Fighter => 210.0,
            _ => 0.0,
        }
    }

    pub fn flies(self) -> bool {
        matches!(self, Self::Fighter | Self::Helicopter)
    }

    fn has_radar(self) -> bool {
        matches!(self, Self::Corvette | Self::Launcher | Self::Fighter)
    }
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
    /// 0 to 1 as a radar locks on.
    pub lock: f32,
    /// Seconds until its gun, and its radar, are ready.
    gun_wait: f32,
    radar_wait: f32,
    burst: u32,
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
    /// Aimed once, as it leaves.
    Missile {
        from: Vec2,
        angle: f32,
    },
}

impl Enemy {
    pub fn new(kind: Kind, pos: Vec2, random: &mut Random) -> Self {
        Self {
            kind,
            pos,
            vel: vec2(-kind.speed(), 0.0),
            toughness: kind.toughness(),
            age: random.range(0.0, 6.0),
            windup: 0.0,
            lock: 0.0,
            gun_wait: random.range(0.6, 1.6),
            radar_wait: random.range(0.6, 1.6),
            burst: 0,
        }
    }

    /// Only the leader of a formation carries a missile, and it has just one.
    pub fn fighter(pos: Vec2, leads: bool, random: &mut Random) -> Self {
        Self {
            age: 0.0,
            radar_wait: if leads { 0.0 } else { f32::INFINITY },
            ..Self::new(Kind::Fighter, pos, random)
        }
    }

    /// Whether a round object overlaps it.
    pub fn touches(&self, at: Vec2, radius: f32) -> bool {
        let half = self.kind.half_size();
        let gap = (at - self.pos).abs() - half;
        gap.max(Vec2::ZERO).length() < radius
    }

    /// Whether a fighter has flown past and out of sight.
    pub fn has_left(&self, target: Vec2) -> bool {
        self.kind == Kind::Fighter && self.pos.x < target.x - 950.0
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
        self.travel(course, dt);

        if !self.kind.is_armed() {
            return None;
        }
        if self.kind.has_radar() && self.track(target, skill, dt) {
            let from = if self.kind.flies() {
                self.pos
            } else {
                self.pos + vec2(0.0, self.kind.half_size().y)
            };
            // It goes where the aircraft is heading, so any change of course dodges it.
            let angle = lead(target.pos - from, target.vel, MISSILE_SPEED).to_angle();
            return Some(Fire::Missile { from, angle });
        }
        if self.kind == Kind::Launcher {
            return None;
        }
        self.shoot(target, skill, random, dt)
    }

    /// Everything that moves holds its course, whatever the aircraft does.
    fn travel(&mut self, course: &Course, dt: f32) {
        let bow = self.pos.x - self.kind.half_size().x - 30.0;
        if matches!(self.kind, Kind::Boat | Kind::Freighter) && !course.is_water(bow) {
            self.vel.x = 0.0;
        }
        self.pos += self.vel * dt;
    }

    /// Follows the aircraft on radar. Returns true when a missile should leave.
    fn track(&mut self, target: &Target, skill: &Skill, dt: f32) -> bool {
        self.radar_wait -= dt;

        let gap = self.pos.x - target.pos.x;
        if gap <= 0.0 {
            self.lock = 0.0;
            return false;
        }

        let (nearest, furthest) = if self.kind == Kind::Fighter {
            FIGHTER_RADAR
        } else {
            (0.0, RADAR_RANGE)
        };
        let sees = target.visible && (nearest..furthest).contains(&gap) && self.radar_wait <= 0.0;
        let change = if sees { dt / LOCK_TIME } else { -dt * 1.6 };
        self.lock = (self.lock + change).clamp(0.0, 1.0);

        if self.lock < 1.0 {
            return false;
        }
        self.lock = 0.0;
        self.radar_wait = if self.kind == Kind::Fighter {
            f32::INFINITY
        } else {
            4.2 * skill.reload
        };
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
        let nearest = if self.kind == Kind::Fighter {
            FIGHTER_BREAK
        } else {
            0.0
        };

        if !(-GUN_RANGE..-nearest).contains(&gap.x) {
            self.windup = 0.0;
            self.burst = 0;
            self.gun_wait = self.gun_wait.max(WINDUP);
            return None;
        }

        if self.kind == Kind::Corvette {
            // Its guns fire on their own rhythm, between missiles.
            let beat = 1.5 * skill.reload;
            let before = self.age % beat;
            self.windup = ((before - beat + WINDUP) / WINDUP).clamp(0.0, 1.0);
            return (before + dt >= beat).then(|| self.flak(gap, target.vel, skill, random));
        }

        self.gun_wait -= dt;
        self.windup = if self.burst == 0 {
            (1.0 - self.gun_wait / WINDUP).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if self.gun_wait > 0.0 {
            return None;
        }

        if self.kind == Kind::GunPit {
            self.gun_wait = 1.7 * skill.reload + random.range(0.0, 0.3);
            return Some(self.flak(gap, target.vel, skill, random));
        }

        self.burst += 1;
        if self.burst < 3 {
            self.gun_wait = 0.13;
        } else {
            self.burst = 0;
            self.gun_wait = 2.1 * skill.reload + random.range(0.0, 0.4);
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
