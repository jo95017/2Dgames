//! Flying: instruments, ejecting, damage, the ground and the deck.

use macroquad::math::{Vec2, vec2};

use super::{
    DECK_HEIGHT, DOMES_BONUS, FATAL_IMPACT, PILOT_BONUS, Phase, SOFT_SINK, SOFT_SLIDE, World,
};
use crate::shared::random::noise;
use crate::storm_petrel::Input;
use crate::storm_petrel::aircraft::{self, Damage, Flight};
use crate::storm_petrel::course::{DOMES, Stage};
use crate::storm_petrel::events::{Blast, Event, Loss};

impl World {
    /// The speed at which the aircraft hangs still, and the push from the wind.
    pub(super) fn air(&self, time: f32) -> (f32, f32) {
        let near_deck = self.over_deck() && self.aircraft.pos.y < DECK_HEIGHT + 260.0;
        let drift = if near_deck { self.ship.vel } else { 0.0 };
        let gust = if self.stage == Stage::Storm {
            noise(self.seed + 9, time * 0.9) * 34.0
        } else {
            0.0
        };
        (drift, gust)
    }

    pub(super) fn fly(&mut self, input: &Input, dt: f32) {
        let (drift, gust) = self.air(self.time);
        let had_fuel = self.aircraft.fuel > 0.0;
        self.aircraft.fly(input, drift, gust, dt);

        // The route ends just past the ship.
        let end = self.ship.x + 1_500.0;
        if self.ship.home && self.aircraft.pos.x > end {
            self.aircraft.pos.x = end;
        }
        self.aircraft.pos.x = self.aircraft.pos.x.max(-600.0);

        self.watch_instruments(had_fuel);
        self.eject(input, dt);
        self.fire(input, dt);
        self.check_ground();
        self.check_collisions();
        self.check_hull();

        let stage = Stage::at(self.aircraft.pos.x);
        if stage > self.stage {
            self.stage = stage;
            self.events.push(Event::StageEntered(stage));
            if stage == Stage::Storm {
                self.next_fighters = self.fighter_delay() * 0.6;
            }
        }
    }

    pub(super) fn watch_instruments(&mut self, had_fuel: bool) {
        let sonic = self.aircraft.vel.x > aircraft::SONIC_SPEED;
        if sonic && !self.was_sonic {
            self.events.push(Event::SonicBoom);
        }
        // Falls back only once clearly slower, so the boom cannot stutter.
        if sonic || self.aircraft.vel.x < aircraft::SONIC_SPEED - 40.0 {
            self.was_sonic = sonic;
        }

        if self.aircraft.fuel < aircraft::LOW_FUEL && !self.was_low {
            self.was_low = true;
            self.events.push(Event::LowFuel);
        }
        if had_fuel && self.aircraft.fuel <= 0.0 {
            self.events.push(Event::Flameout);
        }
    }

    pub(super) fn eject(&mut self, input: &Input, dt: f32) {
        if self.phase != Phase::Flying {
            return;
        }

        self.aircraft.eject_held = if input.eject {
            self.aircraft.eject_held + dt
        } else {
            0.0
        };
        if self.aircraft.eject_held < aircraft::EJECT_HOLD {
            return;
        }

        let at = self.aircraft.pos;
        self.parachute = Some(at + vec2(0.0, 60.0));
        self.events.push(Event::Ejected { at });
        self.lose_aircraft(Loss::Ejected);
    }

    pub(super) fn lose_aircraft(&mut self, how: Loss) {
        if self.phase != Phase::Flying {
            return;
        }

        let at = self.aircraft.pos;
        self.events.push(Event::Explosion {
            at,
            size: Blast::Large,
        });
        self.airframes -= 1;
        if how == Loss::Crashed {
            self.pilots -= 1;
        }
        self.combo = 1;
        self.phase = Phase::Lost { how, left: 2.6 };
        self.events.push(Event::AircraftLost(how));
    }

    pub(super) fn check_hull(&mut self) {
        if self.phase == Phase::Flying
            && self.aircraft.flight == Flight::Flying
            && self.aircraft.damage() == Damage::Wrecked
        {
            // A last upward kick leaves time to eject.
            self.aircraft.flight = Flight::Falling;
            self.aircraft.vel.y = self.aircraft.vel.y.max(0.0) + 190.0;
            self.events.push(Event::OutOfControl);
            self.events.push(Event::Explosion {
                at: self.aircraft.pos,
                size: Blast::Medium,
            });
        }
    }

