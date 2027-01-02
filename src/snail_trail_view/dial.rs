//! The dial: a small picture of the turn beside the cursor, from the way that the snail would
//! be facing when he came to it.

use macroquad::math::{Vec2, vec2};

use super::artist::{Plan, from_above};
use super::page::beside;
use super::palette::{CREAM, GOLD, PINE, SOOT};
use super::patio::way;
use super::tokens::{arc, arrow, colour, slice};
use crate::shared::face::Mood;
use crate::shared::ink::{Ink, fade, mix};
use crate::snail_trail::{Order, World, end_of};

const RADIUS: f32 = 38.0;

/// How far a list turns the snail, clockwise. Brackets that are not closed are gone through
/// once.
fn turned(list: &[Order]) -> i32 {
    let (mut at, mut sum) = (0, 0);
    while at < list.len() {
        match list[at] {
            Order::Left(angle) => sum -= i32::from(angle),
            Order::Right(angle) => sum += i32::from(angle),
            Order::Repeat(times) => {
                let end = end_of(list, at);
                if end < list.len() {
                    // Whole turns are left out, or brackets inside brackets would soon be too many.
                    sum += i32::from(times) * (turned(&list[at + 1..end]) % 360);
                    at = end;
                }
            }
            Order::Forward(_) | Order::End => {}
        }
        at += 1;
    }
    sum
}

/// Which way the snail faces before the word at the cursor, and how far that turns him,
/// clockwise, if it is a turn. Where there is none, he has done everything up to the cursor.
fn reading(world: &World) -> (f32, Option<i32>) {
    let words = world.words();
    let index = beside(&words, world.cursor);
    let here = index.and_then(|index| words[index].order.ok());
    let turn = match here {
        Some(Order::Left(angle)) => Some(-i32::from(angle)),
        Some(Order::Right(angle)) => Some(i32::from(angle)),
        _ => None,
    };
    let done = index.map_or(0, |index| index + usize::from(turn.is_none()));
    let before: Vec<Order> = words[..done]
        .iter()
        .filter_map(|word| word.order.ok())
        .collect();
    let facing = i32::from(world.picture.facing) + turned(&before);
    (facing.rem_euclid(360) as f32, turn)
}

pub fn dial(ink: &mut Ink, world: &World, middle: Vec2, time: f32) {
    let (facing, turn) = reading(world);
    ink.circle(middle, RADIUS, GOLD);
    ink.circle(middle, RADIUS - 2.5, CREAM);

    // Straight on.
    let on = way(facing);
    for k in 0..3 {
        let from = 17.0 + 6.0 * k as f32;
        let (a, b) = (middle + on * from, middle + on * (from + 3.5));
        ink.line(a, b, 2.6, mix(PINE, CREAM, 0.3));
    }
    if let Some(turn) = turn {
        let order = if turn < 0 {
            Order::Left(0)
        } else {
            Order::Right(0)
        };
        let paint = mix(colour(order), SOOT, 0.1);
        let sweep = turn as f32;
        slice(ink, middle, 27.0, facing, sweep, fade(paint, 0.35));
        arc(ink, middle, 27.0, facing, sweep, 5.0, paint);
        arrow(ink, middle, middle + way(facing + sweep) * 35.0, 7.0, paint);
    }
    let plan = Plan {
        facing,
        mood: Mood::Keen,
        look: on,
        time,
        rush: 0.0,
    };
    from_above(ink, middle - vec2(0.5, 0.5), 0.22, &plan);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snail_trail::{Edit, Input, Phase};

    #[test]
    fn it_shows_the_turn_beside_the_cursor_and_nothing_else() {
        let mut world = World::at_picture(5, 1, 9);
        while world.phase != Phase::Writing {
            world.step(&Input::default(), 0.1);
        }
        let mut edit = |edit: Edit| {
            world.step(&Input { edit: Some(edit) }, 0.01);
            reading(&world)
        };
        assert_eq!(edit(Edit::Type('R')), (0.0, Some(90)));
        assert_eq!(edit(Edit::Type('3')), (0.0, Some(3)));
        assert_eq!(edit(Edit::Type('0')), (0.0, Some(30)));
        assert_eq!(edit(Edit::Type('F')), (30.0, None));
        assert_eq!(edit(Edit::Type('L')), (30.0, Some(-90)));
        for key in "2(R".chars() {
            edit(Edit::Type(key));
        }
        // Three quarters round: 30 on, and 90 back.
        assert_eq!(edit(Edit::Move(0)), (300.0, Some(90)));
        // Twice what is in the brackets, once they are closed.
        assert_eq!(edit(Edit::Type(')')), (120.0, None));
        // Back beside the first turn.
        assert_eq!(edit(Edit::Pick(2)), (0.0, Some(30)));
        assert_eq!(edit(Edit::Pick(0)), (0.0, None));
    }

    /// How deep brackets go is only looked into when the programme is played.
    #[test]
    fn brackets_far_too_deep_to_play_do_not_upset_it() {
        let code = "36(36(36(36(36(R)))))";
        let mut world = (1..=10)
            .map(|number| World::at_picture(4, 1, number))
            .find(|world| world.spaces() >= 11)
            .unwrap();
        while world.phase != Phase::Writing {
            world.step(&Input::default(), 0.1);
        }
        for key in code.chars() {
            let edit = Some(Edit::Type(key));
            world.step(&Input { edit }, 0.01);
        }
        assert_eq!(world.code, code);
        // So many quarter turns come to whole turns.
        assert_eq!(reading(&world), (0.0, None));
    }
}
