//! How the barbarians choose a move: they look a few moves ahead, less far and less carefully
//! at the lower skills.

use super::board::{Board, Kind, Move, Side, Square, file, row};
use crate::shared::random::Random;

/// How one strength plays.
struct Strength {
    /// How often a move is made without thinking.
    careless: f32,
    /// Moves looked ahead.
    depth: u32,
    /// Whether exchanges are followed to their end.
    follows: bool,
    /// How much the judgement of a move may be out, in hundredths of a pawn.
    blur: f32,
}

const STRENGTHS: [Strength; 5] = [
    Strength {
        careless: 0.5,
        depth: 1,
        follows: false,
        blur: 150.0,
    },
    Strength {
        careless: 0.18,
        depth: 2,
        follows: false,
        blur: 80.0,
    },
    Strength {
        careless: 0.0,
        depth: 2,
        follows: true,
        blur: 45.0,
    },
    Strength {
        careless: 0.0,
        depth: 3,
        follows: true,
        blur: 15.0,
    },
    Strength {
        careless: 0.0,
        depth: 5,
        follows: true,
        blur: 3.0,
    },
];

/// Positions looked at before the search gives up going deeper. It keeps a Raspberry Pi within
/// the time that the barbarians have.
const MOST: u32 = 120_000;

const MATE: i32 = 100_000;

/// A move for whoever's turn it is, by a player of strength 1 to 5. `past` is every position so
/// far, with this one last. There must be a move to make.
pub fn choose(board: &Board, past: &[Board], level: u8, seed: u64) -> Move {
    let strength = &STRENGTHS[usize::from(level.clamp(1, 5) - 1)];
    let mut random = Random::new(seed ^ 0xc4e5);
    let moves = board.legal_moves();
    if random.unit() < strength.careless {
        return moves[(random.unit() * moves.len() as f32) as usize];
    }

    let mut search = Search {
        looked: 0,
        follows: strength.follows,
    };
    // Each way is judged with the same mistake at every depth. One that there is no time to
    // look at stays below every other.
    let mut choices: Vec<(Move, Board, i32, i32)> = moves
        .iter()
        .map(|&next| {
            let blur = random.spread(strength.blur) as i32;
            (next, board.after(next), blur, -MATE * 4)
        })
        .collect();
    for depth in 1..=strength.depth {
        let mut best = -MATE * 2;
        let mut scores = Vec::with_capacity(choices.len());
        for (_, after, blur, _) in &choices {
            let times = past
                .iter()
                .filter(|old| old.is_same_position(after))
                .count();
            let score = if times >= 2 {
                0
            } else {
                // Anything that could still be the best with its blur is looked into.
                let floor = best.saturating_sub(blur.abs() + strength.blur as i32 + 1);
                -search.best(after, depth - 1, -MATE * 2, -floor, 1)
            };
            best = best.max(score);
            scores.push(score + blur);
            if search.is_spent() {
                break;
            }
        }
        if search.is_spent() && depth > 1 {
            break;
        }
        for (choice, score) in choices.iter_mut().zip(scores) {
            choice.3 = score;
        }
        // The best first, so that the next time round is quicker.
        choices.sort_by_key(|choice| -choice.3);
        if choices[0].3 > MATE / 2 {
            break;
        }
    }
    choices[0].0
}

/// Where a move would lose at least `least`, in hundredths of a pawn, when another would not.
/// That is the square where the loss begins, or the king's if it would be mate. None if the
/// move is no worse than it need be. Only what can be taken at once counts.
pub fn blunder(board: &Board, next: Move, least: i32) -> Option<Square> {
    let (mine, at) = after_best_reply(board, next);
    let at = at?;
    if material(board) - mine < least {
        return None;
    }
    let moves = board.legal_moves();
    let is_better = |&other: &Move| after_best_reply(board, other).0 - mine >= least;
    moves.iter().any(is_better).then_some(at)
}

/// What a move comes to for the side that makes it, once the other side has taken what it
/// best can, and where that is.
fn after_best_reply(board: &Board, next: Move) -> (i32, Option<Square>) {
    let after = board.after(next);
    let (mut worst, mut at) = (-material(&after), None);
    for reply in after.legal_moves() {
        let then = after.after(reply);
        let mates = then.is_in_check(board.turn) && then.legal_moves().is_empty();
        let (score, place) = if mates {
            (-MATE, board.king(board.turn).unwrap_or(reply.to))
        } else if after.taken_by(reply).is_some() || reply.promote.is_some() {
            (exchange(&then, reply.to), reply.to)
        } else {
            continue;
        };
        if score < worst {
            (worst, at) = (score, Some(place));
        }
    }
    (worst, at)
}

/// What is on the board for whoever's turn it is, less what the other side has.
fn material(board: &Board) -> i32 {
    board
        .pieces()
        .map(|(_, piece)| {
            let worth = worth(piece.kind);
            if piece.side == board.turn {
                worth
            } else {
                -worth
            }
        })
        .sum()
}

