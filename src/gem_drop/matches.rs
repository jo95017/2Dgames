//! Which gems line up, which swaps would make them, and what special gems set off.

use super::board::{Board, Cell, Colour, Kind, Line, SIDE, Swap, Way};

/// The shortest line that joins another across it, whatever the skill needs on its own.
const BRANCH: usize = 3;

/// How far a burst reaches, in steps.
const BURST: usize = 2;

/// Gems that line up, and what they make.
#[derive(Debug, Clone)]
pub struct Cluster {
    pub cells: Vec<Cell>,
    pub makes: Option<Kind>,
}

struct Run {
    colour: Colour,
    line: Line,
    cells: Vec<Cell>,
}

/// Everything one blow clears.
#[derive(Debug, Clone, Default)]
pub struct Blast {
    pub cells: Vec<Cell>,
    /// Special gems set off, in order. A prism comes with the colour it clears.
    pub fired: Vec<(Cell, Kind, Option<Colour>)>,
}

impl Board {
    fn colour_at(&self, cell: Cell) -> Option<Colour> {
        self.at(cell)?.kind.colour()
    }

    /// Length of the line of one colour through a square, along two opposite ways.
    fn reach(&self, cell: Cell, ways: [Way; 2]) -> usize {
        let colour = self.colour_at(cell);
        if colour.is_none() {
            return 0;
        }
        let side = |way| {
            std::iter::successors(cell.next(way), move |next: &Cell| next.next(way))
                .take_while(|&next| self.colour_at(next) == colour)
                .count()
        };
        1 + side(ways[0]) + side(ways[1])
    }

    pub fn lines_up(&self, cell: Cell, need: usize) -> bool {
        self.reach(cell, [Way::Left, Way::Right]) >= need
            || self.reach(cell, [Way::Up, Way::Down]) >= need
    }

    /// Whether a swap would clear something.
    pub fn allows(&self, swap: Swap, need: usize) -> bool {
        let (Some(from), Some(to)) = (self.at(swap.from), self.at(swap.to)) else {
            return false;
        };
        if !swap.from.is_beside(swap.to) {
            return false;
        }
        if from.kind.is_special() && to.kind.is_special() {
            return true;
        }
        if from.kind == Kind::Prism || to.kind == Kind::Prism {
            return from.kind != Kind::Key && to.kind != Kind::Key;
        }

        let mut after = self.clone();
        after.exchange(swap);
        after.lines_up(swap.from, need) || after.lines_up(swap.to, need)
    }

    /// Every swap that would clear something.
    pub fn moves(&self, need: usize) -> Vec<Swap> {
        let swaps = |from: Cell| {
            [Way::Right, Way::Down].into_iter().filter_map(move |way| {
                Some(Swap {
                    from,
                    to: from.next(way)?,
                })
            })
        };
        Cell::all()
            .flat_map(swaps)
            .filter(|&swap| self.allows(swap, need))
            .collect()
    }

    fn runs(&self) -> Vec<Run> {
        let mut runs = Vec::new();
        for line in [Line::Across, Line::Down] {
            for lane in 0..SIDE {
                let cell = |step| match line {
                    Line::Across => Cell {
                        col: step,
                        row: lane,
                    },
                    Line::Down => Cell {
                        col: lane,
                        row: step,
                    },
                };
                let mut start = 0;
                for end in 1..=SIDE {
                    let colour = self.colour_at(cell(start));
                    if end < SIDE && colour.is_some() && self.colour_at(cell(end)) == colour {
                        continue;
                    }
                    if let Some(colour) = colour
                        && end - start >= BRANCH
                    {
                        runs.push(Run {
                            colour,
                            line,
                            cells: (start..end).map(cell).collect(),
                        });
                    }
                    start = end;
                }
            }
        }
        runs
    }

