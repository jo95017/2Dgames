//! The score, the patch, the rockets left and the skill. They are printed on the sky, so
//! that a lump goes over them and is never hidden.

use macroquad::math::{Vec2, vec2};

use super::captain;
use super::cat;
use super::lands::{LANDS, Land, brush};
use super::rocket;
use crate::moon_cheese::{ARRIVING, NAMES, PATCHES, Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::model::Lamp;
use crate::shared::poster::{GOLD, SOOT, WHITE, raised};
use crate::tile_palace_view::face::Pose;

pub const PAPER: macroquad::prelude::Color = hex(0xfff0d0);

/// A brass porthole with somebody in it.
fn porthole(ink: &mut Ink, at: Vec2, reach: f32, land: &Land) {
    ink.circle(at, reach + 7.0, SOOT);
    ink.circle(at, reach + 5.0, GOLD);
    ink.circle(at + vec2(1.4, 1.8), reach + 2.0, hex(0xb06818));
    ink.circle(at, reach, land.sky[2]);
    ink.circle(at + vec2(0.0, reach * 0.18), reach * 0.8, land.sky[1]);
    for k in 0..6 {
        let turn = Vec2::from_angle(0.3 + k as f32 / 6.0 * std::f32::consts::TAU);
        ink.circle(at + turn * (reach + 3.4), 1.8, hex(0x7c3c10));
    }
}

/// `came` is how far the cat's porthole has opened, from 0 to 1.
pub fn draw(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    lamp: Lamp,
    (his, cats): (&Pose, &Pose),
    came: f32,
) {
    let land = &LANDS[world.patch - 1];
    let shadow = fade(SOOT, 0.7);
    let small = Style::new(13.0, PAPER).weight(0.2).light().spread(0.06);

    porthole(ink, vec2(58.0, 58.0), 37.0, land);
    captain::head(&mut brush(ink, lamp, vec2(56.0, 64.0), 0.8), his);

    let score = Style::new(38.0, WHITE).weight(0.2).spread(0.03);
    let text = world.score.to_string();
    raised(ink, letters, &text, vec2(114.0, 20.0), &score, shadow);
    for k in 0..world.rockets {
        let at = vec2(126.0 + 27.0 * k as f32, 87.0);
        rocket::badge(&mut brush(ink, lamp, at, 0.5));
    }

    let right = 1_254.0;
    let name = Style::new(15.0, PAPER)
        .weight(0.2)
        .light()
        .spread(0.05)
        .right();
    raised(ink, letters, land.name, vec2(right, 22.0), &name, shadow);
    for k in 0..PATCHES {
        let at = vec2(right - 7.0 - 21.0 * (PATCHES - 1 - k) as f32, 55.0);
        ink.circle(at, 8.4, SOOT);
        let (patch, done) = (k + 1, k + 1 < world.patch);
        if patch == world.patch {
            ink.circle(at, 7.6, GOLD);
            ink.circle(at + vec2(1.6, 1.0), 2.2, hex(0xb06818));
            ink.circle(at + vec2(-2.4, -1.6), 1.7, hex(0xb06818));
        } else {
            let paint = if done { hex(0xa86c30) } else { land.sky[2] };
            ink.circle(at, 6.4, paint);
        }
    }
    let skill = format!(
        "SKILL {}  {}",
        world.skill.level,
        NAMES[usize::from(world.skill.level) - 1]
    );
    let style = Style {
        colour: mix(PAPER, land.sky[1], 0.25),
        ..small.right()
    };
    letters.write(ink, &skill, vec2(right, 76.0), &style);

    if came > 0.0 {
        let at = vec2(1_214.0 + 130.0 * (1.0 - came), 146.0);
        porthole(ink, at, 33.0, land);
        let mut pen = brush(ink, lamp, at + vec2(0.0, 13.0), 0.62);
        cat::head(&mut pen, cats, 0.5 + 0.5 * (cats.time * 5.0).sin());
    }
}

/// The poster's words for a new patch, and its thanks when it is clear.
pub fn banner(ink: &mut Ink, letters: &Lettering, world: &World, points: u32) {
    let land = &LANDS[world.patch - 1];
    let age = world.phase_time;
    let (over, name, under, life) = match world.phase {
        Phase::Arriving => (
            format!("PATCH {} OF {PATCHES}", world.patch),
            land.name,
            land.promise.to_string(),
            ARRIVING,
        ),
        Phase::Cleared | Phase::Won => (
            format!("+{points}"),
            land.farewell,
            "SCOOP UP THE CRUMBS".to_string(),
            if world.phase == Phase::Won { 2.6 } else { 3.6 },
        ),
        _ => return,
    };
    let under = if world.crumbs.is_empty() && world.phase != Phase::Arriving {
        String::new()
    } else {
        under
    };
    let shown = ((age / 0.25).min((life - age) / 0.25)).clamp(0.0, 1.0);
    let slide = 40.0 * (1.0 - shown);
    let line = |size: f32, colour| {
        Style::new(size, fade(colour, shown))
            .weight(0.2)
            .spread(0.05)
            .light()
            .centred()
    };
    let shadow = fade(SOOT, 0.8 * shown);
    // High up, and clear of the rocket that is waiting in the middle.
    for (text, y, size, colour) in [
        (over.as_str(), 128.0, 20.0, GOLD),
        (name, 162.0, 44.0, WHITE),
        (under.as_str(), 224.0, 18.0, PAPER),
    ] {
        raised(
            ink,
            letters,
            text,
            vec2(640.0 - slide, y),
            &line(size, colour),
            shadow,
        );
    }
}
