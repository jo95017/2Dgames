//! Which sound each event makes.

use macroquad::math::Vec2;

use crate::fairy_lights::{Event, FIELD, World};
use crate::shared::audio::Audio;

/// Least seconds between two notes of the wires, however fast a lamp is waved about.
const REST: f32 = 0.1;

/// Semitones up from the lowest note: a scale on which nothing can sound wrong.
const SCALE: [f32; 11] = [
    -12.0, -10.0, -8.0, -5.0, -3.0, 0.0, 2.0, 4.0, 7.0, 9.0, 12.0,
];

/// How far to the left or right a sound comes from.
fn pan(at: Vec2) -> f32 {
    (at.x / FIELD.x - 0.5) * 0.9
}

/// The notes that the wires make as they light and go dark. The more are lit, the higher the
/// note.
#[derive(Default)]
pub struct Chimes {
    rested: f32,
    /// How many wires were lit when it last sounded, and how many are now.
    heard: usize,
    now: usize,
}

impl Chimes {
    /// Forgets a tangle, and begins with another, in silence.
    pub fn hush(&mut self, lit: usize) {
        (self.heard, self.now) = (lit, lit);
    }

    pub fn change(&mut self, lit: usize) {
        self.now = lit;
    }

    pub fn step(&mut self, wires: usize, at: f32, dt: f32, audio: &mut Audio) {
        self.rested += dt;
        if self.now == self.heard || self.rested < REST {
            return;
        }
        let place = self.now * (SCALE.len() - 1) / wires.max(1);
        let rate = (SCALE[place] / 12.0).exp2();
        if self.now > self.heard {
            audio.play("wake", 0.55, at, rate);
        } else {
            audio.play("doze", 0.34, at, rate);
        }
        self.heard = self.now;
        self.rested = 0.0;
    }
}

pub fn react(event: &Event, world: &World, count: u32, audio: &mut Audio) {
    let at = |bulb: usize| pan(world.bulbs[bulb].at);
    // No two together sound the same.
    let rate = 1.0 + 0.06 * (count % 4) as f32;
    match *event {
        Event::VillageStarted => audio.play("tumble", 0.5, -0.5, 1.0),
        Event::Chose { bulb } => audio.play("choose", 0.4, at(bulb), rate),
        Event::PickedUp { bulb } => audio.play("whee", 0.42, at(bulb), rate),
        Event::PutDown { bulb } => audio.play("settle", 0.55, at(bulb), rate),
        Event::PutBack { bulb } => audio.play("settle", 0.35, at(bulb), 0.84),
        Event::Nailed { bulb } => audio.play("harrumph", 0.55, at(bulb), 1.0),
        Event::Hinted { bulb, .. } => audio.play("hint", 0.5, at(bulb), 1.0),
        Event::Lit { .. } => audio.play("alight", 0.8, 0.0, 1.0),
        Event::FuseSpent => audio.play("bang", 0.7, -0.5, 1.0),
        // The wires have chimes of their own, and the shell plays the endings.
        Event::Wires { .. } | Event::Won | Event::Lost => {}
    }
}
