//! The strip under the roof: torches, the hall, the dinosaur so far, the clock and the score.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::brush::{Brush, CREAM, DANGER, DARK, GOLD};
use super::halls::ALL;
use super::kid::beam;
use crate::museum_night::{ARRIVING, HALL_NAMES, HALLS, NAMES, Phase, WIDTH, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::raised;

/// Words that explain others.
const FAINT: Color = hex(0xc8a8f0);

/// The eaves of the doll's house, which everything else is written on.
fn roof(ink: &mut Ink, tile: Color) {
    ink.hard = true;
    for k in 0..33 {
        let x = -20.0 + 40.0 * k as f32;
        let paint = if k % 2 == 0 {
            tile
        } else {
            mix(tile, CREAM, 0.16)
        };
        ink.convex(
            &[
                vec2(x, 40.0),
                vec2(x + 40.0, 40.0),
                vec2(x + 40.0, 53.0),
                vec2(x + 20.0, 60.0),
                vec2(x, 53.0),
            ],
            paint,
        );
    }
    ink.hard = false;
    ink.rect(-20.0, -20.0, WIDTH + 40.0, 70.0, hex(0x1c0e44));
    ink.rect(-20.0, 48.0, WIDTH + 40.0, 3.0, GOLD);
}

/// A torch, on or worn out.
fn torch(ink: &mut Ink, at: Vec2, on: bool) {
    let mut b = Brush::small(ink, at, 1.0).turned(0.5);
    let (body, ring, glass) = if on {
        (hex(0xf0384c), GOLD, hex(0xfff4b0))
    } else {
        (hex(0x43306c), hex(0x54407c), hex(0x34245c))
    };
    if on {
        b.mark(
            &[(-6.0, 10.0), (-11.0, 19.0), (11.0, 19.0), (6.0, 10.0)],
            hex(0xe8c860),
        );
    }
    b.block(
        &[(-4.0, -13.0), (-4.0, 3.0), (4.0, 3.0), (4.0, -13.0)],
        body,
    );
    b.block(&[(-4.6, 2.0), (-7.6, 9.0), (7.6, 9.0), (4.6, 2.0)], ring);
    b.mark(&[(-7.0, 8.6), (-6.0, 11.0), (6.0, 11.0), (7.0, 8.6)], glass);
}

pub fn draw(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    let hall = &ALL[world.hall - 1];
    roof(ink, hall.trim);
    for k in 0..world.skill.torches {
        torch(ink, vec2(26.0 + 27.0 * k as f32, 25.0), k < world.torches);
    }
    let small = Style::new(11.0, FAINT).weight(0.19).spread(0.05).lightest();
    let name = Style::new(19.0, CREAM)
        .weight(0.19)
        .spread(0.03)
        .narrow(0.92)
        .lightest();
    let left = 226.0;
    letters.write(
        ink,
        &format!("HALL {} OF {HALLS}", world.hall),
        vec2(left, 7.0),
        &small,
    );
    raised(
        ink,
        letters,
        HALL_NAMES[world.hall - 1],
        vec2(left, 23.0),
        &name,
        DARK,
    );

    let right = WIDTH - 22.0;
    letters.write(ink, "SCORE", vec2(right, 7.0), &small.right());
    letters.write(
        ink,
        &world.score.to_string(),
        vec2(right, 23.0),
        &name.right(),
    );
    let level = usize::from(world.skill.level);
    letters.write(
        ink,
        &format!("SKILL {level}"),
        vec2(1_130.0, 7.0),
        &small.right(),
    );
    letters.write(
        ink,
        NAMES[level - 1],
        vec2(1_130.0, 26.0),
        &Style { size: 14.0, ..name }.right(),
    );

    if let Some(clock) = world.clock {
        let hurry = clock <= 10.0;
        let beat = if hurry {
            1.0 + 0.16 * (time * 9.0).sin().abs()
        } else {
            1.0
        };
        let paint = if hurry { DANGER } else { GOLD };
        let at = vec2(800.0, 24.0);
        ink.circle(at, 17.0 * beat, paint);
        ink.circle(at, 13.0 * beat, CREAM);
        let turn =
            Vec2::from_angle(-std::f32::consts::FRAC_PI_2 - clock / 60.0 * std::f32::consts::TAU);
        ink.line(at, at + turn * 11.0 * beat, 2.6, DARK);
        ink.line(at, at - vec2(0.0, 7.0), 2.6, DARK);
        let seconds = clock.ceil() as u32;
        let style = Style::new(23.0 * beat, if hurry { hex(0xff8890) } else { CREAM })
            .weight(0.2)
            .lightest();
        letters.write(
            ink,
            &format!("{}:{:02}", seconds / 60, seconds % 60),
            vec2(826.0, 13.0),
            &style,
        );
    }
}

/// The name of a hall, while its lights come on.
pub fn banner(ink: &mut Ink, letters: &Lettering, world: &World) {
    if world.phase != Phase::Arriving {
        return;
    }
    let age = world.phase_time;
    let shown = ((age / 0.22).min((ARRIVING - age) / 0.22)).clamp(0.0, 1.0);
    let hall = &ALL[world.hall - 1];
    let (y, half) = (296.0, 62.0 * shown);
    ink.rect(-20.0, y - half - 5.0, WIDTH + 40.0, half * 2.0 + 10.0, GOLD);
    ink.rect(
        -20.0,
        y - half,
        WIDTH + 40.0,
        half * 2.0,
        mix(hall.trim, DARK, 0.62),
    );
    if shown < 0.9 {
        return;
    }
    let slide = 26.0 * (1.0 - (age / 0.4).min(1.0)).powi(2);
    let style = |size: f32, colour| {
        Style::new(size, colour)
            .weight(0.2)
            .spread(0.05)
            .light()
            .centred()
    };
    raised(
        ink,
        letters,
        HALL_NAMES[world.hall - 1],
        vec2(640.0 - slide, y - 42.0),
        &style(46.0, CREAM),
        DARK,
    );
    let bones = format!("FIND THE BONES OF {}", world.dinosaur().name);
    letters.write(
        ink,
        &bones,
        vec2(640.0 + slide, y + 22.0),
        &style(19.0, GOLD),
    );
}

/// The rooms are dark at first, and light up one storey after another. It is over before
/// anybody can move.
pub fn lights(ink: &mut Ink, world: &World) {
    if world.phase != Phase::Arriving {
        return;
    }
    for (k, y) in [520.0, 360.0, 200.0, 60.0].into_iter().enumerate() {
        let left = 1.0 - ((world.phase_time - 0.12 * k as f32) / 0.12).clamp(0.0, 1.0);
        let high = if k == 3 { 140.0 } else { 160.0 };
        ink.rect(-20.0, y, WIDTH + 40.0, high, fade(DARK, 0.85 * left));
    }
}

/// Which way the goose will come, while it is still outside.
pub fn warning(ink: &mut Ink, at: Vec2, way: f32, time: f32) {
    let middle = at.y - 15.0;
    let blink = 0.42 + 0.3 * (time * 12.0).sin();
    for k in 0..16 {
        let x = (80.0 * k as f32 + time * 420.0 * way).rem_euclid(WIDTH);
        let tip = vec2(x + 9.0 * way, middle);
        let arrow = [
            tip + vec2(-15.0 * way, -11.0),
            tip + vec2(-6.0 * way, -11.0),
            tip + vec2(9.0 * way, 0.0),
            tip + vec2(-6.0 * way, 11.0),
            tip + vec2(-15.0 * way, 11.0),
            tip,
        ];
        super::brush::fill(ink, &arrow, fade(DANGER, blink));
    }
}

/// The light of the player's own torch.
pub fn head_torch(ink: &mut Ink, feet: Vec2, tall: f32, facing: f32) {
    beam(ink, feet, tall, facing, tall * 2.7);
}
