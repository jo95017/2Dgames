//! Which sound each event makes.

use macroquad::math::Vec2;

use crate::museum_night::{Bumper, Event, WIDTH, World};
use crate::shared::audio::Audio;

/// How far to the left or right a sound comes from.
fn pan(at: Vec2) -> f32 {
    (at.x / WIDTH - 0.5) * 1.1
}

/// Semitones above the first, for each bone that is found in a hall.
const STAIRS: [i32; 7] = [0, 2, 4, 5, 7, 9, 12];

fn step_up(steps: usize) -> f32 {
    2.0_f32.powf(STAIRS[steps.min(STAIRS.len() - 1)] as f32 / 12.0)
}

/// `count` numbers the events, so that no two together sound the same.
pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    let vary = 0.95 + 0.05 * (count % 3) as f32;
    match *event {
        Event::HallBegan => audio.play("lights_on", 0.5, 0.0, 1.0),
        Event::Jumped { at } => audio.play("jump", 0.4, pan(at), vary),
        Event::Landed { at, drop } if drop > 20.0 => {
            audio.play("land", (0.2 + drop / 500.0).min(0.6), pan(at), vary);
        }
        Event::Bone { at, .. } => {
            let found = world.bones.iter().filter(|bone| bone.found).count();
            audio.play("bone", 0.6, pan(at), step_up(found.saturating_sub(1)));
        }
        Event::Bumped { at, by } => {
            let name = match by {
                Bumper::Armour => "bump_armour",
                Bumper::Goose => "bump_goose",
                Bumper::Fall => "bump_fall",
                Bumper::Clock => "bump_clock",
            };
            audio.play(name, 0.8, pan(at), 1.0);
        }
        Event::Back { at } => audio.play("wake", 0.5, pan(at), 1.0),
        Event::GooseCame { at } => audio.play("honk", 0.8, pan(at), 1.0),
        Event::GooseLeft => audio.play("goose_leaves", 0.3, 0.0, 1.0),
        Event::LiftStopped { at } => audio.play("lift", 0.22, pan(at), 1.0),
        Event::Hurry => audio.play("hurry", 0.7, 0.0, 1.0),
        Event::HallCleared { .. } => audio.play("drum_roll", 0.6, 0.0, 1.0),
        // The shell plays the music and the endings.
        Event::Landed { .. } | Event::Won | Event::Over => {}
    }
}

/// A slipper comes down.
pub fn slipper(at: Vec2, left: bool, audio: &mut Audio) {
    audio.play("slipper", 0.16, pan(at), if left { 1.0 } else { 1.09 });
}

pub fn rung(at: Vec2, audio: &mut Audio) {
    audio.play("rung", 0.2, pan(at), 1.0);
}

pub fn snore(at: Vec2, audio: &mut Audio) {
    audio.play("snore", 0.12, pan(at), 1.0);
}

/// Part of the dinosaur clicks into its place.
pub fn click(which: usize, audio: &mut Audio) {
    audio.play("click", 0.6, 0.0, step_up(which));
}

/// All of it is there.
pub fn finished(audio: &mut Audio) {
    audio.play("finished", 0.8, 0.0, 1.0);
}
