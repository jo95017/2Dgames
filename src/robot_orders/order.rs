//! The orders, and what a list of them comes to.

/// One line of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    Up,
    Down,
    Left,
    Right,
    Forward,
    TurnLeft,
    TurnRight,
    /// Does everything down to its End this many times.
    Repeat(u8),
    End,
    /// Does the second list.
    Call,
}

/// The list that is followed, and the one it can call.
pub type Lists = [Vec<Order>; 2];

/// Which list an order is in, and where.
pub type Place = (usize, usize);

/// The most orders the robot does before it is tired out.
pub const LONGEST: usize = 300;

/// The things to do, in turn, with every Repeat and Call written out, and where each is
/// written. No longer than one more than [`LONGEST`].
pub fn spell_out(lists: &Lists) -> Vec<(Place, Order)> {
    let second = block(lists, 1, 0, lists[1].len(), &[]);
    block(lists, 0, 0, lists[0].len(), &second)
}

/// The orders of one list from `from` up to `to`. A list calls `called`.
fn block(
    lists: &Lists,
    which: usize,
    from: usize,
    to: usize,
    called: &[(Place, Order)],
) -> Vec<(Place, Order)> {
    let list = &lists[which];
    let mut out = Vec::new();
    let mut at = from;
    while at < to && out.len() <= LONGEST {
        match list[at] {
            Order::Repeat(times) => {
                let end = end_of(list, at).min(to);
                let inside = block(lists, which, at + 1, end, called);
                for _ in 0..times {
                    out.extend(&inside);
                }
                at = end;
            }
            Order::Call => out.extend(called),
            // One with no Repeat before it means nothing.
            Order::End => {}
            order => out.push(((which, at), order)),
        }
        at += 1;
    }
    out.truncate(LONGEST + 1);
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
