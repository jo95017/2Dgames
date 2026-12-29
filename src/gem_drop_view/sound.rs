//! What each event sounds like.

use super::board::centre;
use crate::gem_drop::Event;
use crate::gem_drop::board::{Cell, Kind};
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;

/// Steps of the scale a chain climbs, in semitones: always in tune with the music.
const CLIMB: [f32; 9] = [0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0];

/// The shortest time between two landings heard, in seconds.
const PATTER: f32 = 0.05;

#[derive(Default)]
pub struct Sound {
    since_landing: f32,
    spared: usize,
}

fn climb(step: usize) -> f32 {
    2f32.powf(CLIMB[step.min(CLIMB.len() - 1)] / 12.0)
}

fn pan(cell: Cell) -> f32 {
    (centre(cell).x / WIDTH * 2.0 - 1.0) * 0.6
}

impl Sound {
    pub fn step(&mut self, dt: f32) {
        self.since_landing += dt;
    }

    pub fn react(&mut self, event: &Event, audio: &mut Audio) {
        let mut play = |name: &str, volume, pan, rate| audio.play(name, volume, pan, rate);
        match *event {
            Event::HandMoved => play("ui_move", 0.4, 0.0, 1.0),
            Event::Picked { cell } => play("pick", 0.5, pan(cell), 1.0),
            Event::PutDown => play("pick", 0.35, 0.0, 0.75),
            Event::Swapped { swap } => play("swap", 0.55, pan(swap.from), 1.0),
            Event::SlidBack { swap } => play("slide_back", 0.5, pan(swap.from), 1.0),
            Event::Wave { chain, .. } => {
                let step = chain as usize - 1;
                play("clear", 0.7, 0.0, climb(step));
                if chain > 2 {
                    play("clear", 0.35, 0.0, climb(step + 2));
                }
            }
            Event::Fired { cell, kind, .. } => match kind {
                Kind::Beam(..) => play("beam", 0.5, pan(cell), 1.0),
                Kind::Burst(_) => play("burst", 0.6, pan(cell), 1.0),
                Kind::Prism => play("prism", 0.7, 0.0, 1.0),
                Kind::Gem(_) | Kind::Key => {}
            },
            Event::Made { cell, .. } => play("made", 0.6, pan(cell), 1.0),
            Event::IceBroken { cell, left } => {
                play("ice", 0.4, pan(cell), if left == 0 { 1.0 } else { 0.8 });
            }
            Event::KeyWon { cell } => play("key", 0.8, pan(cell), 1.0),
            Event::GoalMet { .. } => play("goal", 0.7, 0.0, 1.0),
            Event::Landed { cell } if self.since_landing > PATTER => {
                self.since_landing = 0.0;
                play("land", 0.3, pan(cell), 0.9 + 0.04 * cell.col as f32);
            }
            Event::Shuffled => play("shuffle", 0.6, 0.0, 1.0),
            Event::Spared { cell } => {
                play("pick", 0.6, pan(cell), climb(self.spared));
                self.spared += 1;
            }
            Event::LevelWon { .. } => play("level_won", 0.7, 0.0, 1.0),
            Event::OutOfMoves => play("no_moves", 0.7, 0.0, 1.0),
            Event::LevelBegun { .. } => self.spared = 0,
            Event::Landed { .. }
            | Event::Cleared { .. }
            | Event::HeartLost { .. }
            | Event::GameWon
            | Event::GameOver => {}
        }
    }
}
