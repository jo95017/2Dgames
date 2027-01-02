//! Which sound each event makes, and the hiss of a tray on snow and on ice.

use super::riders::{self, BONK};
use crate::shared::audio::Audio;
use crate::tea_tray_derby::{Event, Kind, Phase, RIVALS, World};

fn pan(x: f32) -> f32 {
    (x - 640.0) / 900.0
}

/// Semitones above the first pair of flags, for one pair after another.
const SCALE: [i32; 6] = [0, 2, 4, 7, 9, 12];

pub fn react(event: &Event, world: &World, audio: &mut Audio) {
    // The others are only heard when they can be seen.
    let heard = |who: Option<usize>| {
        let sled = who.map_or(&world.player, |k| &world.rivals[k].sled);
        let apart = sled.along - world.player.along;
        let volume = match who {
            None => 1.0,
            Some(_) if (-260.0..640.0).contains(&apart) => 0.45,
            Some(_) => 0.0,
        };
        (volume, pan(sled.x))
    };
    let here = pan(world.player.x);
    match *event {
        Event::Go => {
            audio.play("go", 0.7, 0.0, 1.0);
            audio.play("cheer", 0.45, 0.0, 1.0);
        }
        Event::Tumbled { who, on } => {
            let (volume, side) = heard(who);
            audio.play("mew", 0.55 * volume, side, 1.0);
            let hit = match on {
                Kind::Tree => "tree",
                Kind::Rock => "rock",
                Kind::Goose => "honk",
            };
            audio.play(hit, 0.75 * volume, side, 1.0);
        }
        Event::Bumped { who, with, hard } if hard > 0.2 => {
            let volume = if who.is_none() {
                1.0
            } else {
                heard(Some(with)).0
            };
            audio.play(
                "donk",
                (0.25 + 0.4 * hard) * volume,
                here,
                0.94 + 0.05 * with as f32,
            );
        }
        Event::ThroughGate { gate, .. } => {
            let run = world.passed[..gate]
                .iter()
                .rev()
                .take_while(|&&passed| passed == Some(true))
                .count();
            let note = SCALE[run.min(SCALE.len() - 1)] as f32;
            audio.play("flags", 0.55, here, 2.0_f32.powf(note / 12.0));
        }
        Event::MissedGate { .. } => audio.play("missed", 0.35, here, 1.0),
        Event::TookOff { who } => {
            let (volume, side) = heard(who);
            audio.play("takeoff", 0.5 * volume, side, 1.0);
        }
        Event::Landed { who } => {
            let (volume, side) = heard(who);
            audio.play("land", 0.65 * volume, side, 1.0);
        }
        Event::IntoDeepSnow => audio.play("flump", 0.7, here, 1.0),
        Event::Overtook { .. } => audio.play("overtook", 0.5, here, 1.0),
        Event::OvertakenBy { .. } => audio.play("raspberry", 0.5, here, 1.0),
        Event::Home { .. } => audio.play("home", 0.4, 0.3, 1.0),
        Event::Finished { place, .. } => {
            audio.play("finished", 0.7, 0.0, if place == 1 { 1.0 } else { 0.89 });
            audio.play("cheer", 0.7, 0.0, 1.0);
        }
        Event::FellShort => audio.play("short", 0.7, 0.0, 1.0),
        Event::Bumped { .. } | Event::RunStarted | Event::Won | Event::Lost => {}
    }
}

/// A word from the commentator.
pub fn gabble(audio: &mut Audio, pitch: f32) {
    audio.play("gabble", 0.3, 0.1, 0.9 + 0.25 * pitch);
}

/// Whether there is a knock now for a number of the count before the off.
fn counts(world: &World, dt: f32) -> bool {
    // Half a step late, as the first count of a game begins a step after the others.
    let passed = |time: f32| (time - dt / 2.0).floor();
    let next = passed(world.phase_time - dt) < passed(world.phase_time);
    world.phase == Phase::Ready && next && world.phase_time < 2.9
}

/// What goes on all the time, and the knocks that the rules do not speak of. `dt` is the
/// length of a step.
pub fn steady(world: &World, audio: &mut Audio, dt: f32) {
    if counts(world, dt) {
        audio.play("count", 0.55, 0.0, 1.0);
    }
    for who in 0..=RIVALS {
        let sled = riders::sled(world, who);
        let near = (sled.along - world.player.along).abs() < 500.0;
        if near
            && sled
                .tumbled()
                .is_some_and(|t| (BONK..BONK + dt / 1.3).contains(&t))
        {
            audio.play(
                "bonk",
                if who == RIVALS { 0.7 } else { 0.3 },
                pan(sled.x),
                1.0,
            );
        }
    }

    let sled = &world.player;
    let fast = sled.speed / world.skill.speed;
    let on_snow = !sled.is_flying() && !sled.is_tumbling() && !sled.is_in_deep_snow();
    let icy = world.course.is_icy(sled.along);
    let hiss = if on_snow { (fast * 0.3).min(0.38) } else { 0.0 };
    let slew = (sled.sideways / world.skill.turn).abs();
    let (snow, ice) = if icy {
        (0.0, hiss * 1.3)
    } else {
        (hiss * (0.6 + 0.5 * slew), 0.0)
    };
    audio.set_loop("slide", snow, pan(sled.x), 0.75 + 0.35 * fast);
    audio.set_loop("ice", ice, pan(sled.x), 0.8 + 0.25 * fast);
    let wind = if sled.is_boosted() || sled.is_flying() {
        0.34
    } else {
        0.0
    };
    audio.set_loop("whoosh", wind, pan(sled.x), 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::stage::STEP;
    use crate::tea_tray_derby::Input;

    /// The first time and on every other try. Nobody steers, so each try falls short.
    #[test]
    fn every_count_before_the_off_has_three_knocks() {
        let mut world = World::new(5, 1);
        let mut knocks = Vec::new();
        while world.phase != Phase::Lost && world.time < 400.0 {
            world.step(&Input::default(), STEP);
            if world.take_events().contains(&Event::RunStarted) {
                knocks.push(0);
            }
            *knocks.last_mut().unwrap() += usize::from(counts(&world, STEP));
        }
        assert_eq!(knocks, [3, 3, 3]);
    }
}
