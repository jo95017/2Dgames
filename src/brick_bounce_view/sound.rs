//! Which sound each event makes. Bricks ring up a scale that fits the music's key.

use macroquad::math::Vec2;

use crate::brick_bounce::{Event, Kind};
use crate::shared::audio::Audio;

/// Semitones above C for each brick of a run: the five-note scale, twice over.
const SCALE: [i32; 11] = [0, 2, 4, 7, 9, 12, 14, 16, 19, 21, 24];

/// A burst breaks many bricks at once; more than this many together are only noise.
const TOGETHER: u32 = 3;

#[derive(Default)]
pub struct Ringing(u32);

fn pan(at: Vec2) -> f32 {
    (at.x - 640.0) / 900.0
}

fn rate(semitones: i32) -> f32 {
    2.0_f32.powf(semitones as f32 / 12.0)
}

impl Ringing {
    /// Call before each step.
    pub fn step(&mut self) {
        self.0 = 0;
    }

    pub fn react(&mut self, event: &Event, audio: &mut Audio) {
        match *event {
            Event::Launched { at } => audio.play("launch", 0.45, pan(at), 1.0),
            Event::EdgeHit { at } => audio.play("edge", 0.3, pan(at), 1.0),
            Event::BatHit { at, off } => {
                audio.play("bat", 0.55, pan(at), 1.0 + 0.12 * off.abs());
            }
            Event::Stuck { at } => audio.play("stick", 0.5, pan(at), 1.0),
            Event::BrickHit { at, kind, run, .. } => {
                let name = if kind == Kind::Core { "core" } else { "crack" };
                audio.play(name, 0.55, pan(at), 1.0);
                self.ring(run, 0.3, at, audio);
            }
            Event::Clang { at, .. } => audio.play("clang", 0.35, pan(at), 1.0),
            Event::BrickBroken { at, kind, run, .. } => {
                if kind == Kind::Core {
                    audio.play("unlock", 0.8, 0.0, 1.0);
                }
                self.ring(run, 0.55, at, audio);
            }
            Event::Burst { at } => audio.play("burst", 0.6, pan(at), 1.0),
            Event::Zapped { at } => audio.play("zap", 0.5, pan(at), 1.0),
            Event::GiftDropped { at } => audio.play("gift", 0.3, pan(at), 1.0),
            Event::GiftTaken { at, .. } => audio.play("take", 0.55, pan(at), 1.0),
            Event::NetCaught { at } => audio.play("net", 0.6, pan(at), 1.0),
            Event::BallLost { at } => audio.play("lost", 0.5, pan(at), 1.0),
            Event::LifeWon => audio.play("life", 0.5, 0.0, 1.0),
            Event::Unlocked { .. } => audio.play("unlock", 0.75, 0.0, 1.0),
            Event::WallCleared => audio.play("clear", 0.65, 0.0, 1.0),
            // The shell plays the music and the endings.
            Event::WallStarted | Event::LifeLost | Event::Won | Event::Lost => {}
        }
    }

    /// Sounds one brick's note.
    fn ring(&mut self, run: u32, volume: f32, at: Vec2, audio: &mut Audio) {
        self.0 += 1;
        if self.0 > TOGETHER {
            return;
        }
        let step = (run.max(1) as usize - 1).min(SCALE.len() - 1);
        // Two bells, an octave apart, keep each near its own pitch.
        let (name, note) = if step < 5 {
            ("glass_low", SCALE[step])
        } else {
            ("glass_high", SCALE[step] - 12)
        };
        audio.play(name, volume, pan(at), rate(note));
    }
}
