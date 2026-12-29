//! What falls from broken bricks.

use macroquad::math::Vec2;

use crate::shared::random::Random;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GiftKind {
    Wide,
    Three,
    Slow,
    Magnet,
    Net,
    /// A mixed blessing: a quicker ball, but every brick counts double.
    Rush,
}

impl GiftKind {
    pub const HELPFUL: [Self; 5] = [Self::Three, Self::Wide, Self::Slow, Self::Magnet, Self::Net];
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gift {
    pub kind: GiftKind,
    pub at: Vec2,
    pub age: f32,
}

/// Every kind once in a random order, then every kind again, so that luck never leaves
/// one out.
#[derive(Debug, Clone)]
pub struct Bag {
    left: Vec<GiftKind>,
    mixed: bool,
}

impl Bag {
    pub fn new(mixed: bool) -> Self {
        Self {
            left: Vec::new(),
            mixed,
        }
    }

    pub fn draw(&mut self, random: &mut Random) -> GiftKind {
        if self.left.is_empty() {
            self.left.extend(GiftKind::HELPFUL);
            if self.mixed {
                self.left.push(GiftKind::Rush);
            }
        }
        let pick = (random.unit() * self.left.len() as f32) as usize;
        self.left.swap_remove(pick)
    }
}
