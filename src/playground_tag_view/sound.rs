//! What each event sounds like.

use super::place;
use crate::playground_tag::world::Outcome;
use crate::playground_tag::{Event, PLAYER, World};
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;

/// Marbles gathered within this many seconds of each other climb a scale.
const STREAK: f32 = 1.6;

/// The notes of the scale, as rates of the marble's own note.
const SCALE: [f32; 8] = [1.0, 1.125, 1.25, 1.5, 1.667, 2.0, 2.25, 2.5];

#[derive(Default)]
pub struct Sound {
    streak: usize,
    since: f32,
}

impl Sound {
    pub fn pass_time(&mut self, dt: f32) {
        self.since += dt;
    }

    pub fn react(&mut self, event: &Event, world: &World, audio: &mut Audio) {
        let pan = |x: f32| (x / WIDTH * 2.0 - 1.0) * 0.6;
        match *event {
            Event::Marble { at } => {
                self.streak = if self.since < STREAK {
                    (self.streak + 1).min(SCALE.len() - 1)
                } else {
                    0
                };
                self.since = 0.0;
                audio.play(
                    "marble",
                    0.55,
                    pan(place(at.centre()).x),
                    SCALE[self.streak],
                );
            }
            Event::TreatArrives { at } => {
                audio.play("treat_arrives", 0.5, pan(place(at.centre()).x), 1.0);
            }
            Event::TreatEaten { .. } => audio.play("treat", 0.7, 0.0, 1.0),
            Event::Tagged { by, who } => {
                let x = place(world.children[who].at()).x;
                if who == PLAYER {
                    audio.play("tagged_me", 0.8, 0.0, 1.0);
                } else if by == PLAYER {
                    audio.play("tagged_them", 0.8, 0.0, 1.0);
                } else {
                    audio.play("tag", 0.45, pan(x), 1.0);
                }
            }
            Event::Count { number } => {
                let rate = [1.0, 1.125, 1.25][usize::from(number.clamp(1, 3)) - 1];
                let volume = if world.it == PLAYER { 0.6 } else { 0.3 };
                audio.play("count", volume, 0.0, rate);
            }
            Event::Chase => {
                let volume = if world.it == PLAYER { 0.65 } else { 0.35 };
                audio.play("chase", volume, 0.0, 1.0);
            }
            Event::Dash => audio.play("dash", 0.5, 0.0, 1.0),
            Event::StarLost => audio.play("star_lost", 0.6, 0.0, 1.0),
            Event::StarWon => audio.play("star_won", 0.7, 0.0, 1.0),
            Event::TooLong => audio.play("bump", 0.8, 0.0, 0.8),
            Event::Tick => audio.play("tick", 0.6, 0.0, 1.0),
            Event::Bell { outcome } => {
                audio.play("bell", 0.8, 0.0, 1.0);
                if matches!(outcome, Outcome::AllMarbles | Outcome::Free) {
                    audio.play("cheer", 0.5, 0.0, 1.0);
                }
            }
            Event::Opens => {}
        }
    }
}
