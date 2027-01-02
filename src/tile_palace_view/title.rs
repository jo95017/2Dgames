//! The game's name, with the flourishes due to a queen. The font is Cinzel Decorative.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{GOLD, SOOT, WHITE};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(64.0, 56.0),
            size: 96.0,
            colours: &[SOOT, GOLD],
        },
        Line {
            at: vec2(49.0, 206.0),
            size: 86.0,
            colours: &[SOOT, WHITE],
        },
    ];
    NAME.write(ink, &lines);
}