    /// Gems that line up now. Lines that cross belong together.
    pub fn clusters(&self, need: usize) -> Vec<Cluster> {
        let runs = self.runs();
        let mut used = vec![false; runs.len()];
        let mut clusters = Vec::new();

        for first in 0..runs.len() {
            if used[first] || runs[first].cells.len() < need {
                continue;
            }
            used[first] = true;
            let mut members = vec![first];
            let mut cells = runs[first].cells.clone();
            while let Some(more) = (0..runs.len()).find(|&i| {
                !used[i]
                    && runs[i].colour == runs[first].colour
                    && runs[i].cells.iter().any(|cell| cells.contains(cell))
            }) {
                used[more] = true;
                members.push(more);
                for &cell in &runs[more].cells {
                    if !cells.contains(&cell) {
                        cells.push(cell);
                    }
                }
            }

            let colour = runs[first].colour;
            let longest = members
                .iter()
                .map(|&i| &runs[i])
                .max_by_key(|run| run.cells.len());
            let makes = longest.and_then(|run| match run.cells.len() {
                length if length >= need + 2 => Some(Kind::Prism),
                _ if members.len() > 1 => Some(Kind::Burst(colour)),
                length if length > need => Some(Kind::Beam(colour, run.line)),
                _ => None,
            });
            clusters.push(Cluster { cells, makes });
        }
        clusters
    }

    /// Follows a blow through every special gem it sets off. `struck` says which colour a
    /// prism clears; one set off by another gem clears whichever colour is commonest.
    pub fn blast(&self, seeds: &[Cell], struck: Option<Colour>) -> Blast {
        let mut blast = Blast::default();
        let mut waiting = seeds.to_vec();
        let mut seen = [false; SIDE * SIDE];

        while let Some(cell) = waiting.pop() {
            let Some(piece) = self.at(cell) else { continue };
            if seen[cell.index()] || piece.kind == Kind::Key {
                continue;
            }
            seen[cell.index()] = true;
            blast.cells.push(cell);
            if !piece.kind.is_special() {
                continue;
            }

            let colour = match piece.kind {
                Kind::Prism => struck
                    .filter(|_| seeds.contains(&cell))
                    .or_else(|| self.commonest()),
                _ => None,
            };
            blast.fired.push((cell, piece.kind, colour));
            waiting.extend(Cell::all().filter(|&other| match piece.kind {
                Kind::Beam(_, Line::Across) => other.row == cell.row,
                Kind::Beam(_, Line::Down) => other.col == cell.col,
                Kind::Burst(_) => {
                    other.col.abs_diff(cell.col) + other.row.abs_diff(cell.row) <= BURST
                }
                _ => colour.is_some() && self.colour_at(other) == colour,
            }));
        }
        blast
    }

    fn commonest(&self) -> Option<Colour> {
        let count = |colour| {
            Cell::all()
                .filter(|&cell| self.colour_at(cell) == Some(colour))
                .count()
        };
        Colour::ALL.into_iter().max_by_key(|&colour| count(colour))
    }

    /// What clears once a swap has been made, and the special gems it leaves.
    pub fn outcome(&self, swap: Swap, need: usize) -> (Blast, Vec<(Cell, Kind)>) {
        let kinds = [swap.from, swap.to].map(|cell| self.at(cell).map(|piece| piece.kind));
        let special = |kind: Option<Kind>| kind.is_some_and(Kind::is_special);
        if kinds == [Some(Kind::Prism); 2] {
            let all: Vec<Cell> = Cell::all().collect();
            return (self.blast(&all, None), Vec::new());
        }
        if kinds.contains(&Some(Kind::Prism)) || kinds.into_iter().all(special) {
            let struck = kinds.into_iter().flatten().find_map(Kind::colour);
            return (self.blast(&[swap.from, swap.to], struck), Vec::new());
        }
        self.harvest(need, &[swap.to, swap.from])
    }

    /// What clears now, and the special gems it leaves. They appear in one of the
    /// `favoured` squares if they can, where the player is looking.
    pub fn harvest(&self, need: usize, favoured: &[Cell]) -> (Blast, Vec<(Cell, Kind)>) {
        let clusters = self.clusters(need);
        let seeds: Vec<Cell> = clusters.iter().flat_map(|c| c.cells.clone()).collect();
        let made = clusters
            .iter()
            .filter_map(|cluster| {
                let place = favoured
                    .iter()
                    .find(|cell| cluster.cells.contains(cell))
                    .unwrap_or(&cluster.cells[cluster.cells.len() / 2]);
                Some((*place, cluster.makes?))
            })
            .collect();
        (self.blast(&seeds, None), made)
    }
}
