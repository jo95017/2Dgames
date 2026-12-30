//! The six pictures of palace life. Each is a square 600 units wide, drawn upwards from its
//! lower left corner, and each can move.

mod balloon;
mod bath;
mod cats;
mod feast;
mod goose;
mod horse;
mod things;

use macroquad::math::{Vec2, vec2};
pub use things::{rings, star};

use super::palette::{COOL, WARM, pen};
use crate::shared::ink::{Ink, Print};
use crate::shared::model::{Light, Pen};
use crate::tile_palace::WALLS;

/// How wide a picture is drawn.
pub const SIDE: f32 = 600.0;

/// How wide the small copy is, on the screen.
pub const SMALL: f32 = 208.0;

struct Picture {
    name: &'static str,
    light: Light,
    /// What keeps still.
    back: fn(&mut Pen),
    /// What moves, some seconds after it came to life. At 0 it is as it is on the tiles.
    /// Nothing in it may reach further out than the picture's frame is wide.
    front: fn(&mut Pen, f32),
}

const PICTURES: [Picture; WALLS] = [
    Picture {
        name: "THE QUEEN RIDES OUT",
        light: WARM,
        back: horse::back,
        front: horse::front,
    },
    Picture {
        name: "A LIGHT SUPPER",
        light: WARM,
        back: feast::back,
        front: feast::front,
    },
    Picture {
        name: "THE QUEEN GOES UP",
        light: WARM,
        back: balloon::back,
        front: balloon::front,
    },
    Picture {
        name: "THE GOOSE WAR",
        light: WARM,
        back: goose::back,
        front: goose::front,
    },
    Picture {
        name: "BATH NIGHT",
        light: COOL,
        back: bath::back,
        front: bath::front,
    },
    Picture {
        name: "ALL HER CATS",
        light: WARM,
        back: cats::back,
        front: cats::front,
    },
];

pub fn name(picture: usize) -> &'static str {
    PICTURES[picture].name
}

/// One picture, cut up in every way that the game needs.
pub struct Cuts {
    back: Print,
    whole: Print,
    /// The whole, for showing small.
    small: Print,
    /// Nine tiles, and sixteen.
    tiles: [Vec<Print>; 2],
}

impl Cuts {
    fn new(picture: &Picture) -> Self {
        let square = Vec2::splat(SIDE);
        let paint = |ink: &mut Ink, wide: f32, moves: bool| {
            let mut pen = pen(ink, picture.light, vec2(0.0, wide), wide / SIDE);
            (picture.back)(&mut pen);
            if moves {
                (picture.front)(&mut pen, 0.0);
            }
        };
        let back = Print::new(1.5, |ink| paint(ink, SIDE, false))
            .without_hidden(SIDE)
            .piece(Vec2::ZERO, square);
        let still = |wide: f32| {
            Print::new(1.5, |ink| paint(ink, wide, true))
                .without_hidden(wide)
                .piece(Vec2::ZERO, Vec2::splat(wide))
        };
        // Drawn again at its own size, the small copy has soft edges and no needless detail.
        let (whole, small) = (still(SIDE), still(SMALL));
        let tiles = [3, 4].map(|side| {
            let size = SIDE / side as f32;
            (0..side * side)
                .map(|i| {
                    let corner = vec2((i % side) as f32, (i / side) as f32) * size;
                    whole.piece(corner, Vec2::splat(size))
                })
                .collect()
        });
        Self {
            back,
            whole,
            small,
            tiles,
        }
    }

    pub fn all() -> Vec<Self> {
        PICTURES.iter().map(Self::new).collect()
    }

    /// The piece that belongs in one place, counted along the rows.
    pub fn tile(&self, side: usize, home: usize) -> &Print {
        &self.tiles[usize::from(side == 4)][home]
    }

    pub fn whole(&self) -> &Print {
        &self.whole
    }

    pub fn small(&self) -> &Print {
        &self.small
    }

    /// Draws the picture alive, `wide` across, with its top left corner at `at`.
    pub fn alive(&self, ink: &mut Ink, picture: usize, at: Vec2, wide: f32, time: f32) {
        let size = wide / SIDE;
        ink.print_at(&self.back, at, size);
        let Picture { light, front, .. } = PICTURES[picture];
        front(&mut pen(ink, light, at + vec2(0.0, wide), size), time);
    }
}
