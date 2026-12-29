//! The levels: the shape of each board, what must be done there, and in how many moves.

use super::board::{Board, Cell, Colour, Kind, SIDE};
use super::skill::Skill;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Gems(Colour),
    /// Break the ice behind the gems.
    Ice,
    /// Bring the keys to the bottom.
    Keys,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    pub target: Target,
    pub left: u32,
    pub total: u32,
}

pub struct Level {
    pub name: &'static str,
    /// `#` is a square, `1` and `2` are squares with that much ice behind them, `K` is
    /// where a key starts, and anything else is rock.
    shape: [&'static str; SIDE],
    gems: &'static [(Colour, u32)],
    /// Moves allowed at each skill, set by measuring how players that choose at random
    /// and players that choose well get on.
    moves: [u32; 5],
}

pub const LEVELS: [Level; 7] = [
    Level {
        name: "LANTERN GATE",
        shape: [
            "########", "########", "########", "########", "########", "########", "########",
            "########",
        ],
        gems: &[(Colour::Ruby, 18), (Colour::Sapphire, 18)],
        moves: [20, 20, 19, 15, 14],
    },
    Level {
        name: "ICE HOLLOW",
        shape: [
            ".######.", "########", "########", "##1111##", "##1111##", "##1111##", "#111111#",
            ".######.",
        ],
        gems: &[],
        moves: [40, 30, 24, 17, 21],
    },
    Level {
        name: "THE LOST KEY",
        shape: [
            "########", "########", "###K####", "########", "########", "########", ".######.",
            "..####..",
        ],
        gems: &[(Colour::Topaz, 12)],
        moves: [60, 45, 34, 22, 18],
    },
    Level {
        name: "TWO TOWERS OF GLASS",
        shape: [
            "########", "########", "###..###", "###..###", "###..###", "########", "########",
            "########",
        ],
        gems: &[
            (Colour::Emerald, 18),
            (Colour::Topaz, 18),
            (Colour::Ruby, 18),
        ],
        moves: [26, 26, 25, 21, 20],
    },
    Level {
        name: "THE FROZEN STAR",
        shape: [
            "..####..", ".##11##.", "##1221##", "#122221#", "#122221#", "##1221##", ".##11##.",
            "..####..",
        ],
        gems: &[],
        moves: [32, 28, 23, 20, 24],
    },
    Level {
        name: "KEEPERS OF THE DEEP",
        shape: [
            "########", "########", "########", "###..###", "#K####K#", "########", "#1####1#",
            "11####11",
        ],
        gems: &[],
        moves: [85, 60, 55, 36, 42],
    },
    Level {
        name: "THE CROWN ROOM",
        shape: [
            "########", "########", "#1#K##1#", "#11##11#", "#111111#", "#111111#", "########",
            "########",
        ],
        gems: &[(Colour::Sapphire, 20), (Colour::Ruby, 20)],
        moves: [60, 45, 33, 24, 26],
    },
];

impl Level {
    /// The board as the level begins, filled with gems, and its goals.
    pub fn open(
        &self,
        skill: &Skill,
        random: &mut crate::shared::random::Random,
    ) -> (Board, Vec<Goal>) {
        let mark = |cell: Cell| self.shape[cell.row].as_bytes().get(cell.col).copied();
        let mut board = Board::bare(|cell| matches!(mark(cell), Some(b'#' | b'1' | b'2' | b'K')));
        let mut ice = 0;
        let mut keys = 0;
        for cell in Cell::all() {
            match mark(cell) {
                Some(b'K') => {
                    board.set(cell, Kind::Key);
                    keys += 1;
                }
                Some(layers @ (b'1' | b'2')) => {
                    let layers = i32::from(layers - b'0') + skill.thicker;
                    board.set_ice(cell, layers.clamp(1, 2) as u8);
                    ice += 1;
                }
                _ => {}
            }
        }
        board.deal(skill.need, skill.colours, random);

        let gems = self.gems.iter().map(|&(colour, count)| {
            let count = (count as f32 * skill.greed).round() as u32;
            (Target::Gems(colour), count)
        });
        let goals = gems
            .chain([(Target::Ice, ice), (Target::Keys, keys)])
            .filter(|&(_, total)| total > 0)
            .map(|(target, total)| Goal {
                target,
                left: total,
                total,
            })
            .collect();
        (board, goals)
    }

    /// Moves allowed, `tries` times after the first.
    pub fn moves(&self, skill: &Skill, tries: u32) -> u32 {
        let first = self.moves[usize::from(skill.level) - 1];
        first + (first as f32 * skill.kindness * tries as f32) as u32
    }
}
