//! Which sound each event makes.

use macroquad::math::Vec2;

use crate::museum_night::{Bumper, Event, World};
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;

/// How far to the left or right a sound comes from.
fn pan(at: Vec2) -> f32 {
    (at.x / WIDTH - 0.5) * 1.1
}

/// Semitones above the first, for each bone that is found in a hall.
const STAIRS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

fn climbs(k: usize) -> f32 {
    2.0_f32.powf(STAIRS[k.min(STAIRS.len() - 1)] as f32 / 12.0)
}

/// `count` numbers the events, so that no two together sound the same.
pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    let vary = 0.95 + 0.05 * (count % 3) as f32;
    match *event {
        Event::HallBegan if world.hall > 1 => audio.play("curtain", 0.5, 0.0, 1.0),
        Event::Jumped { at } => audio.play("jump", 0.4, pan(at), vary),
        Event::Landed { at, drop } if drop > 60.0 => {
            audio.play("land", 0.45, pan(at), vary);
        }
        Event::Landed { at, .. } => audio.play("land", 0.22, pan(at), vary),
        Event::Bone { at, .. } => {
            let found = world.bones.iter().filter(|bone| bone.found).count();
            audio.play("bone", 0.6, pan(at), climbs(found.saturating_sub(1)));
        }
        Event::Bumped { at, by } => {
            let name = match by {
                Bumper::Armour => "clang",
                Bumper::Goose => "goose_bump",
                Bumper::Fall => "thud",
                Bumper::Clock => "yawn",
            };
            audio.play(name, 0.75, pan(at), 1.0);
        }
        Event::Back { at } => audio.play("back", 0.45, pan(at), 1.0),
        Event::GooseCame { at } => audio.play("honk", 0.7, pan(at), 1.0),
        Event::LiftStopped { at } => audio.play("lift", 0.16, pan(at), 1.0),
        Event::Hurry => audio.play("hurry", 0.6, 0.0, 1.0),
        Event::HallCleared { .. } => audio.play("cleared", 0.6, 0.0, 1.0),
        // The shell plays the music and the endings.
        Event::HallBegan | Event::GooseLeft | Event::Won | Event::Over => {}
    }
}

/// A boot comes down, or a hand takes the next rung.
pub fn step(at: Vec2, climbing: bool, count: u32, audio: &mut Audio) {
    let name = if climbing { "rung" } else { "step" };
    audio.play(name, 0.16, pan(at), 0.94 + 0.06 * (count % 3) as f32);
}

/// A suit of armour snores at the end of its walk.
pub fn snore(at: Vec2, which: usize, audio: &mut Audio) {
    audio.play("snore", 0.22, pan(at), 0.9 + 0.1 * (which % 3) as f32);
}

/// Part of a skeleton clicks into its place.
pub fn click(k: usize, audio: &mut Audio) {
    audio.play("click", 0.6, 0.0, climbs(k));
}

pub fn whole(audio: &mut Audio) {
    audio.play("whole", 0.7, 0.0, 1.0);
}
