//! A chessboard, and every move that is allowed on it.

/// From 0 for a1, along the row to 7 for h1, and up to 63 for h8.
pub type Square = u8;

pub fn file(square: Square) -> i32 {
    i32::from(square % 8)
}

/// From 0, where the Romans begin, to 7.
pub fn row(square: Square) -> i32 {
    i32::from(square / 8)
}

fn square(file: i32, row: i32) -> Option<Square> {
    let on = 0..8;
    (on.contains(&file) && on.contains(&row)).then(|| (row * 8 + file) as Square)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl Kind {
    /// What it is worth, in pawns.
    pub fn worth(self) -> u32 {
        match self {
            Kind::Pawn => 1,
            Kind::Knight | Kind::Bishop => 3,
            Kind::Rook => 5,
            Kind::Queen => 9,
            Kind::King => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// White, who moves first.
    Romans,
    Barbarians,
}

impl Side {
    pub fn other(self) -> Self {
        match self {
            Side::Romans => Side::Barbarians,
            Side::Barbarians => Side::Romans,
        }
    }

    /// Which way its pawns go.
    pub(super) fn onward(self) -> i32 {
        match self {
            Side::Romans => 1,
            Side::Barbarians => -1,
        }
    }

    /// The row that its king begins on.
    pub(super) fn home(self) -> i32 {
        match self {
            Side::Romans => 0,
            Side::Barbarians => 7,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub side: Side,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    /// What a pawn becomes at the far side.
    pub promote: Option<Kind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pieces: [Option<Piece>; 64],
    pub turn: Side,
    /// Whether each side may still castle, on the king's side and the queen's.
    castling: [[bool; 2]; 2],
    /// The square that a pawn has just passed over by going two at once.
    passed: Option<Square>,
    /// Moves, by either side, since a pawn moved or a piece was taken.
    pub quiet: u32,
}

const STRAIGHT: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
const SLANTING: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, -1), (-1, 1)];
const ALL_WAYS: [(i32, i32); 8] = [
    (0, 1),
    (1, 0),
    (0, -1),
    (-1, 0),
    (1, 1),
    (1, -1),
    (-1, -1),
    (-1, 1),
];
const LEAPS: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
pub const PROMOTIONS: [Kind; 4] = [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight];

impl Board {
    pub fn start() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
            .expect("the first position is written properly")
    }

    /// Reads a position in the usual notation (Forsyth-Edwards). A side may have no king, for
    /// lessons. None if it is not written properly.
    pub fn from_fen(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let mut pieces = [None; 64];
        let rows: Vec<&str> = parts.next()?.split('/').collect();
        if rows.len() != 8 {
            return None;
        }
        for (down, line) in rows.iter().enumerate() {
            let mut across = 0;
            for letter in line.chars() {
                if let Some(gap) = letter.to_digit(9) {
                    across += gap as i32;
                    continue;
                }
                let kind = match letter.to_ascii_lowercase() {
                    'p' => Kind::Pawn,
                    'n' => Kind::Knight,
                    'b' => Kind::Bishop,
                    'r' => Kind::Rook,
                    'q' => Kind::Queen,
                    'k' => Kind::King,
                    _ => return None,
                };
                let side = if letter.is_ascii_uppercase() {
                    Side::Romans
                } else {
                    Side::Barbarians
                };
                let at = square(across, 7 - down as i32)?;
                pieces[usize::from(at)] = Some(Piece { side, kind });
                across += 1;
            }
            if across != 8 {
                return None;
            }
        }
        let turn = match parts.next()? {
            "w" => Side::Romans,
            "b" => Side::Barbarians,
            _ => return None,
        };
        let rights = parts.next().unwrap_or("-");
        let castling = [['K', 'Q'], ['k', 'q']].map(|pair| pair.map(|one| rights.contains(one)));
        let passed = match parts.next().unwrap_or("-").as_bytes() {
            [across, up] => square(
                i32::from(*across) - i32::from(b'a'),
                i32::from(*up) - i32::from(b'1'),
            ),
            _ => None,
        };
        let quiet = parts.next().unwrap_or("0").parse().ok()?;
        Some(Self {
            pieces,
            turn,
            castling,
            passed,
            quiet,
        })
    }

    pub fn at(&self, at: Square) -> Option<Piece> {
        self.pieces.get(usize::from(at)).copied().flatten()
    }

    /// Every piece, and where it is.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        (0..64).filter_map(|at| Some((at, self.at(at)?)))
    }

    pub fn king(&self, side: Side) -> Option<Square> {
        let king = Piece {
            side,
            kind: Kind::King,
        };
        self.pieces()
            .find(|&(_, piece)| piece == king)
            .map(|(at, _)| at)
    }

    /// Whether the side's king could be taken. One with no king is never in check.
    pub fn is_in_check(&self, side: Side) -> bool {
        self.king(side)
            .is_some_and(|king| self.is_attacked(king, side.other()))
    }

    /// Whether a side could take something on this square.
    pub fn is_attacked(&self, at: Square, by: Side) -> bool {
        let (x, y) = (file(at), row(at));
        let holds = |dx: i32, dy: i32, kind: Kind| {
            square(x + dx, y + dy).and_then(|near| self.at(near)) == Some(Piece { side: by, kind })
        };
        // A pawn that could take this square stands behind it, as it sees things.
        let behind = -by.onward();
        if holds(-1, behind, Kind::Pawn) || holds(1, behind, Kind::Pawn) {
            return true;
        }
        if LEAPS.iter().any(|&(dx, dy)| holds(dx, dy, Kind::Knight))
            || ALL_WAYS.iter().any(|&(dx, dy)| holds(dx, dy, Kind::King))
        {
            return true;
        }
        let meets = |ways: &[(i32, i32)], kind: Kind| {
            ways.iter().any(|&way| {
                self.along(at, way)
                    .last()
                    .and_then(|end| self.at(end))
                    .is_some_and(|p| p.side == by && (p.kind == kind || p.kind == Kind::Queen))
            })
        };
        meets(&STRAIGHT, Kind::Rook) || meets(&SLANTING, Kind::Bishop)
    }

    /// The squares from one, this way, up to and with the first that has a piece on it.
    fn along(&self, from: Square, (dx, dy): (i32, i32)) -> impl Iterator<Item = Square> + '_ {
        let mut next = square(file(from) + dx, row(from) + dy);
        std::iter::from_fn(move || {
            let here = next?;
            next = match self.at(here) {
                None => square(file(here) + dx, row(here) + dy),
                Some(_) => None,
            };
            Some(here)
        })
    }

    /// Every move that is allowed.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = self.moves_by_pattern();
        moves.retain(|&next| !self.after(next).is_in_check(self.turn));
        moves
    }

    /// Every move that takes something, and is allowed.
    pub fn captures(&self) -> Vec<Move> {
        let mut moves = self.moves_by_pattern();
        moves.retain(|&next| {
            self.taken_by(next).is_some() && !self.after(next).is_in_check(self.turn)
        });
        moves
    }

    /// Where the pieces could go if nobody minded about the king.
    pub fn moves_by_pattern(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(48);
        for (from, piece) in self.pieces().filter(|(_, piece)| piece.side == self.turn) {
            match piece.kind {
                Kind::Pawn => self.pawn(from, &mut moves),
                Kind::Knight => self.leap(from, &LEAPS, &mut moves),
                Kind::Bishop => self.slide(from, &SLANTING, &mut moves),
                Kind::Rook => self.slide(from, &STRAIGHT, &mut moves),
                Kind::Queen => self.slide(from, &ALL_WAYS, &mut moves),
                Kind::King => {
                    self.leap(from, &ALL_WAYS, &mut moves);
                    self.castle(from, &mut moves);
                }
            }
        }
        moves
    }

    fn is_own(&self, at: Square) -> bool {
        self.at(at).is_some_and(|piece| piece.side == self.turn)
    }

    fn leap(&self, from: Square, leaps: &[(i32, i32)], moves: &mut Vec<Move>) {
        let landings = leaps
            .iter()
            .filter_map(|&(dx, dy)| square(file(from) + dx, row(from) + dy))
            .filter(|&to| !self.is_own(to));
        moves.extend(landings.map(|to| Move::plain(from, to)));
    }

    fn slide(&self, from: Square, ways: &[(i32, i32)], moves: &mut Vec<Move>) {
        for &way in ways {
            let squares = self.along(from, way).filter(|&to| !self.is_own(to));
            moves.extend(squares.map(|to| Move::plain(from, to)));
        }
    }

    fn pawn(&self, from: Square, moves: &mut Vec<Move>) {
        let onward = self.turn.onward();
        let (x, y) = (file(from), row(from));
        let mut go = |to: Square| {
            if row(to) == self.turn.other().home() {
                moves.extend(PROMOTIONS.map(|kind| Move {
                    from,
                    to,
                    promote: Some(kind),
                }));
            } else {
                moves.push(Move::plain(from, to));
            }
        };
        let empty = |to: &Square| self.at(*to).is_none();
        if let Some(one) = square(x, y + onward).filter(empty) {
            go(one);
            let first = self.turn.home() + onward;
            if let Some(two) = square(x, y + 2 * onward)
                .filter(empty)
                .filter(|_| y == first)
            {
                go(two);
            }
        }
        for dx in [-1, 1] {
            let Some(to) = square(x + dx, y + onward) else {
                continue;
            };
            let other = self.at(to).is_some_and(|piece| piece.side != self.turn);
            if other || self.passed == Some(to) {
                go(to);
            }
        }
    }

    fn castle(&self, from: Square, moves: &mut Vec<Move>) {
        let home = self.turn.home();
        let them = self.turn.other();
        if Some(from) != square(4, home) || self.is_attacked(from, them) {
            return;
        }
        let rook = Some(Piece {
            side: self.turn,
            kind: Kind::Rook,
        });
        // Where the rook is, which squares must be empty, and which the king passes over.
        let sides: [(i32, &[i32], i32, i32); 2] = [(7, &[5, 6], 5, 6), (0, &[1, 2, 3], 3, 2)];
        for (k, (corner, between, over, to)) in sides.into_iter().enumerate() {
            let at = |x: i32| (home * 8 + x) as Square;
            if self.castling[self.turn as usize][k]
                && self.at(at(corner)) == rook
                && between.iter().all(|&x| self.at(at(x)).is_none())
                && !self.is_attacked(at(over), them)
            {
                moves.push(Move::plain(from, at(to)));
            }
        }
    }

    /// Where the piece is that a move would take, which is not always where the move ends.
    pub fn taken_by(&self, next: Move) -> Option<Square> {
        if self.at(next.to).is_some() {
            return Some(next.to);
        }
        let is_pawn = self.at(next.from)?.kind == Kind::Pawn;
        (is_pawn && file(next.from) != file(next.to))
            .then(|| square(file(next.to), row(next.from)))
            .flatten()
    }

    /// Where the rook goes from and to, if a move is castling.
    pub fn castles(&self, next: Move) -> Option<(Square, Square)> {
        let is_king = self.at(next.from)?.kind == Kind::King;
        let far = file(next.to) - file(next.from);
        let home = next.from - next.from % 8;
        match far {
            2 if is_king => Some((home + 7, home + 5)),
            -2 if is_king => Some((home, home + 3)),
            _ => None,
        }
    }

    /// The board after a move, which must be one that the pieces can make.
    pub fn after(&self, next: Move) -> Self {
        let mut board = self.clone();
        let Some(piece) = board.pieces[usize::from(next.from)].take() else {
            return board;
        };
        let taken = self.taken_by(next);
        if let Some(at) = taken {
            board.pieces[usize::from(at)] = None;
        }
        if let Some((from, to)) = self.castles(next) {
            board.pieces[usize::from(to)] = board.pieces[usize::from(from)].take();
        }
        board.pieces[usize::from(next.to)] = Some(Piece {
            side: piece.side,
            kind: next.promote.unwrap_or(piece.kind),
        });

        // A king or a rook that has moved, or a rook that was taken, cannot castle.
        for side in [Side::Romans, Side::Barbarians] {
            let home = (side.home() * 8) as Square;
            for (k, corner) in [home + 7, home].into_iter().enumerate() {
                let touched = [next.from, next.to];
                if touched.contains(&corner) || next.from == home + 4 {
                    board.castling[side as usize][k] = false;
                }
            }
        }

        let is_pawn = piece.kind == Kind::Pawn;
        board.turn = self.turn.other();
        board.quiet = if is_pawn || taken.is_some() {
            0
        } else {
            self.quiet + 1
        };
        // Remembered only if a pawn stands ready to take it, so that two positions that play
        // the same are the same.
        board.passed = None;
        if is_pawn && (row(next.to) - row(next.from)).abs() == 2 {
            let hunter = Some(Piece {
                side: board.turn,
                kind: Kind::Pawn,
            });
            let beside = |dx: i32| square(file(next.to) + dx, row(next.to));
            let ready = [-1, 1].into_iter().filter_map(beside);
            if ready.into_iter().any(|at| board.at(at) == hunter) {
                board.passed = Some((next.from + next.to) / 2);
            }
        }
        board
    }

    /// The same board with the other side to move, for lessons where one side stands still.
    pub fn with_turn(mut self, turn: Side) -> Self {
        self.turn = turn;
        self.passed = None;
        self
    }

    /// Whether the pieces, the turn and everything that may be done are the same. This is
    /// what counts when a position comes again.
    pub fn is_same_position(&self, other: &Self) -> bool {
        self.pieces == other.pieces
            && self.turn == other.turn
            && self.castling == other.castling
            && self.passed == other.passed
    }

    /// Whether neither side has enough left to give mate, whatever the other does.
    pub fn has_too_few(&self) -> bool {
        let others: Vec<(Square, Piece)> = self
            .pieces()
            .filter(|(_, piece)| piece.kind != Kind::King)
            .collect();
        let shade = |at: Square| (file(at) + row(at)) % 2;
        match others[..] {
            [] => true,
            [(_, piece)] => matches!(piece.kind, Kind::Knight | Kind::Bishop),
            _ => {
                let (first, _) = others[0];
                others
                    .iter()
                    .all(|&(at, piece)| piece.kind == Kind::Bishop && shade(at) == shade(first))
            }
        }
    }
}

impl Move {
    fn plain(from: Square, to: Square) -> Self {
        Self {
            from,
            to,
            promote: None,
        }
    }
}
