//! The grid of gems: what lies in each square, how it falls and how it is shuffled.

use crate::shared::random::Random;

pub const SIDE: usize = 8;
const SQUARES: usize = SIDE * SIDE;

/// How fast gems fall, in squares.
const GRAVITY: f32 = 62.0;
const TOP_SPEED: f32 = 17.0;

/// How long a new piece counts as having rested, so that it does not bounce.
pub const NEW: f32 = 10.0;

/// Shuffles tried before a prism is dealt instead, which can always be swapped.
const SHUFFLES: u32 = 400;

/// Times new gems are dealt again to leave a possible move.
const DEALS: u32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// A square of the board. Row 0 is the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
}

impl Cell {
    pub fn all() -> impl Iterator<Item = Cell> {
        (0..SQUARES).map(|i| Cell {
            col: i % SIDE,
            row: i / SIDE,
        })
    }

    pub fn index(self) -> usize {
        self.row * SIDE + self.col
    }

    pub fn next(self, way: Way) -> Option<Cell> {
        let (col, row) = match way {
            Way::Up => (self.col, self.row.checked_sub(1)?),
            Way::Down => (self.col, self.row + 1),
            Way::Left => (self.col.checked_sub(1)?, self.row),
            Way::Right => (self.col + 1, self.row),
        };
        (col < SIDE && row < SIDE).then_some(Cell { col, row })
    }

    pub fn is_beside(self, other: Cell) -> bool {
        self.col.abs_diff(other.col) + self.row.abs_diff(other.row) == 1
    }

    /// The way that leads most nearly to another square.
    pub fn towards(self, other: Cell) -> Way {
        let across = self.col.abs_diff(other.col) >= self.row.abs_diff(other.row);
        match (across, other.col > self.col, other.row > self.row) {
            (true, true, _) => Way::Right,
            (true, false, _) => Way::Left,
            (false, _, true) => Way::Down,
            (false, _, false) => Way::Up,
        }
    }
}

/// Two neighbours that change places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swap {
    pub from: Cell,
    pub to: Cell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Ruby,
    Emerald,
    Sapphire,
    Topaz,
    Amethyst,
    Diamond,
}

impl Colour {
    /// The skills with fewer colours use the first few.
    pub const ALL: [Self; 6] = [
        Self::Ruby,
        Self::Emerald,
        Self::Sapphire,
        Self::Topaz,
        Self::Amethyst,
        Self::Diamond,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Across,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Gem(Colour),
    /// Clears its whole row or column.
    Beam(Colour, Line),
    /// Clears the squares around it.
    Burst(Colour),
    /// Clears every gem of one colour.
    Prism,
    /// Must be brought to the bottom. Nothing clears it.
    Key,
}

impl Kind {
    pub fn colour(self) -> Option<Colour> {
        match self {
            Self::Gem(colour) | Self::Beam(colour, _) | Self::Burst(colour) => Some(colour),
            Self::Prism | Self::Key => None,
        }
    }

