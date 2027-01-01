//! The orders, and what a list of them comes to.

/// One line of the list. Turns are in degrees, and lengths in steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    Forward(u8),
    Left(u16),
    Right(u16),
    /// Does everything down to its End this many times.
    Repeat(u8),
    End,
}

/// The most orders the snail does before it is tired out.
pub const LONGEST: usize = 300;

/// The things to do, in turn, with every Repeat written out, and where in the list each is
/// written. No longer than [`LONGEST`].
pub fn spell_out(list: &[Order]) -> Vec<(usize, Order)> {
    let mut out = block(list, 0, list.len());
    out.truncate(LONGEST);
    out
}

fn block(list: &[Order], from: usize, to: usize) -> Vec<(usize, Order)> {
    let mut out = Vec::new();
    let mut at = from;
    while at < to && out.len() < LONGEST {
        match list[at] {
            Order::Repeat(times) => {
                let end = end_of(list, at).min(to);
                let inside = block(list, at + 1, end);
                for _ in 0..times {
                    out.extend(&inside);
                }
                at = end;
            }
            // One with no Repeat before it means nothing.
            Order::End => {}
            order => out.push((at, order)),
        }
        at += 1;
    }
    out
}

/// Where the End of a Repeat is, or the end of the list if it has none.
pub fn end_of(list: &[Order], repeat: usize) -> usize {
    let mut depth = 0;
    for (at, order) in list.iter().enumerate().skip(repeat) {
        match order {
            Order::Repeat(_) => depth += 1,
            Order::End => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at;
        }
    }
    list.len()
}

/// How many Repeats a place in the list is inside.
pub fn depth(list: &[Order], at: usize) -> usize {
    let count =
        |wanted: fn(&Order) -> bool| list[..at].iter().filter(|order| wanted(order)).count();
    let begun = count(|order| matches!(order, Order::Repeat(_)));
    begun.saturating_sub(count(|order| *order == Order::End))
}
