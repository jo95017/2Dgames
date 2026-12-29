//! The children on the playground, with the signs that say who is who.

use std::f32::consts::TAU;

use macroquad::math::{Vec2, vec2};
use macroquad::prelude::WHITE;

use super::child::{self, Mood, Pose};
use super::palette::{BOARD_DEEP, IT, IT_DEEP, LINE, Look, SAFE, Weather, YOU};
use super::{place, star};
use crate::playground_tag::names::Names;
use crate::playground_tag::world::Outcome;
use crate::playground_tag::{CHILDREN, PLAYER, Phase, World};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::stage::WIDTH;

/// Feet are a little below the middle of a square.
const FEET: f32 = 13.0;

/// Steps at which a child looks frightened of whoever is it.
const NEAR: u8 = 5;

/// Where a child's feet are in the picture.
pub fn feet(world: &World, who: usize) -> Vec2 {
    place(world.children[who].at()) + vec2(0.0, FEET)
}

fn mood(world: &World, who: usize) -> Mood {
    let child = &world.children[who];
    match world.phase {
        Phase::Rest(Outcome::Caught | Outcome::OutOfStars) if who == PLAYER => return Mood::Sad,
        Phase::Rest(_) | Phase::Finished => return Mood::Cheering,
        Phase::Ready => return Mood::Happy,
        Phase::Playing => {}
    }
    if who == world.it {
        return if world.counting().is_some() {
            Mood::Counting
        } else if child.mind.puffed > 0.0 {
            Mood::Puffed
        } else {
            Mood::Eager
        };
    }
    let near = world.maze.steps(world.children[world.it].cell, child.cell) <= NEAR;
    if child.mind.puffed > 0.0 {
        Mood::Puffed
    } else if child.mind.dream > 0.0 {
        Mood::Dreamy
    } else if near && child.safe <= 0.0 {
        Mood::Scared
    } else {
        Mood::Happy
    }
}

/// Draws the rings on the ground, and then the children, farthest first.
pub fn draw(ink: &mut Ink, world: &World, look: &Look, strides: &[f32; CHILDREN], time: f32) {
    rings(ink, world, time);

    let mut order: [usize; CHILDREN] = std::array::from_fn(|who| who);
    order.sort_by(|&a, &b| {
        let height = |who: usize| world.children[who].at().y;
        height(a).total_cmp(&height(b))
    });
    for who in order {
        let child = &world.children[who];
        let mut pose = Pose {
            winter: look.weather == Weather::Snow,
            ..Pose::new(child.facing, mood(world, who), time)
        };
        let counting = who == world.it && world.counting().is_some();
        if pose.mood == Mood::Counting || matches!(world.phase, Phase::Rest(_)) {
            pose.facing = crate::playground_tag::maze::Dir::Down;
        }
        if child.heading.is_some() && world.phase == Phase::Playing && !counting {
            pose = pose.running(strides[who]);
        }
        let at = feet(world, who);
        child::draw(ink, who, &pose, at, 1.0);

        if pose.mood == Mood::Puffed {
            for sign in [-1.0_f32, 1.0] {
                let t = (time * 1.6 + sign * 0.25).fract();
                let drop = at + vec2(sign * (13.0 + 9.0 * t), -44.0 - 14.0 * t + 26.0 * t * t);
                ink.ellipse(drop, vec2(4.2, 5.2), LINE);
                ink.ellipse(drop, vec2(2.6, 3.6), SAFE);
            }
        }
        if child.safe > 0.0 && world.phase == Phase::Playing {
            bubble(ink, at - vec2(0.0, 24.0), child.safe, time);
        }
    }
}

/// Red under whoever is it, and yellow under the player.
fn rings(ink: &mut Ink, world: &World, time: f32) {
    let oval = |ink: &mut Ink, at: Vec2, radius: f32, width: f32, share: f32, colour| {
        let count = (36.0 * share).round() as usize;
        let points: Vec<Vec2> = (0..count + usize::from(share < 1.0))
            .map(|i| {
                let turn = Vec2::from_angle(i as f32 / 36.0 * TAU - TAU / 4.0);
                at + turn * vec2(radius, radius * 0.62)
            })
            .collect();
        ink.stroke(&points, width, colour, share >= 1.0);
    };

    let at = feet(world, world.it) - vec2(0.0, 3.0);
    let beat = 0.5 + 0.5 * (time * 7.0).sin();
    for (size, strength) in [(40.0, 0.16), (31.0, 0.26)] {
        let radii = vec2(size, size * 0.66) * (1.0 + 0.08 * beat);
        ink.ellipse(at, radii, fade(IT, strength));
    }
    oval(ink, at, 27.0 + 3.0 * beat, 8.0, 1.0, IT_DEEP);
    oval(ink, at, 27.0 + 3.0 * beat, 4.5, 1.0, IT);

    let at = feet(world, PLAYER) - vec2(0.0, 3.0);
    let radius = if world.it == PLAYER { 19.0 } else { 23.0 };
    oval(ink, at, radius, 7.0, 1.0, LINE);
    oval(ink, at, radius, 4.0, 1.0, YOU);
}