    pub fn is_special(self) -> bool {
        matches!(self, Self::Beam(..) | Self::Burst(_) | Self::Prism)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Piece {
    pub kind: Kind,
    /// Tells one gem from every other, wherever it falls.
    pub serial: u32,
    /// Squares still to fall.
    pub lift: f32,
    speed: f32,
    /// Seconds since it landed.
    pub rested: f32,
    /// Shattering, and gone when the clearing ends.
    pub going: bool,
}

impl Piece {
    fn new(kind: Kind, serial: u32, lift: f32) -> Self {
        Self {
            kind,
            serial,
            lift,
            speed: 0.0,
            rested: NEW,
            going: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Board {
    pieces: [Option<Piece>; SQUARES],
    /// False where the rock comes through. Gems fall past it.
    open: [bool; SQUARES],
    ice: [u8; SQUARES],
    /// Pieces dealt so far.
    pub dealt: u32,
}

impl Board {
    /// A board of open squares with nothing on them.
    pub fn bare(is_open: impl Fn(Cell) -> bool) -> Self {
        let mut open = [false; SQUARES];
        for cell in Cell::all() {
            open[cell.index()] = is_open(cell);
        }
        Self {
            pieces: [None; SQUARES],
            open,
            ice: [0; SQUARES],
            dealt: 0,
        }
    }

    /// Reads a board from rows of letters: R, G, B, Y, V and W are gems, K is a key, and
    /// anything else is rock.
    pub fn drawn(rows: &[&str; SIDE]) -> Self {
        let kind = |cell: Cell| {
            Some(match rows[cell.row].as_bytes().get(cell.col)? {
                b'R' => Kind::Gem(Colour::Ruby),
                b'G' => Kind::Gem(Colour::Emerald),
                b'B' => Kind::Gem(Colour::Sapphire),
                b'Y' => Kind::Gem(Colour::Topaz),
                b'V' => Kind::Gem(Colour::Amethyst),
                b'W' => Kind::Gem(Colour::Diamond),
                b'K' => Kind::Key,
                _ => return None,
            })
        };
        let mut board = Self::bare(|cell| kind(cell).is_some());
        for cell in Cell::all() {
            if let Some(kind) = kind(cell) {
                board.set(cell, kind);
            }
        }
        board
    }

    /// The board as `drawn` reads it. Special gems are written in small letters.
    pub fn letters(&self) -> String {
        let letter = |cell| match self.at(cell).map(|piece| piece.kind) {
            Some(Kind::Gem(colour)) => char::from(b"RGBYVW"[colour as usize]),
            Some(Kind::Beam(colour, _) | Kind::Burst(colour)) => {
                char::from(b"rgbyvw"[colour as usize])
            }
            Some(Kind::Prism) => '*',
            Some(Kind::Key) => 'K',
            None => '.',
        };
        Cell::all().map(letter).collect()
    }

    pub fn at(&self, cell: Cell) -> Option<Piece> {
        self.pieces[cell.index()]
    }

    pub fn is_open(&self, cell: Cell) -> bool {
        self.open[cell.index()]
    }

    pub fn ice(&self, cell: Cell) -> u8 {
        self.ice[cell.index()]
    }

    pub fn set_ice(&mut self, cell: Cell, layers: u8) {
        self.ice[cell.index()] = layers;
    }

    /// Puts a new piece in a square, at rest.
    pub fn set(&mut self, cell: Cell, kind: Kind) {
        self.dealt += 1;
        self.pieces[cell.index()] = Some(Piece::new(kind, self.dealt, 0.0));
    }

    pub fn remove(&mut self, cell: Cell) {
        self.pieces[cell.index()] = None;
    }

    pub fn find(&self, serial: u32) -> Option<Cell> {
        Cell::all().find(|&cell| self.at(cell).is_some_and(|p| p.serial == serial))
    }

    pub fn exchange(&mut self, swap: Swap) {
        self.pieces.swap(swap.from.index(), swap.to.index());
    }

    // --- dealing -----------------------------------------------------------------

    /// Fills every empty square so that nothing lines up yet and something can.
    pub fn deal(&mut self, need: usize, colours: usize, random: &mut Random) {
        let empty: Vec<Cell> = Cell::all()
            .filter(|&cell| self.is_open(cell) && self.at(cell).is_none())
            .collect();
        for _ in 0..SHUFFLES {
            for &cell in &empty {
                for _ in 0..12 {
                    self.set(cell, any_gem(colours, random));
                    if !self.lines_up(cell, need) {
                        break;
                    }
                }
            }
            if self.is_playable(need) {
                return;
            }
        }
        self.deal_prism();
    }

    /// Mixes the gems, but leaves keys where they are.
    pub fn shuffle(&mut self, need: usize, random: &mut Random) {
        let loose: Vec<Cell> = Cell::all()
            .filter(|&cell| self.at(cell).is_some_and(|p| p.kind != Kind::Key))
            .collect();
        for _ in 0..SHUFFLES {
            for i in (1..loose.len()).rev() {
                let j = (random.unit() * (i + 1) as f32) as usize;
                self.pieces.swap(loose[i].index(), loose[j].index());
            }
            if self.is_playable(need) {
                return;
            }
        }
        self.deal_prism();
    }

    fn is_playable(&self, need: usize) -> bool {
        self.clusters(need).is_empty() && !self.moves(need).is_empty()
    }

    /// Turns a gem that has a neighbour into a prism.
    fn deal_prism(&mut self) {
        let coloured = |cell: Cell| self.at(cell).is_some_and(|p| p.kind.colour().is_some());
        let place = Cell::all().find(|&cell| {
            let mut beside = [Way::Right, Way::Down].iter().filter_map(|&w| cell.next(w));
            coloured(cell) && beside.any(coloured)
        });
        if let Some(cell) = place {
            self.set(cell, Kind::Prism);
        }
    }

    // --- falling -----------------------------------------------------------------

    /// Holds every piece up above the board, to pour in from the left.
    pub fn hoist(&mut self) {
        for cell in Cell::all() {
            if let Some(piece) = &mut self.pieces[cell.index()] {
                let wait = (SIDE - cell.row) as f32 * 0.35 + cell.col as f32 * 0.7;
                piece.lift = SIDE as f32 + 1.0 + wait;
            }
        }
    }

    /// Lets pieces fall into the gaps below them, and new gems into the gaps left above.
    pub fn collapse(&mut self, colours: usize, random: &mut Random) {
        for col in 0..SIDE {
            let open: Vec<Cell> = (0..SIDE)
                .rev()
                .map(|row| Cell { col, row })
                .filter(|&cell| self.is_open(cell))
                .collect();
            let column: Vec<(usize, Piece)> = open
                .iter()
                .filter_map(|&cell| Some((cell.row, self.at(cell)?)))
                .collect();

            for (i, &cell) in open.iter().enumerate() {
                let piece = match column.get(i) {
                    Some(&(row, piece)) => Piece {
                        lift: piece.lift + (cell.row - row) as f32,
                        ..piece
                    },
                    None => {
                        self.dealt += 1;
                        // Each new gem starts above the one before it.
                        let lift = (cell.row + 1 + i - column.len()) as f32;
                        Piece::new(any_gem(colours, random), self.dealt, lift)
                    }
                };
                self.pieces[cell.index()] = Some(piece);
            }
        }
    }

    /// Lets gems fall as `collapse` does, and if that would leave nothing to do, deals the
    /// new ones again: a shuffle is kind, but it interrupts.
    pub fn refill(&mut self, need: usize, colours: usize, random: &mut Random) {
        let before = self.dealt;
        self.collapse(colours, random);
        for _ in 0..DEALS {
            if !self.clusters(need).is_empty() || !self.moves(need).is_empty() {
                return;
            }
            for piece in self.pieces.iter_mut().flatten() {
                if piece.serial > before {
                    piece.kind = any_gem(colours, random);
                }
            }
        }
    }

    /// Moves whatever is falling. Returns the squares landed on.
    pub fn fall(&mut self, dt: f32) -> Vec<Cell> {
        let mut landed = Vec::new();
        for cell in Cell::all() {
            let Some(piece) = &mut self.pieces[cell.index()] else {
                continue;
            };
            piece.rested += dt;
            if piece.lift <= 0.0 {
                continue;
            }
            piece.speed = (piece.speed + GRAVITY * dt).min(TOP_SPEED);
            piece.lift -= piece.speed * dt;
            if piece.lift <= 0.0 {
                piece.lift = 0.0;
                piece.speed = 0.0;
                piece.rested = 0.0;
                landed.push(cell);
            }
        }
        landed
    }

    pub fn is_falling(&self) -> bool {
        self.pieces.iter().flatten().any(|piece| piece.lift > 0.0)
    }

    // --- clearing ----------------------------------------------------------------

    pub fn mark_going(&mut self, cell: Cell) {
        if let Some(piece) = &mut self.pieces[cell.index()] {
            piece.going = true;
        }
    }

    /// Takes away everything marked as going.
    pub fn sweep(&mut self) {
        for piece in &mut self.pieces {
            if piece.is_some_and(|piece| piece.going) {
                *piece = None;
            }
        }
    }

    /// Keys that have come to the lowest open square of their column.
    pub fn keys_home(&self) -> Vec<Cell> {
        (0..SIDE)
            .filter_map(|col| {
                let foot = (0..SIDE)
                    .rev()
                    .map(|row| Cell { col, row })
                    .find(|&cell| self.is_open(cell))?;
                (self.at(foot)?.kind == Kind::Key).then_some(foot)
            })
            .collect()
    }
}

fn any_gem(colours: usize, random: &mut Random) -> Kind {
    let colours = colours.clamp(1, Colour::ALL.len());
    let pick = (random.unit() * colours as f32) as usize;
    Kind::Gem(Colour::ALL[pick.min(colours - 1)])
}
