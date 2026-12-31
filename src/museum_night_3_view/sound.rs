//! Which sound each event makes.

use macroquad::math::Vec2;

use super::page;
use crate::museum_night::{Bumper, Event, WIDTH, World};
use crate::shared::audio::Audio;

/// How far to the left or right a sound comes from.
fn pan(at: Vec2) -> f32 {
    (at.x / WIDTH - 0.5) * 1.1
}

/// Semitones up for each bone of a hall, so that seven of them climb a scale.
const STAIRS: [i32; 7] = [0, 2, 4, 5, 7, 9, 12];

/// `count` numbers the events, so that no two together sound the same.
pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    let vary = 0.95 + 0.05 * (count % 3) as f32;
    match *event {
        Event::HallBegan if world.hall > 1 => audio.play("hall", 0.5, 0.0, 1.0),
        Event::Jumped { at } => audio.play("jump", 0.4, pan(at), vary),
        Event::Landed { at, drop } if drop > 20.0 => {
            audio.play("land", (drop / 320.0).clamp(0.25, 0.7), pan(at), vary);
        }
        Event::Bone { at, .. } => {
            let found = world.bones.iter().filter(|bone| bone.found).count();
            let up = STAIRS[found.clamp(1, STAIRS.len()) - 1];
            audio.play("bone", 0.6, pan(at), 2.0_f32.powf(up as f32 / 12.0));
            audio.play("cheer", 0.35, 0.0, vary);
        }
        Event::Bumped { at, by } => {
            let name = match by {
                Bumper::Armour => "clank",
                Bumper::Goose => "honk_hit",
                Bumper::Fall => "crash",
                Bumper::Clock => "chime",
            };
            audio.play(name, 0.75, pan(at), 1.0);
            audio.play("rattle", 0.6, pan(at), 1.0);
            audio.play("gasp", 0.35, 0.0, 1.0);
        }
        Event::Back { at } => audio.play("wake", 0.5, pan(at), 1.0),
        Event::GooseCame { at } => audio.play("honk", 0.7, pan(at), 1.0),
        Event::LiftStopped { at } => audio.play("lift", 0.18, pan(at), 1.0),
        Event::Hurry => audio.play("hurry", 0.6, 0.0, 1.0),
        Event::HallCleared { .. } => audio.play("built", 0.7, 0.0, 1.0),
        // The shell plays the music and the endings.
        Event::HallBegan | Event::Landed { .. } | Event::GooseLeft | Event::Won | Event::Over => {}
    }
}

/// A foot comes down on a floor, or a hand on a ladder.
pub fn step(at: Vec2, climbs: bool, count: u32, audio: &mut Audio) {
    let name = if climbs { "rung" } else { "step" };
    audio.play(name, 0.16, pan(at), 0.94 + 0.06 * (count % 3) as f32);
}

/// A suit of armour has come to the end of its walk, and stands there asleep.
pub fn snore(at: Vec2, count: u32, audio: &mut Audio) {
    audio.play("snore", 0.12, pan(at), 0.88 + 0.08 * (count % 4) as f32);
}

/// Taps, and then the dinosaur's own noise, as its page goes on from one time to another.
pub fn dinosaur(hall: usize, before: f32, now: f32, audio: &mut Audio) {
    const VOICES: [&str; 8] = [
        "styracosaurus",
        "gallimimus",
        "deinonychus",
        "plateosaurus",
        "carnotaurus",
        "therizinosaurus",
        "giganotosaurus",
        "argentinosaurus",
    ];
    if page::clicks(before, now) {
        audio.play("click", 0.6, 0.0, 0.9 + 0.1 * now);
    }
    if page::wakes(before, now) {
        audio.play("alive", 0.6, 0.0, 1.0);
    }
    if page::moves(before, now) {
        audio.play(VOICES[hall - 1], 0.7, -0.2, 1.0);
    }
}
