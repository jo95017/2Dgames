//! A kitten on a tea tray. The player's and the others' slide by the same rules.

use super::course::{BANK, Course};
use super::skill::Skill;
use super::world::Input;

/// A tray's radius.
pub const TRAY: f32 = 22.0;
/// Seconds in the air from a ramp.
pub const FLIGHT: f32 = 0.9;
/// Seconds that a tumble lasts.
pub const TUMBLE: f32 = 1.3;

/// Seconds after a tumble, a landing or a nudge when nothing can be hit.
const SPARED: f32 = 1.5;
const LANDED: f32 = 0.5;
const NUDGED: f32 = 0.7;
/// Seconds of extra speed from a pair of flags.
const BOOST: f32 = 1.3;

/// Speed with a key held or a boost, as a share of the tray's own.
const TUCK: f32 = 1.25;
const BRAKE: f32 = 0.45;
const BOOSTED: f32 = 1.25;
/// Turning with Up held, as a share of turning without.
const STIFF: f32 = 0.65;

/// How fast speed changes, as shares of the tray's own speed in a second.
const QUICKEN: f32 = 1.1;
const SLOW: f32 = 1.5;
const DRAG: f32 = 1.3;

/// How quickly a tray in the air answers, beside 7 on snow.
const IN_THE_AIR: f32 = 1.5;

/// How fast a tray in deep snow can be pushed sideways.
const WADE: f32 = 130.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Sled {
    pub x: f32,
    pub along: f32,
    /// Down the mountain and across it, in units a second.
    pub speed: f32,
    pub sideways: f32,
    /// This kitten's own speed, as a share of the skill's.
    pub pace: f32,
    /// Seconds left of each.
    flying: f32,
    tumbling: f32,
    spared: f32,
    boosted: f32,
    deep: bool,
}

/// What a step did to a tray.
#[derive(Debug, Clone, Copy, Default)]
pub struct Slid {
    pub landed: bool,
    pub into_deep_snow: bool,
}

impl Sled {
    pub fn new(x: f32, along: f32, pace: f32) -> Self {
        Self {
            x,
            along,
            speed: 0.0,
            sideways: 0.0,
            pace,
            flying: 0.0,
            tumbling: 0.0,
            spared: 0.0,
            boosted: 0.0,
            deep: false,
        }
    }

    pub fn is_flying(&self) -> bool {
        self.flying > 0.0
    }

    pub fn is_tumbling(&self) -> bool {
        self.tumbling > 0.0
    }

    pub fn is_boosted(&self) -> bool {
        self.boosted > 0.0
    }

    /// Just up from a tumble, just landed or just nudged, when nothing can be hit.
    pub fn is_spared(&self) -> bool {
        self.spared > 0.0
    }

    pub fn is_in_deep_snow(&self) -> bool {
        self.deep
    }

    /// How high it is, from 0 to 1.
    pub fn height(&self) -> f32 {
        let share = 1.0 - self.flying / FLIGHT;
        if self.is_flying() {
            4.0 * share * (1.0 - share)
        } else {
            0.0
        }
    }

    /// How far through a tumble it is, from 0 to 1.
    pub fn tumbled(&self) -> Option<f32> {
        self.is_tumbling().then(|| 1.0 - self.tumbling / TUMBLE)
    }

    pub fn can_be_hit(&self) -> bool {
        !self.is_flying() && !self.is_tumbling() && !self.is_spared()
    }

    pub fn tumble(&mut self) {
        self.tumbling = TUMBLE;
        self.speed = 0.0;
        self.sideways = 0.0;
        self.boosted = 0.0;
    }

    /// Pushed aside by another tray. Nobody tumbles from that, even with a tree in the way.
    pub fn nudge(&mut self, by: f32, sideways: f32) {
        self.x += by;
        self.sideways = sideways;
        self.spared = self.spared.max(NUDGED);
    }

    pub fn take_off(&mut self) {
        self.flying = FLIGHT;
    }

    pub fn boost(&mut self) {
        self.boosted = BOOST;
    }

    pub fn slide(&mut self, input: &Input, skill: &Skill, course: &Course, dt: f32) -> Slid {
        let mut slid = Slid::default();
        self.spared = (self.spared - dt).max(0.0);
        self.boosted = (self.boosted - dt).max(0.0);
        if self.is_tumbling() {
            self.tumbling -= dt;
            if !self.is_tumbling() {
                self.spared = SPARED;
            }
            return slid;
        }
        if self.is_flying() {
            self.flying -= dt;
            if !self.is_flying() {
                self.spared = LANDED;
                slid.landed = true;
            }
        }

        let (left, right) = course.edges(self.along);
        let was_deep = self.deep;
        self.deep = !self.is_flying() && !(left..=right).contains(&self.x);
        slid.into_deep_snow = self.deep && !was_deep;

        let own = skill.speed * self.pace;
        let (across, upward) = (input.across.clamp(-1.0, 1.0), input.upward);
        if self.deep {
            self.speed = (self.speed - own * DRAG * dt).max(0.0);
            self.sideways = across * WADE;
        } else if !self.is_flying() {
            let held = match upward {
                _ if upward > 0.0 => TUCK,
                _ if upward < 0.0 => BRAKE,
                _ => 1.0,
            };
            let wanted = own * held * if self.is_boosted() { BOOSTED } else { 1.0 };
            self.speed = if self.speed < wanted {
                (self.speed + own * QUICKEN * dt).min(wanted)
            } else {
                (self.speed - own * SLOW * dt).max(wanted)
            };
        }
        if !self.deep {
            let turn = skill.turn * if upward > 0.0 { STIFF } else { 1.0 };
            let grip = if self.is_flying() {
                IN_THE_AIR
            } else {
                course.grip(self.along)
            };
            let change = across * turn - self.sideways;
            let most = skill.turn * grip * dt;
            self.sideways += change.clamp(-most, most);
        }

        self.along += self.speed * dt;
        self.x = (self.x + self.sideways * dt).clamp(left - BANK + TRAY, right + BANK - TRAY);
        slid
    }
}
