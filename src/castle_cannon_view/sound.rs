//! Which sound each event makes.

use macroquad::math::Vec2;

use super::scenery::water;
use crate::castle_cannon::{Event, Pumpkin, World};
use crate::shared::audio::Audio;

fn pan(at: Vec2) -> f32 {
    (at.x - 640.0) / 900.0
}

pub fn react(event: &Event, world: &World, audio: &mut Audio) {
    match *event {
        Event::Turned => audio.play("tick", 0.22, -0.5, 0.8 + world.aim.power / 250.0),
        Event::Fired { at, pumpkin } => {
            audio.play("fire", 0.75, pan(at), 1.0);
            if pumpkin != Pumpkin::Plain {
                audio.play("special", 0.4, pan(at), 1.0);
            }
        }
        Event::Split { at } => audio.play("split", 0.55, pan(at), 1.0),
        Event::Bounced { at } => audio.play("bounce", 0.55, pan(at), 1.0),
        Event::BoxHit { at, .. } => audio.play("box", 0.7, pan(at), 1.0),
        Event::WallHit { at } => audio.play("wall", 0.55, pan(at), 1.0),
        Event::Splat { at } => {
            let wet = water(world.castle).is_some_and(|level| at.y > level - 6.0);
            audio.play(if wet { "splash" } else { "splat" }, 0.6, pan(at), 1.0);
        }
        Event::Gone => audio.play("gone", 0.4, 0.8, 1.0),
        Event::CastleDown { at, .. } => {
            audio.play("down", 0.8, pan(at), 1.0);
            audio.play("cheer", 0.6, 0.0, 1.0);
        }
        Event::CartSpent => audio.play("cart", 0.6, -0.4, 1.0),
        // The shell plays the music and the endings.
        Event::CastleStarted | Event::Won | Event::Lost => {}
    }
}
