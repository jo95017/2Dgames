//! The strip along the top: where the guard is, the torches, the skeleton so far, and points.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::cabinet::{self, Exhibit};
use super::effects::outlined;
use super::kit::{BRASS, Brush, CREAM, DARK, GOLD, SCARLET};
use crate::museum_night::{ARRIVING, HALL_NAMES, HALLS, NAMES, Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

pub const STRIP: f32 = 56.0;
const QUIET: Color = hex(0xa8a4e8);
/// The middle of the small skeleton.
pub const TRAY: Vec2 = vec2(690.0, 27.0);

fn plain(size: f32, colour: Color) -> Style {
    Style::new(size, colour).weight(0.19).spread(0.05)
}

/// A torch, which is lit while it is left.
pub fn torch(ink: &mut Ink, at: Vec2, size: f32, lit: bool) {
    let mut brush = Brush::new(ink, at, Vec2::splat(size));
    brush.place.angle = std::f32::consts::FRAC_PI_2;
    if lit {
        brush.mark(
            &[(13.0, 6.0), (24.0, 11.0), (24.0, -11.0), (13.0, -6.0)],
            fade(hex(0xffe890), 0.75),
        );
    }
    let metal = if lit { BRASS } else { hex(0x4c4888) };
    brush.block(
        &[
            (-17.0, -4.0),
            (-17.0, 4.0),
            (3.0, 4.0),
            (12.0, 8.5),
            (12.0, -8.5),
            (3.0, -4.0),
        ],
        metal,
    );
    let glass = if lit { hex(0xfffbd0) } else { hex(0x302c6c) };
    brush.mark(&[(9.0, 7.5), (13.0, 8.0), (13.0, -8.0), (9.0, -7.5)], glass);
    if lit {
        brush.mark(
            &[(-8.0, 2.5), (-2.0, 2.5), (-2.0, -1.5), (-8.0, -1.5)],
            SCARLET,
        );
    }
}

pub fn draw(ink: &mut Ink, letters: &Lettering, world: &World, exhibit: &Exhibit) {
    ink.rect(-24.0, -24.0, 1_328.0, 24.0 + STRIP, hex(0x1a1450));
    ink.rect(-24.0, STRIP - 1.0, 1_328.0, 3.0, GOLD);

    let hall = format!("HALL {} OF {HALLS}", world.hall);
    letters.write(ink, &hall, vec2(22.0, 9.0), &plain(12.0, QUIET));
    letters.write(
        ink,
        HALL_NAMES[world.hall - 1],
        vec2(22.0, 28.0),
        &plain(18.0, CREAM),
    );

    let count = world.skill.torches;
    for k in 0..count {
        let at = vec2(330.0 + 32.0 * k as f32, 32.0);
        torch(ink, at, 0.92, k < world.torches);
    }

    cabinet::tray(ink, TRAY);
    exhibit.draw_small(ink, TRAY, |which| world.bones[which].found);

    letters.write(ink, "SCORE", vec2(800.0, 9.0), &plain(12.0, QUIET));
    letters.write(
        ink,
        &world.score.to_string(),
        vec2(800.0, 27.0),
        &plain(20.0, CREAM),
    );

    let x = 940.0;
    letters.write(
        ink,
        NAMES[usize::from(world.skill.level) - 1],
        vec2(x, 9.0),
        &plain(12.0, GOLD),
    );
    for k in 0..5 {
        let paint = if k < world.skill.level {
            GOLD
        } else {
            hex(0x4c4888)
        };
        ink.rect(x + 17.0 * f32::from(k), 29.0, 12.0, 17.0, paint);
    }

    if let Some(left) = world.clock {
        let short = left <= 10.0;
        let beat = if short { (left * 6.0).sin().abs() } else { 0.0 };
        let paint = if short {
            mix(SCARLET, CREAM, 0.3 * beat)
        } else {
            hex(0x2c2878)
        };
        let corner = vec2(1_110.0, 6.0);
        ink.rect(corner.x, corner.y, 152.0, 42.0, paint);
        let at = corner + vec2(24.0, 21.0);
        ink.circle(at, 15.0, CREAM);
        ink.circle(at, 12.0, DARK);
        let whole = world.skill.clock.unwrap_or(1.0).max(1.0);
        let turn = (1.0 - left / whole) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        ink.line(at, at + Vec2::from_angle(turn) * 9.0, 3.0, GOLD);
        ink.line(at, at - vec2(0.0, 7.0), 2.4, CREAM);
        let seconds = left.ceil() as u32;
        let text = format!("{}:{:02}", seconds / 60, seconds % 60);
        let style = plain(24.0, CREAM);
        letters.write(ink, &text, corner + vec2(50.0, 9.0), &style);
    }
}

/// Names the hall, while it is coming into view.
pub fn banner(ink: &mut Ink, letters: &Lettering, world: &World) {
    if world.phase != Phase::Arriving {
        return;
    }
    let age = world.phase_time;
    let shows = ((age - 0.25) / 0.2)
        .min((ARRIVING - age) / 0.2)
        .clamp(0.0, 1.0);
    if shows <= 0.0 {
        return;
    }
    let at = vec2(640.0, 330.0);
    let half = 118.0 * shows;
    ink.rect(
        -24.0,
        at.y - half * 0.62,
        1_328.0,
        half * 1.24,
        fade(DARK, 0.82),
    );
    for y in [at.y - half * 0.62, at.y + half * 0.62 - 3.0] {
        ink.rect(-24.0, y, 1_328.0, 3.0, GOLD);
    }
    let name = HALL_NAMES[world.hall - 1];
    outlined(
        ink,
        letters,
        name,
        at - vec2(0.0, 20.0),
        56.0 * shows,
        fade(GOLD, shows),
    );
    let says = "SEVEN BONES. WHOSE ARE THEY?";
    outlined(
        ink,
        letters,
        says,
        at + vec2(0.0, 43.0),
        20.0 * shows,
        fade(CREAM, shows),
    );
}
