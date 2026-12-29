//! Players for tests, captures and measuring: a good one, a careless one and a bad one.
//! The best move also serves as the hint.

use super::board::{Cell, Kind, SIDE, Swap};
use super::hand::Input;
use super::levels::Target;
use super::world::{Phase, World};
use crate::shared::random::hash;

impl World {
    /// Plays the move that does most good now, after thinking for `pause` seconds.
    pub fn autopilot(&self, pause: f32) -> Input {
        self.play(pause, |world, moves| {
            moves.max_by(|a, b| world.value(*a).total_cmp(&world.value(*b)))
        })
    }

    /// Plays any possible move, without looking at what it does.
    pub fn rambler(&self) -> Input {
        self.play(0.0, |world, moves| {
            let moves: Vec<Swap> = moves.collect();
            let luck = hash(world.seed, i64::from(world.board.dealt));
            moves.get((luck * moves.len() as f32) as usize).copied()
        })
    }

    /// Plays the move that does least good.
    pub fn squanderer(&self) -> Input {
        self.play(0.0, |world, moves| {
            moves.min_by(|a, b| world.value(*a).total_cmp(&world.value(*b)))
        })
    }

    fn play(
        &self,
        pause: f32,
        choose: impl Fn(&Self, &mut dyn Iterator<Item = Swap>) -> Option<Swap>,
    ) -> Input {
        // The second click follows the first at once; it does not wait to think.
        if self.phase != Phase::Ready || (self.idle < pause && self.hand.picked.is_none()) {
            return Input::default();
        }
        let mut moves = self.board.moves(self.skill.need).into_iter();
        let Some(swap) = choose(self, &mut moves) else {
            return Input::default();
        };
        let picked = self.hand.picked == Some(swap.from);
        let cell = if picked { swap.to } else { swap.from };
        Input {
            press: Some(cell),
            drag: Some(cell),
            ..Input::default()
        }
    }

    /// The move to show a player who is stuck: a useful one for beginners, any for others.
    pub(super) fn show_hint(&self) -> Option<Swap> {
        let moves = self.board.moves(self.skill.need).into_iter();
        if self.skill.level <= 2 {
            moves.max_by(|a, b| self.value(*a).total_cmp(&self.value(*b)))
        } else {
            moves.min_by_key(|swap| swap.from.row)
        }
    }

    /// How much good a move does at once, without guessing what falls next.
    fn value(&self, swap: Swap) -> f32 {
        let mut after = self.board.clone();
        after.exchange(swap);
        let (blast, made) = after.outcome(swap, self.skill.need);

        let wants = |target| {
            self.goals
                .iter()
                .any(|goal| goal.target == target && goal.left > 0)
        };
        let key_above = |cell: Cell| {
            (0..cell.row).any(|row| {
                let piece = after.at(Cell { row, ..cell });
                piece.is_some_and(|piece| piece.kind == Kind::Key)
            })
        };

        let cleared: f32 = blast
            .cells
            .iter()
            .map(|&cell| {
                let kind = after.at(cell).map(|piece| piece.kind);
                let colour = kind.and_then(Kind::colour);
                let mut worth = 1.0 + cell.row as f32 / SIDE as f32 * 0.5;
                if colour.is_some_and(|colour| wants(Target::Gems(colour))) {
                    worth += 3.0;
                }
                if after.ice(cell) > 0 {
                    worth += 5.0;
                }
                if key_above(cell) {
                    worth += 6.0;
                }
                worth
            })
            .sum();
        let gained: f32 = made
            .iter()
            .map(|(_, kind)| match kind {
                Kind::Prism => 14.0,
                Kind::Burst(_) => 9.0,
                _ => 7.0,
            })
            .sum();
        cleared + gained
    }
}
