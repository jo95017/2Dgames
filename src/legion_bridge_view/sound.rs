//! Which sound each event makes. Stones ring up a scale as the run grows.

use super::bridge::stone_at;
use crate::legion_bridge::Event;
use crate::shared::audio::Audio;

/// Semitones above the first stone's note: the five-note scale of the music.
const SCALE: [i32; 10] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21];

pub fn react(event: &Event, audio: &mut Audio) {
    match *event {
        Event::Typed => audio.play("key", 0.35, 0.3, 1.0),
        Event::Rubbed => audio.play("key", 0.3, 0.3, 0.75),
        Event::StoneLaid { stone, .. } => {
            let pan = (stone_at(stone).x - 640.0) / 900.0;
            audio.play("stone", 0.7, pan, 1.0);
            let note = SCALE[stone.min(SCALE.len() - 1)];
            audio.play("chime", 0.45, pan, 2.0_f32.powf(note as f32 / 12.0));
        }
        Event::Missed => audio.play("growl", 0.5, -0.5, 1.0),
        Event::BridgeBuilt { .. } => audio.play("built", 0.7, 0.0, 1.0),
        Event::BonusStarted => audio.play("scroll", 0.5, 0.0, 1.0),
        Event::NumeralRead { .. } => audio.play("read", 0.6, 0.0, 1.0),
        Event::NumeralMissed => audio.play("hush", 0.4, 0.0, 1.0),
        Event::Raided => audio.play("raid", 0.7, -0.4, 1.0),
        // The shell plays the music and the endings.
        Event::BridgeStarted | Event::Won | Event::Lost => {}
    }
}

/// Different footfalls, so that a march does not repeat itself.
pub const TRAMPS: [&str; 6] = [
    "tramp_1", "tramp_2", "tramp_3", "tramp_4", "tramp_5", "tramp_6",
];

/// What the legion shouts as it marches: left, right.
pub const SHOUTS: [&str; 6] = ["sin_1", "dex_1", "sin_2", "dex_2", "sin_3", "dex_3"];

/// One footfall of the whole legion, which stands at `x`, and the word that goes with it.
/// `count` is how many came before.
pub fn tramp(count: i32, x: f32, audio: &mut Audio) {
    let pan = (x - 640.0) / 900.0;
    let turn = count.rem_euclid(TRAMPS.len() as i32) as usize;
    // The feet are under the voices, or they would hide the words.
    audio.play(TRAMPS[turn], 0.45, pan, 1.0);
    audio.play(SHOUTS[turn], 0.8, pan, 1.0);
}
