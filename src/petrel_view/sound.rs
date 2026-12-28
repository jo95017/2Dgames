//! What each event sounds like, and the engine's note.

use macroquad::math::Vec2;

use super::View;
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;
use crate::storm_petrel::aircraft::{LOW_FUEL, TOP_SPEED};
use crate::storm_petrel::course::Stage;
use crate::storm_petrel::random::hash;
use crate::storm_petrel::{Blast, Event, Phase, World};

const LOOPS: [&str; 3] = ["engine_loop", "hover_loop", "wind_loop"];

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
            Event::RocketAway => self.play_at("rocket", 0.7, craft, view, 1.1),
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
            Event::Fighters { behind } => {
                let pan = if behind { -0.9 } else { 0.9 };
                self.audio.play("flyby", 0.8, pan, 0.8);
            }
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
        self.audio.set_loop(LOOPS[0], engine, note.max(0.3));
        self.audio
            .set_loop(LOOPS[1], hover, 0.85 + 0.3 * craft.hover());

        let storm = if world.stage == Stage::Storm {
            0.32
        } else {
            0.0
        };
        let wind = storm + 0.22 * speed.max(0.0).powi(2);
        self.audio
            .set_loop(LOOPS[2], wind, 0.8 + 0.5 * speed.max(0.0));

        self.until_missile = (self.until_missile - dt).max(0.0);
        let danger = !world.missiles.is_empty() || world.lock() > 0.25;
        if danger && world.phase == Phase::Flying && self.until_missile == 0.0 {
            self.until_missile = MISSILE_BEAT;
            let rate = if world.missiles.is_empty() { 0.8 } else { 1.05 };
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
            self.audio.set_loop(name, 0.0, 1.0);
        }
    }
}
