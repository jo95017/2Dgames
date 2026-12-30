//! Which sound each event makes.

use crate::robot_orders::{Event, Order, Stumble, World};
use crate::shared::audio::Audio;

pub fn react(event: &Event, world: &World, audio: &mut Audio) {
    // The room is on the left of the picture, and the list on the right.
    let across = world.robot.at.0 as f32 / world.room.wide as f32;
    let here = 0.7 * across - 0.7;
    match *event {
        Event::Written => audio.play("write", 0.45, 0.4, 1.0),
        Event::Rubbed => audio.play("rub", 0.4, 0.4, 1.0),
        Event::Refused => audio.play("refuse", 0.4, 0.4, 1.0),
        Event::SetOff => audio.play("go", 0.5, 0.2, 1.0),
        Event::Did { order, .. } => match order {
            Order::TurnLeft => audio.play("turn", 0.4, here, 0.9),
            Order::TurnRight => audio.play("turn", 0.4, here, 1.12),
            _ => audio.play("move", 0.45, here, 1.0),
        },
        Event::Bumped => audio.play("bump", 0.65, here, 1.0),
        Event::BoltTaken { .. } => audio.play("bolt", 0.6, here, 1.0),
        Event::DoorOpened { .. } => audio.play("door", 0.6, here, 1.0),
        Event::SatDown { why } => {
            let rate = if why == Stumble::NoMoreOrders {
                1.12
            } else {
                1.0
            };
            audio.play("sit", 0.55, here, rate);
        }
        Event::BatterySpent => audio.play("battery", 0.6, 0.0, 1.0),
        Event::Charged { .. } => audio.play("charge", 0.7, here, 1.0),
        // The shell plays the music and the endings.
        Event::RoomStarted | Event::Won | Event::Lost => {}
    }
}