/// Round somebody who cannot be tagged.
fn bubble(ink: &mut Ink, at: Vec2, left: f32, time: f32) {
    // It wobbles, and pops when it is done.
    if left < 0.6 && (left * 10.0).fract() < 0.4 {
        return;
    }
    let size = 31.0 + (time * 5.0).sin();
    ink.circle(at, size, fade(SAFE, 0.28));
    ink.ring(at, size, 2.8, fade(WHITE, 0.95));
    let shine: Vec<Vec2> = (0..5)
        .map(|i| at + Vec2::from_angle(3.5 + i as f32 * 0.2) * (size - 7.0))
        .collect();
    ink.stroke(&shine, 3.0, WHITE, false);
}

/// Names under the feet, and the signs over the heads. Drawn over everything else.
pub fn signs(ink: &mut Ink, letters: &Lettering, world: &World, names: &Names, time: f32) {
    let mut taken: Vec<(Vec2, f32)> = Vec::new();
    // Whoever is it, and then the player, get the best places.
    let mut order: [usize; CHILDREN] = std::array::from_fn(|who| who);
    order.sort_by_key(|&who| (who != world.it, who));

    for who in order {
        let style = Style::new(12.5, WHITE).weight(0.2).spread(0.05).centred();
        let half = letters.width(names.of(who), &style) / 2.0 + 7.0;
        let under = feet(world, who) + vec2(0.0, 6.0);
        let mut at = vec2(under.x.clamp(half + 4.0, WIDTH - half - 4.0), under.y);
        while let Some(&(other, _)) = taken
            .iter()
            .find(|(t, h)| (t.y - at.y).abs() < 19.0 && (t.x - at.x).abs() < h + half)
        {
            at.y = other.y + 19.5;
        }
        taken.push((at, half));

        let (paper, words) = if who == world.it {
            (IT, WHITE)
        } else if who == PLAYER {
            (YOU, LINE)
        } else {
            (BOARD_DEEP, WHITE)
        };
        plate(ink, at, half, paper);
        let style = Style {
            colour: words,
            ..style
        };
        letters.write(ink, names.of(who), at + vec2(0.0, 3.0), &style);
    }

    if world.phase == Phase::Finished {
        return;
    }
    let bounce = (time * 6.0).sin().abs() * 4.0;
    let over = |who: usize| feet(world, who) - vec2(0.0, 58.0 + bounce);
    if world.it != PLAYER {
        arrow(ink, over(PLAYER));
    }
    dreams(ink, world, time);
    it_sign(ink, letters, world, over(world.it));
}

fn plate(ink: &mut Ink, at: Vec2, half: f32, paper: macroquad::prelude::Color) {
    let shape = |grow: f32| {
        [
            at + vec2(-half - grow + 3.0, -grow),
            at + vec2(half + grow - 3.0, -grow),
            at + vec2(half + grow, 9.0),
            at + vec2(half + grow - 3.0, 18.5 + grow),
            at + vec2(-half - grow + 3.0, 18.5 + grow),
            at + vec2(-half - grow, 9.0),
        ]
    };
    ink.convex(&shape(2.0), LINE);
    ink.convex(&shape(0.0), paper);
}

fn arrow(ink: &mut Ink, tip: Vec2) {
    let shape = |grow: f32| {
        [
            tip + vec2(0.0, 7.0 + grow * 1.5),
            tip + vec2(-10.0 - grow * 1.5, -7.0 - grow),
            tip + vec2(10.0 + grow * 1.5, -7.0 - grow),
        ]
    };
    ink.convex(&shape(2.2), LINE);
    ink.convex(&shape(0.0), YOU);
}

/// The burst over whoever is it: the word, or the number they have counted to.
fn it_sign(ink: &mut Ink, letters: &Lettering, world: &World, at: Vec2) {
    let count = world.counting();
    let size = if count.is_some() { 25.0 } else { 21.0 };
    let at = vec2(at.x, (at.y - 15.0).max(super::TOP + 6.0));
    for (grow, colour) in [(3.0, LINE), (0.0, IT)] {
        let points: Vec<Vec2> = (0..20)
            .map(|i| {
                let far = if i % 2 == 0 { size } else { size * 0.76 };
                at + Vec2::from_angle(i as f32 / 20.0 * TAU) * (far + grow)
            })
            .collect();
        // Close enough to round to fill as if it had no hollows.
        ink.convex(&points, colour);
    }
    let (text, tall) = match count {
        Some(number) => (number.to_string(), 25.0),
        None => ("IT".to_owned(), 17.0),
    };
    let style = Style::new(tall, WHITE).weight(0.23).spread(0.06).centred();
    letters.write(ink, &text, at - vec2(0.0, tall / 2.0), &style);
}

/// A thought over anybody who has stopped to dream.
fn dreams(ink: &mut Ink, world: &World, time: f32) {
    for who in 1..CHILDREN {
        let child = &world.children[who];
        if who == world.it || child.mind.dream <= 0.0 || world.phase != Phase::Playing {
            continue;
        }
        let head = feet(world, who) - vec2(-14.0, 50.0);
        let cloud = head + vec2(13.0, -17.0);
        for (grow, colour) in [(2.0, LINE), (0.0, WHITE)] {
            ink.circle(head, 2.6 + grow, colour);
            ink.circle(head + vec2(5.0, -6.0), 3.6 + grow, colour);
            for (x, y, size) in [
                (-9.0, 1.0, 8.0),
                (0.0, -4.0, 10.5),
                (10.0, 1.0, 8.5),
                (1.0, 4.0, 8.0),
            ] {
                ink.circle(cloud + vec2(x, y), size + grow, colour);
            }
        }
        star(ink, cloud, 7.5, time * 1.5, mix(YOU, IT, 0.2));
    }
}
