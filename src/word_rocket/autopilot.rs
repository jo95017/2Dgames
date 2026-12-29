//! A steady player who knows the words but not which one was picked.

use super::world::{Mark, Phase, World};
use super::{Input, words};

/// Seconds to look at a new word, and between letters.
const READING: f32 = 2.0;
const THINKING: f32 = 1.3;

pub fn play(world: &World) -> Input {
    let ready = world.since >= READING && world.since_guess >= THINKING;
    if world.phase != Phase::Guessing || !ready {
        return Input::default();
    }

    // The letter that most of the words that still fit would have.
    let fitting: Vec<&str> = words::of(world.skill.level)
        .filter(|word| word.clue == world.clue() && fits(world, word.text))
        .map(|word| word.text)
        .collect();
    let guess = (b'A'..=b'Z')
        .filter(|&letter| world.mark(letter) == Mark::Fresh)
        .max_by_key(|&letter| {
            let having = |text: &&&str| text.contains(char::from(letter));
            fitting.iter().filter(having).count()
        });

    Input {
        guess,
        ..Input::default()
    }
}

/// Whether a word agrees with everything shown so far.
fn fits(world: &World, text: &str) -> bool {
    let shown = world.word().as_bytes();
    text.len() == shown.len()
        && text.bytes().enumerate().all(|(i, letter)| {
            if world.shows(i) {
                letter == shown[i]
            } else {
                world.mark(letter) == Mark::Fresh
            }
        })
}
