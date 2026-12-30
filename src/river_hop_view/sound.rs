//! Which sound each event makes. Hops climb the scale as the kitten nears home.

use crate::river_hop::{Event, Mishap, World, basket_x};
use crate::shared::audio::Audio;

/// Semitones above the first row's note, from the scale of the music.
const SCALE: [i32; 11] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24];

fn pan(x: f32) -> f32 {
    (x - 640.0) / 900.0
}

pub fn react(event: &Event, world: &World, audio: &mut Audio) {
    let here = pan(world.kitten.x);
    match *event {
        Event::Hopped { .. } => {
            let note = SCALE[world.kitten.row.min(SCALE.len() - 1)];
            audio.play("hop", 0.45, here, 2.0_f32.powf(note as f32 / 12.0));
        }
        Event::Blocked => audio.play("blocked", 0.4, here, 1.0),
        Event::Boarded => audio.play("board", 0.4, here, 1.0),
        Event::Bumped { at, by } => {
            audio.play("bump", 0.65, pan(at.x), 1.0);
            audio.play("mew", 0.5, pan(at.x), 1.0);
            if by == Mishap::Dog {
                audio.play("woof", 0.6, pan(at.x), 1.0);
            }
        }
        Event::Splashed { at } => {
            audio.play("splash", 0.7, pan(at.x), 1.0);
            audio.play("mew", 0.4, pan(at.x), 1.15);
        }
        Event::OutOfTime => audio.play("yawn", 0.55, here, 1.0),
        Event::Home { basket, .. } => {
            audio.play("home", 0.6, pan(basket_x(basket)), 1.0);
            audio.play("purr", 0.6, pan(basket_x(basket)), 1.0);
        }
        Event::FarmDone { .. } => audio.play("farm", 0.7, 0.0, 1.0),
        // The shell plays the music and the endings.
        Event::FarmStarted | Event::Won | Event::Lost => {}
    }
}
