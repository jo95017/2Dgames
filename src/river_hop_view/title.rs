//! The game's name, in letters that bounce. The font is Galindo.

use std::sync::LazyLock;

use macroquad::math::vec2;

use super::palette::{GOLD, SOOT, WHITE};
use crate::shared::ink::Ink;
use crate::shared::title::{Line, Title};

static NAME: LazyLock<Title> = LazyLock::new(|| Title::new(include_str!("title.txt")));

pub fn name(ink: &mut Ink) {
    let lines = [
        Line {
            at: vec2(47.5, 54.0),
            size: 100.0,
            colours: &[SOOT, GOLD],
        },
        Line {
            at: vec2(46.0, 175.0),
            size: 122.0,
            colours: &[SOOT, WHITE],
        },
    ];
    NAME.write(ink, &lines);
}
