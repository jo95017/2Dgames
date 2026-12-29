//! Which sound goes with what.

use crate::clean_plate::{Event, Kind, LANE, World};
use crate::shared::audio::Audio;

pub fn play(event: &Event, world: &World, audio: &mut Audio) {
    let pan = |x: f32| ((x - LANE.0) / (LANE.1 - LANE.0) - 0.5) * 0.9;
    let here = pan(world.plate.pos.x);
    match *event {
        Event::Fired { .. } => audio.play("fire", 0.32, here, 1.0),
        Event::Caught { at, .. } => {
            // Each step up the pile sounds a step up the scale.
            const SCALE: [f32; 8] = [1.0, 1.122, 1.26, 1.498, 1.682, 2.0, 2.245, 2.52];
            let step = world
                .plate
                .pile
                .len()
                .saturating_sub(1)
                .min(SCALE.len() - 1);
            audio.play("catch", 0.6, pan(at.x), SCALE[step]);
        }
        Event::Binned { at, kind, .. } => {
            let rate = if kind == Kind::Jelly { 0.85 } else { 1.0 };
            audio.play("lid_snap", 0.7, pan(at.x), rate);
        }
        Event::Wobbled { at } => audio.play("wobble", 0.6, pan(at.x), 1.0),
        Event::Wasted { at, .. } => audio.play("waste", 0.6, pan(at.x), 1.0),
        Event::RunGrew { times } => {
            audio.play("run_up", 0.55, 0.0, 0.9 + 0.1 * times as f32);
        }
        Event::Cracked { .. } => audio.play("crack", 0.8, here, 1.0),
        Event::Toppled { .. } => audio.play("topple", 0.7, here, 1.0),
        Event::Banked { count, .. } => {
            audio.play("bank", 0.7, here, 1.0 + 0.01 * count as f32);
        }
        Event::PodBurst { at } => audio.play("pod", 0.55, pan(at.x), 1.0),
        Event::Melted { at } => audio.play("melt", 0.25, pan(at.x), 1.0),
        Event::Slipped => audio.play("slip", 0.5, here, 1.0),
        Event::MouseCame { at } => audio.play("mouse", 0.5, pan(at.x), 1.0),
        Event::MouseStole { at } => audio.play("mouse", 0.5, pan(at.x), 1.25),
        Event::MouseScared { at, .. } => audio.play("mouse_drop", 0.6, pan(at.x), 1.0),
        Event::PlateMended => audio.play("mend", 0.6, -0.5, 1.0),
        Event::CourseBegan(_) => audio.play("course", 0.6, 0.0, 1.0),
        Event::CakeArrived => audio.play("cake", 0.7, 0.0, 1.0),
        Event::CakeHit { at } => audio.play("splat", 0.4, pan(at.x), 1.0),
        Event::TierDown { left, .. } => {
            audio.play("tier", 0.8, 0.0, 1.15 - 0.05 * left as f32);
        }
        // The shell plays a jingle for each ending.
        Event::Won => audio.play("run_up", 0.6, 0.0, 1.0),
        Event::Lost => {}
    }
}