    pub(super) fn hurt(&mut self, amount: f32) {
        let damage = self.aircraft.hurt(amount, &self.skill);
        if damage > 0.0 {
            self.combo = 1;
            self.events.push(Event::PlayerHit { damage });
        }
    }

    pub(super) fn check_ground(&mut self) {
        if self.phase != Phase::Flying {
            return;
        }

        let pos = self.aircraft.pos;
        let wheels = pos.y - aircraft::WHEELS;

        if self.over_deck() && wheels <= DECK_HEIGHT {
            self.touch_deck();
            return;
        }

        let ground = self.course.surface(pos.x);
        if wheels <= ground {
            self.scrape(vec2(pos.x, ground));
        }
    }

    /// Bounces off the ground or the sea.
    pub(super) fn scrape(&mut self, at: Vec2) {
        let water = self.course.is_water(at.x);
        let vel = self.aircraft.vel;
        let along = self.course.slope(at.x) * vel.x;
        let impact = along - vel.y;

        self.events.push(Event::Scraped { at, water });
        if self.aircraft.flight == Flight::Falling || impact > FATAL_IMPACT {
            self.lose_aircraft(Loss::Crashed);
            return;
        }

        self.hurt(12.0 + impact.max(0.0) * 0.07);
        self.aircraft.pos.y = at.y + aircraft::WHEELS + 1.0;
        self.aircraft.vel.y = along.max(0.0) + 120.0;
        self.aircraft.vel.x *= 0.88;
        self.aircraft.bouncing = 0.4;
    }

    pub(super) fn touch_deck(&mut self) {
        let vel = self.aircraft.vel;
        let slide = (vel.x - self.ship.vel).abs();
        let sink = -vel.y;
        let from_above = self.aircraft.pos.y - aircraft::WHEELS > DECK_HEIGHT - 26.0;

        if self.aircraft.flight == Flight::Falling {
            self.lose_aircraft(Loss::Crashed);
            return;
        }

        self.aircraft.pos.y = DECK_HEIGHT + aircraft::WHEELS;
        if from_above && sink <= SOFT_SINK && slide <= SOFT_SLIDE {
            self.aircraft.vel = vec2(self.ship.vel, 0.0);
            self.aircraft.throttle = 0.0;
            self.aircraft.pitch = 0.0;
            self.aircraft.roll = 0.0;
            self.aircraft.flight = Flight::Parked;
            self.events.push(Event::Touchdown { gentle: true });
            if self.ship.home {
                self.finish(sink);
            } else {
                self.phase = Phase::Ready;
            }
            return;
        }

        self.events.push(Event::Touchdown { gentle: false });
        if sink > FATAL_IMPACT * 0.8 {
            self.lose_aircraft(Loss::Crashed);
            return;
        }
        self.hurt(14.0 + sink.max(0.0) * 0.06 + slide * 0.03);
        self.aircraft.pos.y += 2.0;
        self.aircraft.vel.y = 150.0;
        self.aircraft.bouncing = 0.6;
        self.aircraft.vel.x *= 0.92;
    }

    pub(super) fn finish(&mut self, sink: f32) {
        let gentle = (500.0 * (1.0 - sink / SOFT_SINK)).clamp(0.0, 500.0) as u32;
        let mut bonuses = vec![
            ("FUEL LEFT", self.aircraft.fuel as u32 * 25),
            ("AIRFRAME", self.aircraft.hull as u32 * 20),
            ("PILOTS HOME", self.pilots * PILOT_BONUS),
            ("SOFT LANDING", gentle),
        ];
        if self.tally.domes as usize == DOMES.len() {
            bonuses.push(("ALL THREE DOMES", DOMES_BONUS));
        }

        let earned: u32 = bonuses.iter().map(|(_, points)| points).sum();
        let skill = ((self.score + earned) as f32 * (self.skill.bonus() - 1.0)) as u32;
        if skill > 0 {
            bonuses.push(("SKILL", skill));
        }

        self.score += earned + skill;
        self.tally.bonuses = bonuses;
        self.phase = Phase::Landed;
        self.events.push(Event::MissionComplete);
    }
}
