//! What each event sounds like, and the engine's note.

use macroquad::math::Vec2;

use super::View;
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;
use crate::storm_petrel::aircraft::{LOW_FUEL, TOP_SPEED};
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::enemies::Kind;
use crate::storm_petrel::random::hash;
use crate::storm_petrel::{Blast, Event, Phase, World};

const LOOPS: [&str; 4] = ["engine_loop", "hover_loop", "wind_loop", "rotor_loop"];

/// Distance at which a helicopter sounds half as loud as beside the aircraft.
const ROTOR_REACH: f32 = 380.0;

/// Seconds between warning sounds.
const MISSILE_BEAT: f32 = 0.5;
const FUEL_BEAT: f32 = 2.4;

pub struct Sound {
    pub audio: Audio,
    until_missile: f32,
    until_fuel: f32,
    /// Counts sounds, so that repeated ones differ a little in pitch.
    count: i64,
}

impl Sound {
    pub fn new(audio: Audio) -> Self {
        Self {
            audio,
            until_missile: 0.0,
            until_fuel: 0.0,
            count: 0,
        }
    }

    pub fn play(&mut self, name: &str, volume: f32) {
        self.audio.play(name, volume, 0.0, 1.0);
    }

    /// Plays a sound at a place, quieter when it is out of the picture.
    fn play_at(&mut self, name: &str, volume: f32, at: Vec2, view: &View, rate: f32) {
        let across = (at.x - view.corner.x) / WIDTH * 2.0 - 1.0;
        let distance = (across.abs() - 1.0).max(0.0);
        self.count += 1;
        let rate = rate * (0.94 + 0.12 * hash(500, self.count));
        self.audio
            .play(name, volume / (1.0 + 3.0 * distance), across * 0.7, rate);
    }

    pub fn react(&mut self, event: &Event, world: &World, view: &View) {
        let craft = world.aircraft.pos;
        match *event {
            Event::Cannon => self.play_at("cannon", 0.42, craft, view, 1.0),
            Event::Overheated => self.play_at("hit", 0.6, craft, view, 0.55),
            Event::Empty => self.play("ui_move", 0.7),
            Event::BombAway => {
                self.play_at("bomb_release", 0.7, craft, view, 1.0);
                self.play_at("bomb_whistle", 0.35, craft, view, 1.15);
            }
            Event::Explosion { at, size } => {
                let (name, volume, rate) = match size {
                    Blast::Small => ("explosion_small", 0.55, 1.25),
                    Blast::Medium => ("explosion_small", 0.85, 0.95),
                    Blast::Large => ("explosion_large", 1.0, 1.0),
                };
                self.play_at(name, volume, at, view, rate);
            }
            Event::Splash { at, big } => {
                let (volume, rate) = if big { (0.75, 1.0) } else { (0.10, 1.7) };
                self.play_at("splash", volume, at, view, rate);
            }
            Event::Struck { at } => self.play_at("hit", 0.35, at, view, 1.25),
            Event::Dust { at } => self.play_at("hit", 0.10, at, view, 0.7),
            Event::Flak { at } => self.play_at("flak", 0.6, at, view, 1.0),
            Event::EnemyShot { at } => self.play_at("cannon", 0.22, at, view, 0.65),
            Event::MissileAway { at } => self.play_at("rocket", 0.8, at, view, 0.8),
            Event::PlayerHit { .. } => self.play_at("hit", 0.95, craft, view, 0.75),
            Event::Scraped { at, water } => {
                let name = if water { "splash" } else { "touchdown" };
                self.play_at(name, 0.7, at, view, 1.2);
            }
            Event::NearMiss { at, .. } => self.play_at("flyby", 0.45, at, view, 1.5),
            Event::Kill { combo, .. } if combo > 1 => {
                // Each kill in a run rings a step higher.
                let rate = 0.9 + 0.09 * combo as f32;
                self.audio.play("ui_select", 0.5, 0.0, rate);
            }
            Event::Fighters => self.audio.play("flyby", 0.8, 0.9, 0.8),
            Event::StageEntered(_) => self.play("ui_select", 0.7),
            Event::SonicBoom => self.audio.play("explosion_large", 0.5, 0.0, 1.7),
            Event::Flameout => self.audio.play("hit", 0.8, 0.0, 0.4),
            Event::OutOfControl => self.audio.play("missile_warning", 0.9, 0.0, 0.7),
            Event::Lifted => self.audio.play("touchdown", 0.5, 0.0, 1.3),
            Event::Touchdown { gentle } => {
                self.play("touchdown", 0.9);
                if !gentle {
                    self.audio.play("hit", 0.9, 0.0, 0.6);
                }
            }
            Event::Ejected { .. } => self.play("eject", 0.9),
            Event::Relaunched => self.play("flyby", 0.8),
            Event::MissionComplete => {
                self.audio.stop_music();
                self.play("jingle_win", 0.9);
            }
            Event::GameOver => {
                self.audio.stop_music();
                self.play("jingle_lose", 0.9);
            }
            Event::Kill { .. } | Event::LowFuel | Event::AircraftLost(_) => {}
        }
    }

