//! Which sound each event makes.

use macroquad::math::Vec2;

use crate::moon_cheese::{Event, Size, World};
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;

/// How far to the left or right a sound comes from.
fn pan(at: Vec2) -> f32 {
    (at.x / WIDTH - 0.5) * 1.1
}

/// Semitones above the first, for crumbs that are scooped up one soon after another.
const STAIRS: [i32; 10] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21];

/// `count` numbers the events, so that no two together sound the same, and `run` the crumbs
/// that came close together.
pub fn react(event: &Event, world: &World, count: u32, run: u32, audio: &mut Audio) {
    let vary = 0.95 + 0.05 * (count % 3) as f32;
    match *event {
        Event::PatchBegan if world.patch > 1 => audio.play("warp", 0.5, 0.0, 1.0),
        Event::Fired => {
            let name = ["fire1", "fire2", "fire3"][count as usize % 3];
            audio.play(name, 0.34, pan(world.rocket.at), 1.0);
        }
        Event::Broken { at, size, .. } => {
            let (name, volume) = match size {
                Size::Big => ("break_big", 0.75),
                Size::Middling => ("break_middling", 0.65),
                Size::Small => ("break_small", 0.55),
            };
            audio.play(name, volume, pan(at), vary);
        }
        Event::Scooped { at, .. } => {
            let up = STAIRS[(run as usize).min(STAIRS.len() - 1)];
            audio.play("scoop", 0.5, pan(at), 2.0_f32.powf(up as f32 / 12.0));
        }
        Event::Bumped { at } => {
            audio.play("bump", 0.8, pan(at), 1.0);
            audio.play("parachute", 0.5, pan(at), 1.0);
        }
        Event::RocketReady { at } => audio.play("ready", 0.55, pan(at), 1.0),
        Event::CatCame => audio.play("cat_comes", 0.5, 0.0, 1.0),
        Event::CatThrew { at, .. } => audio.play("throw", 0.5, pan(at), vary),
        Event::WoolBurst { at } => audio.play("wool", 0.55, pan(at), vary),
        Event::CatHit { at, .. } => audio.play("cat_hit", 0.65, pan(at), 1.0),
        Event::CatLeft => audio.play("cat_leaves", 0.3, 0.0, 1.0),
        Event::PatchCleared { .. } => audio.play("cleared", 0.65, 0.0, 1.0),
        // The shell plays the music and the endings.
        Event::PatchBegan | Event::Won | Event::Over => {}
    }
}

/// The engine: a soft roar that is always running, and heard only when it pushes.
pub fn engine(world: &World, audio: &mut Audio) {
    let on = world.is_flying() && world.rocket.thrusting;
    let volume = if on { 0.26 } else { 0.0 };
    let speed = world.rocket.velocity.length() / 340.0;
    audio.set_loop("thrust", volume, pan(world.rocket.at), 0.92 + 0.16 * speed);
}
