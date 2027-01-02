//! The game's name, spelt out by fairies. The font is Griffy.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{GOLD, SOOT, WHITE};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(58.0, 55.0),
            size: 100.0,
            colours: &[SOOT, GOLD],
        },
        Line {
            at: vec2(177.0, 193.0),
            size: 100.0,
            colours: &[SOOT, WHITE],
        },
    ];
    NAME.write(ink, &lines);
}
