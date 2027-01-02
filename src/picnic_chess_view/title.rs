//! The game's name, in letters that have eaten well. The font is Spicy Rice.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{CREAM, CRIMSON, GOLD};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(51.0, 54.0),
            size: 103.0,
            colours: &[CRIMSON, CREAM],
        },
        Line {
            at: vec2(51.0, 174.0),
            size: 107.5,
            colours: &[CRIMSON, GOLD],
        },
    ];
    NAME.write(ink, &lines);
}
