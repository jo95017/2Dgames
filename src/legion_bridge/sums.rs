//! The sums, drawn at random within what a skill level has learnt.

use crate::shared::random::Random;

/// Things to count: `second` more of them, or `second` of the first taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Count {
    pub first: u32,
    pub second: u32,
    pub takes_away: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sum {
    /// With spaces round every number and sign, and `?` for the number to find.
    pub text: String,
    pub answer: u32,
    pub count: Option<Count>,
}

/// The largest number in any answer.
const MOST: u32 = 200;

impl Sum {
    fn new(text: String, answer: u32) -> Self {
        Self {
            text,
            answer,
            count: None,
        }
    }

    pub fn draw(level: u8, random: &mut Random) -> Self {
        let turn = random.unit();
        match level {
            1 => counted(random),
            2 if turn < 0.5 => plain(random, 20, 2),
            2 => table(random, &[2, 5, 10]),
            3 if turn < 0.5 => plain(random, 100, 11),
            3 => table(random, &[2, 3, 4, 5, 8, 10]),
            4 if turn < 0.45 => table(random, &[3, 4, 6, 7, 8, 9, 11, 12]),
            4 if turn < 0.85 => shared_out(random),
            4 => plain(random, 100, 15),
            _ if turn < 0.4 => one_missing(random),
            _ if turn < 0.75 => two_steps(random),
            _ => two_steps_missing(random),
        }
    }
}

fn pick(random: &mut Random, low: u32, high: u32) -> u32 {
    (random.range(low as f32, high as f32 + 1.0) as u32).clamp(low, high)
}

fn one_of(random: &mut Random, items: &[u32]) -> u32 {
    items[pick(random, 0, items.len() as u32 - 1) as usize]
}

/// Up to ten, with things to count.
fn counted(random: &mut Random) -> Sum {
    let takes_away = random.unit() < 0.45;
    let (first, second) = if takes_away {
        let first = pick(random, 2, 10);
        (first, pick(random, 1, first))
    } else {
        let total = pick(random, 2, 10);
        let first = pick(random, 1, total - 1);
        (first, total - first)
    };
    let (sign, answer) = if takes_away {
        ('-', first - second)
    } else {
        ('+', first + second)
    };
    Sum {
        text: format!("{first} {sign} {second} = ?"),
        answer,
        count: Some(Count {
            first,
            second,
            takes_away,
        }),
    }
}

/// Adding or taking away, with nothing over `most` or under `least`.
fn plain(random: &mut Random, most: u32, least: u32) -> Sum {
    let total = pick(random, least * 2 + 2, most);
    let part = pick(random, least, total - least);
    if random.unit() < 0.5 {
        Sum::new(format!("{part} + {} = ?", total - part), total)
    } else {
        Sum::new(format!("{total} - {part} = ?"), total - part)
    }
}

fn table(random: &mut Random, tables: &[u32]) -> Sum {
    let (a, b) = (pick(random, 2, 12), one_of(random, tables));
    let (a, b) = if random.unit() < 0.5 { (a, b) } else { (b, a) };
    Sum::new(format!("{a} × {b} = ?"), a * b)
}

fn shared_out(random: &mut Random) -> Sum {
    let (a, b) = (pick(random, 2, 12), pick(random, 2, 12));
    Sum::new(format!("{} ÷ {b} = ?", a * b), a)
}

fn one_missing(random: &mut Random) -> Sum {
    let (a, b) = (pick(random, 3, 12), pick(random, 3, 12));
    let total = pick(random, 40, 150);
    let part = pick(random, 12, total - 12);
    match pick(random, 0, 4) {
        0 => Sum::new(format!("{a} × ? = {}", a * b), b),
        1 => Sum::new(format!("? ÷ {a} = {b}"), a * b),
        2 => Sum::new(format!("{} ÷ ? = {b}", a * b), a),
        3 => Sum::new(format!("{part} + ? = {total}"), total - part),
        _ => Sum::new(format!("? - {part} = {}", total - part), total),
    }
}

fn two_steps(random: &mut Random) -> Sum {
    let (a, b) = (pick(random, 3, 12), pick(random, 3, 12));
    let extra = pick(random, 2, 40);
    let product = a * b;
    match pick(random, 0, 2) {
        0 => Sum::new(format!("{a} × {b} + {extra} = ?"), product + extra),
        1 => {
            let extra = extra.min(product - 1);
            Sum::new(format!("{a} × {b} - {extra} = ?"), product - extra)
        }
        _ => Sum::new(format!("{product} ÷ {a} + {extra} = ?"), b + extra),
    }
}

fn two_steps_missing(random: &mut Random) -> Sum {
    let (a, b) = (pick(random, 3, 12), pick(random, 3, 12));
    let product = a * b;
    let extra = pick(random, 2, 30);
    debug_assert!(product + extra <= MOST);
    match pick(random, 0, 2) {
        0 => Sum::new(format!("{a} × ? + {extra} = {}", product + extra), b),
        1 => {
            let extra = extra.min(product - 1);
            Sum::new(format!("{a} × ? - {extra} = {}", product - extra), b)
        }
        _ => Sum::new(format!("{a} × {b} + ? = {}", product + extra), extra),
    }
}
