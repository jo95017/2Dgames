//! Beside the board: the goals, the moves left, hearts, score and crown.

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::Color;

use super::board::{self, CELL, CORNER, block, middle};
use super::crown;
use super::effects::Effects;
use super::gems::{self, Gems, Pose};
use super::palette::{GOLD, GOLD_DARK, GOLD_DEEP, GOLD_PALE, IVORY, NIGHT, WHITE};
use super::words::edged;
use crate::gem_drop::board::{Colour, SIDE};
use crate::gem_drop::levels::{Goal, LEVELS, Target};
use crate::gem_drop::{Phase, World};
use crate::shared::ink::{Ink, fade, hex, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::random::smoothstep;

const PLATE_TOP: Color = hex(0x33245c);
const PLATE_FOOT: Color = hex(0x1c1238);
const LEFT: f32 = 28.0;
const RIGHT: f32 = 988.0;
const WIDE: f32 = 264.0;

const GOALS: f32 = 156.0;
const PITCH: f32 = 96.0;

/// Moves left at which the number starts to beat.
const FEW: u32 = 3;

/// Where a goal's picture is.
pub fn goal_at(i: usize) -> Vec2 {
    vec2(LEFT + 58.0, GOALS + 46.0 + PITCH * i as f32)
}

/// A dark plate in a gold frame.
pub fn plate(ink: &mut Ink, corner: Vec2, size: Vec2) {
    block(ink, corner - 5.0, size + 10.0, 14.0, GOLD, GOLD_DEEP);
    block(ink, corner - 1.5, size + 3.0, 11.0, NIGHT, NIGHT);
    block(ink, corner, size, 10.0, PLATE_TOP, PLATE_FOOT);
}

pub fn draw(
    ink: &mut Ink,
    letters: &Lettering,
    gems: &Gems,
    world: &World,
    effects: &Effects,
    time: f32,
) {
    draw_goals(ink, letters, gems, world, effects, time);
    draw_moves(ink, letters, world, time);
    draw_state(ink, letters, gems, world, time);
}

fn draw_goals(
    ink: &mut Ink,
    letters: &Lettering,
    gems: &Gems,
    world: &World,
    effects: &Effects,
    time: f32,
) {
    let tall = GOALS - 48.0 + PITCH * world.goals.len() as f32;
    plate(ink, vec2(LEFT, 48.0), vec2(WIDE, tall));
    draw_need(ink, gems, world, 48.0 + tall + 18.0);
    let centre = LEFT + WIDE / 2.0;
    let heading = Style::new(25.0, GOLD_PALE)
        .weight(0.19)
        .spread(0.06)
        .centred();
    let text = format!("LEVEL {}", world.level + 1);
    letters.write(ink, &text, vec2(centre, 66.0), &heading);
    let name = LEVELS[world.level].name;
    let small = Style::new(13.0, IVORY).weight(0.18).spread(0.08).centred();
    letters.write(ink, name, vec2(centre, 106.0), &small);
    ink.rect(LEFT + 24.0, 134.0, WIDE - 48.0, 2.0, GOLD_DARK);

    for (i, goal) in world.goals.iter().enumerate() {
        let lit = effects.lit.get(i).copied().unwrap_or(0.0);
        let at = goal_at(i);
        picture(ink, gems, goal.target, at, 30.0 * (1.0 + 0.18 * lit), time);

        let done = 1.0 - goal.left as f32 / goal.total.max(1) as f32;
        let bar = vec2(LEFT + 112.0, at.y + 22.0);
        ink.rect(bar.x, bar.y, 124.0, 9.0, NIGHT);
        ink.rect(
            bar.x + 1.5,
            bar.y + 1.5,
            121.0 * done,
            6.0,
            mix(GOLD, WHITE, lit * 0.7),
        );
        if goal.left == 0 {
            tick(ink, vec2(bar.x + 34.0, at.y - 4.0), 24.0);
        } else {
            let style = Style::new(38.0 + 5.0 * lit, mix(IVORY, WHITE, lit)).weight(0.17);
            letters.write(
                ink,
                &goal.left.to_string(),
                vec2(bar.x, at.y - 26.0),
                &style,
            );
        }
    }
}

/// How many gems must line up, as a row of them.
fn draw_need(ink: &mut Ink, gems: &Gems, world: &World, top: f32) {
    let need = world.skill.need;
    let wide = 40.0 * need as f32 + 24.0;
    let left = LEFT + (WIDE - wide) / 2.0;
    plate(ink, vec2(left, top), vec2(wide, 48.0));
    for i in 0..need {
        let at = vec2(left + 32.0 + 40.0 * i as f32, top + 24.0);
        gems.gem(ink, Colour::Emerald, &Pose::new(at, 14.0), i as f32);
    }
}

/// What a goal asks for.
pub fn picture(ink: &mut Ink, gems: &Gems, target: Target, at: Vec2, size: f32, time: f32) {
    match target {
        Target::Gems(colour) => gems.gem(ink, colour, &Pose::new(at, size), time),
        Target::Ice => board::draw_ice(ink, at, size * 1.9, 1),
        Target::Keys => gems::key(ink, &Pose::new(at, size * 1.1), time),
    }
}

fn tick(ink: &mut Ink, at: Vec2, size: f32) {
    let points = [
        at + vec2(-0.8, 0.0) * size,
        at + vec2(-0.2, 0.6) * size,
        at + vec2(0.9, -0.7) * size,
    ];
    ink.stroke(&points, size * 0.52, NIGHT, false);
    ink.stroke(&points, size * 0.3, hex(0x6ff0a0), false);
}

fn draw_moves(ink: &mut Ink, letters: &Lettering, world: &World, time: f32) {
    plate(ink, vec2(RIGHT, 48.0), vec2(WIDE, 146.0));
    let centre = RIGHT + WIDE / 2.0;
    let small = Style::new(17.0, GOLD_PALE)
        .weight(0.19)
        .spread(0.14)
        .centred();
    letters.write(ink, "MOVES", vec2(centre, 64.0), &small);

    let few = world.moves <= FEW && world.phase == Phase::Ready;
    let beat = if few {
        (time * 6.0).sin().max(0.0)
    } else {
        0.0
    };
    let colour = if few {
        mix(hex(0xff8a7a), WHITE, beat)
    } else {
        WHITE
    };
    let size = 74.0 + 6.0 * beat;
    let style = Style::new(size, colour).weight(0.16).centred();
    let at = vec2(centre, 136.0 - size / 2.0);
    letters.write(ink, &world.moves.to_string(), at, &style);

    // Two arrows that pass each other: what a move is.
    for way in [-1.0, 1.0] {
        let at = vec2(centre + way * 98.0, 136.0);
        let along = vec2(16.0 * way, 0.0);
        ink.line(at - along, at + along * 0.5, 6.0, GOLD);
        let back = at + along * 0.4;
        ink.convex(
            &[
                at + along * 1.3,
                back + vec2(0.0, 11.0),
                back - vec2(0.0, 11.0),
            ],
            GOLD,
        );
    }
}

fn draw_state(ink: &mut Ink, letters: &Lettering, gems: &Gems, world: &World, time: f32) {
    plate(ink, vec2(RIGHT, 216.0), vec2(WIDE, 316.0));
    let centre = RIGHT + WIDE / 2.0;

    let count = world.skill.hearts;
    for i in 0..count {
        let x = centre + (i as f32 - (count as f32 - 1.0) / 2.0) * 44.0;
        gems.heart(ink, vec2(x, 250.0), 15.0, i < world.hearts);
    }

    let small = Style::new(13.0, GOLD_PALE)
        .weight(0.19)
        .spread(0.14)
        .centred();
    letters.write(ink, "SCORE", vec2(centre, 286.0), &small);
    let style = Style::new(32.0, WHITE).weight(0.17).centred();
    letters.write(ink, &world.score.to_string(), vec2(centre, 310.0), &style);

    // The crown takes the room that the tempo leaves.
    let mut middle = 458.0;
    if world.skill.tempo.is_some() {
        middle = 476.0;
        let bar = vec2(RIGHT + 24.0, 368.0);
        let hot = mix(GOLD, hex(0xff5a4a), (world.streak as f32 - 1.0) / 3.0);
        ink.rect(bar.x, bar.y, 150.0, 14.0, NIGHT);
        ink.rect(bar.x + 2.0, bar.y + 2.0, 146.0 * world.tempo, 10.0, hot);
        let times = Style::new(25.0, hot).weight(0.2).right();
        let text = format!("X{}", world.streak);
        letters.write(ink, &text, vec2(RIGHT + WIDE - 22.0, 362.0), &times);
    }
    let won =
        world.level + usize::from(matches!(world.phase, Phase::LevelWon { .. }) || world.is_won());
    crown::draw(ink, gems, vec2(centre, middle), 60.0, won, time);
}

/// Words and pictures over the board, at the start and end of a level.
pub fn draw_banner(
    ink: &mut Ink,
    letters: &Lettering,
    gems: &Gems,
    world: &World,
    opened: f32,
    time: f32,
) {
    match world.phase {
        Phase::Shuffling { .. } => {
            let rise = ribbon(ink, 1.0, 40.0);
            words(
                ink,
                letters,
                "MIXING THE GEMS",
                vec2(middle().x, rise - 13.0),
                26.0,
                IVORY,
            );
        }
        Phase::Sparing { age } => {
            let show = smoothstep(0.0, 0.2, age);
            words(
                ink,
                letters,
                "ALL DONE!",
                middle() - vec2(0.0, 40.0),
                64.0 * show,
                GOLD_PALE,
            );
        }
        Phase::LevelWon { age } => {
            let show = smoothstep(0.0, 0.25, age);
            let y = ribbon(ink, show, 118.0);
            if show < 1.0 {
                return;
            }
            let at = vec2(middle().x, y);
            words(
                ink,
                letters,
                "A JEWEL FOR THE CROWN",
                at + vec2(0.0, 58.0),
                24.0,
                IVORY,
            );
            let grow = 1.0 + 0.8 * (1.0 - smoothstep(0.2, 0.6, age));
            rays(ink, at - vec2(0.0, 26.0), 96.0, time);
            let pose = Pose::new(at - vec2(0.0, 26.0), 62.0 * grow);
            gems.gem(ink, crown::jewel(world.level), &pose, time);
        }
        Phase::OutOfMoves { age } => {
            let y = ribbon(ink, smoothstep(0.0, 0.25, age), 96.0);
            if age < 0.25 {
                return;
            }
            let at = vec2(middle().x, y);
            words(
                ink,
                letters,
                "OUT OF MOVES",
                at - vec2(0.0, 68.0),
                36.0,
                IVORY,
            );
            words(
                ink,
                letters,
                "TRY AGAIN!",
                at + vec2(0.0, 40.0),
                26.0,
                GOLD_PALE,
            );
            // The heart that was used, beside those still left.
            let count = world.hearts + 1;
            for i in 0..count {
                let x = at.x + (i as f32 - (count as f32 - 1.0) / 2.0) * 50.0;
                let last = i == world.hearts;
                let size = if last {
                    18.0 * (1.0 - smoothstep(0.7, 1.2, age))
                } else {
                    18.0
                };
                gems.heart(ink, vec2(x, at.y + 4.0), size, true);
            }
        }
        _ => draw_opening(ink, letters, gems, world, opened, time),
    }
}

/// The goals, large, while the first gems pour in.
fn draw_opening(
    ink: &mut Ink,
    letters: &Lettering,
    gems: &Gems,
    world: &World,
    opened: f32,
    time: f32,
) {
    const STAY: f32 = 1.9;
    if opened > STAY || !matches!(world.phase, Phase::Falling | Phase::Ready) {
        return;
    }
    let show = smoothstep(0.0, 0.2, opened) * smoothstep(STAY, STAY - 0.25, opened);
    let y = ribbon(ink, show, 100.0);
    if show < 1.0 {
        return;
    }
    let text = format!("LINE UP {}", world.skill.need);
    words(
        ink,
        letters,
        &text,
        vec2(middle().x, y - 78.0),
        34.0,
        GOLD_PALE,
    );
    let count = world.goals.len() as f32;
    for (i, Goal { target, total, .. }) in world.goals.iter().enumerate() {
        let x = middle().x + (i as f32 - (count - 1.0) / 2.0) * 132.0;
        picture(ink, gems, *target, vec2(x, y + 8.0), 36.0, time);
        words(
            ink,
            letters,
            &total.to_string(),
            vec2(x, y + 54.0),
            26.0,
            IVORY,
        );
    }
}

/// A band across the board, `show` of the way open. Returns its middle.
fn ribbon(ink: &mut Ink, show: f32, half: f32) -> f32 {
    let (at, half) = (middle(), half * show);
    let wide = CELL * SIDE as f32;
    let corner = vec2(CORNER.x, at.y - half);
    block(
        ink,
        corner - vec2(12.0, 4.0),
        vec2(wide + 24.0, half * 2.0 + 8.0),
        4.0,
        GOLD,
        GOLD_DARK,
    );
    block(
        ink,
        corner - vec2(12.0, 0.0),
        vec2(wide + 24.0, half * 2.0),
        2.0,
        PLATE_TOP,
        PLATE_FOOT,
    );
    at.y
}

fn words(ink: &mut Ink, letters: &Lettering, text: &str, at: Vec2, size: f32, colour: Color) {
    if size < 1.0 {
        return;
    }
    let style = Style::new(size, colour).weight(0.19).spread(0.05).centred();
    edged(ink, letters, text, at, &style);
}

/// Light turning behind something precious.
pub fn rays(ink: &mut Ink, at: Vec2, reach: f32, time: f32) {
    for i in 0..10 {
        let turn = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 10.0 + time * 0.25);
        let side = turn.perp() * reach * 0.16;
        let far = at + turn * reach;
        ink.ribbon(&[at, far], |k| {
            let wide = if k == 0 { 2.0 } else { side.length() * 2.0 };
            (wide, fade(GOLD_PALE, if k == 0 { 0.55 } else { 0.0 }))
        });
    }
}
