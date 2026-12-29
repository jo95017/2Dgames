//! What each event sounds like, and the bonus ship's warble.

use macroquad::math::Vec2;

use crate::moon_guard::{Event, Kind, Phase, World};
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;

const BEATS: [&str; 4] = ["beat_1", "beat_2", "beat_3", "beat_4"];

fn pan(at: Vec2) -> f32 {
    (at.x / WIDTH * 2.0 - 1.0) * 0.6
}

pub fn react(event: &Event, world: &World, audio: &mut Audio) {
    let mut play = |name, volume, pan, rate| audio.play(name, volume, pan, rate);
    match *event {
        Event::March { beat } => {
            // The beat climbs as well as quickening. Very quick beats are softer.
            let fallen = world.fallen();
            let rate = 1.0 + 0.35 * fallen;
            play(BEATS[usize::from(beat) % 4], 0.75 - 0.3 * fallen, 0.0, rate);
        }
        Event::Fired => {
            let rate = if world.double > 0.0 { 1.2 } else { 1.0 };
            play("shoot", 0.38, pan(world.cannon.place()), rate);
        }
        Event::Bombed { at } => play("bomb", 0.28, pan(at), 1.0),
        Event::Destroyed { kind, at, .. } => {
            let (name, rate) = match kind {
                Kind::Splitter => ("split", 1.0),
                Kind::Shard => ("shard", 1.0),
                Kind::Eye => ("pop", 1.2),
                Kind::Wasp => ("pop", 1.08),
                Kind::Drone => ("pop", 0.96),
                Kind::Warden => ("pop", 0.86),
                Kind::Hawk => ("pop", 0.78),
            };
            play(name, 0.6, pan(at), rate);
        }
        Event::Bared { at } => play("clang", 0.8, pan(at), 1.0),
        Event::Crumbled { at } => play("crumble", 0.6, pan(at), 1.0),
        Event::Grounded { at } => play("crumble", 0.25, pan(at), 0.7),
        Event::Met { at } => play("fizz", 0.6, pan(at), 1.0),
        Event::DiveWarned { at } => play("dive_warning", 0.55, pan(at), 1.0),
        Event::Dived { at } => play("dive", 0.6, pan(at), 1.0),
        Event::ShipDestroyed { at, .. } => {
            play("pod_lost", 0.6, pan(at), 1.3);
            play("bonus", 0.8, pan(at), 1.0);
        }
        Event::Collected { .. } => play("power", 0.85, 0.0, 1.0),
        Event::CannonLost { at } => play("cannon_lost", 0.9, pan(at), 1.0),
        Event::CannonReady => play("ready", 0.8, 0.0, 1.0),
        Event::ThrownBack | Event::CoreBared => play("alarm", 0.7, 0.0, 1.0),
        Event::Glanced { at } => play("clang", 0.5, pan(at), 1.5),
        Event::PodHit { at } => play("dent", 0.7, pan(at), 1.0),
        Event::CoreHit { at } => play("dent", 0.8, pan(at), 1.25),
        Event::PodLost { at, .. } => play("pod_lost", 0.8, pan(at), 1.0),
        Event::Reinforced => play("wave", 0.7, 0.0, 1.2),
        Event::MothershipLost { at, .. } => play("mothership_lost", 1.0, pan(at), 1.0),
        Event::WaveBegan => play("wave", 0.7, 0.0, 1.0),
        Event::WaveCleared { .. } => play("cleared", 0.8, 0.0, 1.0),
        // When they land, nothing else has made a noise.
        Event::Over if world.cannons > 0 => play("alarm", 0.8, 0.0, 0.8),
        Event::ShipCame | Event::Won | Event::Over => {}
    }
}

/// Keeps the bonus ship's warble going. Call it every frame.
pub fn follow(world: &World, audio: &mut Audio) {
    let over = matches!(world.phase, Phase::Won | Phase::Over);
    let (volume, at) = match &world.ship {
        Some(ship) if !over => (0.28, pan(ship.at)),
        _ => (0.0, 0.0),
    };
    audio.set_loop("ship_loop", volume, at, 1.0);
}