fn worth(kind: Kind) -> i32 {
    match kind {
        Kind::Pawn => 100,
        Kind::Knight => 320,
        Kind::Bishop => 330,
        Kind::Rook => 500,
        Kind::Queen => 900,
        Kind::King => 0,
    }
}

/// The best that whoever's turn it is can come out of an exchange on one square with. They take
/// with the least they have, and may stop at once.
fn exchange(board: &Board, at: Square) -> i32 {
    let value = |next: &Move| {
        board.at(next.from).map_or(0, |piece| match piece.kind {
            Kind::King => MATE,
            kind => worth(kind),
        })
    };
    let takers = board.captures().into_iter().filter(|next| next.to == at);
    let now = material(board);
    takers
        .min_by_key(value)
        .map_or(now, |next| now.max(-exchange(&board.after(next), at)))
}

/// The likeliest first: whatever takes the most with the least.
fn by_gain(board: &Board, mut moves: Vec<Move>) -> Vec<Move> {
    let gain = |next: &Move| {
        let value = |at: Square| board.at(at).map_or(0, |piece| worth(piece.kind));
        let taken = board.taken_by(*next).map_or(0, value);
        let risk = if taken > 0 { value(next.from) / 10 } else { 0 };
        taken - risk + next.promote.map_or(0, worth)
    };
    moves.sort_by_cached_key(|next| -gain(next));
    moves
}

struct Search {
    looked: u32,
    follows: bool,
}

impl Search {
    fn is_spent(&self) -> bool {
        self.looked >= MOST
    }

    /// How good a position is for whoever's turn it is, `depth` moves on. Anything up to `low`
    /// or from `high` is as good as those.
    fn best(&mut self, board: &Board, depth: u32, mut low: i32, high: i32, ply: i32) -> i32 {
        self.looked += 1;
        if board.quiet >= 100 || board.has_too_few() {
            return 0;
        }
        if depth == 0 || self.is_spent() {
            return if self.follows {
                self.settle(board, low, high)
            } else {
                self.judge(board, ply)
            };
        }
        let mut any = false;
        for next in by_gain(board, board.moves_by_pattern()) {
            let after = board.after(next);
            if after.is_in_check(board.turn) {
                continue;
            }
            any = true;
            low = low.max(-self.best(&after, depth - 1, -high, -low, ply + 1));
            if low >= high {
                return low;
            }
        }
        match any {
            true => low,
            false => ended(board, ply),
        }
    }

    /// The same, when the game may have ended just here.
    fn judge(&self, board: &Board, ply: i32) -> i32 {
        if board.is_in_check(board.turn) && board.legal_moves().is_empty() {
            return ended(board, ply);
        }
        standing(board)
    }

    /// Follows exchanges until nothing more is worth taking.
    fn settle(&mut self, board: &Board, mut low: i32, high: i32) -> i32 {
        self.looked += 1;
        low = low.max(standing(board));
        if low >= high || self.looked >= 2 * MOST {
            return low;
        }
        for next in by_gain(board, board.captures()) {
            low = low.max(-self.settle(&board.after(next), -high, -low));
            if low >= high {
                break;
            }
        }
        low
    }
}

/// No moves: mate, and the sooner the worse, or stalemate.
fn ended(board: &Board, ply: i32) -> i32 {
    if board.is_in_check(board.turn) {
        ply - MATE
    } else {
        0
    }
}

/// How good a position looks for whoever's turn it is: what there is, and where it stands.
fn standing(board: &Board) -> i32 {
    let big = board
        .pieces()
        .filter(|(_, piece)| piece.kind.worth() >= 3)
        .count();
    let late = big <= 6;
    board
        .pieces()
        .map(|(at, piece)| {
            let up = match piece.side {
                Side::Romans => row(at),
                Side::Barbarians => 7 - row(at),
            };
            // From 0 at the corners to 6 in the middle.
            let (x, y) = (file(at), row(at));
            let middle = x.min(7 - x) + y.min(7 - y);
            let place = match piece.kind {
                Kind::Pawn => up * if late { 12 } else { 4 } + if up < 5 { middle * 3 } else { 20 },
                Kind::Knight => middle * 7 - if up == 0 { 12 } else { 0 },
                Kind::Bishop => middle * 4 - if up == 0 { 12 } else { 0 },
                Kind::Rook => i32::from(up == 6) * 20,
                Kind::Queen => middle * 2,
                Kind::King if late => middle * 7,
                Kind::King => -up * 14 + if (x - 4).abs() >= 2 { 18 } else { 0 },
            };
            let value = worth(piece.kind) + place;
            if piece.side == board.turn {
                value
            } else {
                -value
            }
        })
        .sum()
}
