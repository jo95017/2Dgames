//! The language that the snail is told things in, and what a programme in it comes to.
//!
//! `F5` is five steps forward and `F` is one. `R45` and `L45` are turns, and `R` and `L` are
//! turns of 90 degrees. `4(F5R)` does what is in the brackets four times.

use std::ops::Range;

use super::order::Order;
use super::skill::{LONG, Skill, TIMES};

/// A quarter turn, which needs no number.
const QUARTER: u16 = 90;

/// A letter with its number, a bracket with its number, or a number that belongs to nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Where it is in the programme.
    pub at: Range<usize>,
    pub order: Result<Order, Why>,
}

/// Why a programme cannot be played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// Forward is from 1 to 9 steps.
    Length,
    /// The snail does not turn like that at this skill.
    Turn,
    /// Brackets are done from 2 to 36 times.
    Times,
    /// A bracket with no number of times before it.
    NoTimes,
    /// A number with no letter before it, and no bracket after it.
    Alone,
    /// A bracket that is never closed.
    Open,
    /// One that closes nothing.
    Close,
    /// More brackets inside brackets than this skill has.
    Deep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub at: Range<usize>,
    pub why: Why,
}

/// Whether a key takes up a space. Numbers are free.
pub fn counts(key: char) -> bool {
    matches!(key, 'F' | 'L' | 'R' | '(' | ')')
}

fn number(digits: &str) -> Option<u16> {
    (!digits.starts_with('0'))
        .then(|| digits.parse().ok())
        .flatten()
}

fn times(digits: &str) -> Option<u8> {
    let times = u8::try_from(number(digits)?).ok()?;
    (2..=TIMES).contains(&times).then_some(times)
}

fn letter(letter: char, digits: &str, skill: &Skill) -> Result<Order, Why> {
    if letter == 'F' {
        let long = match digits {
            "" => Some(1),
            _ => number(digits).and_then(|long| u8::try_from(long).ok()),
        };
        return long
            .filter(|long| (1..=LONG).contains(long))
            .map(Order::Forward)
            .ok_or(Why::Length);
    }
    let angle = match digits {
        "" => Some(QUARTER),
        _ => number(digits),
    };
    let angle = angle
        .filter(|&angle| skill.allows_turn(angle))
        .ok_or(Why::Turn)?;
    Ok(if letter == 'L' {
        Order::Left(angle)
    } else {
        Order::Right(angle)
    })
}

/// How many of the digits between a letter and a bracket are the letter's. The others are how
/// many times the bracket is done: `R454(` is a turn of 45 and then four times. Turns that are
/// on the dial are the likeliest, and then the longest.
fn share(name: char, digits: &str, skill: &Skill) -> usize {
    let fits = |&own: &usize| {
        times(&digits[own..]).is_some() && letter(name, &digits[..own], skill).is_ok()
    };
    let on_dial = |own: &usize| {
        let angle = number(&digits[..*own]).unwrap_or(QUARTER);
        name == 'F' || skill.turns.contains(&angle)
    };
    let ways = || (0..digits.len()).rev().filter(fits);
    ways()
        .find(on_dial)
        .or_else(|| ways().next())
        // None of them works. The last digit at least is the bracket's.
        .unwrap_or(digits.len().saturating_sub(1))
}

/// The words of a programme, whether or not they make sense together.
pub fn words(code: &str, skill: &Skill) -> Vec<Word> {
    let digits_from = |from: usize| {
        let rest = &code[from..];
        from + rest
            .find(|key: char| !key.is_ascii_digit())
            .unwrap_or(rest.len())
    };
    let mut words = Vec::new();
    let mut at = 0;
    while let Some(key) = code[at..].chars().next() {
        let from = at;
        let order = match key {
            'F' | 'L' | 'R' => {
                at += 1;
                let end = digits_from(at);
                let digits = &code[at..end];
                let own = if code[end..].starts_with('(') {
                    share(key, digits, skill)
                } else {
                    digits.len()
                };
                at += own;
                letter(key, &digits[..own], skill)
            }
            ')' => {
                at += 1;
                Ok(Order::End)
            }
            _ => {
                let end = digits_from(at);
                let digits = &code[at..end];
                let bracket = code[end..].starts_with('(');
                // Whatever else is here is passed over, so that this always comes to an end.
                at = (end + usize::from(bracket)).max(from + key.len_utf8());
                if !bracket {
                    Err(Why::Alone)
                } else if digits.is_empty() {
                    Err(Why::NoTimes)
                } else {
                    times(digits).map(Order::Repeat).ok_or(Why::Times)
                }
            }
        };
        words.push(Word {
            at: from..at,
            order,
        });
    }
    words
}

/// The orders in a programme, one for each of its words, or the first thing wrong with it.
pub fn read(code: &str, skill: &Skill) -> Result<Vec<Order>, Fault> {
    let words = words(code, skill);
    let mut open = Vec::new();
    for word in &words {
        let fault = |why| Fault {
            at: word.at.clone(),
            why,
        };
        match word.order {
            Err(why) => return Err(fault(why)),
            Ok(Order::Repeat(_)) => {
                open.push(word.at.clone());
                if open.len() > skill.nesting {
                    return Err(fault(Why::Deep));
                }
            }
            Ok(Order::End) => {
                open.pop().ok_or_else(|| fault(Why::Close))?;
            }
            Ok(_) => {}
        }
    }
    if let Some(at) = open.pop() {
        return Err(Fault { at, why: Why::Open });
    }
    Ok(words
        .into_iter()
        .filter_map(|word| word.order.ok())
        .collect())
}

/// Orders as a programme, as short as it can be.
pub fn write(list: &[Order]) -> String {
    let turn = |letter: char, angle: u16| match angle {
        QUARTER => letter.to_string(),
        _ => format!("{letter}{angle}"),
    };
    list.iter()
        .map(|&order| match order {
            Order::Forward(long) => format!("F{long}"),
            Order::Left(angle) => turn('L', angle),
            Order::Right(angle) => turn('R', angle),
            Order::Repeat(times) => format!("{times}("),
            Order::End => ")".to_owned(),
        })
        .collect()
}
