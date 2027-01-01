//! Which sound each event makes. Orders are notes on one scale, so a programme is a tune.

use super::page::beside;
use super::patio::place;
use crate::shared::audio::Audio;
use crate::shared::stage::WIDTH;
use crate::snail_trail::{Event, Order, World};

/// Semitones up from the lowest note: five to an octave, so that nothing sounds wrong.
const SCALE: [f32; 15] = [
    -12.0, -10.0, -8.0, -5.0, -3.0, 0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0, 19.0, 21.0,
];

/// Least seconds between two notes of a walk, however much it is hurried.
const REST: f32 = 0.07;

fn rate(place: usize) -> f32 {
    (SCALE[place.min(SCALE.len() - 1)] / 12.0).exp2()
}

/// The sound of an order, and how high it is.
fn note(order: Order) -> (&'static str, f32) {
    match order {
        // Further is higher.
        Order::Forward(long) => ("forward", rate(usize::from(long) + 2)),
        // A wide turn to the left is low, and one to the right is high.
        Order::Left(angle) => (
            "left",
            rate(6_usize.saturating_sub(usize::from(angle / 30))),
        ),
        Order::Right(angle) => ("right", rate(5 + usize::from(angle / 30))),
        Order::Repeat(times) => ("repeat", rate(4 + usize::from(times).min(8))),
        Order::End => ("repeat", rate(3)),
    }
}

/// Plays the tune of a walk, and no faster than can be heard.
#[derive(Default)]
pub struct Band {
    rested: f32,
}

impl Band {
    pub fn step(&mut self, dt: f32) {
        self.rested += dt;
    }

    pub fn react(&mut self, event: &Event, world: &World, audio: &mut Audio) {
        let pan = (place(world.snail().at).x / WIDTH - 0.35) * 1.2;
        match *event {
            Event::PictureStarted => audio.play("easel", 0.5, 0.2, 1.0),
            Event::Written => {
                audio.play("write", 0.4, 0.3, 1.0);
                let words = world.words();
                let order = beside(&words, world.cursor).and_then(|at| words[at].order.ok());
                if let Some(order) = order {
                    let (name, rate) = note(order);
                    audio.play(name, 0.3, 0.3, rate);
                }
            }
            Event::Rubbed => audio.play("rub", 0.5, 0.3, 1.0),
            Event::Refused => audio.play("refuse", 0.5, 0.2, 1.0),
            Event::Senseless(_) => audio.play("unfinished", 0.4, 0.2, 1.0),
            Event::SetOff => audio.play("setoff", 0.5, pan, 1.0),
            Event::Began { order, .. } => {
                if self.rested >= REST {
                    self.rested = 0.0;
                    let (name, rate) = note(order);
                    audio.play(name, 0.55, pan, rate);
                }
            }
            Event::Strayed => audio.play("strayed", 0.55, pan, 1.0),
            Event::WentWrong { strayed: true } => audio.play("wrong", 0.6, 0.0, 1.0),
            Event::WentWrong { strayed: false } => audio.play("unfinished", 0.55, 0.0, 1.0),
            Event::Right { .. } => audio.play("tada", 0.75, 0.0, 1.0),
            Event::LettuceSpent => audio.play("gasp", 0.6, -0.5, 1.0),
            // The shell plays the endings.
            Event::Won => {}
            Event::Lost => audio.play("gasp", 0.6, -0.5, 0.9),
        }
    }
}
