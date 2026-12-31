//! The strip along the top: torches, the hall, the dinosaur so far, the score and the clock.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::effects::Effects;
use super::paint::{CREAM, DANGER, GAY, GOLD, INK, NIGHT, PINK, TEAL};
use super::skeleton::Skeleton;
use crate::museum_night::{ARRIVING, Bumper, HALL_NAMES, HALLS, NAMES, PARTS, Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};

/// Where the dinosaur stands in the gauges, and where found bones fly to.
const DINOSAUR: Vec2 = vec2(640.0, 51.0);
pub const NEST: Vec2 = vec2(640.0, 28.0);

const STRIP: f32 = 54.0;
const FAINT: Color = hex(0xb898d8);

fn small(size: f32, colour: Color) -> Style {
    Style::new(size, colour).weight(0.19).spread(0.05).light()
}

fn torch(ink: &mut Ink, at: Vec2, lit: bool, time: f32) {
    let glass = if lit { GOLD } else { hex(0x3c2458) };
    let metal = if lit { hex(0xe0404c) } else { hex(0x543470) };
    if lit {
        ink.circle(at, 15.0 + (time * 11.0 + at.x).sin(), fade(GOLD, 0.2));
    }
    let shape = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| at + vec2(x, y)).collect()
    };
    ink.convex(
        &shape(&[(-6.0, -7.0), (6.0, -7.0), (8.0, 9.0), (-8.0, 9.0)]),
        glass,
    );
    if lit {
        ink.ellipse(at + vec2(0.0, 2.0), vec2(3.0, 5.0), CREAM);
    }
    ink.convex(
        &shape(&[(-8.0, -6.0), (8.0, -6.0), (4.0, -12.0), (-4.0, -12.0)]),
        metal,
    );
    ink.convex(
        &shape(&[(-9.0, 8.0), (9.0, 8.0), (9.0, 12.0), (-9.0, 12.0)]),
        metal,
    );
}

pub fn draw(
    ink: &mut Ink,
    letters: &Lettering,
    world: &World,
    all: &[Skeleton],
    effects: &Effects,
    time: f32,
) {
    // A strip with a cut-paper edge.
    ink.rect(-4.0, -4.0, 1_288.0, STRIP, NIGHT);
    ink.hard = true;
    for k in 0..64 {
        let x = 20.0 * k as f32;
        let paint = mix(GAY[k % GAY.len()], NIGHT, 0.12);
        ink.convex(
            &[
                vec2(x, STRIP - 5.0),
                vec2(x + 20.0, STRIP - 5.0),
                vec2(x + 10.0, STRIP + 4.0),
            ],
            paint,
        );
    }
    ink.hard = false;
    ink.rect(-4.0, STRIP - 6.0, 1_288.0, 2.0, GOLD);

    for k in 0..world.skill.torches {
        torch(
            ink,
            vec2(26.0 + 25.0 * k as f32, 24.0),
            k < world.torches,
            time,
        );
    }

    let x = 222.0;
    ink.circle(vec2(x, 24.0), 17.0, PINK);
    letters.write(
        ink,
        &world.hall.to_string(),
        vec2(x, 14.0),
        &small(20.0, CREAM).centred(),
    );
    letters.write(
        ink,
        HALL_NAMES[world.hall - 1],
        vec2(x + 26.0, 15.0),
        &small(18.0, CREAM),
    );

    let kind = &all[world.hall - 1];
    ink.convex(
        &[
            vec2(546.0, -4.0),
            vec2(734.0, -4.0),
            vec2(722.0, STRIP + 6.0),
            vec2(558.0, STRIP + 6.0),
        ],
        INK,
    );
    // The one with plates is taller than the rest.
    let size = if world.hall == 2 { 0.8 } else { 0.94 };
    kind.draw_small(ink, DINOSAUR, size, |which| {
        world.bones[which].found && !effects.is_flying(which)
    });

    letters.write(ink, "SCORE", vec2(764.0, 18.0), &small(13.0, FAINT));
    letters.write(
        ink,
        &world.score.to_string(),
        vec2(830.0, 12.0),
        &small(24.0, CREAM),
    );
    let name = NAMES[usize::from(world.skill.level) - 1];
    let end = if world.clock.is_some() {
        1_120.0
    } else {
        1_262.0
    };
    letters.write(ink, name, vec2(end, 17.0), &small(15.0, GOLD).right());

    if let Some(clock) = world.clock {
        let hurry = clock < 10.0 && world.phase == Phase::Playing;
        let beat = if hurry {
            (time * 8.0).sin().max(0.0)
        } else {
            0.0
        };
        let at = vec2(1_160.0, 24.0);
        let paint = if hurry {
            mix(DANGER, CREAM, beat * 0.5)
        } else {
            TEAL
        };
        ink.circle(at, 18.0 + 2.0 * beat, paint);
        ink.circle(at, 14.0 + 2.0 * beat, CREAM);
        let share = clock / world.skill.clock.unwrap_or(1.0);
        let hand =
            Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + (1.0 - share) * std::f32::consts::TAU);
        ink.line(at, at + hand * 11.0, 3.4, INK);
        let left = clock.ceil() as u32;
        let text = format!("{}:{:02}", left / 60, left % 60);
        let size = 23.0 + 3.0 * beat;
        letters.write(
            ink,
            &text,
            vec2(1_264.0, 24.0 - size / 2.0),
            &small(size, if hurry { paint } else { CREAM }).right(),
        );
    }
}

/// The name of a hall as it opens, and what went wrong after a bump.
pub fn banner(ink: &mut Ink, letters: &Lettering, world: &World, by: Option<Bumper>) {
    match world.phase {
        Phase::Arriving => {
            let age = world.phase_time;
            let shut = (age / 0.22)
                .min(1.0)
                .min(((ARRIVING - age) / 0.18).clamp(0.0, 1.0));
            let (half, y) = (102.0 * shut, 346.0);
            ink.rect(-4.0, y - half - 5.0, 1_288.0, half * 2.0 + 10.0, GOLD);
            ink.rect(-4.0, y - half, 1_288.0, half * 2.0, NIGHT);
            if shut < 1.0 {
                return;
            }
            let line = |text: &str, up: f32, style: &Style, ink: &mut Ink| {
                letters.write(ink, text, vec2(640.0, y + up), &style.centred());
            };
            line(
                &format!("HALL {} OF {HALLS}", world.hall),
                -80.0,
                &small(19.0, GOLD),
                ink,
            );
            line(HALL_NAMES[world.hall - 1], -44.0, &small(58.0, CREAM), ink);
            let name = world.dinosaur().name.to_uppercase();
            let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
                "AN"
            } else {
                "A"
            };
            let text = format!("FIND THE {} BONES OF {article} {name}", PARTS.len());
            line(&text, 44.0, &small(22.0, TEAL), ink);
        }
        Phase::Bumped if world.phase_time > 0.35 => {
            let text = match by {
                Some(Bumper::Fall) => "TOO FAR TO FALL!",
                Some(Bumper::Clock) => "TIME IS UP! TRY AGAIN",
                Some(Bumper::Goose) => "JUMP OVER THE GOOSE!",
                _ => "NEVER WAKE A SLEEPWALKER",
            };
            let style = small(22.0, CREAM).centred();
            let half = letters.width(text, &style) / 2.0 + 24.0;
            ink.rect(640.0 - half, 72.0, half * 2.0, 42.0, NIGHT);
            ink.rect(640.0 - half, 112.0, half * 2.0, 3.0, DANGER);
            letters.write(ink, text, vec2(640.0, 82.0), &style);
        }
        _ => {}
    }
}
