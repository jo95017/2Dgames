//! Which sound each event makes, and what the pictures and the people say.

use super::cast::{JOKE, SPLAT};
use crate::shared::audio::Audio;
use crate::tile_palace::{Event, Phase, World};

/// Seconds from a wall's last tile to its picture coming to life.
pub const WAKES: f32 = 0.5;

/// One for each picture, as it comes to life.
const LIVES: [&str; 6] = ["whinny", "wobble", "breeze", "honk", "bubbles", "miaow"];

/// How far to the left or right a sound comes from.
fn pan(world: &World) -> f32 {
    let gap = world.board.gap().0 as f32 + 0.5;
    (gap / world.board.side() as f32 - 0.5) * 0.8
}

/// `count` numbers the slides, so that no two together sound the same.
pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    match *event {
        Event::Slid { count: tiles, .. } => {
            let name = ["slide1", "slide2", "slide3", "slide4"][count as usize % 4];
            let rate = 1.04 - 0.05 * tiles as f32 + 0.015 * (count % 3) as f32;
            audio.play(name, 0.62, pan(world), rate);
        }
        Event::Stuck => audio.play("stuck", 0.5, pan(world), 1.0),
        Event::Hinted { .. } => audio.play("hint", 0.5, 0.5, 1.0),
        Event::Mended { .. } => audio.play("mended", 0.75, 0.0, 1.0),
        Event::TrowelSpent => audio.play("boing", 0.6, 0.7, 1.0),
        // The shell plays the music and the endings.
        Event::WallStarted | Event::Won | Event::Lost => {}
    }
}

/// Sounds that come some time after an event. The last step took the time from `before`, and
/// the tiles of a new shuffle set off at `leave`.
pub fn follow(world: &World, before: f32, leave: f32, audio: &mut Audio) {
    let due = |at: f32| before < at && world.phase_time >= at;
    match world.phase {
        Phase::Arriving if due(leave) => audio.play("tumble", 0.5, 0.0, 1.0),
        Phase::Mended => {
            if due(WAKES) {
                audio.play(LIVES[world.picture()], 0.65, 0.0, 1.0);
            }
            if due(1.1) {
                audio.play("queen_glad", 0.45, -0.7, 1.0);
            }
        }
        Phase::Spent => {
            if due(SPLAT) {
                audio.play("splat", 0.7, -0.7, 1.0);
            }
            if due(SPLAT + 0.12) {
                audio.play("queen_gasp", 0.5, -0.7, 1.0);
            }
            if due(JOKE) {
                audio.play("queen_laugh", 0.5, -0.7, 1.0);
                audio.play("mole_laugh", 0.45, 0.7, 1.0);
            }
        }
        // The last seconds of a clock can be heard.
        Phase::Sliding => {
            if let (Some(left), Some(limit)) = (world.time_left(), world.limit()) {
                let gone = world.phase_time - before;
                if left < 10.0 && limit > 10.0 && (left + gone).ceil() > left.ceil() {
                    audio.play("tick", 0.4, 0.6, 1.0);
                }
            }
        }
        _ => {}
    }
}