    /// Keeps the engine, the wind and the warnings going. Call it every frame.
    pub fn follow(&mut self, world: &World, dt: f32) {
        let craft = &world.aircraft;
        let running = matches!(world.phase, Phase::Ready | Phase::Flying) && craft.fuel > 0.0;
        let speed = craft.vel.x / TOP_SPEED;

        let (engine, hover) = if running {
            (0.16 + 0.42 * craft.throttle, 0.42 * craft.hover())
        } else {
            (0.0, 0.0)
        };
        // Climbing loads the engine and drops its note a little.
        let note = 0.62 + 0.75 * craft.throttle + 0.12 * speed - craft.vel.y * 0.00025;
        self.audio.set_loop(LOOPS[0], engine, 0.0, note.max(0.3));
        self.audio
            .set_loop(LOOPS[1], hover, 0.0, 0.85 + 0.3 * craft.hover());

        let storm = if world.stage == Stage::Storm {
            0.32
        } else {
            0.0
        };
        let wind = storm + 0.22 * speed.max(0.0).powi(2);
        self.audio
            .set_loop(LOOPS[2], wind, 0.0, 0.8 + 0.5 * speed.max(0.0));

        let (rotor, pan, rate) = nearest_rotor(world);
        self.audio.set_loop(LOOPS[3], rotor, pan, rate);

        self.until_missile = (self.until_missile - dt).max(0.0);
        let coming = world.missile_coming();
        let danger = coming || world.lock() > 0.25;
        if danger && world.phase == Phase::Flying && self.until_missile == 0.0 {
            self.until_missile = MISSILE_BEAT;
            let rate = if coming { 1.05 } else { 0.8 };
            self.audio.play("missile_warning", 0.55, 0.0, rate);
        }

        self.until_fuel = (self.until_fuel - dt).max(0.0);
        if craft.fuel < LOW_FUEL && running && self.until_fuel == 0.0 {
            self.until_fuel = FUEL_BEAT;
            self.play("low_fuel", 0.6);
        }
    }

    /// Quietens the engine and wind, for a pause.
    pub fn hush(&mut self) {
        for name in LOOPS {
            self.audio.set_loop(name, 0.0, 0.0, 1.0);
        }
    }
}

/// Volume, pan and rate for the nearest helicopter: louder close by, and lower in pitch
/// once it has gone past.
fn nearest_rotor(world: &World) -> (f32, f32, f32) {
    world
        .enemies
        .iter()
        .filter(|enemy| enemy.kind == Kind::Helicopter)
        .map(|enemy| enemy.pos - world.aircraft.pos)
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .filter(|gap| gap.length() < 4.0 * ROTOR_REACH)
        .map_or((0.0, 0.0, 1.0), |gap| {
            let across = (gap.x / 700.0).clamp(-1.0, 1.0);
            let volume = 0.6 / (1.0 + (gap.length() / ROTOR_REACH).powi(2));
            (volume, 0.8 * across, 1.0 + 0.08 * across)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::vec2;

    #[test]
    fn a_helicopter_is_loudest_beside_the_aircraft_and_drops_in_pitch_behind() {
        let mut world = World::new(1, 1);
        world.enemies.retain(|e| e.kind == Kind::Helicopter);
        world.enemies.truncate(1);
        let mut hear = |gap: f32| {
            world.enemies[0].pos = world.aircraft.pos + vec2(gap, 0.0);
            nearest_rotor(&world)
        };

        let (ahead, beside, behind) = (hear(600.0), hear(0.0), hear(-600.0));
        assert!(beside.0 > ahead.0 && beside.0 > behind.0);
        assert!(ahead.1 > 0.0 && behind.1 < 0.0);
        assert!(ahead.2 > behind.2);
        assert_eq!(hear(5_000.0).0, 0.0);
    }
}
